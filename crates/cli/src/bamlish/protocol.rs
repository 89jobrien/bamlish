//! Serves version 1 JSONL requests with bounded concurrent BAML invocation.

use std::collections::HashSet;
use std::io::{self, BufRead, Write};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::task::JoinSet;

use super::invoker::{ErrorCode, FunctionInvoker, InvocationError};

#[derive(Debug, Serialize)]
struct SuccessResponse {
    version: u8,
    id: String,
    ok: bool,
    result: Value,
}

impl SuccessResponse {
    fn new(id: String, result: Value) -> Self {
        Self {
            version: 1,
            id,
            ok: true,
            result,
        }
    }
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    version: u8,
    id: Option<String>,
    ok: bool,
    error: InvocationError,
}

impl ErrorResponse {
    fn new(id: Option<String>, error: InvocationError) -> Self {
        Self {
            version: 1,
            id,
            ok: false,
            error,
        }
    }
}

#[derive(Debug, Deserialize)]
struct WorkerRequest {
    version: u8,
    id: String,
    function: String,
    params: Value,
}

fn parse_worker_request(line: &str) -> Result<WorkerRequest, ErrorResponse> {
    let value: Value = serde_json::from_str(line).map_err(|_| {
        ErrorResponse::new(
            None,
            InvocationError::new(ErrorCode::InvalidJson, "invalid JSON", false),
        )
    })?;
    let id = value
        .as_object()
        .and_then(|object| object.get("id"))
        .and_then(Value::as_str)
        .filter(|id| !id.trim().is_empty())
        .map(str::to_owned);
    let request: WorkerRequest = serde_json::from_value(value).map_err(|error| {
        ErrorResponse::new(
            id.clone(),
            InvocationError::new(
                ErrorCode::InvalidRequest,
                format!("invalid request: {error}"),
                false,
            ),
        )
    })?;

    if request.version != 1 {
        return Err(ErrorResponse::new(
            id,
            InvocationError::new(ErrorCode::UnsupportedVersion, "unsupported version", false),
        ));
    }
    if request.id.trim().is_empty() {
        return Err(ErrorResponse::new(
            None,
            InvocationError::new(ErrorCode::InvalidRequest, "invalid id", false),
        ));
    }
    if request.function.trim().is_empty() {
        return Err(ErrorResponse::new(
            id,
            InvocationError::new(ErrorCode::InvalidRequest, "invalid function", false),
        ));
    }
    if !request.params.is_object() {
        return Err(ErrorResponse::new(
            id,
            InvocationError::new(ErrorCode::InvalidRequest, "invalid params", false),
        ));
    }

    Ok(request)
}

pub(super) async fn run_jsonl_worker<R, W, I>(
    mut reader: R,
    writer: W,
    max_in_flight: usize,
    invoker: I,
) -> io::Result<()>
where
    R: BufRead,
    W: Write + Send + 'static,
    I: FunctionInvoker + Clone + Send + Sync + 'static,
{
    if max_in_flight == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "max_in_flight must be greater than zero",
        ));
    }

    let writer = Arc::new(Mutex::new(writer));
    let in_flight_ids = Arc::new(Mutex::new(HashSet::new()));
    let mut tasks = JoinSet::new();
    let mut line = String::new();
    let mut first_error = None;

    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                first_error.get_or_insert(error);
                break;
            }
        }
        if line.trim().is_empty() {
            continue;
        }
        let request = match parse_worker_request(&line) {
            Ok(request) => request,
            Err(response) => {
                if let Err(error) = write_response(&writer, &response) {
                    first_error.get_or_insert(error);
                    break;
                }
                continue;
            }
        };
        let inserted = in_flight_ids
            .lock()
            .map_err(|_| io::Error::other("in-flight ID mutex poisoned"))?
            .insert(request.id.clone());
        if !inserted {
            if let Err(error) = write_response(
                &writer,
                &ErrorResponse::new(
                    Some(request.id),
                    InvocationError::new(
                        ErrorCode::DuplicateId,
                        "duplicate in-flight request ID",
                        false,
                    ),
                ),
            ) {
                first_error.get_or_insert(error);
                break;
            }
            continue;
        }

        let task_writer = Arc::clone(&writer);
        let task_invoker = invoker.clone();
        let in_flight_id = InFlightId {
            id: request.id.clone(),
            ids: Arc::clone(&in_flight_ids),
        };
        tasks.spawn(async move {
            let _in_flight_id = in_flight_id;
            let response = task_invoker.invoke(&request.function, request.params).await;
            match response {
                Ok(result) => {
                    write_response(&task_writer, &SuccessResponse::new(request.id, result))
                }
                Err(error) => {
                    write_response(&task_writer, &ErrorResponse::new(Some(request.id), error))
                }
            }
        });

        if tasks.len() == max_in_flight {
            record_first_error(&mut first_error, join_next(&mut tasks).await);
        }
    }

    while !tasks.is_empty() {
        record_first_error(&mut first_error, join_next(&mut tasks).await);
    }
    let flush_result = writer
        .lock()
        .map_err(|_| io::Error::other("writer mutex poisoned"))
        .and_then(|mut writer| writer.flush());
    record_first_error(&mut first_error, flush_result);

    match first_error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

