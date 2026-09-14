# Design: MCP Runnable Policy

## Goal

Make MCP transport limits configurable and runnable-aware while supporting an `auto`, `local`, or
`cloud` provider policy for the server process.

## Approved Approach

Adapt the shared core invocation policy without changing MCP tool argument schemas or adding a new
wire protocol.

## Crate Ownership

- **Owner crate**: `bamlish-mcp` owns transport concurrency, timeout, and server ceilings.
- **Dependency**: `bamlish` supplies `ProviderMode`, `InvokeOptions`, and per-runnable limits.

## Public API

```rust
#[derive(Debug, Clone, Copy)]
pub struct BamlishMcpConfig {
    max_argument_bytes: usize,
    max_concurrent_calls: usize,
    call_timeout: Duration,
}

impl Default for BamlishMcpConfig;

impl BamlishMcpConfig {
    pub const fn with_max_argument_bytes(self, bytes: usize) -> Self;
    pub const fn with_max_concurrent_calls(self, calls: usize) -> Self;
    pub const fn with_call_timeout(self, timeout: Duration) -> Self;
}

#[derive(Debug, Clone, Copy)]
pub struct ConfiguredCoreRunnableExecutor {
    options: InvokeOptions,
}

impl ConfiguredCoreRunnableExecutor {
    pub const fn new(provider: ProviderMode) -> Self;
}

impl<E: RunnableExecutor> BamlishMcp<E> {
    pub fn with_config(executor: E, config: BamlishMcpConfig) -> Result<Self, McpBuildError>;
}
```

`BamlishMcp::new` and unit `CoreRunnableExecutor` remain default-auto compatibility APIs.

## Binary Contract

```text
bamlish-mcp [--provider auto|local|cloud]
             [--max-argument-bytes N]
             [--max-concurrent-calls N]
             [--timeout-seconds N]
```

The effective byte limit is the smaller of the server ceiling and
`RunnableDefinition::limits().max_argument_bytes()`. Defaults permit the largest generated PDF
request while retaining stricter per-runnable limits.

## Data Flow

1. Clap creates MCP transport config and a configured core executor.
2. Tool routing resolves the runnable before measuring arguments.
3. MCP applies effective bytes, semaphore, and timeout, then core applies provider policy.

## Out of Scope

- Per-tool-call provider overrides.
- Authentication, HTTP/SSE transport, streaming, or provider-side hard cancellation.

## Risk

- [x] Existing constructors remain compatible.
- [x] CLI dependency `clap` is added to `bamlish-mcp` from workspace dependencies.
- [x] Zero concurrency, zero timeout, and undersized ceilings must be rejected at startup.
