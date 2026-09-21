//! Exposes the generated BAML client, typed models, and dynamic runnable API.

// Include the generated client from the crate root (baml-cli places it alongside src/)
#[path = "../baml_client/mod.rs"]
#[allow(clippy::all)]
pub mod baml_client;

#[path = "generated/runnables.rs"]
mod generated_runnables;
mod markdown_source;
mod runnable;

// Flatten types to crate root — callers use `bamlish::BranchInsight` etc.
pub use baml_client::types::*;

// Flatten the async call surface — callers use `bamlish::B.AnalyzeBranch.call(...)`
pub use baml_client::B;

// Expose supporting items callers may need
// TODO: Confirm downstream consumers need these convenience exports before stabilizing them.
pub use baml_client::{ClientRegistry, Error, FunctionOptions, TypeBuilder};
pub use markdown_source::{
    LoadedMarkdown, MarkdownSource, MarkdownSourceError, resolve_markdown_input,
};
pub use runnable::{
    InvokeError, InvokeOptions, ProviderMode, RunnableClass, RunnableDefinition, RunnableLimits,
    invoke_runnable, invoke_runnable_with_options, runnable, runnables,
};

// Expose the async and sync client modules for callers that prefer the module-qualified style
pub use baml_client::async_client;
pub use baml_client::sync_client;

/// Pre-warms the BAML runtime. Call once at startup to avoid latency on the first LLM request.
// TODO: Add public API examples and behavior tests to raise documentation and test coverage.
pub fn init() {
    baml_client::init();
}

#[cfg(test)]
mod schema_tests {
    fn client_block<'a>(schema: &'a str, client: &str) -> &'a str {
        let declaration = format!("client<llm> {client}");
        let start = schema
            .find(&declaration)
            .unwrap_or_else(|| panic!("client '{client}' not found in clients.baml"));
        let after = &schema[start..];
        let remainder = &after[declaration.len()..];
        let end = ["\nclient<llm>", "\nretry_policy "]
            .into_iter()
            .filter_map(|boundary| remainder.find(boundary))
            .min()
            .map(|index| index + declaration.len())
            .unwrap_or(after.len());
        &after[..end]
    }

    #[test]
    fn physical_clients_define_retry_policies() {
        let schema = include_str!("../../../baml_src/clients.baml");

        for client in ["OpenAIFast", "OpenAISmart", "OllamaFast", "OllamaSmart"] {
            assert!(client_block(schema, client).contains("retry_policy"));
        }
    }

    #[test]
    fn logical_clients_fallback_without_multiplying_retries() {
        let schema = include_str!("../../../baml_src/clients.baml");

        for (client, expected_strategy) in [
            ("Fast", "strategy [OpenAIFast, OllamaFast, OllamaSmart]"),
            ("Smart", "strategy [OpenAISmart, OllamaSmart, OllamaFast]"),
        ] {
            let block = client_block(schema, client);
            assert!(block.contains("provider fallback"));
            assert!(block.contains(expected_strategy));
            assert!(!block.contains("retry_policy"));
        }
    }
}
