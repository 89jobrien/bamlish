# Plan: Generalize baml_src — Core Restructure

## Goal

Restructure `baml_src/` into `core/` and `extensions/` directories, extract domain-agnostic
primitives, and verify `cargo xtask check` passes against the new layout.

## Architecture

- **Crates affected**: `bamlish` (lib), `xtask`
- **New files**: `baml_src/core/primitives.baml`, `baml_src/core/council.baml`,
  `baml_src/core/benchmarks.baml`, all `baml_src/extensions/**/*.baml`
- **Modified files**: `baml_src/core/generators.baml` (output_dir depth),
  `xtask/src/main.rs` (BAML_SRC constant)
- **Deleted files**: all flat `baml_src/*.baml` files (replaced by core/ and extensions/)
- **Data flow**: `baml_src/core/` → `baml-cli check` → valid; `baml_src/` → `baml-cli
generate` → `baml_client/`

## Tech Stack

- Rust edition 2024
- `baml = "0.221.0"`, `baml-py@0.221.0` (via uvx)
- No new dependencies

---

## Tasks

### Task 1: Create directory skeleton

**File(s)**: `baml_src/core/`, `baml_src/extensions/git/`,
`baml_src/extensions/sessions/`, `baml_src/extensions/conversations/`,
`baml_src/extensions/todos/`, `baml_src/extensions/containers/`,
`baml_src/extensions/agent/`
**Run**: `cargo xtask check`

1. Create directories:

   ```text
   mkdir -p baml_src/core
   mkdir -p baml_src/extensions/git
   mkdir -p baml_src/extensions/sessions
   mkdir -p baml_src/extensions/conversations
   mkdir -p baml_src/extensions/todos
   mkdir -p baml_src/extensions/containers
   mkdir -p baml_src/extensions/agent
   ```

2. No test needed — structural only. Verify with `ls baml_src/`.

3. Commit: `git commit -m "chore(baml): scaffold core/ and extensions/ directories"`

---

### Task 2: Move and update core files

**File(s)**: `baml_src/core/clients.baml`, `baml_src/core/meta.baml`
**Run**: `cargo xtask check`

Copy `clients.baml` and `meta.baml` into `core/` with the changes below.

1. `baml_src/core/clients.baml` — copy of current `baml_src/clients.baml` with env-overridable
   model names on all base clients (inspired by crux `cruxx-agentic/baml_src/clients.baml`).
   Each base client gains an `env.X_MODEL` option that falls back to the current hardcoded value
   when the env var is unset. Example for `OpenAI_GPT5`:

   ```diff
   -  model "gpt-5.2"
   +  model env.OPENAI_MODEL
   ```

   Apply the same pattern to `OpenAI_GPT5Mini`, `OpenAI_GPT5Chat`, `Anthropic_Opus4`,
   `Anthropic_Sonnet4`, `Anthropic_Haiku`. Logical pool clients (`CustomGPT5`, etc.) are
   unchanged — they reference base clients, not model names directly.

2. `baml_src/core/meta.baml` — exact copy of current `baml_src/meta.baml`, with one fix:
   replace the stale `GPT4` client reference with `CustomGPT5Mini`:

   ```diff
   -function GetMetaBamlFunctions(user_input: string) -> MetaBamlFunction[] {
   -  client GPT4
   +function GetMetaBamlFunctions(user_input: string) -> MetaBamlFunction[] {
   +  client CustomGPT5Mini
   ```

   Apply the same client swap to `GetMetaBamlClasses` and `GetMetaBamlEnums`.

3. Commit: `git commit -m "chore(baml): move clients and meta into core/"`

---

### Task 3: Write core/generators.baml

**File(s)**: `baml_src/core/generators.baml`

`output_dir` must resolve to the workspace root from `baml_src/core/`, so two levels up:

```text
generator target {
    output_type "rust"
    output_dir "../../"
    version "0.221.0"
    default_client_mode async
}
```

Commit: `git commit -m "chore(baml): add core/generators.baml with corrected output_dir"`

---

### Task 4: Write core/council.baml

**File(s)**: `baml_src/core/council.baml`

Copy `council_insights.baml` with two changes:

