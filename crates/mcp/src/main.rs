//! Runs the Bamlish MCP server over standard input and output.

use bamlish_mcp::{BamlishMcp, CoreRunnableExecutor};
use rmcp::{ServiceExt, transport::stdio};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let server = BamlishMcp::new(CoreRunnableExecutor)?;
    server.serve(stdio()).await?.waiting().await?;
    Ok(())
}
