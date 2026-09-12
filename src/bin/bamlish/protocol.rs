#![cfg_attr(not(test), allow(dead_code))]

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum ErrorCode {
    InvalidJson,
    UnsupportedVersion,
    InvalidRequest,
    DuplicateId,
    UnknownFunction,
    InvalidParams,
    ProviderFailure,
    SerializationFailure,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct InvocationError {
    code: ErrorCode,
    message: String,
    retryable: bool,
}

impl InvocationError {
    fn new(code: ErrorCode, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code,
            message: message.into(),
            retryable,
        }
    }
}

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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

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
}
