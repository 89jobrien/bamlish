#![cfg_attr(not(test), allow(dead_code))]

use serde::Serialize;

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
    function: FunctionName,
}

const REGISTRY: &[RegistryEntry] = &[
    RegistryEntry {
        stable: "quick-summarize",
        raw: "baml:QuickSummarize",
        function: FunctionName::QuickSummarize,
    },
    RegistryEntry {
        stable: "extract-decisions",
        raw: "baml:ExtractKeyDecisions",
        function: FunctionName::ExtractKeyDecisions,
    },
    RegistryEntry {
        stable: "summarize-conversation",
        raw: "baml:SummarizeConversation",
        function: FunctionName::SummarizeConversation,
    },
    RegistryEntry {
        stable: "local-chat",
        raw: "baml:LocalChat",
        function: FunctionName::LocalChat,
    },
    RegistryEntry {
        stable: "local-agent-summary",
        raw: "baml:LocalAgentSummary",
        function: FunctionName::LocalAgentSummary,
    },
];

pub(super) fn resolve_function(name: &str) -> Result<FunctionName, InvocationError> {
    REGISTRY
        .iter()
        .find(|entry| name == entry.stable || name == entry.raw)
        .map(|entry| entry.function)
        .ok_or_else(|| {
            InvocationError::new(
                ErrorCode::UnknownFunction,
                format!("unknown function: {name}"),
                false,
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_resolves_stable_and_raw_names() {
        let pairs = [
            (
                "quick-summarize",
                "baml:QuickSummarize",
                FunctionName::QuickSummarize,
            ),
            (
                "extract-decisions",
                "baml:ExtractKeyDecisions",
                FunctionName::ExtractKeyDecisions,
            ),
            (
                "summarize-conversation",
                "baml:SummarizeConversation",
                FunctionName::SummarizeConversation,
            ),
            ("local-chat", "baml:LocalChat", FunctionName::LocalChat),
            (
                "local-agent-summary",
                "baml:LocalAgentSummary",
                FunctionName::LocalAgentSummary,
            ),
        ];

        for (stable, raw, expected) in pairs {
            assert_eq!(resolve_function(stable).unwrap(), expected);
            assert_eq!(resolve_function(raw).unwrap(), expected);
        }

        for name in ["QuickSummarize", "baml:AnalyzeBranch"] {
            let error = resolve_function(name).unwrap_err();
            assert_eq!(error.code, ErrorCode::UnknownFunction);
            assert!(!error.retryable);
        }
    }
}
