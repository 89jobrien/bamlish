# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this
repository.

## What this is

`bamlish` is a standalone BAML schema library and generated Rust client for structured LLM output.
It was extracted from `devloop` and provides AI analysis functions used across multiple projects
(devloop, doob, maestro). The crate re-exports the generated `baml_client` and exposes it as a
library.

## Build and test

```bash
# BAML typecheck + cargo check (primary dev loop)
cargo xtask check

# Regenerate baml_client after schema changes, then verify Rust compiles
cargo xtask generate

# Full CI gate: BAML check, cargo check, clippy, tests
cargo xtask ci

# Schema lint test only (no API key required)
cargo test

# Run BAML function tests through the pinned CLI
uvx --from baml-py@0.221.0 baml-cli test --from baml_src

# Benchmarks
cargo bench
```

The xtask alias is defined in `.cargo/config.toml` and the implementation lives in `xtask/src/main.rs`.
The BAML CLI version it invokes is pinned in `BAML_VERSION` there — keep it in sync with
`Cargo.toml` and `generators.baml`.

> The `generators.baml` `version` field and the `Cargo.toml` `baml` dependency must match.
> Current target: `0.221.0`.

## Architecture

```text
baml_src/                    BAML schema source — edit these
crates/core/baml_client/     Generated Rust client — DO NOT edit manually
crates/core/src/generated/  Generated runnable metadata, schemas, and dispatch
crates/cli/                  One-shot CLI and concurrent JSONL protocol worker
crates/mcp/                  Generated-tool stdio MCP server
xtask/                       Generation, conformance, and quality tasks
```

The binary supports `bamlish <function>` for one-shot JSON input and
`bamlish serve [--max-in-flight N]` for version 1 JSONL input. Worker concurrency defaults to eight;
the complete protocol and stable function aliases are documented in `README.md`.
The `bamlish-mcp` binary exposes every generated BAML function as a lower-snake-case MCP tool.

### Schema files

| File                                                  | Domain                                                           |
| ----------------------------------------------------- | ---------------------------------------------------------------- |
| `clients.baml`                                        | OpenAI and Ollama clients with `Fast` and `Smart` fallback pools |
| `generators.baml`                                     | Rust client generation pinned to BAML 0.221.0                    |
| `main.baml`                                           | Entry point and local helper functions                           |
| `core/council_insights.baml`                          | Multi-role analysis and council synthesis                        |
| `core/meta.baml`                                      | Runtime and natural-language schema generation                   |
| `core/benchmark_tests.baml`                           | Differentiation tests and edge cases                             |
| `extensions/git/branch_insights.baml`                 | Git branch health, intent extraction, and timeline Q&A           |
| `extensions/conversations/conversation_analysis.baml` | Claude transcript analysis                                       |
| `extensions/sessions/session_analysis.baml`           | Session logs, errors, and productivity                           |
| `extensions/agent/devloop.baml`                       | Agent tasks, code analysis, and planning                         |
| `extensions/todos/doob.baml`                          | Todo summaries, triage, standups, and handoffs                   |

### Client routing

- `Fast` → OpenAI gpt-5-mini → Ollama llama3.2 → gpt-oss
- `Smart` → OpenAI gpt-5.2 → Ollama gpt-oss → llama3.2
- Physical clients own retries; logical fallback pools do not multiply attempts.
- Schema lint tests guard the approved clients, fallback order, and retry placement.

### Recovering from a baml_client version mismatch

If `cargo check` fails with attribute macro errors (`cannot find attribute 'baml' in this scope`),
the generated client and runtime versions have drifted. Regenerate after aligning the version pins:

```bash
# Update generators.baml version to match Cargo.toml first, then:
uvx --from baml-py@0.221.0 baml-cli generate
```

## Environment

| Variable         | Purpose         |
| ---------------- | --------------- |
| `OPENAI_API_KEY` | OpenAI provider |

Cloud calls require `OPENAI_API_KEY`; functions fall back to local Ollama without a key. Schema
lint tests require neither provider.

@OPAVS.md
