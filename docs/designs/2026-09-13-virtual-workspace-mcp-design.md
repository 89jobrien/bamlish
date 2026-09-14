# Design: Virtual Workspace and Generated MCP Server

## Goal

Convert bamlish into a virtual Cargo workspace, expose every generated BAML function as an
individual MCP tool, and route every function through a small resilient OpenAI-to-Ollama client
surface without maintaining handwritten registries.

## Approved Approach

Use `crates/core`, `crates/cli`, and `crates/mcp`, with `cargo xtask generate` producing both the
BAML Rust client and a shared runnable catalog consumed by the CLI and MCP server. All BAML
functions use one of two logical clients named `Fast` and `Smart`; both prefer OpenAI and fall back
to local Ollama models.

## Context Map

### Files to Move or Modify

| File                          | Purpose                              | Change                                                                      |
| ----------------------------- | ------------------------------------ | --------------------------------------------------------------------------- |
| `Cargo.toml`                  | Root package and workspace manifest  | Replace the root package with a virtual workspace manifest                  |
| `Cargo.lock`                  | Dependency lockfile                  | Resolve the new crate graph and `rmcp` dependencies                         |
| `baml_src/clients.baml`       | BAML provider routing                | Replace legacy and Anthropic clients with `Fast` and `Smart` fallback pools |
| `baml_src/**/*.baml`          | BAML function definitions            | Route every function through only `Fast` or `Smart`                         |
| `baml_src/generators.baml`    | BAML generator configuration         | Generate the client under `crates/core`                                     |
| `src/lib.rs`                  | Public bamlish library               | Move to `crates/core/src/lib.rs`                                            |
| `src/bin/bamlish.rs`          | CLI entry point                      | Move to `crates/cli/src/main.rs` and use the generated catalog              |
| `src/bin/bamlish/invoker.rs`  | Handwritten five-function registry   | Replace with the generated core invocation API                              |
| `src/bin/bamlish/prompt.rs`   | Interactive argument collection      | Move into the CLI crate and derive prompts from JSON Schema                 |
| `src/bin/bamlish/protocol.rs` | JSONL worker protocol                | Move into the CLI crate                                                     |
| `tests/extensions_fake.rs`    | Core fake-provider integration tests | Move to `crates/core/tests/extensions_fake.rs`                              |
| `benches/*.rs`                | Core benchmarks                      | Move to `crates/core/benches`                                               |
| `xtask/src/main.rs`           | Generation and quality tasks         | Generate the runnable catalog after BAML generation                         |
| `xtask/src/conformance.rs`    | Schema conformance                   | Verify generated-client and runnable-catalog parity                         |
| `README.md`                   | Installation and CLI documentation   | Document workspace paths and MCP configuration                              |
| `AGENTS.md`                   | Agent development guide              | Document the reduced client surface and fallback invariants                 |
| `CLAUDE.md`                   | Repository guidance                  | Remove stale Anthropic and legacy client routing references                 |

### Files to Add

| File                                     | Purpose                                                                 |
| ---------------------------------------- | ----------------------------------------------------------------------- |
| `crates/core/Cargo.toml`                 | Public `bamlish` package manifest                                       |
| `crates/core/src/runnable.rs`            | Stable runnable metadata and invocation API                             |
| `crates/core/src/generated/runnables.rs` | Generated metadata, schemas, and typed dispatch for every BAML function |
| `crates/cli/Cargo.toml`                  | `bamlish-cli` package with the `bamlish` binary                         |
| `crates/mcp/Cargo.toml`                  | `bamlish-mcp` package manifest                                          |
| `crates/mcp/src/lib.rs`                  | Testable MCP service assembly                                           |
| `crates/mcp/src/main.rs`                 | Thin stdio server entry point                                           |
| `xtask/src/mcp_codegen.rs`               | Generated-client parser and runnable source generator                   |

### Dependencies

| Component                 | Relationship                                                                         |
| ------------------------- | ------------------------------------------------------------------------------------ |
| `crates/cli`              | Depends on `crates/core` and preserves the `bamlish` executable name                 |
| `crates/mcp`              | Depends on `crates/core` and dynamically builds routes from its generated catalog    |
| `xtask`                   | Reads generated Rust under `crates/core/baml_client` and writes the runnable catalog |
| Downstream path consumers | Must change a repository-root path dependency to `crates/core`                       |

### Existing Coverage