1. Remove the `CitedFinding` class (it moves to `primitives.baml`).
2. Scrub `@description` text that references "branch" or "code" — replace with
   subject-agnostic language ("the subject under analysis", "the input provided").

The file opens with a comment referencing `CitedFinding` from `primitives.baml`:

```text
// council.baml — Multi-role parallel analysis framework.
// CitedFinding is defined in primitives.baml (BAML classes are global).
```

All other content (role classes, synthesis function, tests) is preserved verbatim except
the description scrub. Key substitutions in `@description` strings:

| Before                        | After                                   |
| ----------------------------- | --------------------------------------- |
| `"...of branch state..."`     | `"...of the subject under analysis..."` |
| `"...code health..."`         | `"...subject health..."`                |
| `"...branch under review..."` | `"...subject under review..."`          |

Commit: `git commit -m "chore(baml): add core/council.baml, scrub domain-specific descriptions"`

---

### Task 5: Write core/primitives.baml

**File(s)**: `baml_src/core/primitives.baml`

Full file content:

````text
// primitives.baml — Domain-agnostic types and functions.
// These are the reusable building blocks for any BAML schema extension.

// ============================================================================
// CORE TYPES
// ============================================================================

// An observation grounded in specific evidence from the input.
// Source format: file::symbol:line, commit::hash, session::name, or URL.
class CitedFinding {
  finding string @description("The observation, risk, recommendation, or concern")
  source string @description("Structured source reference: file path with symbol and line, \
    commit hash (commit::abc123), session name (session::my-session), or URL")
}

// Domain-agnostic intent extracted from a natural-language entry.
class UserIntent {
  user_message string @description("The actual user message or request")
  intent string @description("Brief description of what the user was trying to accomplish")
  task_type string @description("Type of task: feature, bugfix, refactor, research, \
    documentation, question, system, etc.")
  is_system_generated bool @description("True if this is a system-generated entry with no \
    real user message")
  should_skip bool @description("True if this entry has no meaningful work content")
  skip_reason string? @description("Reason for skipping if should_skip is true")
}

// Answer to a question over an arbitrary context corpus.
class QuestionAnswer {
  answer string @description("Natural language answer to the question")
  confidence float @description("0-1 confidence based on available data")
  supporting_evidence string[] @description("Items from context that support this answer")
  suggestions string[] @description("Follow-up questions or areas to explore")
}

// Structured representation of a parsed log line.
class LogMetadata {
  session_id string? @description("Session identifier if present")
  branch_name string? @description("Git branch if mentioned")
  file_path string? @description("File path if mentioned")
  line_number int? @description("Line number if present")
  error_code string? @description("Error code or status code")
  duration_ms int? @description("Duration in milliseconds if present")
}

class ParsedLogEntry {
  timestamp string @description("ISO 8601 timestamp")
  log_level "DEBUG" | "INFO" | "WARN" | "ERROR" @description("Log severity level")
  source string @description("Component that generated the log")
  message string @description("Main log message")
  metadata LogMetadata? @description("Additional structured data if present")
}

// Generic task item — aligned with crux's Task shape for ecosystem compatibility.
class Task {
  id string? @description("Unique task identifier")
  name string @description("Snake_case identifier")
  title string @description("Human-readable title (max 60 chars)")
  description string @description("1-3 sentences describing what to implement")
  priority string @description("P0, P1, or P2 (P0 = blocking, P1 = core, P2 = nice-to-have)")
  status string @description("open, in_progress, complete, blocked")
  files string[] @description("File paths likely to be created or modified")
}

// Generic implementation plan.
class AgentPlan {
  goal string @description("Overall goal")
  approach string @description("Implementation approach")
  steps string[] @description("Step-by-step plan")
  risks string[] @description("Potential risks or challenges")
  estimated_effort string @description("Effort estimate")
}

// Code analysis result for any file in any language.
class CodeAnalysis {
  file_path string @description("Path to the file")
  summary string @description("High-level summary")
  issues string[] @description("Potential issues or improvements")
  complexity string @description("Complexity assessment: low, medium, high")
}

// Generic agent health observation.
class AgentInsight {
  agent_id string
  summary string
  risk_level "low" | "medium" | "high"
  recommendations string[]
  confidence float
}

