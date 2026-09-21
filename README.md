# bamlish

Structured LLM output workspace for Rust and MCP clients. It defines BAML schemas, exposes a
generated Rust client, and publishes every generated function as an individual MCP tool.

Covers: git branch analysis, multi-role council synthesis, Claude session parsing, doob task
analysis, devloop agent planning, and meta-schema generation.

## Binary CLI

Install the `bamlish` binary from this checkout:

```bash
cargo xtask install
```

Include the MCP server when needed:

```bash
cargo xtask install --mcp
```

Discover the available commands and their focused help:

```bash
bamlish --help
bamlish summarize-conversation --help
```

### Interactive commands

When stdin is a terminal, one-shot commands collect their required values interactively:

```text
$ bamlish local-chat
Message: Explain Rust lifetimes simply
Calling local-chat...
{"response":"..."}
```

Short values and nonnegative counts use validated terminal prompts. Long inputs such as transcripts
and conversation excerpts open `$VISUAL`, then `$EDITOR`, with `vi` as the fallback. Pressing Ctrl-C
at a prompt, leaving edited input empty, or exiting the editor unsuccessfully stops before calling a
provider.

Prompts, progress, and diagnostics are written to stderr. A successful result is written as compact
JSON to stdout, so redirecting the result remains safe.

### Piped JSON

When stdin is piped or redirected, one-shot commands retain their automation contract: they read one
strict JSON object, write one JSON result to stdout, and exit with status 0 on success or 1 on error.
Missing fields, unknown fields, and incorrect field types are rejected before a provider call.

```bash
printf '%s\n' '{"message":"hello"}' | bamlish local-chat
```

The five stable one-shot commands are `quick-summarize`, `extract-decisions`,
`summarize-conversation`, `local-chat`, and `local-agent-summary`.

## Local project analysis

Xtask can collect bounded content from a verified public GitHub repository and run the more involved
BAML workflows directly:

```bash
cargo xtask project council ../minibox --extended
cargo xtask project audit ../minibox --extended
cargo xtask project productivity ../devloop --days 7
```

Council mode reviews the public branch delta with the `AnalyzeBranch_*` BAML functions. Audit mode
samples the whole public project, including manifests, architecture documentation, the remote
repository map, and representative source files, then runs `AnalyzeProject_StrictCritic`,
`AnalyzeProject_CreativeExplorer`, and `AnalyzeProject_GeneralAnalyst` before
`SynthesizeProjectCouncilInsights`. Pass `--extended` to add the project security and performance
reviewers. Productivity mode summarizes public commits from the requested period. Commands write
structured JSON to stdout and progress messages to stderr.

The commands fail closed unless `gh` verifies that the origin repository is public and the current
branch has a matching pushed remote ref. They read provider input only from remote-tracking Git
objects, exclude local changes and agent sessions, disable external diff drivers, and run all
collected repository content through `redact --profile full` before calling a model.

These workflows use the configured `Smart` client pool and may create multiple model calls. Review
provider usage and cost before running extended council analysis.

## MCP server

Install and run the stdio server:

```bash
cargo install --path crates/mcp --bin bamlish-mcp
bamlish-mcp
```

An MCP client configuration can launch it directly:

```json
{
  "mcpServers": {
    "bamlish": {
      "command": "bamlish-mcp"
    }
  }
}
```

The tool list is generated from the BAML client. Each BAML function becomes one lower-snake-case
tool, such as `analyze_branch`, `generate_commit_message`, or `resolve_merge_conflicts`. Inputs and
outputs use generated JSON Schemas, and successful calls return structured JSON.

### Persistent worker

The persistent worker accepts newline-delimited JSON on stdin:

```bash
bamlish serve --max-in-flight 8
```

The default `--max-in-flight` value is 8. It must be a positive integer and bounds the number of
provider calls running concurrently.

### JSONL protocol

Each non-empty input line is one version 1 request. `params` must be an object containing the
selected function's typed parameters.

```text
{"version":1,"id":"req-1","function":"quick-summarize","params":{"first_messages":"start","last_messages":"end","tool_count":2}}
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
bamlish = { path = "../bamlish/crates/core" }
```

Types and the async call surface are exposed at the crate root:

```rust
use bamlish::{B, BranchInsight, CitedFinding};

let insight: BranchInsight = B.AnalyzeBranch.call(
    "feature/auth",
    commits,
    sessions,
    commit_count,
    session_count,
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

### Runtime-defined extraction

`ExtractDynamicData` accepts a schema supplied at runtime through BAML's `TypeBuilder`:

```rust
use bamlish::{B, TypeBuilder};

