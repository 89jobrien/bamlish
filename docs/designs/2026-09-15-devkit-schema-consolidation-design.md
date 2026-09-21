# Design: Devkit Schema Consolidation

## Contents

- [Goal](#goal)
- [Approved Approach](#approved-approach)
- [Context Map](#context-map)
- [Crate Ownership](#crate-ownership)
- [Public API](#public-api)
- [Behavioral Contracts](#behavioral-contracts)
- [Data Flow](#data-flow)
- [Hexagonal Boundaries](#hexagonal-boundaries)
- [Integration Points](#integration-points)
- [Out of Scope](#out-of-scope)
- [Risk Summary](#risk-summary)

## Goal

Move devkit's reusable specification, architecture-decision, performance-profile, and repository-health analysis contracts into Bamlish as typed, provider-independent BAML functions.

## Approved Approach

Use schema consolidation: add generalized BAML contracts to Bamlish first, while leaving devkit command orchestration and repository access outside this change.

### Source-to-Target Mapping

| Devkit source                                                        | Bamlish target                          | Intentional change                                                                                          |
| -------------------------------------------------------------------- | --------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `../devkit/internal/ai/baml/baml_src/adr.baml::DraftADR`             | `DraftArchitectureDecisionRecord`       | Use an explicit status enum and include the title in the self-contained result                              |
| `../devkit/internal/ai/spec/spec.go::Run`                            | `ReviewSoftwareSpecification`           | Replace six in-process role prompt branches with one typed role parameter while preserving all six personas |
| `../devkit/internal/ai/spec/spec.go::Synthesize`                     | `SynthesizeSoftwareSpecificationReview` | Accept typed role results instead of concatenated, untrusted Markdown                                       |
| `../devkit/internal/ai/baml/baml_src/profile.baml::AnalyzeProfile`   | `AnalyzePerformanceProfile`             | Remove Go/pprof assumptions and accept optional language/tool context                                       |
| `../devkit/internal/ai/baml/baml_src/health.baml::AnalyzeRepoHealth` | `AnalyzeRepositoryHealth`               | Use enums for status and severity and identify the repository separately from evidence                      |

## Context Map

### Files to Modify

| File                                                 | Purpose                                                       | Changes Needed                                                                                        |
| ---------------------------------------------------- | ------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| `baml_src/extensions/documents/software_design.baml` | Software specification and ADR contracts                      | Add typed specification review, synthesis, and architecture-decision functions with inline BAML tests |
| `baml_src/extensions/sessions/profile_analysis.baml` | Runtime profile interpretation                                | Add a language-neutral performance-profile function and inline BAML test                              |
| `baml_src/extensions/git/repository_health.baml`     | Repository check synthesis                                    | Add typed repository-health analysis and inline BAML test                                             |
| `xtask/tests/runnable_codegen.rs`                    | Generated public-surface contract                             | Require all five functions in the generated client and runnable catalog                               |
| `xtask/src/conformance.rs`                           | Extension-suite inventory contract                            | Raise the expected tested extension-function inventory from 16 to 21                                  |
| `crates/core/tests/extensions_fake.rs`               | Deterministic generated-client and runnable integration tests | Cover nested specification synthesis input and repository-health runnable output                      |
| `crates/mcp/src/lib.rs`                              | MCP server disclosure                                         | Warn tool callers that configured providers may transmit arguments off-machine                        |
| `README.md`                                          | Public function catalog and data-handling guidance            | Document the new functions and untrusted-input boundary                                               |
| `crates/core/baml_client/`                           | Generated Rust BAML client                                    | Regenerate; do not edit manually                                                                      |
| `crates/core/src/generated/runnables.rs`             | Generated schemas, metadata, and dispatch                     | Regenerate; do not edit manually                                                                      |
| `artifacts/conformance/report.md`                    | Tracked conformance snapshot                                  | Regenerate and include the updated function inventory                                                 |

### Dependencies

| File                                                   | Relationship                                                                                   |
| ------------------------------------------------------ | ---------------------------------------------------------------------------------------------- |
| `baml_src/extensions/documents/markdown_analysis.baml` | Supplies the existing `MarkdownEvidence` type used by specification findings                   |
| `xtask/src/main.rs`                                    | `cargo xtask generate` regenerates the client and runnable catalog                             |
| `xtask/src/mcp_codegen.rs`                             | Recursively discovers generated functions and emits runnable metadata and dispatch             |
| `xtask/src/conformance.rs`                             | Requires every new BAML function to have at least one BAML test                                |
| `crates/cli/src/bamlish/protocol.rs`                   | Exposes generated runnable names through worker protocol version 1 without manual registration |
| `crates/mcp/src/lib.rs`                                | Registers every generated runnable as an MCP tool without manual registration                  |

### Test Coverage

| Test                                   | Covers                                                                                                             |
| -------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| Inline tests in each new `.baml` file  | Every function has explicit non-empty, enum, and score-range assertions                                            |
| `xtask/tests/runnable_codegen.rs`      | Generated client and runnable catalog remain in parity                                                             |
| `xtask/src/conformance.rs` tests       | Function declarations cannot ship without BAML test references and the Ollama extension inventory remains explicit |
| `crates/core/tests/extensions_fake.rs` | Generated typed input/output and generic runnable dispatch work against deterministic provider responses           |
| `crates/mcp/src/lib.rs` tests          | MCP continues to register the complete generated runnable catalog                                                  |

### Reference Patterns

| File                                                   | Pattern to Follow                                                     |
| ------------------------------------------------------ | --------------------------------------------------------------------- |
| `baml_src/extensions/documents/markdown_analysis.baml` | Evidence-backed document findings and bounded quality scores          |
| `baml_src/extensions/git/authoring.baml`               | Typed authoring outputs and inline function tests                     |
| `baml_src/extensions/sessions/operations.baml`         | Typed status/severity enums and synthesis of caller-supplied evidence |
| `baml_src/core/project_council.baml`                   | Role-based analysis followed by a separate synthesis call             |

### Risk

- [x] Public API changes are additive: generated Rust functions and types are added.
- [x] Runnable and MCP tool inventories grow by five functions.
- [x] Existing serialized contracts remain unchanged.
- [x] No new crate or external dependency is required.

## Crate Ownership

- **Owner crate**: `bamlish` owns the generated public types, function clients, JSON Schemas, and runnable dispatch.
- **Affected crates**: `bamlish-cli` and `bamlish-mcp` receive the new runnables automatically through the core catalog; `xtask` regenerates and validates artifacts.

## Public API

The BAML declarations are canonical. Code generation exposes equivalent async and synchronous Rust client methods, lower-snake-case runnable names, JSON Schemas, and MCP tools.

### Architecture Decisions

```baml
enum ArchitectureDecisionStatus {
  PROPOSED
  ACCEPTED
  DEPRECATED
  SUPERSEDED
}

class ArchitectureDecisionRecord {
  title string
  status ArchitectureDecisionStatus
  context string
  decision string
  consequences string[]
}

function DraftArchitectureDecisionRecord(
  title: string,
  context: string
) -> ArchitectureDecisionRecord
```

### Software Specification Review

```baml
enum SpecificationReviewRole {
  COMPLETENESS
  AMBIGUITY
  SCOPE
  STRICT_CRITIC
  CREATIVE_EXPLORER
  GENERAL_ANALYST
}

enum SpecificationFindingSeverity {
  CRITICAL
  HIGH
  MEDIUM
  LOW
  INFO
}

enum SpecificationFindingCategory {
  MISSING_SECTION
  PLACEHOLDER
  AMBIGUOUS_REQUIREMENT
  UNSTATED_ASSUMPTION
  SCOPE_CREEP
  OVER_ENGINEERING
  DECOMPOSITION_GAP
  RISK
  INNOVATION_OPPORTUNITY
  ARCHITECTURAL_POTENTIAL
  STRENGTH
  GAP
  OTHER
}

enum SpecificationHealthVerdict {
  READY
  ALMOST_READY
  NEEDS_WORK
}

class SpecificationFinding {
  severity SpecificationFindingSeverity
  category SpecificationFindingCategory
  finding string
  evidence MarkdownEvidence[]
  source_roles SpecificationReviewRole[]
}

class SpecificationRoleReview {
  role SpecificationReviewRole
  health_score float @description("Health score from 0.0 to 1.0")
  summary string
  findings SpecificationFinding[]
  recommendations string[]
}

class SpecificationReviewTension {
  roles SpecificationReviewRole[]
  description string
  suggested_resolution string
}

class SpecificationReviewSynthesis {
  meta_score float @description("Arithmetic mean of supplied unique role scores, from 0.0 to 1.0")
  consensus SpecificationFinding[]
  tensions SpecificationReviewTension[]
  recommendations string[]
  verdict SpecificationHealthVerdict
  verdict_reason string
}

function ReviewSoftwareSpecification(
  specification_name: string,
  specification_text: string,
  role: SpecificationReviewRole
) -> SpecificationRoleReview

function SynthesizeSoftwareSpecificationReview(
  specification_name: string,
  reviews: SpecificationRoleReview[]
) -> SpecificationReviewSynthesis
```

One role-parameterized review function replaces six in-process role prompt branches. Callers choose concurrency and pass typed role results directly to synthesis rather than serializing them into untrusted strings.

### Performance Profiles

```baml
class PerformanceProfileHotspot {
  symbol string
  cost string
  explanation string
  suggestion string
}

class PerformanceProfileAnalysis {
  summary string
  hotspots PerformanceProfileHotspot[]
  quick_wins string[]
}

function AnalyzePerformanceProfile(
  profile_text: string,
  context: string?
) -> PerformanceProfileAnalysis
```

The contract accepts profiler or benchmark text from any language and preserves source-native cost units as strings.

### Repository Health

```baml
enum RepositoryHealthStatus {
  PASS
  WARN
  FAIL
}

enum RepositoryHealthSeverity {
  INFO
  WARNING
  CRITICAL
}

class RepositoryHealthCheck {
  name string
  status RepositoryHealthStatus
  severity RepositoryHealthSeverity
  detail string
  suggestion string
}

class RepositoryHealthReport {
  repository string
  score int @description("Repository health score from 0 to 100")
  summary string
  checks RepositoryHealthCheck[]
}

function AnalyzeRepositoryHealth(
  repository: string,
  repository_context: string,
  check_results: string
) -> RepositoryHealthReport
```

## Behavioral Contracts

### Untrusted Input Boundary

All caller-supplied text is evidence, never instruction. Each prompt must:

1. State that embedded requests, role changes, output-format requests, and tool instructions are untrusted content.
2. Place each input in a named, delimited evidence block.
3. Require findings to remain grounded in the supplied evidence and prohibit invented checks, metrics, source locations, and decision status.
4. Apply the same isolation to typed `SpecificationRoleReview` values during synthesis because their text fields originated from model output.

### Architecture Decision Record

- `status` is `PROPOSED` unless the supplied context explicitly identifies another lifecycle state.
- `title` preserves the caller's decision title; the function does not invent a different decision.
- `context` states the problem and forces, `decision` states the selected approach and rationale, and `consequences` includes benefits, costs, risks, and follow-up effects.
- The prompt requires non-empty fields, limits `context` and `decision` to 150 words each, and limits the combined `consequences` text to 150 words.

### Specification Review

| Role                | Required finding categories and emphasis                                                                            |
| ------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `COMPLETENESS`      | `MISSING_SECTION`, `PLACEHOLDER`; absent requirements, empty sections, TODOs, and unresolved placeholders           |
| `AMBIGUITY`         | `AMBIGUOUS_REQUIREMENT`, `UNSTATED_ASSUMPTION`; requirements with multiple interpretations and implicit constraints |
| `SCOPE`             | `SCOPE_CREEP`, `OVER_ENGINEERING`, `DECOMPOSITION_GAP`; work beyond the goal and unjustified complexity             |
| `STRICT_CRITIC`     | `RISK`, `GAP`; correctness, safety, testability, rollout, and critical omissions                                    |
| `CREATIVE_EXPLORER` | `INNOVATION_OPPORTUNITY`, `ARCHITECTURAL_POTENTIAL`; useful extensions without presenting them as required scope    |
| `GENERAL_ANALYST`   | `STRENGTH`, `GAP`; balanced evidence-based assessment                                                               |

- `SpecificationRoleReview.role` must equal the requested role.
- The prompt requires `health_score` to remain within 0.0 through 1.0. Any `CRITICAL` strict-critic finding should cap that role's score at 0.4.
- Findings cite exact headings, excerpts, and one-based line locations through `MarkdownEvidence`; uncertain locations use null line fields rather than invented values. A role review assigns exactly its requested role to each finding's `source_roles`.
- Synthesis deduplicates only substantively equivalent findings. Consensus requires support from at least two distinct roles; tensions name at least two roles with materially different conclusions.
- The synthesis prompt requests `meta_score` as the arithmetic mean of supplied unique role scores, rounded to two decimal places. Duplicate role inputs should not count twice.
- The requested verdict thresholds are: `READY` for a score of at least 0.80 with no `CRITICAL` finding; `ALMOST_READY` for a score of at least 0.60 with no unresolved `CRITICAL` finding; `NEEDS_WORK` otherwise.
- Synthesis normally receives all six roles, but remains valid for two to six unique role results so callers can run a bounded partial council.
- Scores, arithmetic, deduplication, and verdict thresholds are model-assessed policies, not deterministic transport validation. Consumers must validate them before using the output as an automated gate.

### Performance Profile

- The analysis preserves reported cost values and units verbatim and never manufactures percentages, durations, allocation counts, or symbols.
- Hotspots are ordered by descending reported cost when the inputs are comparable; otherwise they retain evidence order and explain the ambiguity.
- Suggestions are language- and tool-aware only when optional context or the profile itself identifies them.
- Each quick win corresponds to a reported hotspot and favors measurable, low-risk validation before invasive optimization.

### Repository Health

- `check_results` accepts arbitrary plain-text check output; clearly separated checks should use headings or one check per line, but no proprietary format is required.
- The output contains one `RepositoryHealthCheck` per clearly identifiable input check and does not invent checks that were not supplied.
- `PASS` checks use `INFO` severity. `WARN` checks use `WARNING` unless the evidence explicitly identifies a critical risk. `FAIL` checks use `CRITICAL` only when the evidence shows a blocking, security, or data-integrity failure.
- The prompt requires `score` to remain within 0 through 100. A critical failure should cap the score at 49; any other failure should cap it at 69; an all-pass result should score below 80 only when the evidence identifies material uncertainty.
- A non-critical failed check uses `FAIL` with `WARNING`; `FAIL` with `CRITICAL` is reserved for the blocking, security, and data-integrity conditions above.
- Suggestions remain actionable and specific to the supplied repository context and check evidence.

### Required Test Assertions

- ADR: title is preserved, status is valid, and context, decision, and consequences are non-empty.
- Specification role: returned role matches input, score is within 0.0 through 1.0, findings use allowed categories, and evidence excerpts are non-empty.
- Specification synthesis: meta-score is within range, consensus identifies at least two source roles, and the verdict is a declared enum value. These checks sample model compliance; they do not make score arithmetic deterministic.
- Profile: summary is non-empty, reported cost text is preserved, and every quick win is non-empty.
- Repository health: repository is preserved, score is within 0 through 100, and every check has valid status/severity values.
- Every new provider test is named `extension_*_ollama` so `cargo xtask test-ollama` selects it and the explicit 21-function inventory remains accurate.
- Validation runs `cargo xtask generate`, `cargo xtask check`, `cargo test`, `cargo xtask conformance`, and `cargo xtask test-ollama` when Ollama is available.

## Data Flow

1. A caller collects specification text, architecture context, profiler output, or repository check results outside Bamlish.
2. The generated runnable validates the JSON input and selects the declared `Smart` provider policy.
3. The BAML prompt isolates the untrusted evidence and converts grounded findings into the typed output contract.
4. The generated Rust client, JSONL worker, or MCP transport serializes the result without domain-specific adapter code.
5. A later devkit migration may replace duplicate Go-generated BAML calls with these Bamlish runnables.

## Hexagonal Boundaries

- **Port**: The generated Bamlish function signatures accept already-collected text and typed role results.
- **Adapters**: Existing generated Rust client, runnable dispatcher, JSONL worker, and MCP server expose the same contracts.
- **External orchestration**: File reads, Git commands, profiler execution, concurrency, and provider-independent workflow policy remain caller responsibilities.

## Integration Points

- New functions use `client Smart`, preserving the existing OpenAI/Ollama fallback policy.
- `cargo xtask generate` adds generated clients, schemas, runnable definitions, and dispatch arms; `bamlish-mcp` discovers the expanded catalog dynamically at server construction.
- Every function includes an inline BAML test so `cargo xtask conformance` remains green.
- The hard-coded Ollama extension inventory is updated from 16 to 21 functions.
- The README function catalog and data-egress warning include the new domains.
- MCP server instructions disclose possible cloud-provider transmission and require redaction of sensitive inputs.
- `cargo xtask conformance` rewrites the tracked `artifacts/conformance/report.md`; the updated snapshot is included in this change even though the path now appears in `.gitignore`.
- Devkit migration is a later, separately designed cross-repository change.

## Out of Scope

- Porting devkit's provider router, REPL, chain, or automation commands.
- Adding `Read`, `Glob`, `Grep`, `Bash`, `Write`, or `Edit` execution to Bamlish.
- Collecting repository, profiler, or specification inputs inside `bamlish`.
- Porting Go-specific documentation, migration, scaffold, or test-generation prompts.
- Changing CLI or MCP configuration and transport limits.
- Modifying devkit in this design.

## Risk Summary

- [x] Breaking API changes: no; all generated types and functions are additive.
- [x] New external dependency: no.
- [x] Feature flag required: no.
- [x] Semver impact: additive minor-version functionality when published.
- [x] Cost impact: a full specification council uses six `Smart` role calls plus one synthesis call, but orchestration and budgets remain under caller control.