// ============================================================================
// ERROR ANALYSIS
// ============================================================================

class ErrorPattern {
  error_category "build" | "test" | "runtime" | "dependency" | "linting" @description("Type of error")
  error_message string @description("Representative error message")
  frequency int @description("Number of occurrences")
  affected_sessions string[] @description("Session IDs where this error occurred")
  first_seen string @description("ISO 8601 timestamp of first occurrence")
  last_seen string @description("ISO 8601 timestamp of last occurrence")
  resolution_strategy string? @description("How this was typically resolved, if known")
}

class ErrorAnalysis {
  total_errors int @description("Total number of errors in the time range")
  unique_patterns ErrorPattern[] @description("Distinct error patterns identified")
  chronic_issues ErrorPattern[] @description("Errors that recur frequently and need systematic fix")
  recommended_fixes string[] @description("Actions to prevent these errors from recurring")
}

// ============================================================================
// PRODUCTIVITY
// ============================================================================

class ProductivityMetrics {
  time_period string @description("e.g., 'March 10, 2026' or 'Week of March 4-10, 2026'")
  total_sessions int @description("Number of sessions")
  total_time_minutes int @description("Total time spent in sessions")
  average_productivity_score float @description("Average productivity score across sessions")
  total_commits int @description("Total commits made")
  primary_activities string[] @description("Most common activities")
  common_blockers string[] @description("Most frequent types of blockers")
  key_achievements string[] @description("Major accomplishments during this period")
  areas_for_improvement string[] @description("Patterns suggesting needed improvements")
}

// ============================================================================
// DECISION / PROBLEM TRACKING
// ============================================================================

class ConversationDecision {
  timestamp string @description("When the decision was made")
  decision string @description("What was decided")
  rationale string @description("Why this decision was made")
  alternatives_considered string[] @description("Other options that were considered")
}

class ProblemSolution {
  problem string @description("Description of the problem encountered")
  timestamp string @description("When the problem was identified")
  solution string @description("How it was solved")
  tools_used string[] @description("Tools used to solve it")
  time_to_resolve_minutes float? @description("How long it took to resolve")
}

// ============================================================================
// ARCHITECTURE / QUALITY
// ============================================================================

class ArchitectureInsight {
  component string @description("Component being analyzed")
  purpose string @description("High-level purpose of this component")
  design_patterns string[] @description("Detected design patterns and architectural styles")
  dependencies string[] @description("Key dependencies and their roles")
  complexity string @description("Complexity assessment: low, medium, high, very-high")
  test_coverage string @description("Test coverage assessment: poor, fair, good, excellent")
  suggestions string[] @description("Architecture improvement suggestions")
}

class TestInsight {
  test_types string[] @description("Types of tests: unit, integration, e2e, snapshot, etc.")
  coverage_gaps string[] @description("Areas with insufficient test coverage")
  flaky_tests string[] @description("Tests that fail intermittently")
  test_performance string @description("Test suite execution time assessment")
  improvement_suggestions string[] @description("Test suite improvement recommendations")
}

class APIInsight {
  endpoint_usage string[] @description("Most frequently used API endpoints")
  authentication_method string @description("Primary authentication method used")
  error_patterns string[] @description("Common API errors encountered")
  performance_metrics string @description("API performance assessment")
  integration_suggestions string[] @description("API integration improvement suggestions")
}

class TaskExecution {
  task_runner string @description("Detected task runner: make, just, cargo, npm, etc.")
  common_tasks string[] @description("Most frequently executed tasks")
  execution_patterns string[] @description("Detected patterns: sequential, parallel, cached")
  failure_rate float @description("0-1 ratio of failed task executions")
  optimization_opportunities string[] @description("Task execution optimization suggestions")
  bottlenecks string[] @description("Identified performance bottlenecks")
}

// ============================================================================
// NLP PRIMITIVES (from crux extract.baml)
// ============================================================================

class Entity {
  name string @description("The entity as it appears in the text")
  entity_type string @description("PERSON, ORGANIZATION, LOCATION, DATE, CONCEPT, or OTHER")
  description string? @description("Brief description if context is available")
}

