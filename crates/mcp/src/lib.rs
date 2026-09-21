//! Adapts the generated runnable catalog into bounded MCP tool routes.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use bamlish::{InvokeError, RunnableDefinition};
use rmcp::handler::server::tool::{ToolCallContext, ToolRoute, ToolRouter};
use rmcp::model::{
    CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerInfo, Tool,
    ToolAnnotations,
};
use rmcp::{ErrorData, ServerHandler, tool_handler};
use serde_json::{Value, json};
use tokio::sync::Semaphore;

const MAX_ARGUMENT_BYTES: usize = 1024 * 1024;
const MAX_CONCURRENT_CALLS: usize = 8;
const CALL_TIMEOUT: Duration = Duration::from_secs(120);

/// Executes one generated runnable independently of the MCP protocol adapter.
pub trait RunnableExecutor: Clone + Send + Sync + 'static {
    /// Invokes `runnable` with validated JSON-compatible arguments.
    fn invoke(
        &self,
        runnable: &'static RunnableDefinition,
        arguments: Value,
    ) -> impl Future<Output = Result<Value, InvokeError>> + Send;
}

/// Production executor backed by the generated bamlish client.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreRunnableExecutor;

impl RunnableExecutor for CoreRunnableExecutor {
    async fn invoke(
        &self,
        runnable: &'static RunnableDefinition,
        arguments: Value,
    ) -> Result<Value, InvokeError> {
        bamlish::invoke_runnable(runnable.name(), arguments).await
    }
}

/// Error encountered while constructing the generated MCP tool router.
#[derive(Debug, thiserror::Error)]
pub enum McpBuildError {
    /// A generated schema is not valid JSON.
    #[error("invalid {kind} schema for {runnable}: {source}")]
    InvalidSchema {
        runnable: &'static str,
        kind: &'static str,
        source: serde_json::Error,
    },
    /// MCP requires both input and output schemas to be JSON objects.
    #[error("{kind} schema for {runnable} must be an object")]
    NonObjectSchema {
        runnable: &'static str,
        kind: &'static str,
    },
}

/// MCP service exposing every generated BAML runnable as a tool.
#[derive(Debug, Clone)]
pub struct BamlishMcp<E> {
    executor: E,
    limiter: Arc<Semaphore>,
    tool_router: ToolRouter<Self>,
}

impl<E: RunnableExecutor> BamlishMcp<E> {
    /// Builds a server and dynamically registers the generated runnable catalog.
    pub fn new(executor: E) -> Result<Self, McpBuildError> {
        let mut server = Self {
            executor,
            limiter: Arc::new(Semaphore::new(MAX_CONCURRENT_CALLS)),
            tool_router: ToolRouter::new(),
        };
        for runnable in bamlish::runnables() {
            server.tool_router.add_route(tool_route(runnable)?);
        }
        Ok(server)
    }

    /// Returns the number of generated MCP tools.
    pub fn tool_count(&self) -> usize {
        self.tool_router.map.len()
    }

    /// Returns true when the generated route exists.
    pub fn has_tool(&self, name: &str) -> bool {
        self.tool_router.has_route(name)
    }
}

fn tool_route<E: RunnableExecutor>(
    runnable: &'static RunnableDefinition,
) -> Result<ToolRoute<BamlishMcp<E>>, McpBuildError> {
    let input_schema = schema_object(runnable, "input", runnable.input_schema())?;
    let output_schema = output_schema_object(runnable)?;
    let tool = Tool::new(
        runnable.name(),
        runnable.description(),
        Arc::new(input_schema),
    )
    .with_raw_output_schema(Arc::new(output_schema))
    .with_annotations(
        ToolAnnotations::new()
            .read_only(true)
            .destructive(false)
            .idempotent(false)
            .open_world(true),
    );

    Ok(ToolRoute::new_dyn(
        tool,
        |context: ToolCallContext<'_, BamlishMcp<E>>| {
            Box::pin(async move {
                let Some(runnable) = bamlish::runnable(context.name()) else {
                    return Err(ErrorData::invalid_params(
                        format!("unknown runnable: {}", context.name()),
                        None,
                    ));
                };
                let arguments = Value::Object(context.arguments.unwrap_or_default());
                let argument_bytes = serde_json::to_vec(&arguments)
                    .map_err(|error| ErrorData::invalid_params(error.to_string(), None))?;
                if argument_bytes.len() > MAX_ARGUMENT_BYTES {
                    return Err(ErrorData::invalid_params(
                        format!("arguments exceed the {MAX_ARGUMENT_BYTES}-byte limit"),
                        None,
                    ));
                }
                let permit = context
                    .service
                    .limiter
                    .clone()
                    .acquire_owned()
                    .await
                    .map_err(|_| ErrorData::internal_error("call limiter closed", None))?;
                let invocation = context.service.executor.invoke(runnable, arguments);
                let result = tokio::time::timeout(CALL_TIMEOUT, invocation).await;
                drop(permit);
                match result {
                    Ok(Ok(value)) => Ok(CallToolResult::structured(mcp_output(value)).into()),
                    Err(_) => Ok(CallToolResult::error(vec![ContentBlock::text(
                        "provider call timed out",
                    )])
                    .into()),
                    Ok(Err(error @ InvokeError::InvalidArguments { .. })) => {
                        Err(ErrorData::invalid_params(error.to_string(), None))
                    }
                    Ok(Err(error @ InvokeError::UnknownRunnable { .. })) => {
                        Err(ErrorData::invalid_params(error.to_string(), None))
                    }
                    Ok(Err(InvokeError::Execution { .. })) => {
                        Ok(
                            CallToolResult::error(vec![ContentBlock::text("provider call failed")])
                                .into(),
                        )
                    }
                    Ok(Err(InvokeError::Serialization { .. })) => {
                        Ok(CallToolResult::error(vec![ContentBlock::text(
                            "result serialization failed",
                        )])
                        .into())
                    }
                }
            })
        },
    ))
}

