//! Resolves CLI function aliases, invokes generated runnables, and maps stable errors.

use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ErrorCode {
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
pub(super) struct InvocationError {
    pub(super) code: ErrorCode,
    pub(super) message: String,
    pub(super) retryable: bool,
}

impl InvocationError {
    pub(super) fn new(code: ErrorCode, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code,
            message: message.into(),
            retryable,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum FunctionName {
    QuickSummarize,
    ExtractKeyDecisions,
    SummarizeConversation,
    LocalChat,
    LocalAgentSummary,
}

#[derive(Clone, Copy)]
struct RegistryEntry {
    stable: &'static str,
    raw: &'static str,
}

const REGISTRY: &[RegistryEntry] = &[
    RegistryEntry {
        stable: "quick-summarize",
        raw: "baml:QuickSummarize",
    },
    RegistryEntry {
        stable: "extract-decisions",
        raw: "baml:ExtractKeyDecisions",
    },
    RegistryEntry {
        stable: "summarize-conversation",
        raw: "baml:SummarizeConversation",
    },
    RegistryEntry {
        stable: "local-chat",
        raw: "baml:LocalChat",
    },
    RegistryEntry {
        stable: "local-agent-summary",
        raw: "baml:LocalAgentSummary",
    },
];

fn canonical_name(name: &str) -> &str {
    REGISTRY
        .iter()
        .find(|entry| name == entry.stable || name == entry.raw)
        .map_or(name, |entry| entry.raw)
}

pub(super) trait FunctionInvoker {
    fn invoke(
        &self,
        function: &str,
        params: Value,
    ) -> impl std::future::Future<Output = Result<Value, InvocationError>> + Send;
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct BamlFunctionInvoker;

impl FunctionInvoker for BamlFunctionInvoker {
    async fn invoke(&self, function: &str, params: Value) -> Result<Value, InvocationError> {
        let canonical = canonical_name(function);
        bamlish::invoke_runnable(canonical, params)
            .await
            .map(|value| shape_legacy_result(canonical, value))
            .map_err(map_invoke_error)
    }
}

fn shape_legacy_result(function: &str, value: Value) -> Value {
    match function {
        "baml:QuickSummarize" | "baml:LocalAgentSummary" => {
            serde_json::json!({ "summary": value })
        }
        "baml:LocalChat" => serde_json::json!({ "response": value }),
        _ => value,
    }
}

fn map_invoke_error(error: bamlish::InvokeError) -> InvocationError {
    match error {
        bamlish::InvokeError::UnknownRunnable { name } => InvocationError::new(
            ErrorCode::UnknownFunction,
            format!("unknown function: {name}"),
            false,
        ),
        bamlish::InvokeError::InvalidArguments { message, .. } => {
            InvocationError::new(ErrorCode::InvalidParams, message, false)
        }
        bamlish::InvokeError::Execution { .. } => {
            InvocationError::new(ErrorCode::ProviderFailure, "provider call failed", true)
        }
        bamlish::InvokeError::Serialization { message, .. } => {
            InvocationError::new(ErrorCode::SerializationFailure, message, false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_resolves_stable_and_raw_names() {
        for entry in REGISTRY {
            assert_eq!(canonical_name(entry.stable), entry.raw);
            assert_eq!(canonical_name(entry.raw), entry.raw);
            assert!(bamlish::runnable(entry.raw).is_some());
        }
    }

    #[test]
    fn generated_names_pass_through_to_core_catalog() {
        assert_eq!(canonical_name("analyze_branch"), "analyze_branch");
        assert!(bamlish::runnable(canonical_name("analyze_branch")).is_some());
    }

    #[test]
    fn unknown_function_error_is_stable() {
        let error = map_invoke_error(bamlish::InvokeError::UnknownRunnable {
            name: "missing".into(),
        });
        assert_eq!(error.code, ErrorCode::UnknownFunction);
        assert!(!error.retryable);
    }

    #[test]
    fn stable_string_results_keep_their_documented_shapes() {
        assert_eq!(
            shape_legacy_result("baml:QuickSummarize", Value::String("ok".into())),
            serde_json::json!({ "summary": "ok" })
        );
        assert_eq!(
            shape_legacy_result("baml:LocalChat", Value::String("ok".into())),
            serde_json::json!({ "response": "ok" })
        );
    }
}