class ClassifyOutput {
  label string @description("The chosen label — must be one of the provided labels")
  confidence float @description("Confidence score from 0.0 to 1.0")
  reasoning string? @description("Brief explanation of why this label was chosen")
}

// ============================================================================
// FUNCTIONS
// ============================================================================

function ExtractIntent(entry_text: string) -> UserIntent {
  client CustomGPT5Mini
  prompt #"
    Parse this message and extract what the user was actually doing, removing any system
    wrapper text (e.g. "Claude-Mem observing", "memory agent", etc.).

    Entry: {{ entry_text }}

    Instructions:
    - Extract the core action or task
    - Remove all wrapper phrases
    - Determine if this should be skipped (routine operations, no meaningful deliverable,
      pure system events)
    - Set should_skip and skip_reason accordingly

    {{ ctx.output_format }}
  "#
}

function AnswerQuestion(
  question: string,
  context: string,
  subject: string
) -> QuestionAnswer {
  client CustomGPT5Mini
  prompt #"
    You are answering a question about {{ subject }} using the provided context.

    Context:
    {{ context }}

    Question: {{ question }}

    Provide:
    1. A clear, concise answer based on the context
    2. Confidence score (0.0-1.0): 1.0 if directly evident, 0.7-0.9 if reasonable inference,
       0.4-0.6 if speculative, 0.0-0.3 if data doesn't support an answer
    3. Supporting evidence from the context
    4. Suggestions for follow-up questions or areas to explore

    If the question cannot be answered from the available context, say so clearly.

    {{ ctx.output_format }}
  "#
}

function ParseLogEntry(raw_log_line: string) -> ParsedLogEntry {
  client CustomGPT5Mini
  prompt #"
    Parse this raw log line into structured components.

    Raw Log:
    {{ raw_log_line }}

    Extract:
    - Timestamp (convert to ISO 8601: YYYY-MM-DDTHH:MM:SSZ; if timezone missing, assume UTC)
    - Log level (DEBUG, INFO, WARN, or ERROR)
    - Source component (service name, module, or function that logged this)
    - Main message (the actual log content)
    - Any metadata present (session IDs, file paths, error codes, durations, etc.)

    {{ ctx.output_format }}
  "#
}

function Summarize(
  subject: string,
  content: string,
  context: string?
) -> string {
  client CustomHaiku
  prompt #"
    Summarize the current state of {{ subject }}.

    Content:
    {{ content }}

    {% if context %}
    Additional context:
    {{ context }}
    {% endif %}

    Be concise and direct. 3-5 lines max. Focus on what matters now.
  "#
}

function GenerateTitle(
  context: string,
  key_points: string
) -> string {
  client CustomGPT5Mini
  prompt #"
    Generate a concise title (max 80 chars) based on this context and key points.

    Context:
    {{ context }}

    Key points:
    {{ key_points }}

    Make it descriptive and action-oriented. Return only the title text, no quotes or
    formatting.
  "#
}

function AnalyzeCode(code: string, language: string) -> CodeAnalysis {
  client CustomGPT5
  prompt #"
    Analyze this {{ language }} code:

    ```{{ language }}
    {{ code }}
    ```

    Identify issues, suggest improvements, and assess complexity.

    {{ ctx.output_format }}
  "#
}

function DecomposeSpec(text: string) -> Task[] {
  client CustomGPT5
  prompt #"
    You are a technical project manager. Read the following spec or implementation plan and
    decompose it into a structured list of discrete tasks.

    Rules:
    - Each task must be actionable and independently executable
    - id: short kebab-case identifier, e.g. "add-llm-handler"
    - name: snake_case version of id, e.g. "add_llm_handler"
    - title: human-readable title (max 60 chars)
    - description: 1-3 sentences describing exactly what to implement
    - priority: P0 (blocking/critical), P1 (core work), or P2 (nice-to-have)
    - status: always "open"
    - files: list of file paths likely to be created or modified

    Spec / Plan:
    {{ text }}

    {{ ctx.output_format }}
  "#
}

function Classify(text: string, labels: string[]) -> ClassifyOutput {
  client CustomGPT5Mini
  prompt #"
    Classify the following text into exactly one of the provided labels.

    Text: {{ text }}
    Labels: {{ labels }}

    - label: the chosen label (must be one of the provided labels)
    - confidence: 0.0 to 1.0
    - reasoning: brief explanation (optional)

    {{ ctx.output_format }}
  "#
}

