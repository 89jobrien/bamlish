# Generalize baml_src

**Date:** 2026-05-10
**Status:** approved, pending implementation plan

## Goal

Extract a domain-agnostic core from `baml_src/` and organize schemas into reusable domain
extensions. Core ships generic primitives usable by any project. Extensions are domain libraries
(git, sessions, conversations, todos, containers, agent) — not project bundles. Analysis
functions live in `core/primitives.baml` and are called directly. Extensions contain only
domain-specific types and their associated functions.

Maestro is out of scope — it is a private enterprise repo and its schemas stay there.

bamlish is the **shared BAML vocabulary for the entire agentic ecosystem** — not just a
devloop extraction. Known consumers across `~/dev/`:

| Consumer                    | How it uses bamlish core                                                                                                                     |
| --------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `devloop/crates/baml`       | Council analysis, branch insights, session analysis — currently a duplicate of the flat layout; will depend on bamlish core post-restructure |
| `crux/crates/cruxx-agentic` | Has its own `baml_src/clients.baml`; candidate to adopt bamlish client routing                                                               |
| `praxis` (planned)          | `LlmStrategyPlanner` — BAML-driven strategy proposals; direct consumer of core primitives                                                    |
| `praxis` (planned)          | `CouncilEvaluator` — wraps `core/council.baml` council analysis as an `Evaluator` impl                                                       |

## Architecture

### Directory structure

```text
bamlish/baml_src/
  core/
    clients.baml        # LLM client pool + retry policies (unchanged)
    council.baml        # Multi-role council framework (was council_insights.baml)
    primitives.baml     # NEW — domain-agnostic types and functions
    meta.baml           # Meta-schema generation (unchanged)
    generators.baml     # BAML codegen config (output_dir updated for new depth)
    main.baml           # Slim entry point
    benchmarks.baml     # Core-only tests (was benchmark_tests.baml)
  extensions/
    git/
      branch.baml       # BranchInsight, UnifiedBranchInsight, CodeStructureInsight,
                        #   AnalyzeBranch, AnalyzeBranchWithCodeStructure
    sessions/
      analysis.baml     # SessionActivity, SessionBlocker, SessionInsight, AnalyzeSession
      errors.baml       # ErrorPattern, ErrorAnalysis, AnalyzeErrorPatterns
      productivity.baml # ProductivityMetrics, SummarizeProductivity
    conversations/
      transcript.baml   # Claude JSONL types (TokenUsage, ToolUse, AssistantMessage, etc.)
                        #   + SummarizeConversation, AnalyzeToolUsage,
                        #     AnalyzeTaskProgression, GenerateSessionReport
    todos/
      items.baml        # TodoItem, NoteItem, SearchResult, DoobStats, HandoffItem, DepsView
                        #   + SummarizeProjectTodos, TriageOpenTodos, AnalyzeSearchResults,
                        #     InterpretStats, SummarizeHandoff, GenerateStandup
    containers/
      devcontainer.baml # DevContainerInsight, AnalyzeDevContainer
      isolation.baml    # IsolationModeRecommendation, RecommendIsolationMode
    agent/
      tasks.baml        # AgentResponse, BuildAgentSystem, TaskExecutionInsight,
                        #   AnalyzeTaskExecution
```

### core/primitives.baml — full inventory

#### Classes

| Class                  | Extracted from                            | Notes                                                                    |
| ---------------------- | ----------------------------------------- | ------------------------------------------------------------------------ |
| `CitedFinding`         | `council_insights.baml`                   | Evidence-grounded finding, source reference                              |
| `UserIntent`           | `branch_insights.baml`                    | Domain-agnostic intent + task_type classification                        |
| `QuestionAnswer`       | `branch_insights.baml` (`TimelineAnswer`) | Generic Q&A over any context corpus                                      |
| `ParsedLogEntry`       | `session_analysis.baml`                   | Structured log line with level, source, message                          |
| `LogMetadata`          | `session_analysis.baml`                   | Optional structured metadata on a log entry                              |
| `Task`                 | `devloop.baml` + crux `extract.baml`      | Aligned with crux: id, name, title, description, priority, status, files |
| `Entity`               | crux `extract.baml`                       | name, entity_type, description — basic NLP primitive                     |
| `ClassifyOutput`       | crux `extract.baml`                       | label, confidence, reasoning — generic classification result             |
| `AgentPlan`            | `devloop.baml`                            | goal, approach, steps, risks, effort                                     |
| `CodeAnalysis`         | `devloop.baml`                            | file_path, summary, issues, complexity                                   |
| `AgentInsight`         | `main.baml`                               | agent_id, summary, risk_level, recommendations, confidence               |
| `ErrorPattern`         | `session_analysis.baml`                   | Recurring error: category, message, frequency, sessions                  |
| `ErrorAnalysis`        | `session_analysis.baml`                   | Aggregate: total_errors, unique_patterns, chronic_issues                 |
| `ProductivityMetrics`  | `session_analysis.baml`                   | Period summary: sessions, time, commits, blockers                        |
| `ProblemSolution`      | `conversation_analysis.baml`              | problem, solution, tools_used, time_to_resolve                           |
| `ConversationDecision` | `conversation_analysis.baml`              | decision, rationale, alternatives, timestamp                             |
| `ArchitectureInsight`  | `maestro.baml` (generalized)              | component, patterns, deps, complexity, coverage                          |
| `TestInsight`          | `maestro.baml` (generalized)              | test_types, coverage_gaps, flaky_tests, suggestions                      |
| `APIInsight`           | `maestro.baml` (generalized)              | endpoint_usage, error_patterns, performance                              |
| `TaskExecution`        | `maestro.baml` (generalized)              | task_runner, patterns, failure_rate, bottlenecks                         |

