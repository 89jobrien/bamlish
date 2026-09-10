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

# Run BAML function tests (requires API key)
ANTHROPIC_API_KEY=... npx @boundaryml/baml-cli test

# Benchmarks
cargo bench
```

The xtask alias is defined in `.cargo/config.toml` and the implementation lives in `xtask/src/main.rs`.
The BAML CLI version it invokes is pinned in `BAML_VERSION` there — keep it in sync with
`Cargo.toml` and `generators.baml`.

> The `generators.baml` `version` field and the `Cargo.toml` `baml` dependency must match.
> Current target: `0.221.0`.

## Architecture

```
baml_src/          BAML schema source — edit these
baml_client/       Generated Rust client — DO NOT edit manually
src/lib.rs         Re-exports baml_client via #[path] attribute; contains schema lint test
```

### Schema files

| File                         | Domain                                                                                                                                                             |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `clients.baml`               | LLM client pool: OpenAI GPT-5/Mini, Anthropic Sonnet4/Haiku, Ollama. Fallback pools: `CustomGPT5` (big), `CustomGPT5Mini` (fast), `CustomFast` (round-robin)       |
| `branch_insights.baml`       | Git branch health scoring, user intent extraction, timeline Q&A                                                                                                    |
| `council_insights.baml`      | Multi-role parallel analysis (Strict Critic, Creative Explorer, General Analyst, Security, Performance, Maintainability, Product/UX) + `SynthesizeCouncilInsights` |
| `conversation_analysis.baml` | Claude JSONL session parsing: summarize, tool usage, task progression, session title                                                                               |
| `session_analysis.baml`      | DevLoop session log analysis, error pattern detection, productivity summaries                                                                                      |
| `devloop.baml`               | Agent task planning: `BuildAgentSystem`, `AnalyzeCode`, `CreatePlan`                                                                                               |
| `doob.baml`                  | Todo/task management analysis: project summaries, triage, standup generation                                                                                       |
| `maestro.baml`               | K8s session analysis, multi-session orchestration, isolation mode recommendations                                                                                  |
| `meta.baml`                  | Meta-schema generation: `GetMetaBamlFunctions/Classes/Enums` from natural language                                                                                 |
| `main.baml`                  | Entry point with a basic `GetAgentInsights` function                                                                                                               |
| `benchmark_tests.baml`       | Differentiation test suite: difficulty levels, failure cases, creativity, edge cases                                                                               |

### Client routing

- `CustomGPT5` → OpenAI GPT-5 → fallback Anthropic Sonnet4 (synthesis, complex reasoning)
- `CustomGPT5Mini` → OpenAI GPT-5Mini → fallback Anthropic Haiku (lightweight, council roles)
- Both have `retry_policy Exponential` (max 2, 300ms, 1.5×) — required for parallel council calls
- A schema lint test in `src/lib.rs` guards that `CustomGPT5` and `CustomGPT5Mini` always have
  `retry_policy` configured

### Known issue: baml_client version mismatch

The `baml_client/` directory was generated for an older version. If `cargo check` fails with
attribute macro errors (`cannot find attribute 'baml' in this scope`), regenerate:

```bash
# Update generators.baml version to match Cargo.toml first, then:
uvx --from baml-py@0.221.0 baml-cli generate
```

## Environment

| Variable            | Purpose            |
| ------------------- | ------------------ |
| `OPENAI_API_KEY`    | OpenAI provider    |
| `ANTHROPIC_API_KEY` | Anthropic provider |

At least one is required for live function calls. Schema lint tests run without any key.

@OPAVS.md