function ExtractEntities(text: string) -> Entity[] {
  client CustomGPT5Mini
  prompt #"
    Extract all named entities from the following text.

    Text: {{ text }}

    For each entity provide:
    - name: the entity as it appears in the text
    - entity_type: one of PERSON, ORGANIZATION, LOCATION, DATE, CONCEPT, OTHER
    - description: brief description if context is available (optional)

    {{ ctx.output_format }}
  "#
}

function CreatePlan(requirement: string) -> AgentPlan {
  client CustomGPT5
  prompt #"
    Create a detailed implementation plan for:
    {{ requirement }}

    Include approach, steps, risks, and effort estimate.
    Be specific and actionable.

    {{ ctx.output_format }}
  "#
}

function GetAgentInsights(agents: string) -> AgentInsight[] {
  client CustomGPT5Mini
  prompt #"
    Analyze these agent states and provide insights:
    {{ agents }}

    Look for patterns, anomalies, and actionable recommendations.
    Focus on error rates, performance trends, and potential issues.

    {{ ctx.output_format }}
  "#
}

function AnalyzeErrors(
  error_logs: string,
  time_range_days: int
) -> ErrorAnalysis {
  client CustomSonnet4
  prompt #"
    You are analyzing error patterns across {{ time_range_days }} days.

    ERROR LOGS:
    {{ error_logs }}

    Your analysis should:
    1. Group similar errors into patterns
    2. Identify chronic issues (errors recurring across multiple sessions)
    3. Determine typical resolution strategies where patterns emerge
    4. Recommend systemic fixes to prevent recurrence

    Focus on actionable insights that address root causes, not just symptoms.

    {{ ctx.output_format }}
  "#
}

function SummarizeProductivity(
  session_summaries: string,
  time_period: string
) -> ProductivityMetrics {
  client CustomGPT5Mini
  prompt #"
    You are creating a productivity summary for {{ time_period }}.

    SESSION SUMMARIES:
    {{ session_summaries }}

    Analyze across all sessions and provide:
    1. Overall metrics (total sessions, time, commits)
    2. Average productivity score
    3. Primary activities (what was spent most time on)
    4. Common blockers (recurring issues)
    5. Key achievements (what was accomplished)
    6. Areas for improvement (patterns suggesting optimization opportunities)

    {{ ctx.output_format }}
  "#
}

function AnalyzeArchitecture(
  component: string,
  structure: string,
  deps: string,
  tests: string
) -> ArchitectureInsight {
  client CustomGPT5
  prompt #"
    Analyze the architecture of this component:

    Component: {{ component }}

    Code Structure:
    {{ structure }}

    Dependencies:
    {{ deps }}

    Test Structure:
    {{ tests }}

    Provide:
    1. Purpose: What is this component's role?
    2. Design patterns: What patterns are used?
    3. Dependencies: Key dependencies and why they're needed
    4. Complexity: low, medium, high, or very-high
    5. Test coverage: poor, fair, good, or excellent
    6. Suggestions: 2-5 architecture improvement recommendations

    {{ ctx.output_format }}
  "#
}

function AnalyzeTests(
  results: string,
  coverage: string,
  structure: string
) -> TestInsight {
  client CustomGPT5
  prompt #"
    Analyze this test suite:

    Test Results:
    {{ results }}

    Coverage Report:
    {{ coverage }}

    Test Structure:
    {{ structure }}

    Provide:
    1. Test types present
    2. Coverage gaps: what areas lack testing?
    3. Flaky tests: which fail intermittently?
    4. Test performance: how long does the suite take?
    5. Improvement suggestions: 4-6 ways to improve

    {{ ctx.output_format }}
  "#
}

function AnalyzeAPI(
  logs: string,
  errors: string,
  metrics: string
) -> APIInsight {
  client CustomGPT5Mini
  prompt #"
    Analyze API usage:

    Logs:
    {{ logs }}

    Error Logs:
    {{ errors }}

    Metrics:
    {{ metrics }}

    Provide:
    1. Most-used endpoints
    2. Authentication method
    3. Frequent errors
    4. Performance assessment
    5. Integration improvement suggestions

    {{ ctx.output_format }}
  "#
}