#### Functions

| Function                | Signature                                                            | Extracted from                            |
| ----------------------- | -------------------------------------------------------------------- | ----------------------------------------- |
| `ExtractIntent`         | `(entry_text: string) -> UserIntent`                                 | `branch_insights.baml`                    |
| `AnswerQuestion`        | `(question, context, subject: string) -> QuestionAnswer`             | `branch_insights.baml`                    |
| `ParseLogEntry`         | `(raw_log_line: string) -> ParsedLogEntry`                           | `session_analysis.baml`                   |
| `Summarize`             | `(subject, content: string, context: string?) -> string`             | `doob.baml`, `conversation_analysis.baml` |
| `GenerateTitle`         | `(context, key_points: string) -> string`                            | `conversation_analysis.baml`              |
| `AnalyzeCode`           | `(code, language: string) -> CodeAnalysis`                           | `devloop.baml`                            |
| `CreatePlan`            | `(requirement: string) -> AgentPlan`                                 | `devloop.baml`                            |
| `DecomposeSpec`         | `(text: string) -> Task[]`                                           | crux `extract.baml` — spec into tasks     |
| `Classify`              | `(text: string, labels: string[]) -> ClassifyOutput`                 | crux `extract.baml` — generic classifier  |
| `ExtractEntities`       | `(text: string) -> Entity[]`                                         | crux `extract.baml` — NLP entity extract  |
| `GetAgentInsights`      | `(agents: string) -> AgentInsight[]`                                 | `main.baml`                               |
| `AnalyzeErrors`         | `(error_logs: string, time_range_days: int) -> ErrorAnalysis`        | `session_analysis.baml`                   |
| `SummarizeProductivity` | `(session_summaries, time_period: string) -> ProductivityMetrics`    | `session_analysis.baml`                   |
| `AnalyzeArchitecture`   | `(component, structure, deps, tests: string) -> ArchitectureInsight` | `maestro.baml`                            |
| `AnalyzeTests`          | `(results, coverage, structure: string) -> TestInsight`              | `maestro.baml`                            |
| `AnalyzeAPI`            | `(logs, errors, metrics: string) -> APIInsight`                      | `maestro.baml`                            |
| `AnalyzeTaskExecution`  | `(history, runner, times: string) -> TaskExecution`                  | `maestro.baml`                            |

### Cargo features (follow-on plan)

```toml
[features]
default          = []
ext-git          = []
ext-sessions     = []
ext-conversations = []
ext-todos        = []
ext-containers   = []
ext-agent        = []
full             = ["ext-git", "ext-sessions", "ext-conversations",
                    "ext-todos", "ext-containers", "ext-agent"]
```

xtask will copy enabled extension dirs before codegen and remove them after. This is a
follow-on plan once the core structure is stable and verified.

### Client routing (updated)

- `CustomGPT5` → synthesis, architecture, complex reasoning
- `CustomGPT5Mini` → extraction, parsing, lightweight tasks
- `CustomHaiku` / `CustomFast` — fast/cheap CRUD analysis

Model names become env-overridable (inspired by crux `clients.baml`):

```text
client<llm> OpenAI_GPT5 {
  provider openai-responses
  options {
    model env.OPENAI_MODEL    // override; falls back to hardcoded default if unset
    api_key env.OPENAI_API_KEY
  }
}
```

Each base client gets an `env.X_MODEL` override with the current hardcoded name as fallback.
Logical pool clients (`CustomGPT5`, `CustomGPT5Mini`, etc.) are unchanged.

## Tech decisions

- **Single `--from` path**: `baml-cli generate` takes one source dir. For now, `generate`
  targets `baml_src/` (all of core + extensions). Core-only check targets `baml_src/core`.
- **BAML global namespace**: All classes share a single namespace. Extension class names must
  not collide with core. Existing names are already distinct.
- **Extensions are domain libraries**: `git/`, `sessions/`, `todos/`, etc. are reusable by
  any project. No extension is named after a specific project.
- **Maestro excluded**: Maestro schemas are private enterprise code and never referenced here.
  The generalized primitives (`ArchitectureInsight`, `TestInsight`, `APIInsight`,
  `TaskExecution`) are extracted from maestro's patterns but are fully generic.
- **`council.baml` field descriptions**: Scrub any references to "branch" or "code" in
  `@description` annotations so council roles are subject-agnostic.
- **`main.baml`**: Remove the stale `GPT4` client alias (duplicate of `OpenAI_GPT5Chat`).
  `GetAgentInsights` moves to `primitives.baml`; `main.baml` becomes a minimal shim or
  is removed.
- **`generators.baml`**: `output_dir` changes from `"../"` to `"../../"` to keep
  `baml_client/` at the workspace root after the move into `core/`.
- **`BAML_SRC` in xtask**: Updated from `"baml_src"` to `"baml_src/core"` for core-only
  check; generate continues to target `"baml_src"` (core + extensions).

## Out of scope

- Cargo features + xtask extension copy mechanism (follow-on plan)
- Maestro schemas (private enterprise repo)
- Migrating callers in devloop, doob to use new primitive names
- Publishing bamlish as a crate to crates.io
- CI for extension repos