struct InFlightId {
    id: String,
    ids: Arc<Mutex<HashSet<String>>>,
}

impl Drop for InFlightId {
    fn drop(&mut self) {
        if let Ok(mut ids) = self.ids.lock() {
            ids.remove(&self.id);
        }
    }
}

fn write_response<W>(writer: &Arc<Mutex<W>>, response: &impl Serialize) -> io::Result<()>
where
    W: Write,
{
    let mut record = serde_json::to_vec(response).map_err(io::Error::other)?;
    record.push(b'\n');
    writer
        .lock()
        .map_err(|_| io::Error::other("writer mutex poisoned"))?
        .write_all(&record)
}

async fn join_next(tasks: &mut JoinSet<io::Result<()>>) -> io::Result<()> {
    tasks
        .join_next()
        .await
        .ok_or_else(|| io::Error::other("worker task set unexpectedly empty"))?
        .map_err(io::Error::other)?
}

fn record_first_error(first_error: &mut Option<io::Error>, result: io::Result<()>) {
    if let Err(error) = result {
        first_error.get_or_insert(error);
    }
}

#[cfg(test)]
mod tests {
    use std::io::{self, Cursor, Write};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use serde_json::json;

    use super::*;
    use crate::invoker::FunctionInvoker;

    #[derive(Clone, Default)]
    struct FakeInvoker {
        active: Arc<AtomicUsize>,
        completed: Arc<AtomicUsize>,
        peak: Arc<AtomicUsize>,
    }

    impl FunctionInvoker for FakeInvoker {
        async fn invoke(&self, _function: &str, params: Value) -> Result<Value, InvocationError> {
            let active = self.active.fetch_add(1, Ordering::SeqCst) + 1;
            self.peak.fetch_max(active, Ordering::SeqCst);
            if let Some(delay_ms) = params.get("delay_ms").and_then(Value::as_u64) {
                tokio::time::sleep(Duration::from_millis(delay_ms)).await;
            }
            self.active.fetch_sub(1, Ordering::SeqCst);
            self.completed.fetch_add(1, Ordering::SeqCst);
            Ok(json!({ "seen": params }))
        }
    }

    #[derive(Clone, Default)]
    struct FailFirstWriter {
        bytes: Arc<Mutex<Vec<u8>>>,
        flushed: Arc<AtomicBool>,
        writes: Arc<AtomicUsize>,
    }

