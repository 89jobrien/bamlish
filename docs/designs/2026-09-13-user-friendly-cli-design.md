# Design: User-Friendly Interactive CLI

## Goal

Make bamlish's five stable one-shot commands approachable for terminal users through conventional
help, automatic typed prompts, and actionable validation while preserving valid piped JSON and the
version 1 worker protocol.

## Approved Approach

Use `clap` for command parsing and help, `dialoguer` for automatic inline prompts, and a
terminal-isolated `$VISUAL`/`$EDITOR` process for long text fields.

## Context Map

### Files to Modify

| File                        | Purpose                       | Changes Needed                                                    |
| --------------------------- | ----------------------------- | ----------------------------------------------------------------- |
| `Cargo.toml`                | Root crate dependencies       | Add CLI prompting and safe editor process dependencies            |
| `src/bin/bamlish.rs`        | CLI entry point               | Parse commands, select terminal or JSON input, and share dispatch |
| `src/bin/bamlish/prompt.rs` | New interactive input adapter | Collect typed fields and construct invocation parameter objects   |
| `README.md`                 | Consumer documentation        | Document help, prompts, editor use, and JSON compatibility        |

`Cargo.lock` will be updated by Cargo as generated dependency state rather than edited manually.

### Dependencies

| File                          | Relationship                                                         |
| ----------------------------- | -------------------------------------------------------------------- |
| `src/bin/bamlish/invoker.rs`  | Supplies strict parameter decoding and the shared invocation adapter |
| `src/bin/bamlish/protocol.rs` | Continues to use the invocation port for JSONL worker requests       |
| `src/lib.rs`                  | Re-exports generated BAML calls used by `BamlFunctionInvoker`        |
| `xtask/src/main.rs`           | Existing local reference for the project's `clap` derive style       |
| `xtask/Cargo.toml`            | Already pins workspace-compatible `clap` 4.6                         |

No generated file under `baml_client/` or schema file under `baml_src/` changes.

### Test Coverage

| Test location                       | Current coverage                                                   |
| ----------------------------------- | ------------------------------------------------------------------ |
| `src/bin/bamlish.rs` inline tests   | Manual mode parsing, stdin JSON parsing, output, and README tokens |
| `src/bin/bamlish/invoker.rs` tests  | Stable/raw names, strict typed parameters, and adapter bounds      |
| `src/bin/bamlish/protocol.rs` tests | Version 1 envelopes, errors, concurrency, draining, and ordering   |

The new prompt orchestration has no current coverage. It will be tested through a fake `PromptIo`
adapter without opening a terminal or calling an LLM provider.

### Reference Patterns

- `xtask/src/main.rs` uses `clap::{Parser, Subcommand}` and doc comments for generated help.
- `src/bin/bamlish/invoker.rs` keeps provider execution behind `FunctionInvoker` and performs strict
  typed decoding with `serde`.
- `src/bin/bamlish/protocol.rs` keeps machine output on stdout and uses in-memory adapters in tests.

### Risk

- The public Rust library API is unchanged.
- Valid one-shot JSON input and successful output shapes are unchanged.
- Invalid one-shot JSON that currently receives empty-string or zero defaults will instead fail
  before a provider call; this is an intentional correction to invalid-input behavior.
- The version 1 JSONL worker protocol and registry remain unchanged.
- `clap`, `dialoguer`, `shell-words`, and `tempfile` become direct root dependencies.
- `README.md` already has uncommitted user changes; implementation must preserve them.

## Crate Ownership

- **Owner crate**: `bamlish` - interactive input is a transport concern of the existing binary.
- **Affected crates**: only the root `bamlish` crate.
- **New crate**: none.

## CLI Contract

The stable one-shot commands remain:

```text
bamlish quick-summarize
bamlish extract-decisions
bamlish summarize-conversation
bamlish local-chat
bamlish local-agent-summary
```

When stdin is a terminal, each command collects its required fields interactively. Short strings
use inline prompts, counts use validated nonnegative integer prompts, and transcript or excerpt
fields open `$VISUAL`, then `$EDITOR`, with `vi` as a fallback. The editor is attached directly to
the terminal so its output cannot corrupt redirected result JSON. Cancellation, unsuccessful editor
exit, and empty editor content stop before provider invocation.

When stdin is piped or redirected, each command reads one strict JSON object exactly as before.
Missing fields, unknown fields, and wrong types fail with an actionable message instead of reaching
the provider with substituted defaults.

`bamlish --help`, `bamlish --version`, and per-command `--help` are generated by `clap`. The worker
command remains `bamlish serve [--max-in-flight N]`, with a default of 8 and a positive-integer
constraint.

Prompts, progress, and diagnostics use stderr. Successful function results remain one compact JSON
value on stdout, preserving safe redirection and script consumption.

## Public API

This feature adds no public Rust library API. The following interfaces are crate-private to the
binary.

### CLI Types

