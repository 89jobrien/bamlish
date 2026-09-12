use serde::{Deserialize, Serialize};
use serde_json::Value;

use bamlish::B;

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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QuickSummarizeParams {
    first_messages: String,
    last_messages: String,
    tool_count: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExtractDecisionsParams {
    conversation_excerpt: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SummarizeConversationParams {
    transcript_excerpt: String,
    session_id: String,
    total_messages: i64,
    total_tool_uses: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LocalChatParams {
    message: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LocalAgentSummaryParams {
    agents: String,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) enum InvocationCall {
    QuickSummarize {
        first_messages: String,
        last_messages: String,
        tool_count: i64,
    },
    ExtractKeyDecisions {
        conversation_excerpt: String,
    },
    SummarizeConversation {
        transcript_excerpt: String,
        session_id: String,
        total_messages: i64,
        total_tool_uses: i64,
    },
    LocalChat {
        message: String,
    },
    LocalAgentSummary {
        agents: String,
    },
}

impl InvocationCall {
    pub(super) fn parse(function: FunctionName, params: Value) -> Result<Self, InvocationError> {
        match function {
            FunctionName::QuickSummarize => {
                let value: QuickSummarizeParams =
                    decode_params(params, "first_messages, last_messages, or tool_count")?;
                Ok(Self::QuickSummarize {
                    first_messages: value.first_messages,
                    last_messages: value.last_messages,
                    tool_count: value.tool_count,
                })
            }
            FunctionName::ExtractKeyDecisions => {
                let value: ExtractDecisionsParams = decode_params(params, "conversation_excerpt")?;
                Ok(Self::ExtractKeyDecisions {
                    conversation_excerpt: value.conversation_excerpt,
                })
            }
            FunctionName::SummarizeConversation => {
                let value: SummarizeConversationParams = decode_params(
                    params,
                    "transcript_excerpt, session_id, total_messages, or total_tool_uses",
                )?;
                Ok(Self::SummarizeConversation {
                    transcript_excerpt: value.transcript_excerpt,
                    session_id: value.session_id,
                    total_messages: value.total_messages,
                    total_tool_uses: value.total_tool_uses,
                })
            }
            FunctionName::LocalChat => {
                let value: LocalChatParams = decode_params(params, "message")?;
                Ok(Self::LocalChat {
                    message: value.message,
                })
            }
            FunctionName::LocalAgentSummary => {
                let value: LocalAgentSummaryParams = decode_params(params, "agents")?;
                Ok(Self::LocalAgentSummary {
                    agents: value.agents,
                })
            }
        }
    }
}

fn decode_params<T>(params: Value, fields: &str) -> Result<T, InvocationError>
where
    T: for<'de> Deserialize<'de>,
{
    serde_json::from_value(params).map_err(|error| {
        InvocationError::new(
            ErrorCode::InvalidParams,
            format!("invalid {fields}: {error}"),
            false,
        )
    })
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
        let function = resolve_function(function)?;
        let call = InvocationCall::parse(function, params)?;

        match call {
            InvocationCall::QuickSummarize {
                first_messages,
                last_messages,
                tool_count,
            } => B
                .QuickSummarize
                .call(&first_messages, &last_messages, tool_count)
                .await
                .map(|summary| serde_json::json!({ "summary": summary }))
                .map_err(provider_failure),
            InvocationCall::ExtractKeyDecisions {
                conversation_excerpt,
            } => {
                let value = B
                    .ExtractKeyDecisions
                    .call(&conversation_excerpt)
                    .await
                    .map_err(provider_failure)?;
                serialize_result(value)
            }
            InvocationCall::SummarizeConversation {
                transcript_excerpt,
                session_id,
                total_messages,
                total_tool_uses,
            } => {
                let value = B
                    .SummarizeConversation
                    .call(
                        &transcript_excerpt,
                        &session_id,
                        total_messages,
                        total_tool_uses,
                    )
                    .await
                    .map_err(provider_failure)?;
                serialize_result(value)
            }
            InvocationCall::LocalChat { message } => B
                .LocalChat
                .call(&message)
                .await
                .map(|response| serde_json::json!({ "response": response }))
                .map_err(provider_failure),
            InvocationCall::LocalAgentSummary { agents } => B
                .LocalAgentSummary
                .call(&agents)
                .await
                .map(|summary| serde_json::json!({ "summary": summary }))
                .map_err(provider_failure),
        }
    }
}

fn provider_failure(_error: impl std::fmt::Display) -> InvocationError {
    InvocationError::new(ErrorCode::ProviderFailure, "provider call failed", true)
}

fn serialize_result(value: impl Serialize) -> Result<Value, InvocationError> {
    serde_json::to_value(value).map_err(|error| {
        InvocationError::new(ErrorCode::SerializationFailure, error.to_string(), false)
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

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

    #[test]
    fn invocation_call_requires_typed_parameters() {
        let cases = [
            (
                FunctionName::QuickSummarize,
                json!({"first_messages":"first","last_messages":"last","tool_count":3}),
                InvocationCall::QuickSummarize {
                    first_messages: "first".to_string(),
                    last_messages: "last".to_string(),
                    tool_count: 3,
                },
            ),
            (
                FunctionName::ExtractKeyDecisions,
                json!({"conversation_excerpt":"excerpt"}),
                InvocationCall::ExtractKeyDecisions {
                    conversation_excerpt: "excerpt".to_string(),
                },
            ),
            (
                FunctionName::SummarizeConversation,
                json!({"transcript_excerpt":"transcript","session_id":"session","total_messages":4,"total_tool_uses":2}),
                InvocationCall::SummarizeConversation {
                    transcript_excerpt: "transcript".to_string(),
                    session_id: "session".to_string(),
                    total_messages: 4,
                    total_tool_uses: 2,
                },
            ),
            (
                FunctionName::LocalChat,
                json!({"message":"hello"}),
                InvocationCall::LocalChat {
                    message: "hello".to_string(),
                },
            ),
            (
                FunctionName::LocalAgentSummary,
                json!({"agents":"agents"}),
                InvocationCall::LocalAgentSummary {
                    agents: "agents".to_string(),
                },
            ),
        ];

        for (function, params, expected) in cases {
            assert_eq!(InvocationCall::parse(function, params).unwrap(), expected);
        }

        let invalid = [
            (FunctionName::LocalChat, json!({}), "message"),
            (
                FunctionName::QuickSummarize,
                json!({"first_messages":"first","last_messages":"last","tool_count":"3"}),
                "tool_count",
            ),
            (FunctionName::LocalAgentSummary, json!([]), "agents"),
        ];
        for (function, params, field) in invalid {
            let error = InvocationCall::parse(function, params).unwrap_err();
            assert_eq!(error.code, ErrorCode::InvalidParams);
            assert!(!error.retryable);
            assert!(error.message.contains(field), "{}", error.message);
        }
    }

    #[test]
    fn baml_invoker_satisfies_worker_bounds() {
        fn assert_invoker<T: FunctionInvoker + Clone + Send + Sync + 'static>() {}

        assert_invoker::<BamlFunctionInvoker>();
    }

    #[test]
    fn provider_failure_sanitizes_upstream_details() {
        let error = provider_failure("endpoint contained a credential");

        assert_eq!(error.code, ErrorCode::ProviderFailure);
        assert_eq!(error.message, "provider call failed");
        assert!(error.retryable);
    }
}