fn output_schema_object(
    runnable: &'static RunnableDefinition,
) -> Result<serde_json::Map<String, Value>, McpBuildError> {
    let schema = runnable
        .output_schema()
        .map_err(|source| McpBuildError::InvalidSchema {
            runnable: runnable.name(),
            kind: "output",
            source,
        })?;
    if schema.get("type").and_then(Value::as_str) == Some("object") {
        return schema
            .as_object()
            .cloned()
            .ok_or(McpBuildError::NonObjectSchema {
                runnable: runnable.name(),
                kind: "output",
            });
    }
    json!({
        "type": "object",
        "properties": { "result": schema },
        "required": ["result"],
        "additionalProperties": false,
    })
    .as_object()
    .cloned()
    .ok_or(McpBuildError::NonObjectSchema {
        runnable: runnable.name(),
        kind: "output",
    })
}

fn mcp_output(value: Value) -> Value {
    if value.is_object() {
        value
    } else {
        json!({ "result": value })
    }
}

fn schema_object(
    runnable: &'static RunnableDefinition,
    kind: &'static str,
    schema: Result<Value, serde_json::Error>,
) -> Result<serde_json::Map<String, Value>, McpBuildError> {
    schema
        .map_err(|source| McpBuildError::InvalidSchema {
            runnable: runnable.name(),
            kind,
            source,
        })?
        .as_object()
        .cloned()
        .ok_or(McpBuildError::NonObjectSchema {
            runnable: runnable.name(),
            kind,
        })
}

#[tool_handler(router = self.tool_router)]
impl<E: RunnableExecutor> ServerHandler for BamlishMcp<E> {
    fn get_info(&self) -> ServerInfo {
        let mut info = ServerInfo::default();
        info.server_info =
            Implementation::new("bamlish-mcp", env!("CARGO_PKG_VERSION")).with_title("Bamlish MCP");
        info.instructions = Some(
            "Bamlish MCP server. Each tool invokes one generated BAML function and returns \
             structured JSON. Calls may send arguments to a configured cloud provider. Redact \
             sensitive data before invoking tools."
                .into(),
        );
        info.capabilities = ServerCapabilities::builder().enable_tools().build();
        info
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_registers_every_generated_runnable() {
        let server = BamlishMcp::new(CoreRunnableExecutor).expect("build generated router");

        assert_eq!(server.tool_count(), bamlish::runnables().len());
        assert!(!bamlish::runnables().is_empty());
        assert!(server.has_tool("analyze_branch"));
        assert!(server.has_tool("resolve_merge_conflicts"));
    }

    #[test]
    fn primitive_results_are_wrapped_as_mcp_objects() {
        assert_eq!(mcp_output(json!("ok")), json!({ "result": "ok" }));
        assert_eq!(mcp_output(json!([1, 2])), json!({ "result": [1, 2] }));
        assert_eq!(mcp_output(json!({ "ok": true })), json!({ "ok": true }));
    }

    #[test]
    fn server_instructions_disclose_possible_cloud_egress() {
        let server = BamlishMcp::new(CoreRunnableExecutor).expect("build generated router");
        let instructions = server.get_info().instructions.expect("server instructions");

        assert!(instructions.contains("cloud provider"));
        assert!(instructions.contains("Redact sensitive data"));
    }
}
