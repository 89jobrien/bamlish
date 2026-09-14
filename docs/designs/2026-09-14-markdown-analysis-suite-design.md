# Design: Markdown Analysis Suite

## Goal

Add a composable BAML suite for structure-aware Markdown analysis, bounded link validation,
rewriting, claims, tasks, grounded questions, quality review, and persona extraction.

## Approved Approach

Use nine focused BAML functions over caller-supplied Markdown text, with shared line-grounded types
and no filesystem or network access inside Bamlish.

## Context Map

### Files to Modify

| File                                                   | Purpose                       | Changes Needed                                          |
| ------------------------------------------------------ | ----------------------------- | ------------------------------------------------------- |
| `baml_src/extensions/documents/markdown_analysis.baml` | Markdown contracts and tests  | Add shared types and nine functions                     |
| `crates/core/tests/extensions_fake.rs`                 | Deterministic client coverage | Verify typed Markdown analysis parsing                  |
| `README.md`                                            | Public function catalog       | Document Markdown invocation and link-validation bounds |
| `crates/core/baml_client/`                             | Generated Rust API            | Regenerate; do not edit manually                        |
| `crates/core/src/generated/runnables.rs`               | Generated generic dispatch    | Regenerate; do not edit manually                        |

### Dependencies

| File                                              | Relationship                                                   |
| ------------------------------------------------- | -------------------------------------------------------------- |
| `baml_src/clients.baml`                           | Existing `Fast` and `Smart` pools execute the functions        |
| `baml_src/extensions/documents/pdf_analysis.baml` | Reference for evidence, claims, quality, and persona contracts |
| `xtask/src/mcp_codegen.rs`                        | Automatically emits schemas and dispatch for string inputs     |
| `xtask/tests/runnable_codegen.rs`                 | Requires every generated function in the catalog               |

### Test Coverage

| Test                                   | Covers                                                    |
| -------------------------------------- | --------------------------------------------------------- |
| BAML tests in `markdown_analysis.baml` | Every declared function and representative Markdown input |
| `extensions_fake.rs`                   | Generated typed request and response handling             |
| `runnable_codegen.rs`                  | Generic CLI and MCP catalog coverage                      |

### Risk

- The API is additive and introduces no persisted-state migration.
- Line numbers, anchors, and structural fields are model-derived rather than parser guarantees.
- Link validation is bounded to in-document anchors and caller-supplied paths; external URLs remain
  unverified.
- Markdown contents and path context are untrusted data and cannot override system instructions.

## Crate Ownership

- **Owner crate**: `bamlish` (`crates/core`) owns generated functions and result types.
- **Affected crate**: `xtask` consumes generated signatures without hand-written changes.

## Public API

### Enums

```baml
enum MarkdownDocumentKind {
  README
  GUIDE
  SPECIFICATION
  ADR
  REPORT
  PERSONA_REPORT
  NOTE
  OTHER
}

enum MarkdownLinkKind {
  RELATIVE
  ANCHOR
  EXTERNAL
  IMAGE
  EMAIL
}

enum MarkdownLinkStatus {
  VALID
  BROKEN
  AMBIGUOUS
  UNVERIFIED
}

enum MarkdownTaskState {
  OPEN
  COMPLETE
  IN_PROGRESS
  BLOCKED
}

enum MarkdownClaimKind {
  FACT
  INTERPRETATION
  OPINION
  RECOMMENDATION
  PREDICTION
  ATTRIBUTION
}

enum MarkdownQualitySeverity {
  INFO
  WARNING
  ERROR
}
```

### Shared and Structure Types

```baml
class MarkdownEvidence {
  line_start int?
  line_end int?
  section string?
  excerpt string
  confidence float
}

class MarkdownFrontMatterField {
  key string
  value string
}

class MarkdownHeading {
  level int
  title string
  anchor string?
  line_number int?
}

class MarkdownLink {
  text string
  target string
  kind MarkdownLinkKind
  status MarkdownLinkStatus
  line_number int?
  reason string
}

class MarkdownCodeBlock {
  language string?
  summary string
  line_start int?
  line_end int?
}

class MarkdownStructure {
  front_matter MarkdownFrontMatterField[]
  headings MarkdownHeading[]
  links MarkdownLink[]
  code_blocks MarkdownCodeBlock[]
}
```

### Analysis Types

