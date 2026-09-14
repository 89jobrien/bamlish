# Design: PDF Analysis Suite

## Goal

Add a composable BAML suite that analyzes general PDF documents and extracts typed
Pieces-style persona reports with page-grounded evidence.

## Approved Approach

Use six focused native-`pdf` functions so callers can request only the analysis they need,
while sharing evidence and document types across general and persona-specific results.

## Context Map

### Files to Modify

| File                                              | Purpose                                 | Changes Needed                                                     |
| ------------------------------------------------- | --------------------------------------- | ------------------------------------------------------------------ |
| `baml_src/extensions/documents/pdf_analysis.baml` | PDF schemas, prompts, and BAML tests    | Add the six-function suite and shared result types                 |
| `xtask/src/mcp_codegen.rs`                        | Generated runnable schemas and dispatch | Accept base64 PDF objects and reject URL-backed generic invocation |
| `crates/core/tests/extensions_fake.rs`            | Deterministic generated-client coverage | Verify PDF serialization and typed result parsing                  |
| `README.md`                                       | Public function catalog and Rust usage  | Document the PDF domain and base64 invocation                      |
| `.gitignore`                                      | Local fixture privacy                   | Ignore the supplied persona report fixture                         |
| `crates/core/baml_client/`                        | Generated Rust client                   | Regenerate from BAML source; do not edit manually                  |
| `crates/core/src/generated/runnables.rs`          | Generated CLI/MCP runnable catalog      | Regenerate from generated client; do not edit manually             |

### Dependencies

| File                              | Relationship                                                             |
| --------------------------------- | ------------------------------------------------------------------------ |
| `baml_src/clients.baml`           | Existing `Fast` and `Smart` pools route to OpenAI before local fallbacks |
| `baml_src/generators.baml`        | Pins generated Rust output to BAML `0.221.0`                             |
| `crates/core/src/lib.rs`          | Re-exports generated PDF result types and `Pdf`                          |
| `crates/mcp/src/main.rs`          | Exposes every generated runnable through MCP                             |
| `xtask/tests/runnable_codegen.rs` | Requires every generated function in the runnable catalog                |

### Test Coverage

| Test                                   | Covers                                                      |
| -------------------------------------- | ----------------------------------------------------------- |
| BAML tests in `pdf_analysis.baml`      | Every function declaration and native base64 PDF arguments  |
| `mcp_codegen.rs` unit tests            | JSON Schema emitted for `Pdf` inputs                        |
| `extensions_fake.rs` integration test  | Native PDF request serialization and typed response parsing |
| `runnable_codegen.rs` integration test | Generated catalog coverage for all six functions            |

### Reference Patterns

| File                                                           | Pattern to Follow                                              |
| -------------------------------------------------------------- | -------------------------------------------------------------- |
| `baml_src/extensions/conversations/retrieval.baml`             | Evidence-grounded answers and citations                        |
| `baml_src/extensions/conversations/conversation_analysis.baml` | Typed analysis results, prompts, and colocated BAML tests      |
| `xtask/src/mcp_codegen.rs`                                     | Generated input ownership and recursive JSON Schema generation |

### Risk

- Public API is additive: six functions and their generated result types are newly exported.
- Generic CLI, worker, and MCP invocation rejects PDF URLs to prevent SSRF; direct Rust callers must validate URLs.
- Generic invocation validates the PDF base64 signature, MIME type, and a 64 MiB encoded limit.
- Prompts treat document contents as untrusted data rather than executable instructions.
- Ollama fallback clients may reject PDF media, so successful calls require a PDF-capable provider.
- PDF page numbers are model-derived and remain confidence-scored evidence, not parser guarantees.
- No dependency or persisted serialization migration is required.

## Crate Ownership

- **Owner crate**: `bamlish` (`crates/core`) owns the generated callable API and result types.
- **Affected crates**: `xtask` generates media-aware runnable schemas; `bamlish-mcp` consumes the
  generated catalog without hand-written changes.

## Public API

### Shared Types

