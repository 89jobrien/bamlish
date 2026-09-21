# Design: Generic Runnable CLI

## Goal

Expose every generated Bamlish runnable through explicit CLI discovery, schema inspection, and
one-shot invocation while preserving all existing commands and worker behavior.

## Approved Approach

Add `list`, `schema`, and `invoke` commands. Generic invocation accepts strict object-shaped JSON
from stdin or `--args`, and exposes per-call `--provider auto|local|cloud` selection through the
existing core invocation policy.

This focused design supersedes only the CLI contract in
`docs/designs/2026-09-14-invocation-platform-cli-design.md:82`; that document's implemented core
runnable metadata, limits, and provider policy remain authoritative.

## Context Map

### Files to Modify

| File                                | Purpose                                   | Changes Needed                                                              |
| ----------------------------------- | ----------------------------------------- | --------------------------------------------------------------------------- |
| `crates/cli/src/main.rs`            | Clap model and composition root           | Add commands and route them to generic handlers                             |
| `crates/cli/src/bamlish/generic.rs` | New generic CLI adapter                   | List metadata, print schemas, read bounded JSON, invoke with options        |
| `crates/cli/src/bamlish/invoker.rs` | Invocation port and compatibility aliases | Expose name/alias resolution and option-aware invocation                    |
| `README.md`                         | User contract                             | Document commands, outputs, provider behavior, and `--args` disclosure risk |

### Dependencies and Consumers

| File                                 | Relationship                                                                          |
| ------------------------------------ | ------------------------------------------------------------------------------------- |
| `crates/core/src/runnable.rs`        | Existing source of runnable discovery, schemas, limits, and provider mapping          |
| `crates/cli/src/bamlish/protocol.rs` | Existing `FunctionInvoker` consumer; remains protocol-v1 compatible and auto-provider |
| `crates/cli/src/bamlish/prompt.rs`   | Existing five-command interactive UX; remains unchanged                               |
| `crates/cli/Cargo.toml`              | Existing dependencies are sufficient; no manifest change expected                     |

### Test Coverage

| Location                             | Coverage to Add                                                                         |
| ------------------------------------ | --------------------------------------------------------------------------------------- |
| `crates/cli/src/main.rs`             | Clap parsing, conflicts, defaults, and legacy command compatibility                     |
| `crates/cli/src/bamlish/generic.rs`  | List/schema shapes, name resolution, input source conflicts, limits, and output routing |
| `crates/cli/src/bamlish/invoker.rs`  | Provider-option propagation and compatibility aliases                                   |
| `crates/cli/src/bamlish/protocol.rs` | Existing worker tests prove unchanged auto-provider behavior                            |

### Reference Patterns

- `crates/cli/src/main.rs:111` provides strict JSON parsing and stdout/stderr conventions.
- `crates/cli/src/bamlish/invoker.rs:79` is the existing provider-execution port and error mapper.
- `crates/core/src/runnable.rs:154` provides ordered discovery and flexible runnable-name resolution.
- `crates/mcp/src/lib.rs:69` demonstrates generated-catalog iteration independent of BAML schemas.

### Context Risks

- `platform-t3` already tracks this CLI work in `.ctx/godmode/tasks.yaml:560`.
- Active devkit schema generation currently modifies generated core and xtask files; this feature
  must not regenerate or edit those files.
- The current working tree is dirty from another task, so implementation must preserve unrelated
  changes and limit edits to the four files listed above.

## Crate Ownership

- **Owner crate**: `bamlish-cli` owns command parsing, terminal/stdin behavior, presentation, and
  process exit codes.
- **Core dependency**: `bamlish` remains the single source for runnable metadata, provider policy,
  argument limits, name resolution, and typed invocation.
- **No new crate or external dependency** is required.

## CLI Contract

```text
bamlish list [--json]
bamlish schema <name> [--input|--output]
bamlish invoke <name> [--provider auto|local|cloud] [--args JSON]
```

Existing commands remain unchanged:

```text
bamlish quick-summarize
bamlish extract-decisions
bamlish summarize-conversation
bamlish local-chat
bamlish local-agent-summary
bamlish serve [--max-in-flight N]
```

### `list`

- Default output is a deterministic human-readable table on stdout.
- `--json` emits a compact JSON array ordered exactly as `bamlish::runnables()`.
- Each entry contains `name`, `baml_name`, `class`, `supports_local`,
  `max_argument_bytes`, and zero or more compatibility aliases.

### `schema`

- Resolves lower-snake runnable names, original BAML names, `baml:` names, and five compatibility
  aliases.
- With neither selector, emits one compact JSON object containing identity plus both schemas.
- `--input` emits identity plus only `input_schema`; `--output` emits identity plus only
  `output_schema`.
- `--input` and `--output` conflict.

