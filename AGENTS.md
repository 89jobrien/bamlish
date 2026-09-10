# bamlish — Agent Operating Guide

Bamlish is a standalone BAML schema library and generated Rust client for
structured LLM output. It provides AI analysis functions used across multiple
projects (devloop, doob, maestro) and re-exports the generated `baml_client` as
a public library. Edition: 2024.

## Primary Toolkit: `cargo xtask`

All development workflows use xtask. The `.cargo/config.toml` alias delegates
`cargo xtask <task>` to `xtask/src/main.rs`. BAML CLI version is pinned at
`0.221.0` in both `Cargo.toml` and `xtask/src/main.rs`.

### Build & Quality

| xtask                     | Purpose                                            |
| ------------------------- | -------------------------------------------------- |
| `cargo xtask check`       | BAML typecheck + cargo check (primary inner loop)  |
| `cargo xtask generate`    | Regenerate baml_client, fmt, then cargo check      |
| `cargo xtask fmt`         | Format all Rust code                               |
| `cargo xtask pre-commit`  | Fmt check + clippy (warnings denied) + BAML check  |
| `cargo xtask ci`          | Full CI: pre-commit + test + deny + machete + conf |
| `cargo xtask conformance` | Run conformance checks, write report to artifacts  |

### Testing

| Command                          | Purpose                                     |
| -------------------------------- | ------------------------------------------- |
| `cargo test`                     | Run schema lint tests (no API key required) |
| `ANTHROPIC_API_KEY=... \`        |                                             |
| ` npx @boundaryml/baml-cli test` | Run BAML function tests (requires API key)  |
| `cargo bench`                    | Run criterion benchmarks                    |

## Workspace Layout

```
bamlish/
├── baml_src/               BAML schema source — edit these
│   ├── clients.baml        Client pool (GPT-5/Mini, Sonnet4/Haiku, Ollama)
│   ├── branch_insights.baml    Branch analysis & timeline Q&A
│   ├── council_insights.baml   7-role parallel analysis synthesis
│   ├── conversation_analysis.baml   Claude JSONL session parsing
│   ├── session_analysis.baml   DevLoop session log analysis
│   ├── devloop.baml        Agent task planning
│   ├── doob.baml           Todo/task management analysis
│   ├── meta.baml           Meta-schema generation
│   ├── main.baml           Entry point + GetAgentInsights
│   ├── benchmark_tests.baml    Differentiation test suite
│   ├── generators.baml     BAML generation config (version 0.221.0)
│   ├── core/               Shared schema fragments
│   └── extensions/         Domain modules (agent, containers, conversations,
│                           git, sessions, todos)
├── baml_client/            Generated Rust client — DO NOT edit
├── src/lib.rs              Re-exports baml_client; schema lint test
├── src/bin/bamlish.rs      CLI binary entry point
├── xtask/src/main.rs       Task runner implementation
├── benches/                Criterion benchmarks
├── Cargo.toml              Workspace config + dependencies
├── Cargo.lock              Reproducible builds
└── deny.toml               Dependency audit rules
```

Two-crate workspace: main `bamlish` crate + `xtask` build helper.

## Code Conventions

### Rust (Edition 2024)

- **Edition**: 2024 (`Cargo.toml` — no `rust-toolchain.toml` pin; uses the
  active default toolchain)
- **Line width**: 100 characters (convention; no `rustfmt.toml` enforces it)
- **Linting**: `cargo clippy --all-targets -- -D warnings`
- **Formatting**: `cargo fmt --all` (required before commit)
- **Tests**: Unit tests in `mod tests {}`, integration tests in `tests/`
- **Error handling**: `anyhow::Result<T>`, propagate with `?`

### BAML Schema

- **Version pinning**: generators.baml version MUST match Cargo.toml baml
  dependency version (currently 0.221.0)
- **Client routing**:
  - `CustomGPT5` → OpenAI GPT-5 → fallback Anthropic Sonnet4 (synthesis)
  - `CustomGPT5Mini` → OpenAI GPT-5 Mini → fallback Anthropic Haiku (lightweight)
  - `CustomGPT5`/`CustomGPT5Mini` use `retry_policy Exponential` (max 2, 300ms,
    1.5×, max 10s). `Anthropic_Haiku` uses `Constant`; `CustomSonnet4`,
    `CustomHaiku`, and `CustomFast` have no retry policy.
- **Lint test**: `src/lib.rs` guards that `CustomGPT5` and `CustomGPT5Mini`
  always have retry_policy configured

### Dependencies

- **BAML runtime**: `baml` = "0.221.0"
- **Serialization**: `serde`, `serde_json`
- **Async**: `tokio` (multi-threaded runtime)
- **Benchmarking**: `criterion` (harness false)
- **Linting**: `cargo-clippy`, `cargo-deny`, `cargo-machete`

## Workflow: Update BAML Schema

1. Edit files in `baml_src/` (clients.baml, domain-specific files)
2. Run `cargo xtask generate` — regenerates baml_client, formats, verifies compile
3. Run `cargo xtask check` — BAML typecheck + cargo check
4. Run `cargo test` — verify schema-lint and unit tests pass
5. If BAML function calls needed: `ANTHROPIC_API_KEY=... npx @boundaryml/baml-cli
test`
6. Commit: Follow conventional commits (see maestro AGENTS.md § Commit Messages)

## Workflow: Debug a Conformance Failure

1. Run `cargo xtask conformance` to regenerate report
2. Check `artifacts/conformance/report.md` for failed schemas
3. Identify violated patterns (duplicates, orphaned functions, etc.)
4. Fix the offending schema file in `baml_src/`
5. Re-run conformance to verify fix

## Workflow: Reproduce baml_client Version Mismatch

If `cargo check` fails with `cannot find attribute 'baml' in this scope`:

```bash
# Update generators.baml version, then regenerate
uvx --from baml-py@0.221.0 baml-cli generate
```

Verify both `generators.baml` and `Cargo.toml` declare the same version (0.221.0).

## Environment Variables

| Variable            | Purpose                      | Required       |
| ------------------- | ---------------------------- | -------------- |
| `OPENAI_API_KEY`    | OpenAI provider (GPT-5/Mini) | For live calls |
| `ANTHROPIC_API_KEY` | Anthropic provider           | For live calls |

At least one API key is required for live BAML function calls. Schema lint tests
in `cargo test` run without any key. Conformance checks (via xtask) also work
offline.

## Pre-Commit Quality

Run before committing:

```bash
cargo xtask pre-commit   # Fast: fmt-check + clippy + cargo check + BAML check
```

Run full CI locally:

```bash
cargo xtask ci           # Slow: pre-commit + test + deny + machete + conformance
```

## Key Dependencies & Owners

- **bamlish library** — Used by devloop, doob, maestro
- **Extracted from** — devloop (2024); provides central schema management
- **Maintainer** — @89jobrien (Joseph O'Brien)

@OPAVS.md
