# Design: Persistent JSONL Worker

## Goal

Expose bamlish to shell scripts and automation through a persistent, concurrent JSONL process
while preserving the existing one-shot CLI contract.

## Approved Approach

Use the Protocol-First Dispatch Table approach: a handwritten typed registry backs stable curated
commands and explicitly registered raw BAML function names.

## Context Map

### Files to Modify

| File                          | Purpose                   | Changes Needed                                                |
| ----------------------------- | ------------------------- | ------------------------------------------------------------- |
| `src/bin/bamlish.rs`          | CLI entry point           | Select one-shot or `serve` mode and compose the worker        |
| `src/bin/bamlish/protocol.rs` | New JSONL protocol module | Define envelopes and run the concurrent worker loop           |
| `src/bin/bamlish/invoker.rs`  | New invocation module     | Define the port, BAML adapter, validation, and dispatch table |
| `README.md`                   | Consumer documentation    | Document installation, JSONL usage, and stability guarantees  |

### Dependencies

| File                                    | Relationship                                                                |
| --------------------------------------- | --------------------------------------------------------------------------- |
| `src/lib.rs`                            | Re-exports the generated `B` client used by the adapter; no change required |
| `baml_client/functions/async_client.rs` | Supplies the typed calls; generated and not modified                        |
| `Cargo.toml`                            | Already provides serde, serde_json, tokio, and baml; no change required     |

No sibling project currently declares bamlish as a Cargo dependency. Several sibling projects
contain migration notes, but integrating them is outside this design.

### Existing Test Coverage

The inline tests in `src/bin/bamlish.rs` cover stdin JSON parsing, JSON serialization, and existing
command resolution. They do not cover persistent input, concurrency, request correlation, or
structured errors.

### Reference Patterns

- `src/bin/bamlish.rs` establishes stdin JSON input, stdout JSON output, stderr diagnostics, and
  typed calls through `bamlish::B`.
- `src/lib.rs` establishes that generated BAML code is consumed through re-exports rather than
  edited directly.

## Crate Ownership

- **Owner crate**: `bamlish` -- the worker is another transport over the crate's existing generated
  client.
- **Affected crates**: only the root `bamlish` crate.
- **New crate**: none.

## CLI Contract

The existing one-shot form remains valid:

```text
bamlish <curated-function>
```

The persistent form is additive:

```text
bamlish serve [--max-in-flight <positive-integer>]
```

`--max-in-flight` defaults to 8. One-shot commands preserve their current output shapes and exit
codes. The worker writes protocol responses only to stdout and diagnostics only to stderr.

## JSONL Protocol

Each non-empty stdin line contains one request:

```json
{
  "version": 1,
  "id": "req-42",
  "function": "quick-summarize",
  "params": { "first_messages": "...", "last_messages": "...", "tool_count": 3 }
}
```

Successful and failed calls produce one response line:

```json
{"version":1,"id":"req-42","ok":true,"result":{"summary":"..."}}
{"version":1,"id":"req-43","ok":false,"error":{"code":"invalid_params","message":"conversation_excerpt is required","retryable":false}}
```

Protocol rules:

- `version` must be `1`.
- `id` must be a non-empty string and unique among requests still in flight.
- `function` is either a stable kebab-case alias or an explicitly registered `baml:` name.
- `params` must be a JSON object matching the selected function's parameters.
- Responses may arrive out of order and always echo the request ID.
- Malformed input emits an error response with `id: null` and does not stop intake.
- EOF stops intake, drains in-flight requests, flushes stdout, and exits.
- Version 1 does not provide cancellation, partial streaming, or response ordering.

## Rust API

This feature adds no public Rust library API. The CLI and JSONL envelopes are the public consumer
contracts. The binary uses the following crate-private interfaces.

### Invocation Port

```rust
trait FunctionInvoker: Send + Sync {
    fn invoke(
        &self,
        function: &str,
        params: serde_json::Value,
    ) -> impl std::future::Future<
        Output = Result<serde_json::Value, InvocationError>,
    > + Send;
}
```

### Invocation Adapter

```rust
#[derive(Clone, Copy, Debug, Default)]
struct BamlFunctionInvoker;
```

`BamlFunctionInvoker` implements `FunctionInvoker` by validating JSON parameters and invoking the
matching typed member of `bamlish::B`.