function AnalyzeTaskExecution(
  history: string,
  runner: string,
  times: string
) -> TaskExecution {
  client CustomGPT5Mini
  prompt #"
    Analyze task execution patterns.

    Task Runner: {{ runner }}

    Task History:
    {{ history }}

    Execution Times:
    {{ times }}

    Provide:
    1. Common tasks: what tasks are run most frequently?
    2. Execution patterns: sequential, parallel, cached, etc.
    3. Failure rate: 0.0-1.0 ratio of failed executions
    4. Bottlenecks: what is slowing down task execution?
    5. Optimization opportunities: 3-5 ways to speed up tasks

    {{ ctx.output_format }}
  "#
}

// ============================================================================
// TESTS
// ============================================================================

test extract_meaningful_work {
  functions [ExtractIntent]
  args {
    entry_text "Design and implement collapsed timeline view as Dashboard tab"
  }
}

test extract_system_event {
  functions [ExtractIntent]
  args {
    entry_text "Claude-Mem session started"
  }
}

test parse_error_log {
  functions [ParseLogEntry]
  args {
    raw_log_line "2026-03-10 14:23:45 ERROR [cli::analyze] Failed to connect to server (session_id=abc-123, timeout=30s)"
  }
}

test parse_info_log {
  functions [ParseLogEntry]
  args {
    raw_log_line "[2026-03-10T14:23:45Z] INFO cli::main - Starting v0.2.0"
  }
}

test answer_question_with_context {
  functions [AnswerQuestion]
  args {
    question "What have I been working on recently?"
    context "feat: add user authentication (2h ago), fix: token expiration bug (1h ago)"
    subject "development timeline"
  }
}

test summarize_content {
  functions [Summarize]
  args {
    subject "authentication module"
    content "3 pending todos: implement refresh token, add rate limiting, write integration tests"
    context null
  }
}

test generate_title {
  functions [GenerateTitle]
  args {
    context "User asked to implement hexagonal architecture refactoring"
    key_points "Extracted domain models, created port interfaces, implemented adapters"
  }
}

test analyze_code_snippet {
  functions [AnalyzeCode]
  args {
    code "fn main() { println!(\"Hello\"); }"
    language "rust"
  }
}

test create_plan_example {
  functions [CreatePlan]
  args {
    requirement "Add WebSocket streaming to a desktop application"
  }
}
````

Commit: `git commit -m "feat(baml): add core/primitives.baml with domain-agnostic types and functions"`

---

### Task 6: Write core/main.baml

**File(s)**: `baml_src/core/main.baml`

Slim entry point — `GetAgentInsights` now lives in `primitives.baml`. Remove the stale `GPT4`
client (it was a duplicate of `OpenAI_GPT5Chat` with model `gpt-4o-mini`). This file becomes
a minimal comment pointing to primitives:

```text
// main.baml — Entry point for bamlish core.
// Primary functions and types are defined in primitives.baml.
// Client definitions are in clients.baml.
// Council analysis framework is in council.baml.
// Meta-schema generation is in meta.baml.
```

If BAML requires at least one non-comment declaration in the entry file, keep a single
no-op test:

```text
test core_entry {
  functions [GetAgentInsights]
  args {
    agents "[]"
  }
}
```

Commit: `git commit -m "chore(baml): slim core/main.baml, remove stale GPT4 client alias"`

---

### Task 7: Write core/benchmarks.baml

**File(s)**: `baml_src/core/benchmarks.baml`

Keep only tests for functions defined in `core/`. Remove all tests that reference functions
from the old flat files (`AnalyzeBranch`, `AnalyzeSession`, `SummarizeProjectTodos`, etc.).

Retained tests (all functions exist in `primitives.baml` or `council.baml`):

- `ExtractIntent`, `AnswerQuestion`, `ParseLogEntry`, `Summarize`, `GenerateTitle`
- `AnalyzeCode`, `CreatePlan`, `GetAgentInsights`
- `AnalyzeErrors`, `SummarizeProductivity`
- `AnalyzeArchitecture`, `AnalyzeTests`, `AnalyzeAPI`, `AnalyzeTaskExecution`
- Council synthesis tests from `council.baml`
- Meta generation tests from `meta.baml`

