# bamlish

Structured LLM output library for the dev workspace. Defines BAML schemas and exposes a generated
Rust client (`baml_client`) for calling AI functions with type-safe return values.

Covers: git branch analysis, multi-role council synthesis, Claude session parsing, doob task
analysis, maestro session analysis, devloop agent planning, and meta-schema generation.

## Binary CLI

Install the `bamlish` binary from this checkout:

```bash
cargo install --path . --bin bamlish
```

Existing one-shot commands still read one JSON object from stdin, write one JSON result to stdout,
and exit with status 0 on success or 1 on error. Diagnostics are written to stderr.

```bash
printf '%s\n' '{"message":"hello"}' | bamlish local-chat
```

The persistent worker accepts newline-delimited JSON on stdin:

```bash
bamlish serve --max-in-flight 8
```

The default `--max-in-flight` value is 8. It must be a positive integer and bounds the number of
provider calls running concurrently.

### JSONL protocol

Each non-empty input line is one version 1 request. `params` must be an object containing the
selected function's typed parameters.

```json
{
  "version": 1,
  "id": "req-1",
  "function": "quick-summarize",
  "params": {
    "first_messages": "start",
    "last_messages": "end",
    "tool_count": 2
  }
}
```

Every response is one complete JSON line correlated by `id`. A successful response is:

```json
{
  "version": 1,
  "id": "req-1",
  "ok": true,
  "result": { "summary": "A short summary" }
}
```

An error response is:

```json
{
  "version": 1,
  "id": "req-1",
  "ok": false,
  "error": {
    "code": "invalid_params",
    "message": "invalid tool_count",
    "retryable": false
  }
}
```

Malformed JSON produces an `invalid_json` response with a null ID. Other decodable invalid requests
echo a valid supplied ID. Protocol errors do not stop intake. Duplicate IDs are rejected only while
the original request is in flight; an ID can be reused after its response is written.

Responses may arrive out of order, so consumers must correlate them by ID. On EOF, the worker stops
intake, drains all accepted requests, flushes stdout, and exits. Stdout contains JSONL records only;
worker diagnostics go to stderr.

Version 1 does not support cancellation, partial streaming, or ordered responses. Its error codes
are `invalid_json`, `unsupported_version`, `invalid_request`, `duplicate_id`, `unknown_function`,
`invalid_params`, `provider_failure`, and `serialization_failure`. Only `provider_failure` is
retryable.

### Worker functions

Stable aliases are compatibility commitments. Explicit raw BAML names are available for callers
that need them, but may change when the underlying schema changes.

| Stable alias             | Raw BAML name                |
| ------------------------ | ---------------------------- |
| `quick-summarize`        | `baml:QuickSummarize`        |
| `extract-decisions`      | `baml:ExtractKeyDecisions`   |
| `summarize-conversation` | `baml:SummarizeConversation` |
| `local-chat`             | `baml:LocalChat`             |
| `local-agent-summary`    | `baml:LocalAgentSummary`     |

## Rust library usage

Add to `Cargo.toml`:

```toml
bamlish = { path = "../bamlish" }
```

Types and the async call surface are exposed at the crate root:

```rust
use bamlish::{B, BranchInsight, CitedFinding};

let insight: BranchInsight = B.AnalyzeBranch.call(
    "feature/auth".into(),
    commits,
    sessions,
    commit_count,
    session_count,
    None,
).await?;
```

For council analysis, run the role functions in parallel and synthesize:

```rust
use bamlish::{B, CouncilInsight};

let (strict, creative, general) = tokio::join!(
    B.AnalyzeBranch_StrictCritic.call(...),
    B.AnalyzeBranch_CreativeExplorer.call(...),
    B.AnalyzeBranch_GeneralAnalyst.call(...),
);
let council: CouncilInsight = B.SynthesizeCouncilInsights.call(...).await?;
```

## BAML functions by domain

| Domain          | Key functions                                                                                                                                 |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| Branch analysis | `AnalyzeBranch`, `AnalyzeBranchWithCodeStructure`, `ExtractUserIntent`, `AnswerTimelineQuestion`                                              |
| Council         | `AnalyzeBranch_StrictCritic`, `_CreativeExplorer`, `_GeneralAnalyst`, `_SecurityReviewer`, `_PerformanceAnalyst`, `SynthesizeCouncilInsights` |
| Conversation    | `SummarizeConversation`, `AnalyzeToolUsage`, `AnalyzeTaskProgression`, `QuickSummarize`, `GenerateSessionTitle`                               |
| Session logs    | `AnalyzeSession`, `AnalyzeErrorPatterns`, `SummarizeProductivity`, `ParseLogEntry`                                                            |
| Doob            | `SummarizeProjectTodos`, `TriageOpenTodos`, `GenerateStandup`, `SummarizeHandoff`                                                             |
| Maestro         | `AnalyzeMaestroSession`, `AnalyzeMultiSession`, `RecommendIsolationMode`, `AnalyzeTaskExecution`                                              |
| DevLoop         | `BuildAgentSystem`, `AnalyzeCode`, `CreatePlan`                                                                                               |
| Meta            | `GetMetaBamlFunctions`, `GetMetaBamlClasses`, `GetMetaBamlEnums`                                                                              |

## LLM clients

| Client           | Pool                               | Used for                         |
| ---------------- | ---------------------------------- | -------------------------------- |
| `CustomGPT5`     | OpenAI GPT-5 → Anthropic Sonnet4   | Synthesis, complex reasoning     |
| `CustomGPT5Mini` | OpenAI GPT-5Mini → Anthropic Haiku | Lightweight tasks, council roles |
| `CustomFast`     | round-robin Mini/Haiku             | Load distribution                |

Both `CustomGPT5` and `CustomGPT5Mini` have `retry_policy Exponential` (max 2, 300ms base, 1.5×)
for 429 backoff during parallel council execution. A schema lint test guards this invariant.

## Environment variables

| Variable            | Purpose            |
| ------------------- | ------------------ |
| `OPENAI_API_KEY`    | OpenAI provider    |
| `ANTHROPIC_API_KEY` | Anthropic provider |

At least one is required for live calls. Schema lint tests run without any key.

## Regenerating the client

Schema sources live in `baml_src/`. After editing any `.baml` file:

```bash
uvx --from baml-py@0.221.0 baml-cli generate
```

The `generators.baml` `version` field and the `baml` crate version in `Cargo.toml` must match.

## Dev tooling prerequisites

```bash
cargo install cargo-deny --locked
cargo install cargo-outdated --locked
cargo install cargo-nextest --locked
```

## Running tests

```bash
# Schema lint only (no API key required)
cargo test

# BAML function tests (requires API key)
npx @boundaryml/baml-cli test

# Benchmarks
cargo bench
```
