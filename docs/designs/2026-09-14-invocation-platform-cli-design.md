# Design: Invocation Platform and Generic CLI

## Goal

Add one shared provider policy and runnable-specific argument limits, then expose every generated
function through CLI discovery, schema, and invocation commands.

## Approved Approach

Use a unified core invocation contract with `auto` as the compatibility default and explicit
`local` or `cloud` startup/request overrides.

## Crate Ownership

- **Owner crate**: `bamlish` owns provider policy, runnable classification, limits, and invocation.
- **Affected crates**: `xtask` generates metadata and policy-aware dispatch; `bamlish-cli` exposes
  discovery and invocation.

## Public API

```rust
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderMode {
    #[default]
    Auto,
    Local,
    Cloud,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum RunnableClass {
    Fast,
    Smart,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct RunnableLimits {
    max_argument_bytes: usize,
}

impl RunnableLimits {
    pub const fn max_argument_bytes(&self) -> usize;
}

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq)]
pub struct InvokeOptions {
    provider: ProviderMode,
}

impl InvokeOptions {
    pub const fn with_provider(self, provider: ProviderMode) -> Self;
    pub const fn provider(&self) -> ProviderMode;
}

impl RunnableDefinition {
    pub const fn class(&self) -> RunnableClass;
    pub const fn limits(&self) -> RunnableLimits;
    pub const fn client_for(&self, provider: ProviderMode) -> Option<&'static str>;
}

pub async fn invoke_runnable_with_options(
    name: &str,
    arguments: serde_json::Value,
    options: InvokeOptions,
) -> Result<serde_json::Value, InvokeError>;
```

`invoke_runnable` remains unchanged and delegates with default options.

Provider mapping preserves each function's declared tier:

| Provider mode | Fast                 | Smart                 |
| ------------- | -------------------- | --------------------- |
| `auto`        | declared `Fast` pool | declared `Smart` pool |
| `local`       | `OllamaFast`         | `OllamaSmart`         |
| `cloud`       | `OpenAIFast`         | `OpenAISmart`         |

Generated runnable limits are 65 MiB for PDF inputs, 4 MiB for Markdown functions, and 1 MiB by
default. Limits apply before generated typed dispatch.

## CLI Contract

```text
bamlish [--provider auto|local|cloud] list
bamlish [--provider auto|local|cloud] schema <function>
bamlish [--provider auto|local|cloud] invoke <function> < input.json
bamlish [--provider auto|local|cloud] serve [--max-in-flight N]
```

- `list` emits compact JSON metadata for all runnables and five compatibility aliases.
- `schema` emits resolved input/output schemas and alias metadata.
- `invoke` requires piped object-shaped JSON; existing aliases retain interactive prompts and
  legacy output wrappers.
- `serve --provider` sets one provider policy for the worker process. Worker protocol v1 remains
  unchanged.

## Data Flow

1. Xtask reads generated signatures plus BAML `client Fast|Smart` declarations.
2. Generated definitions carry class and limits; core resolves provider mode to a physical client.
3. CLI resolves names, enforces the runnable limit while reading stdin, and invokes core options.

## Integration Points

- Restore `OllamaSmart` and the tested three-client `Fast`/`Smart` fallback strategies in
  `baml_src/clients.baml` before policy mapping.
- Change `xtask::mcp_codegen::generate` to receive `baml_src` and emit class/limit metadata.
- Preserve every existing CLI alias and wrapper exactly.

## Out of Scope

- Arbitrary raw BAML client names.
- Per-request worker provider fields or worker protocol v2.
- Interactive prompting for arbitrary generated schemas.
- Streaming or cancellation.

## Risk

- [x] Existing public invocation remains compatible.
- [x] `RunnableDefinition` grows additive metadata.
- [x] Generated source parsing must reject missing or non-Fast/Smart client assignments.
- [x] No new dependency is required.