Write 2-3 difficulty-level tests per function (easy, medium, edge case) matching the pattern
from the original `benchmark_tests.baml`. Full content mirrors the test blocks already present
in `primitives.baml` plus council and meta tests preserved from the original files.

Commit: `git commit -m "chore(baml): add core/benchmarks.baml, core functions only"`

---

### Task 8: Write extension files

**File(s)**: all `baml_src/extensions/**/*.baml`
**Run**: `uvx --from baml-py@0.221.0 baml-cli check --from baml_src`

Each file below contains the domain types and functions extracted from the original flat
files. Functions that were extracted into `primitives.baml` are removed; what remains are
the domain-specific types and any functions that are genuinely domain-specific (not generic
enough for primitives).

#### extensions/git/branch.baml

Content: `BranchInsight`, `CodeStructureInsight`, `UnifiedBranchInsight`, `AnalyzeBranch`,
`AnalyzeBranchWithCodeStructure` — verbatim from `branch_insights.baml`, minus `UserIntent`,
`ExtractIntent`, `TimelineAnswer`, `AnswerTimelineQuestion` (those moved to primitives).

Opening comment:

```text
// git/branch.baml — Git branch health and code structure analysis.
// UserIntent, ExtractIntent, QuestionAnswer, AnswerQuestion defined in core/primitives.baml.
// CitedFinding defined in core/primitives.baml.
```

#### extensions/sessions/analysis.baml

Content: `SessionActivity`, `SessionBlocker`, `SessionInsight`, `AnalyzeSession` —
verbatim from `session_analysis.baml`.

#### extensions/sessions/errors.baml

Content: `ErrorPattern`, `ErrorAnalysis`, `AnalyzeErrorPatterns` — verbatim from
`session_analysis.baml` section "ERROR PATTERN DETECTION".

Note: `ErrorPattern`, `ErrorAnalysis`, `AnalyzeErrors` also exist in `primitives.baml`.
The extension version (`AnalyzeErrorPatterns`) is kept for backwards compatibility with
existing callers. The primitive version (`AnalyzeErrors`) is the canonical going-forward API.
Add a comment noting this.

#### extensions/sessions/productivity.baml

Content: `ProductivityMetrics`, `SummarizeProductivity` — verbatim from `session_analysis.baml`
section "PRODUCTIVITY SUMMARY".

Note: Same as above — `ProductivityMetrics` and `SummarizeProductivity` also exist in
`primitives.baml`. Extension version kept for backwards compat; add comment.

#### extensions/conversations/transcript.baml

Content: `TokenUsage`, `ToolUse`, `AssistantContentBlock`, `UserMessage`, `AssistantMessage`,
`SystemMessage`, `ProgressEvent`, `QueueOperation`, `ConversationDecision`,
`ToolUsagePattern`, `ConversationTask`, `SessionMetrics`, `ConversationSummary`,
`ToolUsageAnalysis`, `ProblemSolution`, `TaskProgressionAnalysis` + all five analysis
functions — verbatim from `conversation_analysis.baml`.

`ConversationDecision` and `ProblemSolution` also exist in `primitives.baml`; add comment.

#### extensions/todos/items.baml

Content: `TodoItem`, `NoteItem`, `SearchResult`, `DoobStats`, `HandoffItem`, `DepsView`

- all six analysis functions — verbatim from `doob.baml`.

#### extensions/containers/devcontainer.baml

Content: `DevContainerInsight`, `AnalyzeDevContainer` — from `maestro.baml` section
"DevContainer Configuration Analysis". Generalized: remove "Maestro" from class name
(already done — class is `DevContainerInsight` not `MaestroDevContainerInsight`).

#### extensions/containers/isolation.baml

Content: `IsolationModeRecommendation`, `RecommendIsolationMode` — from `maestro.baml`
section "Session Isolation Mode Recommendation". Keep the four named modes (clone, worktree,
workspace, direct) in the prompt as examples, not as an exhaustive constraint.

#### extensions/agent/tasks.baml