| Test                                              | Coverage after move                                        |
| ------------------------------------------------- | ---------------------------------------------------------- |
| `crates/core/src/lib.rs` inline tests             | BAML client routing and retry invariants                   |
| `crates/core/tests/extensions_fake.rs`            | Generated BAML calls against a deterministic fake provider |
| `crates/cli/src/main.rs` inline tests             | Function-name normalization and mode selection             |
| `crates/cli/src/bamlish/prompt.rs` inline tests   | Interactive prompts for stable CLI aliases                 |
| `crates/cli/src/bamlish/protocol.rs` inline tests | Concurrent JSONL worker behavior                           |
| `crates/mcp/src/lib.rs` inline tests              | Generated route registration and MCP result shaping        |

### Reference Patterns

| File                                                | Pattern                                          |
| --------------------------------------------------- | ------------------------------------------------ |
| `/Users/joe/dev/personal-mcp/src/main.rs`           | `rmcp` stdio transport and `ServerHandler` setup |
| `crates/core/baml_client/functions/async_client.rs` | Authoritative generated function signatures      |
| `crates/core/baml_client/types/classes.rs`          | Authoritative generated object input shapes      |
| `xtask/src/conformance.rs`                          | Deterministic generated-surface parity checks    |

## Crate Ownership

- **`crates/core` (`bamlish`)** owns the generated BAML client, runnable metadata, JSON Schemas,
  and typed invocation dispatch.
- **`crates/cli` (`bamlish-cli`)** owns terminal prompting, one-shot stdin execution, and the
  concurrent JSONL worker. Its installed binary remains `bamlish`.
- **`crates/mcp` (`bamlish-mcp`)** owns MCP protocol adaptation and stdio transport.
- **`xtask`** remains at the workspace root and owns repeatable code generation and conformance.

## Public API

### Core Types

```rust
#[derive(Debug, Clone, Copy)]
pub struct RunnableDefinition {
    name: &'static str,
    baml_name: &'static str,
    description: &'static str,
    input_schema: &'static str,
    output_schema: &'static str,
}

#[derive(Debug, thiserror::Error)]
pub enum InvokeError {
    UnknownRunnable { name: String },
    InvalidArguments { runnable: &'static str, message: String },
    Execution { runnable: &'static str, message: String },
    Serialization { runnable: &'static str, message: String },
}
```

### Core Functions

```rust
pub fn runnables() -> &'static [RunnableDefinition];

pub fn runnable(name: &str) -> Option<&'static RunnableDefinition>;

pub async fn invoke_runnable(
    name: &str,
    arguments: serde_json::Value,
) -> Result<serde_json::Value, InvokeError>;
```

### Core Metadata Methods

```rust
impl RunnableDefinition {
    pub const fn name(&self) -> &'static str;
    pub const fn baml_name(&self) -> &'static str;
    pub const fn description(&self) -> &'static str;
    pub fn input_schema(&self) -> Result<serde_json::Value, serde_json::Error>;
    pub fn output_schema(&self) -> Result<serde_json::Value, serde_json::Error>;
}
```

### MCP Port and Service

```rust
pub trait RunnableExecutor: Clone + Send + Sync + 'static {
    fn invoke(
        &self,
        runnable: &'static RunnableDefinition,
        arguments: serde_json::Value,
    ) -> impl Future<Output = Result<serde_json::Value, InvokeError>> + Send;
}

#[derive(Debug, Clone)]
pub struct BamlishMcp<E> {
    executor: E,
    limiter: Arc<Semaphore>,
    tool_router: rmcp::handler::server::tool::ToolRouter<Self>,
}

impl<E: RunnableExecutor> BamlishMcp<E> {
    pub fn new(executor: E) -> Result<Self, McpBuildError>;
}
```

## Generation Contract

`cargo xtask generate` performs these operations in order:

1. Run the pinned BAML generator into `crates/core/baml_client`.
2. Parse the generated async function macros and generated input/output Rust types with `syn`.
3. Generate one snake-case `RunnableDefinition` and one typed dispatch arm per function.
4. Generate recursive JSON Schemas for primitives, options, lists, classes, enums, and unions.
5. Format the workspace and run `cargo check --workspace`.

The generated BAML client is the authoritative runnable surface. The MCP crate contains no
handwritten list of tool names. Adding, removing, or changing a BAML function updates the MCP tool
surface on the next `cargo xtask generate` run.

## Client Routing