```rust
#[derive(clap::Parser)]
struct Cli {
    command: Command,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, clap::Subcommand)]
enum Command {
    QuickSummarize,
    ExtractDecisions,
    SummarizeConversation,
    LocalChat,
    LocalAgentSummary,
    Serve {
        max_in_flight: std::num::NonZeroUsize,
    },
}

impl Command {
    fn function_name(self) -> Option<invoker::FunctionName>;
    fn stable_name(self) -> Option<&'static str>;
}
```

### Interactive Input Port

```rust
pub(super) trait PromptIo {
    fn text(&self, label: &str) -> Result<String, PromptError>;
    fn long_text(&self, label: &str) -> Result<String, PromptError>;
    fn integer(&self, label: &str) -> Result<i64, PromptError>;
}
```

### Dialoguer Adapter

```rust
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct DialoguerPromptIo;

impl PromptIo for DialoguerPromptIo {
    fn text(&self, label: &str) -> Result<String, PromptError>;
    fn long_text(&self, label: &str) -> Result<String, PromptError>;
    fn integer(&self, label: &str) -> Result<i64, PromptError>;
}
```

### Prompt Error

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct PromptError {
    pub(super) message: String,
}

impl PromptError {
    fn new(message: impl Into<String>) -> Self;
}
```

### Prompt Orchestration

```rust
pub(super) fn prompt_params(
    io: &impl PromptIo,
    function: invoker::FunctionName,
) -> Result<serde_json::Value, PromptError>;
```

`prompt_params` owns the mapping from each existing function to field labels and JSON keys. The
adapter owns terminal mechanics only, so tests can verify every generated parameter object with a
deterministic fake.

## Data Flow

### Interactive One-Shot

1. Source: `clap` parses a stable command and stdin reports that it is a terminal.
2. Transform: `prompt_params` requests typed values through `PromptIo` and builds a JSON object.
3. Validate: `BamlFunctionInvoker` decodes the object into the existing typed parameter struct.
4. Execute: `BamlFunctionInvoker` calls the selected generated BAML function.
5. Sink: the CLI writes compact result JSON to stdout and diagnostics to stderr.

### Piped One-Shot

1. Source: the CLI reads a single JSON value from non-terminal stdin.
2. Validate: `BamlFunctionInvoker` strictly decodes the selected function's parameters.
3. Execute: `BamlFunctionInvoker` calls the selected generated BAML function.
4. Sink: the CLI writes the same compact result JSON shape used by the worker adapter.

### Worker

The existing JSONL source, protocol validation, bounded scheduling, invocation adapter, and response
sink remain unchanged.

## Hexagonal Boundaries

- **Port**: `PromptIo` separates field collection from terminal UI behavior.
- **Production adapter**: `DialoguerPromptIo` implements inline prompts and terminal-isolated editor
  invocation.
- **Test adapter**: an inline fake returns queued strings and integers deterministically.
- **Existing execution port**: `FunctionInvoker` continues to isolate transports from BAML calls.

No feature flag is required because both dependencies support the binary's baseline CLI behavior
and do not change the library's exported API.

## Error Behavior

- `clap` handles unknown commands, invalid options, help, and version output.
- Invalid piped JSON identifies JSON syntax errors without echoing input content.
- Strict parameter errors identify missing, unknown, or mistyped fields before provider execution.
- Prompt interruption, editor launch or exit failures, and empty editor content stop before provider
  invocation.
- Provider failures remain sanitized; cloud commands mention required API-key environment variables,
  while local commands mention Ollama at `localhost:11434`.

## Test Strategy

- Parse every stable command and `serve` option through `Cli::try_parse_from`.
- Verify root and per-command help are available through `clap`.
- Reject zero, negative, non-numeric, missing, and extra `--max-in-flight` values.
- Build exact JSON parameter objects for all five functions through a fake `PromptIo`.
- Verify prompt errors stop before invocation.
- Verify piped missing, unknown, and mistyped fields use existing strict invoker errors.
- Preserve all JSONL protocol and registry tests unchanged.
- Run `cargo xtask check`, `cargo test`, and `cargo xtask pre-commit` offline.

## Out Of Scope

- Named flags for function parameters.
- Shell completion generation.
- Configuration files or saved prompt defaults.
- Human-readable or selectable result output formats.
- Automatic API-key or Ollama health probes.
- Interactive selection of a function through a separate wizard command.
- Registering additional BAML functions or exposing raw BAML names as one-shot commands.
- Changing BAML schemas or generated client code.

## Risk Summary

- [ ] Breaking Rust API changes: no.
- [x] CLI behavior change: yes, but only for invalid one-shot input and new terminal interaction.
- [ ] Serialized protocol change: no.
- [x] New external dependencies: `clap`, `dialoguer`, `shell-words`, and `tempfile`, justified by
      conventional help, robust inline input, and safe editor command execution.
- [ ] Feature flag required: no.