let types = TypeBuilder::new();
types.add_baml(r#"
  enum PreferredContactMethod {
    EMAIL @alias("email address")
    PHONE @alias("phone number")
  }

  dynamic class DynamicExtraction {
    person_name string
    preferred_method PreferredContactMethod
  }
"#)?;

let result = B
    .ExtractDynamicData
    .with_type_builder(&types)
    .call("Taylor Morgan prefers email.")
    .await?;
let person_name: String = result.get("person_name")?;
```

Runtime fields remain available through `DynamicExtraction::get`, `get_ref`, `has`, and
`dynamic_fields`, while the extraction function continues to use Bamlish's configured client pool.

### PDF analysis

PDF functions accept BAML's native `Pdf` type. Prefer base64 input so the document is sent directly
through the OpenAI-first client pool:

```rust
use bamlish::B;

let pdf = bamlish::baml_client::new_pdf_from_base64(
    pdf_base64,
    Some("application/pdf"),
);
let report = B.ExtractPersonaReport.call(&pdf).await?;
```

The suite supports document overviews, claim and action extraction, grounded questions, quality
assessment, and typed Pieces-style persona reports. Generic CLI, worker, and MCP invocation accepts
standard base64 PDFs up to 64 MiB encoded (about 48 MiB decoded), preventing URL-backed server-side
requests and unbounded payloads. Direct Rust callers may use
`new_pdf_from_url`, but must validate URLs before construction.
Successful calls require a provider with native PDF support; the local Ollama fallbacks may reject
PDF media. The configured pool is OpenAI-first, so full PDF contents may leave the local machine.

### Markdown analysis

Direct generated BAML clients accept Markdown content as strings:

```rust
use bamlish::B;

let markdown = std::fs::read_to_string("docs/guide.md")?;
let structure = B.ExtractMarkdownStructure.call(&markdown).await?;
```

Generated runnables, including MCP tools and JSONL worker calls, additionally accept either inline
content or a source object. Exactly one of `markdown` or `source` is required:

```json
{"markdown":"# Guide"}
{"source":{"kind":"path","path":"/docs/guide.md"}}
{"source":{"kind":"url","url":"https://example.com/guide.md"}}
```

Path sources may reference any explicitly supplied readable file, including absolute paths and
paths relative to the Bamlish process. They must resolve to a regular UTF-8 file no larger than 1
MiB. Path-loaded Markdown is forced onto the matching local provider and fails when that provider is
unavailable, preventing automatic upload of local files to the cloud fallback. This deliberately
grants the caller local file-read capability; do not expose source-aware tools to untrusted callers
with access to arbitrary arguments.

Remote sources require HTTPS on port 443 with no embedded credentials. Bamlish rejects URLs and
redirects resolving to loopback, private-network, link-local, multicast, unspecified, documentation,
or reserved addresses. DNS results are pinned for each request, automatic redirects are disabled,
redirects are revalidated, response time is bounded, and only Markdown-compatible UTF-8 text up to
1 MiB is accepted.

The suite provides structural extraction, semantic analysis, tasks, claims, grounded questions,
quality review, rewriting, and typed persona reports. Generic invocation limits Markdown to 1 MiB,
path inventories to 10,000 entries and 2 MiB total, and individual paths to 4 KiB. These are UTF-8
byte limits; direct typed Rust calls bypass them. The configured pool is OpenAI-first, so Markdown
and optional source paths may leave the local machine; redact sensitive documents or select a
trusted local provider when required.

`ValidateMarkdownLinks` performs a model-assisted audit using GitHub-style heading anchors and
caller-supplied repository paths; it never fetches external URLs and should not be used as a
security gate. `RewriteMarkdown` returns untrusted revised content without modifying the source
file; review it before applying it. Persona sensitive-data exclusions are best-effort model policy,
so validate and redact persona output before storage or sharing.

## BAML functions by domain

| Domain                | Key functions                                                                                                                                                                                                                 |
| --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Branch analysis       | `AnalyzeBranch`, `AnalyzeBranchWithCodeStructure`, `ExtractUserIntent`, `AnswerTimelineQuestion`                                                                                                                              |
| Council               | `AnalyzeBranch_StrictCritic`, `_CreativeExplorer`, `_GeneralAnalyst`, `_SecurityReviewer`, `_PerformanceAnalyst`, `SynthesizeCouncilInsights`                                                                                 |
| Project council       | `AnalyzeProject_StrictCritic`, `_CreativeExplorer`, `_GeneralAnalyst`, `_SecurityReviewer`, `_PerformanceAnalyst`, `SynthesizeProjectCouncilInsights`                                                                         |
| Conversation          | `SummarizeConversation`, `AnalyzeToolUsage`, `AnalyzeTaskProgression`, `QuickSummarize`, `GenerateSessionTitle`                                                                                                               |
| Session logs          | `AnalyzeSession`, `AnalyzeErrorPatterns`, `SummarizeProductivity`, `ParseLogEntry`                                                                                                                                            |
| Doob                  | `SummarizeProjectTodos`, `TriageOpenTodos`, `GenerateStandup`, `SummarizeHandoff`                                                                                                                                             |
| DevLoop               | `BuildAgentSystem`, `AnalyzeCode`, `CreatePlan`                                                                                                                                                                               |
| Meta                  | `ExtractDynamicData`, `GetMetaBamlFunctions`, `GetMetaBamlClasses`, `GetMetaBamlEnums`                                                                                                                                        |
| Agent extensions      | `EvaluateModelResponse`, `EvaluateAgentTrace`, `DesignParallelAgents`, `SynthesizeParallelAgentResults`, `DecomposeObjective`                                                                                                 |
| Retrieval extensions  | `CondenseFollowUpQuestion`, `AnswerFromDocuments`                                                                                                                                                                             |
| PDF analysis          | `AnalyzePdf`, `ExtractPdfClaims`, `ExtractPdfActionItems`, `AnswerPdfQuestion`, `AssessPdfQuality`, `ExtractPersonaReport`                                                                                                    |
| Markdown analysis     | `AnalyzeMarkdown`, `ExtractMarkdownStructure`, `ExtractMarkdownTasks`, `ExtractMarkdownClaims`, `ValidateMarkdownLinks`, `AnswerMarkdownQuestion`, `AssessMarkdownQuality`, `RewriteMarkdown`, `ExtractMarkdownPersonaReport` |
| Git extensions        | `GenerateCommitMessage`, `DraftPullRequest`, `GenerateChangelog`, `ResolveMergeConflicts`                                                                                                                                     |
| Operations extensions | `AnalyzeProductionLog`, `SummarizeIncident`, `AnalyzeLogPatterns`, `TriageCIFailure`, `DraftIncidentReport`                                                                                                                   |
| Software design       | `DraftArchitectureDecisionRecord`, `ReviewSoftwareSpecification`, `SynthesizeSoftwareSpecificationReview`                                                                                                                     |
| Performance profiles  | `AnalyzePerformanceProfile`                                                                                                                                                                                                   |
| Repository health     | `AnalyzeRepositoryHealth`                                                                                                                                                                                                     |

Software-design, profile, and repository-health functions analyze caller-supplied text only; they
do not read files or execute commands. Inputs and prior role outputs are treated as untrusted
evidence, but the `Smart` pool is OpenAI-first and may send that evidence off-machine. Their scores,
deduplication, and verdict thresholds are model-assessed, so callers must validate results before
using them as automated gates.

## LLM clients

| Client  | Pool                                          | Used for                                   |
| ------- | --------------------------------------------- | ------------------------------------------ |
| `Fast`  | OpenAI gpt-5-mini → Ollama llama3.2 → gpt-oss | Extraction and lightweight analysis        |
| `Smart` | OpenAI gpt-5.2 → Ollama gpt-oss → llama3.2    | Planning, synthesis, and complex reasoning |

Physical clients own bounded cloud or local retries. The `Fast` and `Smart` logical pools do not
retry, preventing multiplied attempts while preserving OpenAI-first Ollama fallback.

## Environment variables

| Variable         | Purpose         |
| ---------------- | --------------- |
| `OPENAI_API_KEY` | OpenAI provider |

Calls fall back to Ollama when OpenAI is unavailable. Schema lint and fake-client tests run
without keys.

## Regenerating the client

Schema sources live in `baml_src/`. After editing any `.baml` file:

```bash
cargo xtask generate
```

This regenerates `crates/core/baml_client` and `crates/core/src/generated/runnables.rs`. The
`generators.baml` version and the workspace `baml` dependency must match.

## Dev tooling prerequisites

Install [`uv`](https://docs.astral.sh/uv/getting-started/installation/) for the pinned BAML CLI
commands, then install the Cargo tools:

```bash
cargo install cargo-deny --locked
cargo install cargo-machete --locked
cargo install cargo-outdated --locked
cargo install cargo-nextest --locked
```

The Ollama stage requires `ollama serve` and two pullable models:

```bash
ollama pull llama3.2
ollama pull gpt-oss
```

## Running tests

```bash
# Schema lint and deterministic fake-client tests (no API key required)
cargo test --workspace
cargo xtask test-fake

# Force extension BAML tests through local Ollama (OpenAI is disabled for this command)
cargo xtask test-ollama

# All BAML function tests using configured production clients
uvx --from baml-py@0.221.0 baml-cli test --from baml_src

# Benchmarks
cargo bench
```
