#![allow(clippy::all)]

// Include the generated client from the crate root (baml-cli places it alongside src/)
#[path = "../baml_client/mod.rs"]
pub mod baml_client;

// Flatten types to crate root — callers use `bamlish::BranchInsight` etc.
pub use baml_client::types::*;

// Flatten the async call surface — callers use `bamlish::B.AnalyzeBranch.call(...)`
pub use baml_client::B;

// Expose supporting items callers may need
pub use baml_client::{ClientRegistry, Error, FunctionOptions, TypeBuilder};

// Expose the async and sync client modules for callers that prefer the module-qualified style
pub use baml_client::async_client;
pub use baml_client::sync_client;

/// Pre-warms the BAML runtime. Call once at startup to avoid latency on the first LLM request.
pub fn init() {
    baml_client::init();
}

#[cfg(test)]
mod schema_tests {
    /// Asserts that the council-facing LLM clients have a retry_policy configured.
    ///
    /// Council roles run in parallel and call OpenAI/Anthropic concurrently.
    /// Without retry_policy, a 429 propagates as a hard failure.
    #[test]
    fn council_clients_have_retry_policy() {
        let schema = include_str!("../baml_src/clients.baml");

        for client in ["CustomGPT5Mini", "CustomGPT5"] {
            let client_decl = format!("client<llm> {}", client);
            let start = schema
                .find(&client_decl)
                .unwrap_or_else(|| panic!("client '{}' not found in clients.baml", client));

            let after = &schema[start..];
            let block_end = after[client_decl.len()..]
                .find("client<llm>")
                .map(|i| i + client_decl.len())
                .unwrap_or(after.len());
            let block = &after[..block_end];

            assert!(
                block.contains("retry_policy"),
                "client '{}' is missing retry_policy — council roles need backoff for 429s.\n\
                 Add `retry_policy Exponential` to the client block in clients.baml.",
                client
            );
        }
    }
}
