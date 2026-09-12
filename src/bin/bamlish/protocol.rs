#![cfg_attr(not(test), allow(dead_code))]

use serde::Serialize;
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
}