### `invoke`

- Resolves names using the same rules as `schema`.
- Accepts one strict JSON object from either `--args` or stdin.
- Rejects non-object JSON, empty input, oversized input, simultaneous non-empty stdin and `--args`,
  and terminal stdin without `--args`.
- Applies the selected runnable's generated encoded-argument limit before provider execution.
- `--provider` defaults to `auto` and maps through `InvokeOptions`.
- Path-loaded Markdown remains forced local by generated dispatch even when `cloud` is requested;
  the more restrictive source policy wins.
- Emits the raw structured runnable result as compact JSON on stdout and diagnostics on stderr.

## Private CLI Types

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
enum ProviderArg {
    Auto,
    Local,
    Cloud,
}

impl From<ProviderArg> for bamlish::ProviderMode;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SchemaSelection {
    Both,
    Input,
    Output,
}

#[derive(Debug, Serialize)]
struct RunnableSummary {
    name: &'static str,
    baml_name: &'static str,
    class: &'static str,
    supports_local: bool,
    max_argument_bytes: usize,
    aliases: Vec<&'static str>,
}
```

## Private Functions and Ports

```rust
fn list_runnables(json: bool) -> Result<(), GenericCliError>;

fn print_schema(
    name: &str,
    selection: SchemaSelection,
) -> Result<(), GenericCliError>;

async fn invoke<R: Read>(
    invoker: &impl FunctionInvoker,
    name: &str,
    provider: ProviderArg,
    args: Option<&str>,
    stdin_is_terminal: bool,
    reader: R,
) -> Result<serde_json::Value, GenericCliError>;

trait FunctionInvoker {
    fn invoke(
        &self,
        function: &str,
        params: serde_json::Value,
    ) -> impl Future<Output = Result<serde_json::Value, InvocationError>> + Send;

    fn invoke_with_options(
        &self,
        function: &str,
        params: serde_json::Value,
        options: bamlish::InvokeOptions,
    ) -> impl Future<Output = Result<serde_json::Value, InvocationError>> + Send;
}
```

`BamlFunctionInvoker::invoke` delegates to `invoke_with_options` using default options so JSONL
worker protocol v1 remains unchanged. The production option-aware path calls
`bamlish::invoke_runnable_with_options`.

## Data Flow

1. Clap parses an explicit generic command without changing legacy command parsing.
2. `list` and `schema` read immutable metadata from `bamlish::runnables()`/`bamlish::runnable()`.
3. `invoke` resolves the definition before reading input so it can apply the runnable-specific byte
   limit.
4. Input is read from one source, decoded as a strict JSON object, and passed with `InvokeOptions`
   through `FunctionInvoker`.
5. Core validates provider capability and arguments, generated dispatch calls BAML, and CLI writes
   one compact JSON result.

## Hexagonal Boundaries

- **Inbound adapter**: Clap plus `generic.rs` converts terminal/process input into runnable calls.
- **Outbound port**: `FunctionInvoker` keeps provider execution replaceable in deterministic tests.
- **Core policy**: `bamlish::RunnableDefinition` and `InvokeOptions` remain transport-independent.
- **Composition root**: `main.rs` wires stdin, stdout, `BamlFunctionInvoker`, and process exit codes.

## Error and Output Policy

- Unknown names and invalid schemas/arguments exit 1 with a concise stderr message.
- Provider execution failures do not expose raw provider diagnostics by default.
- Successful `invoke` and all `--json`/schema outputs contain no progress text on stdout.
- Human `list` output is the only non-JSON generic success format.
- `--args` may expose JSON through shell history and process listings; README must direct sensitive or
  large values to stdin.

## Integration Points

- Preserve the stable alias registry and legacy result wrappers in `invoker.rs`.
- Preserve interactive prompts for the five existing commands.
- Preserve JSONL protocol v1 shape, error codes, concurrency, and auto-provider behavior.
- Complete `platform-t3` only; MCP provider configuration remains `platform-t4`.

## Out of Scope

- Schema-driven interactive prompts for arbitrary runnables.
- Per-request provider selection in JSONL protocol v1.
- Changing `serve`, MCP, BAML schemas, generated clients, or generated runnable metadata.
- Streaming, cancellation, response ordering, or protocol v2.
- Persisting command history or invocation results.

## Risk

- [x] Breaking API changes: no; commands and trait behavior are additive.
- [x] Serialization changes: new CLI-only list/schema output contracts; worker protocol is unchanged.
- [x] New external dependency: no.
- [x] Secret exposure: `--args` is explicitly documented as unsuitable for sensitive values.
- [x] Provider mismatch: core capability checks remain authoritative; source-level local forcing wins.
- [x] Dirty-worktree collision: implementation scope excludes files owned by active schema generation.
