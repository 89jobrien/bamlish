// Consolidates production operations calls from personal-mcp and devkit.
enum OperationsSeverity {
  INFO @alias("info")
  WARN @alias("warning")
  ERROR @alias("error")
  CRITICAL @alias("critical")
  @@dynamic
}

enum OperationsCategory {
  AUTH @alias("authentication")
  NETWORK @alias("network")
  DATABASE @alias("database")
  STORAGE @alias("storage")
  CONFIG @alias("configuration")
  DEPLOY @alias("deployment")
  BUILD @alias("build")
  TEST @alias("test")
  DEPENDENCY @alias("dependency")
  UNKNOWN @alias("unknown")
  @@dynamic
}

enum LogPatternSeverity {
  CRITICAL @alias("critical")
  HIGH @alias("high")
  MEDIUM @alias("medium")
  LOW @alias("low")
  INFO @alias("info")
  @@dynamic
}

enum CIRootCauseCategory {
  DEPENDENCY @alias("dependency")
  CONFIGURATION @alias("configuration")
  CODE @alias("code")
  INFRASTRUCTURE @alias("infrastructure")
  FLAKY_TEST @alias("flaky test")
  RESOURCE_EXHAUSTION @alias("resource exhaustion")
  UNKNOWN @alias("unknown")
  @@dynamic
}

enum CIConfidence {
  HIGH @alias("High")
  MEDIUM @alias("Medium")
  LOW @alias("Low")
}

enum IncidentActionKind {
  MITIGATE @alias("mitigate")
  INVESTIGATE @alias("investigate")
  PREVENT @alias("prevent")
  DOCUMENT @alias("document")
  MONITOR @alias("monitor")
  @@dynamic
}

class ProductionLogEntity {
  kind string
  value string
  @@dynamic
  @@stream.done
}

class ProductionLogEvent {
  timestamp string?
  service string?
  level string?
  severity OperationsSeverity @stream.done @stream.not_null
  category OperationsCategory @stream.done @stream.not_null
  summary string @stream.with_state @stream.not_null
  root_cause string?
  is_actionable bool
  suggested_next_steps (string @stream.done)[]
  entities (ProductionLogEntity @stream.done)[]
  confidence float
  @@dynamic
}

class OperationsIncidentSummary {
  title string
  probable_cause string
  impacted_components string[]
  mitigation_plan string[]
  @@dynamic
}

class OperationsLogPattern {
  pattern string
  count int
  severity LogPatternSeverity @stream.done @stream.not_null
  first_seen string
  last_seen string
  suggestion string
  @@dynamic
}

class LogPatternAnalysis {
  summary string @stream.with_state
  patterns (OperationsLogPattern @stream.done)[]
  @@dynamic
}

class CIFailingJob {
  name string
  log string
}

class CIReproductionSteps {
  steps string[]
  context string
  environment string
  tools string[]
}

class CIRootCause {
  category CIRootCauseCategory @stream.done @stream.not_null
  description string
  @@dynamic
}

class CISuggestedFix {
  kind string
  description string
}

class CITriageReport {
  failing_job CIFailingJob
  root_cause CIRootCause
  suggested_fix CISuggestedFix
  reproduction_steps CIReproductionSteps
  confidence CIConfidence @stream.done @stream.not_null
  @@dynamic
}

class IncidentAction {
  kind IncidentActionKind @stream.done @stream.not_null
  action string
  owner string
  due string
  @@dynamic
}

class IncidentReport {
  timeline string[]
  root_cause string
  impact string
  mitigations_applied string[]
  follow_up_actions (IncidentAction @stream.done)[]
  @@dynamic
}

function AnalyzeProductionLog(log_text: string) -> ProductionLogEvent {
  client Fast
  prompt #"
    You are a production SRE. Parse and diagnose this raw log text. Infer missing
    severity and category conservatively, state uncertainty, and recommend concrete
    debugging actions.

    Raw log:
    ---
    {{ log_text }}
    ---

    {{ ctx.output_format }}
  "#
}

function SummarizeIncident(log_lines: string[]) -> OperationsIncidentSummary {
  client Smart
  prompt #"
    Summarize this incident from the ordered log lines. Distinguish probable cause,
    impacted components, and concrete mitigation steps.

    Log lines:
    {{ log_lines }}

    {{ ctx.output_format }}
  "#
}

function AnalyzeLogPatterns(logs: string) -> LogPatternAnalysis {
  client Smart
  prompt #"
    Group recurring log signatures, estimate occurrence counts, order patterns by
    severity then frequency, and provide one actionable suggestion per pattern.

    Logs:
    ```
    {{ logs }}
    ```

    {{ ctx.output_format }}
  "#
}

function TriageCIFailure(log: string, repo_context: string) -> CITriageReport {
  client Smart
  prompt #"
    Analyze this CI failure. Identify the failing job, classify and explain the root
    cause, suggest a concrete fix, and provide locally reproducible steps.

    {% if repo_context %}Repository context:
    {{ repo_context }}
    {% endif %}

    CI log:
    ```
    {{ log }}
    ```

    {{ ctx.output_format }}
  "#
}

function DraftIncidentReport(description: string, logs: string) -> IncidentReport {
  client Smart
  prompt #"
    Produce a structured incident report with a chronological timeline, specific root
    cause and impact, mitigations already applied, and owned follow-up actions.

    Incident description:
    {{ description }}

    {% if logs %}Supporting logs:
    ```
    {{ logs }}
    ```
    {% endif %}

    {{ ctx.output_format }}
  "#
}

test extension_analyze_production_log_ollama {
  functions [AnalyzeProductionLog]
  args {
    log_text "2026-09-13T06:00:00Z ERROR api pod CrashLoopBackOff in namespace payments"
  }
  @@assert( {{ this.summary|length > 0 }} )
}

test extension_summarize_incident_ollama {
  functions [SummarizeIncident]
  args {
    log_lines [
      "06:00 API latency exceeded 5 seconds"
      "06:03 Database pool exhausted"
      "06:10 Pool size increased and latency recovered"
    ]
  }
  @@assert( {{ this.title|length > 0 }} )
}

test extension_analyze_log_patterns_ollama {
  functions [AnalyzeLogPatterns]
  args {
    logs "ERROR timeout connecting to db\nERROR timeout connecting to db\nWARN retry succeeded"
  }
  @@assert( {{ this.patterns|length > 0 }} )
}

test extension_triage_ci_failure_ollama {
  functions [TriageCIFailure]
  args {
    log "error[E0425]: cannot find value `client` in this scope at src/main.rs:42"
    repo_context "Rust 2024 workspace; failure occurred during cargo test."
  }
  @@assert( {{ this.failing_job.name|length > 0 }} )
}

test extension_draft_incident_report_ollama {
  functions [DraftIncidentReport]
  args {
    description "Checkout requests failed for ten minutes after a database pool change."
    logs "06:00 pool exhausted\n06:10 configuration rolled back\n06:11 recovery confirmed"
  }
  @@assert( {{ this.root_cause|length > 0 }} )
}