`baml_src/clients.baml` contains six clients and no Anthropic provider:

| Client        | Provider           | Model or strategy                          | Retry ownership        |
| ------------- | ------------------ | ------------------------------------------ | ---------------------- |
| `OpenAIFast`  | `openai-responses` | `gpt-5-mini`                               | Exponential leaf retry |
| `OpenAISmart` | `openai-responses` | `gpt-5.2`                                  | Exponential leaf retry |
| `OllamaFast`  | `openai-generic`   | `llama3.2:latest`                          | Short local leaf retry |
| `OllamaSmart` | `openai-generic`   | `gpt-oss:latest`                           | Short local leaf retry |
| `Fast`        | `fallback`         | `OpenAIFast`, `OllamaFast`, `OllamaSmart`  | No outer retry         |
| `Smart`       | `fallback`         | `OpenAISmart`, `OllamaSmart`, `OllamaFast` | No outer retry         |

Functions use `Fast` for extraction, parsing, condensation, titles, and lightweight evaluation.
They use `Smart` for planning, synthesis, branch or session analysis, conflict resolution,
incident reasoning, and authored output. No function references a physical provider directly.

Leaf clients own retries so fallback pools can advance to the next provider without multiplying
attempts. This provides every function with cloud and local execution paths, but does not claim
availability when both OpenAI and Ollama are unavailable.

## Data Flow

1. BAML source is compiled into the generated Rust client under `crates/core/baml_client`.
2. Xtask transforms generated signatures and types into runnable metadata, JSON Schemas, and typed
   dispatch under `crates/core/src/generated/runnables.rs`.
3. The MCP server iterates `bamlish::runnables()` and creates an `rmcp::ToolRoute` for each entry.
4. A tool call passes JSON arguments through `RunnableExecutor` to `bamlish::invoke_runnable`.
5. Generated dispatch validates arguments, invokes the typed BAML client method, and returns JSON.

## Hexagonal Boundaries

- **Port:** `RunnableExecutor` isolates MCP protocol handling from BAML execution.
- **Production adapter:** `CoreRunnableExecutor` delegates to `bamlish::invoke_runnable`.
- **Test adapter:** an in-memory executor records calls and returns deterministic JSON.
- **Protocol adapter:** `BamlishMcp` translates MCP tools and errors without owning BAML logic.

## MCP Behavior

- Transport is stdio only; stdout is reserved for MCP JSON-RPC frames.
- Each generated BAML function appears as one lower-snake-case MCP tool.
- MCP descriptions use deterministic generated text.
- Object results remain unchanged; scalar and array results are wrapped under `result` so MCP
  structured content remains object-shaped.
- Unknown tools and invalid inputs become MCP invalid-parameter errors. Provider failures and
  timeouts become caller-visible tool errors with stable messages.
- Calls are limited to eight concurrent requests, one MiB of arguments, and 120 seconds.

## Conformance

- The generated async client function set must exactly equal the runnable catalog set.
- Every runnable must have a unique valid MCP name and object-shaped input schema.
- Every BAML function must reference exactly `Fast` or `Smart`.
- `clients.baml` must contain no Anthropic provider, model, key, or legacy logical client.
- Both logical clients must include an OpenAI leaf and at least two Ollama leaves.
- `tools/list` must return the complete generated catalog.
- Unit tests verify complete route registration, normalized names, literal unions, and result shaping.

## Out of Scope

- HTTP, SSE, or streamable-HTTP MCP transports.
- MCP resources, prompts, sampling, elicitation, or authentication.
- Runtime addition of BAML source or tools without regeneration.
- Provider-health probing before individual calls.
- Backward compatibility for Cargo path dependencies targeting the old package at the repository root.

## Risk

- [x] **Breaking workspace change:** repository-root Cargo path dependencies must target
      `crates/core` after conversion.
- [x] **New external dependency:** `rmcp` is required by `crates/mcp`; `syn` and `serde_json` are
      required by xtask code generation.
- [x] **Routing behavior change:** all functions move from legacy direct and logical client names to
      `Fast` or `Smart`, and Anthropic is removed from the fallback graph.
- [ ] **Public package rename:** the library remains `bamlish`, the CLI binary remains `bamlish`, and
      the new server is `bamlish-mcp`.
- [ ] **Circular dependency:** CLI and MCP depend only on core; core does not depend on either adapter.
- [ ] **Feature flag:** separate crates keep MCP dependencies out of the core library without flags.