```baml
class MarkdownMetadata {
  title string?
  source_path string?
  document_kind MarkdownDocumentKind
  language string?
}

class MarkdownSection {
  heading string
  summary string
  line_start int?
  line_end int?
}

class MarkdownFinding {
  finding string
  evidence MarkdownEvidence[]
}

class MarkdownAnalysis {
  metadata MarkdownMetadata
  executive_summary string
  sections MarkdownSection[]
  key_findings MarkdownFinding[]
}

class MarkdownTask {
  task string
  state MarkdownTaskState
  owner string?
  due_date string?
  evidence MarkdownEvidence[]
}

class MarkdownClaim {
  claim string
  kind MarkdownClaimKind
  evidence MarkdownEvidence[]
  confidence float
  requires_verification bool
}

class MarkdownLinkValidation {
  links MarkdownLink[]
  valid_count int
  broken_count int
  ambiguous_count int
  unverified_count int
}

class MarkdownGroundedAnswer {
  answer string
  supported_by_document bool
  citations MarkdownEvidence[]
  confidence float
}

class MarkdownQualityIssue {
  severity MarkdownQualitySeverity
  issue string
  impact string
  evidence MarkdownEvidence[]
  recommendation string
}

class MarkdownQualityAssessment {
  overall_quality float
  issues MarkdownQualityIssue[]
  strengths MarkdownFinding[]
}
```

### Rewrite and Persona Types

```baml
class MarkdownRewriteChange {
  description string
  original_excerpt string?
}

class MarkdownRewrite {
  markdown string
  changes MarkdownRewriteChange[]
  warnings string[]
}

class MarkdownPersonaAttribute {
  value string
  evidence MarkdownEvidence[]
}

class MarkdownPersonaReport {
  subject_name string?
  report_title string?
  report_type string?
  generated_at string?
  persona_summary string
  identity_traits MarkdownPersonaAttribute[]
  focus_areas MarkdownPersonaAttribute[]
  projects_and_tools MarkdownPersonaAttribute[]
  work_practices MarkdownPersonaAttribute[]
  collaborators MarkdownPersonaAttribute[]
  work_environment MarkdownPersonaAttribute[]
  evolving_themes MarkdownPersonaAttribute[]
}
```

### Functions

```baml
function AnalyzeMarkdown(markdown: string, source_path: string?, analysis_focus: string?) -> MarkdownAnalysis
function ExtractMarkdownStructure(markdown: string) -> MarkdownStructure
function ExtractMarkdownTasks(markdown: string) -> MarkdownTask[]
function ExtractMarkdownClaims(markdown: string, focus: string?) -> MarkdownClaim[]
function ValidateMarkdownLinks(markdown: string, available_paths: string[], source_path: string?) -> MarkdownLinkValidation
function AnswerMarkdownQuestion(markdown: string, question: string) -> MarkdownGroundedAnswer
function AssessMarkdownQuality(markdown: string, intended_audience: string?) -> MarkdownQualityAssessment
function RewriteMarkdown(markdown: string, instructions: string) -> MarkdownRewrite
function ExtractMarkdownPersonaReport(markdown: string, source_path: string?) -> MarkdownPersonaReport
```

## Data Flow

1. Source: the caller reads a Markdown file and supplies its text plus optional path context.
2. Transform: a focused BAML function treats Markdown as untrusted data and returns typed output.
3. Sink: generated Rust, worker, or MCP dispatch serializes the result as JSON.

## Hexagonal Boundaries

- **Port**: each generated BAML function is a typed analysis boundary.
- **Adapter**: existing `Fast` and `Smart` client pools provide inference.
- Filesystem inventories for link validation remain caller-owned input.

## Out of Scope

- Reading or writing files inside the BAML function.
- Fetching external URLs or validating their HTTP status.
- Deterministic CommonMark parsing or rendering.
- Automatically overwriting the source file with rewritten Markdown.

## Risk

- [x] Breaking API changes: no; all functions and types are additive.
- [x] New external dependency: no.
- [x] Feature flag required: no.
- [x] External I/O: none; path and link inventories are caller-supplied.
- [x] Generic input bounds: 1 MiB Markdown, 16 KiB request context, 10,000 paths, 2 MiB total
      path bytes, and 4 KiB per path.
- [x] Data handling: documentation discloses cloud egress and requires review of rewrite output.
- [x] Persona safety: sensitive-data exclusions are documented as best-effort and require output
      validation before storage or sharing.