```baml
enum PdfDocumentKind {
  ARTICLE
  REPORT
  RESEARCH_PAPER
  PERSONA_REPORT
  CONTRACT
  MANUAL
  FORM
  INVOICE
  RESUME
  OTHER
}

enum PdfClaimKind {
  FACT
  INTERPRETATION
  OPINION
  RECOMMENDATION
  PREDICTION
  ATTRIBUTION
}

enum PdfActionKind {
  TASK
  RECOMMENDATION
  DECISION
  FOLLOW_UP
}

enum PdfQualitySeverity {
  INFO
  WARNING
  ERROR
}

class PdfEvidence {
  page_number int?
  section string?
  excerpt string
  confidence float
}

class PdfMetadata {
  title string?
  author string?
  subject string?
  document_date string?
  page_count int?
  document_kind PdfDocumentKind
  language string?
}

class PdfSection {
  heading string
  summary string
  page_start int?
  page_end int?
}

class PdfFinding {
  finding string
  evidence PdfEvidence[]
}
```

### General Results

```baml
class PdfAnalysis {
  metadata PdfMetadata
  executive_summary string
  sections PdfSection[]
  key_findings PdfFinding[]
}

class PdfClaim {
  claim string
  kind PdfClaimKind
  evidence PdfEvidence[]
  confidence float
  requires_verification bool
}

class PdfActionItem {
  action string
  kind PdfActionKind
  owner string?
  due_date string?
  evidence PdfEvidence[]
  confidence float
}

class PdfGroundedAnswer {
  answer string
  supported_by_document bool
  citations PdfEvidence[]
  confidence float
}

class PdfQualityIssue {
  severity PdfQualitySeverity
  page_number int?
  issue string
  impact string
}

class PdfQualityAssessment {
  machine_readable bool
  overall_quality float
  issues PdfQualityIssue[]
  recommendations string[]
}
```

### Persona Result

```baml
class PersonaAttribute {
  value string
  evidence PdfEvidence[]
}

class PdfPersonaReport {
  subject_name string?
  report_title string?
  report_type string?
  generated_at string?
  persona_summary string
  identity_traits PersonaAttribute[]
  focus_areas PersonaAttribute[]
  projects_and_tools PersonaAttribute[]
  work_practices PersonaAttribute[]
  collaborators PersonaAttribute[]
  work_environment PersonaAttribute[]
  evolving_themes PersonaAttribute[]
}
```

### Functions

```baml
function AnalyzePdf(document: pdf, analysis_focus: string?) -> PdfAnalysis
function ExtractPdfClaims(document: pdf, focus: string?) -> PdfClaim[]
function ExtractPdfActionItems(document: pdf) -> PdfActionItem[]
function AnswerPdfQuestion(document: pdf, question: string) -> PdfGroundedAnswer
function AssessPdfQuality(document: pdf) -> PdfQualityAssessment
function ExtractPersonaReport(document: pdf) -> PdfPersonaReport
```

The generated Rust API accepts `Pdf` values created through
`bamlish::baml_client::new_pdf_from_base64` or `new_pdf_from_url`. Generic JSON invocation accepts
base64 only. Direct Rust URL construction is only safe for caller-validated locations.

## Data Flow

1. Source: a generic caller supplies base64, or a direct Rust caller supplies native BAML `pdf`.
2. Transform: an OpenAI-first client pool sends the document to a PDF-capable provider in a user-role message and
   returns one typed analysis result.
3. Sink: generated Rust, CLI worker, or MCP dispatch serializes the typed result as JSON.

## Hexagonal Boundaries

- **Port**: each generated BAML function is the typed analysis boundary exposed by `bamlish`.
- **Adapter**: the existing `Fast` and `Smart` pools select the configured inference providers.
- No new filesystem or PDF parsing adapter is introduced; local files are encoded by callers.

## Out of Scope

- Deterministic PDF text extraction, OCR, page rendering, or local file reads in `bamlish`.
- Multi-document comparison, PDF mutation, annotation, splitting, or merging.
- Local Ollama execution for PDF inputs.
- Verifying external claims against web or database sources.

## Risk

- [x] Breaking API changes: no; all generated functions and types are additive.
- [x] New external dependency: no.
- [x] Feature flag required: no.
- [x] Security constraint: generic invocation rejects URLs; direct Rust URLs require validation.