    impl Write for FailFirstWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if self.writes.fetch_add(1, Ordering::SeqCst) == 0 {
                return Err(io::Error::other("intentional first write failure"));
            }
            self.bytes.lock().unwrap().write(buf)
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushed.store(true, Ordering::SeqCst);
            Ok(())
        }
    }

    #[derive(Clone, Default)]
    struct TestWriter(Arc<Mutex<Vec<u8>>>);

    impl Write for TestWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(buf)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn response_envelopes_serialize_exact_wire_shapes() {
        let success = SuccessResponse::new("req-1".to_string(), json!({ "summary": "ok" }));
        let error = ErrorResponse::new(
            None,
            InvocationError::new(ErrorCode::InvalidJson, "bad line", false),
        );

        assert_eq!(
            serde_json::to_string(&success).unwrap(),
            r#"{"version":1,"id":"req-1","ok":true,"result":{"summary":"ok"}}"#
        );
        assert_eq!(
            serde_json::to_string(&error).unwrap(),
            r#"{"version":1,"id":null,"ok":false,"error":{"code":"invalid_json","message":"bad line","retryable":false}}"#
        );
    }

    #[test]
    fn parse_worker_request_validates_protocol_contract() {
        let request = parse_worker_request(
            r#"{"version":1,"id":"req-1","function":"quick-summarize","params":{"tool_count":2}}"#,
        )
        .unwrap();
        assert_eq!(request.version, 1);
        assert_eq!(request.id, "req-1");
        assert_eq!(request.function, "quick-summarize");
        assert_eq!(request.params, json!({ "tool_count": 2 }));

        let cases = [
            ("not json", ErrorCode::InvalidJson, None),
            (
                r#"{"version":2,"id":"v2","function":"quick-summarize","params":{}}"#,
                ErrorCode::UnsupportedVersion,
                Some("v2"),
            ),
            (
                r#"{"version":1,"id":"","function":"quick-summarize","params":{}}"#,
                ErrorCode::InvalidRequest,
                None,
            ),
            (
                r#"{"version":1,"id":"missing-function","params":{}}"#,
                ErrorCode::InvalidRequest,
                Some("missing-function"),
            ),
            (
                r#"{"version":1,"id":"empty-function","function":"  ","params":{}}"#,
                ErrorCode::InvalidRequest,
                Some("empty-function"),
            ),
            (
                r#"{"version":1,"id":"missing-params","function":"quick-summarize"}"#,
                ErrorCode::InvalidRequest,
                Some("missing-params"),
            ),
            (
                r#"{"version":1,"id":"bad-params","function":"quick-summarize","params":[]}"#,
                ErrorCode::InvalidRequest,
                Some("bad-params"),
            ),
        ];

        for (line, code, id) in cases {
            let response = parse_worker_request(line).unwrap_err();
            assert_eq!(response.error.code, code);
            assert_eq!(response.id.as_deref(), id);
        }
    }

    #[tokio::test]
    async fn worker_processes_request_and_drains_at_eof() {
        let input = Cursor::new(
            br#"{"version":1,"id":"req-1","function":"quick-summarize","params":{"value":7}}
"#,
        );
        let writer = TestWriter::default();
        let output = Arc::clone(&writer.0);

        run_jsonl_worker(input, writer, 1, FakeInvoker::default())
            .await
            .unwrap();

        let bytes = output.lock().unwrap().clone();
        let response: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(response["version"], 1);
        assert_eq!(response["id"], "req-1");
        assert_eq!(response["ok"], true);
        assert_eq!(response["result"], json!({ "seen": { "value": 7 } }));
    }

    #[tokio::test]
    async fn worker_continues_after_protocol_errors() {
        let input = Cursor::new(
            b"not json\n{\"version\":2,\"id\":\"v2\",\"function\":\"local-chat\",\"params\":{}}\n{\"version\":1,\"id\":\"missing\",\"params\":{}}\n{\"version\":1,\"id\":\"valid\",\"function\":\"local-chat\",\"params\":{\"message\":\"hi\"}}\n",
        );
        let writer = TestWriter::default();
        let output = Arc::clone(&writer.0);

        run_jsonl_worker(input, writer, 1, FakeInvoker::default())
            .await
            .unwrap();

        let bytes = output.lock().unwrap().clone();
        let responses: Vec<Value> = String::from_utf8(bytes)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(responses.len(), 4);
        assert_eq!(responses[0]["id"], Value::Null);
        assert_eq!(responses[0]["error"]["code"], "invalid_json");
        assert_eq!(responses[1]["id"], "v2");
        assert_eq!(responses[1]["error"]["code"], "unsupported_version");
        assert_eq!(responses[2]["id"], "missing");
        assert_eq!(responses[2]["error"]["code"], "invalid_request");
        assert_eq!(responses[3]["id"], "valid");
        assert_eq!(responses[3]["ok"], true);
    }

    #[tokio::test]
    async fn worker_rejects_only_in_flight_duplicate_ids() {
        let input = Cursor::new(
            b"{\"version\":1,\"id\":\"same\",\"function\":\"local-chat\",\"params\":{\"attempt\":1,\"delay_ms\":10}}\n{\"version\":1,\"id\":\"same\",\"function\":\"local-chat\",\"params\":{\"attempt\":2,\"delay_ms\":10}}\n{\"version\":1,\"id\":\"blocker\",\"function\":\"local-chat\",\"params\":{\"delay_ms\":50}}\n{\"version\":1,\"id\":\"same\",\"function\":\"local-chat\",\"params\":{\"attempt\":3}}\n",
        );
        let writer = TestWriter::default();
        let output = Arc::clone(&writer.0);

        run_jsonl_worker(input, writer, 2, FakeInvoker::default())
            .await
            .unwrap();

        let bytes = output.lock().unwrap().clone();
        let responses: Vec<Value> = String::from_utf8(bytes)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let same: Vec<&Value> = responses
            .iter()
            .filter(|response| response["id"] == "same")
            .collect();
        assert_eq!(same.len(), 3);
        assert_eq!(
            same.iter()
                .filter(|response| response["ok"] == true)
                .count(),
            2
        );
        assert_eq!(
            same.iter()
                .filter(|response| response["error"]["code"] == "duplicate_id")
                .count(),
            1
        );
        assert!(
            same.iter()
                .any(|response| response["result"]["seen"]["attempt"] == 1)
        );
        assert!(
            same.iter()
                .any(|response| response["result"]["seen"]["attempt"] == 3)
        );
    }

    #[tokio::test]
    async fn worker_correlates_out_of_order_responses() {
        let input = Cursor::new(
            b"{\"version\":1,\"id\":\"slow\",\"function\":\"local-chat\",\"params\":{\"value\":\"slow-value\",\"delay_ms\":50}}\n{\"version\":1,\"id\":\"fast\",\"function\":\"local-chat\",\"params\":{\"value\":\"fast-value\",\"delay_ms\":1}}\n",
        );
        let writer = TestWriter::default();
        let output = Arc::clone(&writer.0);

        run_jsonl_worker(input, writer, 2, FakeInvoker::default())
            .await
            .unwrap();

        let bytes = output.lock().unwrap().clone();
        let responses: Vec<Value> = String::from_utf8(bytes)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(responses[0]["id"], "fast");
        assert_eq!(responses[0]["result"]["seen"]["value"], "fast-value");
        assert_eq!(responses[1]["id"], "slow");
        assert_eq!(responses[1]["result"]["seen"]["value"], "slow-value");
    }

    #[tokio::test]
    async fn worker_never_exceeds_max_in_flight() {
        let lines = (0..6)
            .map(|id| {
                format!(
                    "{{\"version\":1,\"id\":\"req-{id}\",\"function\":\"local-chat\",\"params\":{{\"delay_ms\":10}}}}\n"
                )
            })
            .collect::<String>();
        let invoker = FakeInvoker::default();
        let peak = Arc::clone(&invoker.peak);
        let writer = TestWriter::default();
        let output = Arc::clone(&writer.0);

        run_jsonl_worker(Cursor::new(lines), writer, 2, invoker)
            .await
            .unwrap();

        assert_eq!(
            String::from_utf8(output.lock().unwrap().clone())
                .unwrap()
                .lines()
                .count(),
            6
        );
        assert_eq!(peak.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn worker_rejects_zero_max_in_flight() {
        let error = run_jsonl_worker(
            Cursor::new(Vec::<u8>::new()),
            TestWriter::default(),
            0,
            FakeInvoker::default(),
        )
        .await
        .unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[tokio::test]
    async fn worker_drains_and_flushes_after_task_failure() {
        let input = Cursor::new(
            b"{\"version\":1,\"id\":\"first\",\"function\":\"local-chat\",\"params\":{}}\n{\"version\":1,\"id\":\"second\",\"function\":\"local-chat\",\"params\":{\"delay_ms\":20}}\n",
        );
        let invoker = FakeInvoker::default();
        let completed = Arc::clone(&invoker.completed);
        let writer = FailFirstWriter::default();
        let flushed = Arc::clone(&writer.flushed);

        let error = run_jsonl_worker(input, writer, 2, invoker)
            .await
            .unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::Other);
        assert_eq!(completed.load(Ordering::SeqCst), 2);
        assert!(flushed.load(Ordering::SeqCst));
    }
}
