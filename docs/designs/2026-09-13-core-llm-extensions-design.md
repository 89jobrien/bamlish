# Design: Core LLM Extensions

## Goal

Consolidate recurring, domain-specific LLM calls from owned sibling projects into reusable,
runtime-extensible BAML contracts under `baml_src/extensions/`.

## Approved Approach

Implement a first wave of six domain files, deduplicating equivalent calls while preserving source
provenance and using dynamic enums and classes for open taxonomies.

## Context Map

### Files to Modify

| File                                               | Purpose                                                                |
| -------------------------------------------------- | ---------------------------------------------------------------------- |
| `baml_src/extensions/agent/evaluation.baml`        | Model-response and agent-trace evaluation                              |
| `baml_src/extensions/agent/planning.baml`          | Parallel-agent design, synthesis, and objective decomposition          |
| `baml_src/extensions/conversations/retrieval.baml` | Follow-up condensation and grounded document answers                   |
| `baml_src/extensions/git/authoring.baml`           | Commit, pull-request, and changelog authoring                          |
| `baml_src/extensions/git/conflicts.baml`           | Structured merge-conflict resolution                                   |
| `baml_src/extensions/sessions/operations.baml`     | Production logs, incidents, recurring patterns, and CI triage          |
| `xtask/src/conformance.rs`                         | Recursively include extension files in function coverage               |
| `xtask/Cargo.toml`                                 | Isolated temporary-directory test support                              |
| `xtask/src/main.rs`                                | Expose fake and Ollama test stages                                     |
| `tests/extensions_fake.rs`                         | Exercise generated calls through a local fake OpenAI-compatible client |
| `README.md`                                        | Public extension inventory and dynamic-type convention                 |
| `baml_client/`                                     | Generated Rust client                                                  |
| `artifacts/conformance/report.md`                  | Generated conformance totals                                           |

### Source Dependencies

- `taskit/baml_src/conflict_resolver.baml`
- `devkit/internal/ai/baml/baml_src/{citriage,incident,logpattern,pr}.baml`
- `personal-mcp/baml_src/log_analysis/{types,functions}.baml`
- `minibox/agentbox/internal/{orchestrator/meta.go,tools/commitmsg.go}`
- `magi/prompts/judge.yaml`
- `praxis/crates/praxis-eval/src/llm_eval.rs`
- `langchainx/crates/langchainx-chain/src/question_answering.rs`
- Concrete retrieval and authoring calls in `toolz`, `cod`, `crux`, and `looprs`

## Crate Ownership

- **Owner crate:** `bamlish` owns all schemas and generated public types.
- **Support crate:** `xtask` enforces recursive schema conformance.

## Public API

### Evaluation

```baml
function EvaluateModelResponse(prompt: string, response: string) -> ModelResponseEvaluation
function EvaluateAgentTrace(metrics: string, steps: string, max_findings: int) -> AgentTraceEvaluation
```

Dynamic types: `EvaluationDimension`, `TraceFindingCategory`, `DimensionScore`,
`ModelResponseEvaluation`, `AgentTraceFinding`, and `AgentTraceEvaluation`.

### Planning

```baml
function DesignParallelAgents(task: string, repo_context: string, sdk_context: string) -> ParallelAgentPlan
function SynthesizeParallelAgentResults(task: string, results: NamedAgentResult[]) -> ParallelAgentSynthesis
function DecomposeObjective(objective: string, repo_context: string) -> ObjectiveTask[]
```

Dynamic types: `ParallelAgentTool`, `ObjectiveLabel`, `ParallelAgentSpec`,
`ParallelAgentPlan`, `ParallelAgentFinding`, `ParallelAgentAction`, `ParallelAgentSynthesis`,
and `ObjectiveTask`.

### Retrieval

```baml
function CondenseFollowUpQuestion(chat_history: string, question: string) -> string
function AnswerFromDocuments(context: string, question: string) -> GroundedAnswer
```

Dynamic types: `CitationKind`, `GroundedCitation`, and `GroundedAnswer`.

### Git Authoring

```baml
function GenerateCommitMessage(context: GitCommitContext) -> CommitMessage
function DraftPullRequest(context: PullRequestContext) -> PullRequestDescription
function GenerateChangelog(project: string, git_log: string, format: "conventional" | "prose") -> Changelog
```

Dynamic types: `CommitType`, `PullRequestChangeType`, `ChangelogCategory`, `CommitMessage`,
`PullRequestChange`, `PullRequestDescription`, `ChangelogEntry`, and `Changelog`.

### Git Conflicts

```baml
function ResolveMergeConflicts(files: MergeConflictInput[]) -> MergeConflictResolution
```

Dynamic types: `MergeResolutionStrategy`, `ResolvedMergeConflict`, and
`MergeConflictResolution`.

### Operations

```baml
function AnalyzeProductionLog(log_text: string) -> ProductionLogEvent
function SummarizeIncident(log_lines: string[]) -> OperationsIncidentSummary
function AnalyzeLogPatterns(logs: string) -> LogPatternAnalysis
function TriageCIFailure(log: string, repo_context: string) -> CITriageReport
function DraftIncidentReport(description: string, logs: string) -> IncidentReport
```

Dynamic types: `OperationsSeverity`, `OperationsCategory`, `LogPatternSeverity`,
`CIRootCauseCategory`, `IncidentActionKind`, `ProductionLogEntity`, `ProductionLogEvent`,
`OperationsIncidentSummary`, `OperationsLogPattern`, `LogPatternAnalysis`, `CIRootCause`,
`CITriageReport`, `IncidentAction`, and `IncidentReport`.

Static inputs and envelopes retain stable required fields. Dynamic classes expose generated
runtime fields through BAML's `get`, `get_ref`, `has`, and `dynamic_fields` methods.

## Data Flow

1. A caller invokes a generated function directly or augments dynamic types through `TypeBuilder`.
2. The function renders optional context conditionally and includes `ctx.output_format`.
3. `Fast` or `Smart` tries OpenAI first and falls back to Ollama.

## BAML Conventions

- `@@dynamic` marks open domain taxonomies and extensible result classes.
- Rust fake-client tests use `TypeBuilder` to add project-specific enum values and class fields.
- `@alias` preserves source-facing spellings while generated variants remain stable.
- `@stream.done`, `@stream.not_null`, and `@stream.with_state` annotate stream behavior.
- `@description` documents non-obvious fields.

## Two-Stage Testing

1. `cargo xtask test-fake` starts deterministic local fake clients and exercises one generated call
   per extension file. This validates request rendering and response decoding without a model.
2. `cargo xtask test-ollama` removes `OPENAI_API_KEY`, forcing every extension BAML test through
   Ollama and validating actual structured model output with BAML assertions.

The fake client is registered at runtime as `FakeLLM`, allowing an ephemeral local port without
changing production client configuration. Physical OpenAI and Ollama clients retry before the
logical `Fast` and `Smart` pools advance to the next provider.

## Out of Scope

- Generic provider adapters, arbitrary chat forwarding, embeddings, and tool-loop orchestration.
- Existing calls already represented by Bamlish's top-level schemas.
- Employer, archived, vendored, and worktree-only projects.
- CLI and JSONL worker registration for the new functions.
- The remaining owned-project catalog; it will be handled in later waves.

## Risk

- [x] Public API change: additive generated functions and types only.
- [x] Serialization change: no existing result type changes.
- [x] New runtime dependency: none.
- [x] New dev dependency: `tempfile` for recursive conformance tests.
- [x] Version parity remains `0.221.0`.