### Protocol Types

```rust
#[derive(Debug, serde::Deserialize)]
struct WorkerRequest {
    version: u8,
    id: String,
    function: String,
    params: serde_json::Value,
}

#[derive(Debug, serde::Serialize)]
struct SuccessResponse {
    version: u8,
    id: String,
    ok: bool,
    result: serde_json::Value,
}

#[derive(Debug, serde::Serialize)]
struct ErrorResponse {
    version: u8,
    id: Option<String>,
    ok: bool,
    error: InvocationError,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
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

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
struct InvocationError {
    code: ErrorCode,
    message: String,
    retryable: bool,
}
```

The concrete success and error structs make the valid wire shapes explicit; constructors always set
`ok` to the corresponding value.

### Worker Function

```rust
async fn run_jsonl_worker<R, W, I>(
    reader: R,
    writer: W,
    max_in_flight: usize,
    invoker: I,
) -> std::io::Result<()>
where
    R: std::io::BufRead,
    W: std::io::Write + Send + 'static,
    I: FunctionInvoker + Clone + Send + Sync + 'static;
```

The worker owns bounded task scheduling, duplicate in-flight ID tracking, response serialization,
and graceful draining. A zero concurrency limit is rejected during CLI argument validation.

## Dispatch Registry

The initial registry deliberately covers only the five existing commands:

| Stable name              | Raw name                     | Generated call            |
| ------------------------ | ---------------------------- | ------------------------- |
| `quick-summarize`        | `baml:QuickSummarize`        | `B.QuickSummarize`        |
| `extract-decisions`      | `baml:ExtractKeyDecisions`   | `B.ExtractKeyDecisions`   |
| `summarize-conversation` | `baml:SummarizeConversation` | `B.SummarizeConversation` |
| `local-chat`             | `baml:LocalChat`             | `B.LocalChat`             |
| `local-agent-summary`    | `baml:LocalAgentSummary`     | `B.LocalAgentSummary`     |

Stable names are compatibility commitments. Raw names mirror BAML schema names and may change when
the schema changes. Additional raw-only adapters are added only when a consumer needs them.

## Data Flow

1. Source: the worker reads one newline-delimited request from stdin.
2. Parse: the protocol module validates the envelope, version, and in-flight ID.
3. Dispatch: the worker passes the function and parameters through `FunctionInvoker`.
4. Adapt: `BamlFunctionInvoker` validates typed parameters and calls the generated BAML client.
5. Sink: the worker serializes one correlated response and writes it atomically to stdout.

## Hexagonal Boundaries

- **Port**: `FunctionInvoker` isolates protocol and concurrency behavior from LLM execution.
- **Production adapter**: `BamlFunctionInvoker` invokes the generated BAML client.
- **Test adapter**: an inline fake invoker returns deterministic values, delays, and errors without
  API keys.

The process transport uses generic `BufRead` and `Write` bounds, allowing in-memory protocol tests
without another I/O abstraction.

## Test Strategy

- Parse and serialize valid protocol envelopes.
- Continue after malformed JSON and unsupported protocol versions.
- Reject missing fields, unknown functions, invalid parameters, and duplicate in-flight IDs.
- Correlate out-of-order concurrent responses by ID.
- Enforce the configured in-flight bound.
- Drain accepted requests after EOF.
- Verify stable and raw names reach the same fake or typed dispatch branch.
- Preserve all existing one-shot command tests.
- Run `cargo xtask check`, `cargo test`, and `cargo xtask pre-commit` offline.

## Out Of Scope

- Registering BAML functions beyond the existing five.
- Generating dispatch adapters from BAML schemas or generated Rust.
- HTTP, Unix sockets, or a separately managed daemon.
- Client SDKs for non-Rust languages.
- Request cancellation, partial streaming, and ordered responses.
- Migrating sibling projects to bamlish.
- Changing BAML schemas or generated client code.

## Risk

- [ ] Breaking Rust API changes: no.
- [ ] Breaking existing CLI changes: no; existing commands retain their contracts.
- [ ] New external dependency: no.
- [ ] Feature flag required: no.
- [x] New serialized contract: yes; protocol version 1 and stable aliases require compatibility
      discipline.
- [x] Concurrent output: yes; complete responses must be serialized under one writer lock so JSONL
      records cannot interleave.