Content: `AgentResponse`, `BuildAgentSystem` — from `devloop.baml`. (`TaskItem`, `AgentPlan`,
`AnalyzeCode`, `CreatePlan` moved to primitives; add comment.)

Also add `TaskExecutionInsight` (renamed from `maestro.baml`'s `TaskExecutionInsight`) and
`AnalyzeTaskExecution` wrapper — but `TaskExecution` and `AnalyzeTaskExecution` already live
in `primitives.baml`. So `agent/tasks.baml` only needs `AgentResponse` + `BuildAgentSystem`.

After writing all extension files, verify:

```text
uvx --from baml-py@0.221.0 baml-cli check --from baml_src
```

Expected: no errors.

Commit: `git commit -m "feat(baml): add domain extension files under extensions/"`

---

### Task 9: Update xtask and delete old flat files

**File(s)**: `xtask/src/main.rs`, deleted `baml_src/*.baml`
**Run**: `cargo xtask check`

1. Update `BAML_SRC` constant and `baml_check` in `xtask/src/main.rs`:

   ```rust
   const BAML_VERSION: &str = "0.221.0";
   const BAML_SRC: &str = "baml_src/core";
   const BAML_SRC_FULL: &str = "baml_src";
   ```

   Update `baml_check` to use `BAML_SRC` (core only):

   ```rust
   fn baml_check() -> Result<()> {
       println!("==> baml-cli check ({BAML_SRC})");
       run(
           "uvx",
           &[
               "--from",
               &format!("baml-py@{BAML_VERSION}"),
               "baml-cli",
               "check",
               "--from",
               BAML_SRC,
           ],
       )
   }
   ```

   Update `generate` to use `BAML_SRC_FULL` (core + extensions):

   ```rust
   fn generate() -> Result<()> {
       println!("==> baml-cli generate");
       run(
           "uvx",
           &[
               "--from",
               &format!("baml-py@{BAML_VERSION}"),
               "baml-cli",
               "generate",
               "--from",
               BAML_SRC_FULL,
           ],
       )?;
       cargo(&["fmt", "--all"])?;
       cargo(&["check", "--workspace"])
   }
   ```

   Also update `run_conformance` to pass `Path::new(BAML_SRC_FULL)` instead of
   `Path::new(BAML_SRC)` so conformance covers all schemas.

2. Delete old flat files:

   ```text
   rm baml_src/clients.baml
   rm baml_src/council_insights.baml
   rm baml_src/benchmark_tests.baml
   rm baml_src/branch_insights.baml
   rm baml_src/conversation_analysis.baml
   rm baml_src/devloop.baml
   rm baml_src/doob.baml
   rm baml_src/generators.baml
   rm baml_src/maestro.baml
   rm baml_src/main.baml
   rm baml_src/meta.baml
   rm baml_src/session_analysis.baml
   ```

3. Verify:

   ```text
   cargo xtask check     → baml-cli check passes on baml_src/core
   cargo xtask generate  → baml-cli generate passes on baml_src (core + extensions)
   cargo check           → Rust compiles
   cargo clippy          → zero warnings
   ```

4. Run: `git branch --show-current`
   Verify output is `main`. Stop immediately if not.

   Commit: `git commit -m "refactor(baml): restructure baml_src into core/ and extensions/, update xtask"`

---

### Task 10: Update src/lib.rs schema lint test

**File(s)**: `src/lib.rs`
**Run**: `cargo test`

The existing schema lint test in `src/lib.rs` references `CustomGPT5` and `CustomGPT5Mini`
retry policies. Verify it still compiles and passes after the restructure (client names are
unchanged). If the test imports specific generated types that no longer exist (due to removed
flat files), update the imports to reference the equivalent types from the new generated
client.

Run: `cargo test`
Expected: all tests green.

Commit if changes needed: `git commit -m "fix(lib): update schema lint test imports after baml_src restructure"`

---

## Verification

After all tasks:

```text
cargo xtask check      # BAML typecheck on core/ + cargo check
cargo xtask generate   # full codegen from baml_src/ + cargo check
cargo test             # schema lint + unit tests
cargo clippy           # zero warnings
```

All four must pass before this plan is considered complete.
