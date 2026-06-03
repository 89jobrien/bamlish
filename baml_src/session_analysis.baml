// ============================================================================
// SESSION LOG ANALYSIS
// ============================================================================
// Analyze development session logs to extract insights and patterns
//
// This schema enables AI-powered analysis of DevLoop sessions to understand:
// - What activities occurred during the session
// - Blockers and issues encountered
// - Productivity patterns
// - Code quality observations
// - Recommended next steps

class SessionActivity {
  activity_type "coding" | "debugging" | "testing" | "refactoring" | "documentation" | "reviewing" @description("Primary type of activity")
  duration_minutes int @description("Estimated time spent on this activity")
  description string @description("Brief description of what was done")
}

class SessionBlocker {
  blocker_type "build_error" | "test_failure" | "dependency_issue" | "design_decision" | "other" @description("Category of blocker")
  description string @description("What blocked progress")
  resolution_status "resolved" | "unresolved" | "workaround" @description("Current state of the blocker")
  time_lost_minutes int? @description("Estimated time lost to this blocker")
}

class SessionInsight {
  session_id string @description("Unique identifier for the session")
  start_time string @description("ISO 8601 timestamp of session start")
  duration_minutes int @description("Total session duration")
  branch_name string? @description("Git branch worked on")
  activities SessionActivity[] @description("List of activities during session")
  blockers SessionBlocker[] @description("Issues encountered during session")
  commits_made int @description("Number of commits created")
  files_modified string[] @description("Key files worked on")
  productivity_score float @description("Score from 0.0 to 1.0 based on output vs blockers")
  key_accomplishments string[] @description("3-5 main accomplishments from the session")
  code_quality_observations string? @description("Notes on code quality if observable from logs")
  recommended_next_steps string[] @description("Suggested next actions based on session context")
}

function AnalyzeSession(
  session_logs: string,
  git_diff_summary: string,
  commit_messages: string,
  session_duration_minutes: int
) -> SessionInsight {
  client CustomGPT5Mini
  prompt #"
    You are analyzing a development session to extract productivity insights.

    SESSION DURATION: {{ session_duration_minutes }} minutes

    SESSION LOGS (chronological):
    {{ session_logs }}

    GIT DIFF SUMMARY (files changed):
    {{ git_diff_summary }}

    COMMIT MESSAGES:
    {{ commit_messages }}

    Your analysis should:
    1. Break down the session into primary activities (coding, debugging, testing, refactoring, documentation, reviewing)
    2. Identify any blockers or issues that slowed progress (build errors, test failures, dependency issues, design decisions)
    3. Calculate a productivity score (0.0-1.0) where high output + few blockers = high score
    4. List 3-5 key accomplishments (what actually got done)
    5. Note any code quality observations (if visible from logs/diffs/commit messages)
    6. Suggest logical next steps based on what was accomplished

    Be specific and actionable. Focus on patterns and insights, not just describing what's there.
    Consider the context: what was the developer trying to achieve and did they succeed?

    {{ ctx.output_format }}
  "#
}

test analyze_productive_session {
  functions [AnalyzeSession]
  args {
    session_logs #"
      2026-03-10 14:00:00 [session-start] Starting session on feature/auth
      2026-03-10 14:05:00 [claude] Implementing OAuth flow
      2026-03-10 14:20:00 [git] Committed: Add OAuth client configuration
      2026-03-10 14:35:00 [test] Running integration tests
      2026-03-10 14:37:00 [test] All tests passed
      2026-03-10 14:45:00 [git] Committed: Add OAuth redirect handler
      2026-03-10 15:00:00 [session-end] Session completed
    "#
    git_diff_summary "Modified: src/auth/oauth.rs, src/config.rs, tests/auth_test.rs"
    commit_messages #"
      Add OAuth client configuration
      Add OAuth redirect handler
    "#
    session_duration_minutes 60
  }
}

test analyze_blocked_session {
  functions [AnalyzeSession]
  args {
    session_logs #"
      2026-03-10 10:00:00 [session-start] Starting session on feature/database
      2026-03-10 10:10:00 [build] cargo build failed: dependency version conflict
      2026-03-10 10:25:00 [research] Investigating diesel vs sqlx
      2026-03-10 10:45:00 [build] Still failing after Cargo.toml updates
      2026-03-10 11:00:00 [stackoverflow] Reading about diesel migration issues
      2026-03-10 11:30:00 [build] Finally resolved, switching to sqlx
      2026-03-10 11:45:00 [git] Committed: Switch from diesel to sqlx
      2026-03-10 12:00:00 [session-end] Session completed
    "#
    git_diff_summary "Modified: Cargo.toml, Removed: src/db/diesel_conn.rs, Added: src/db/sqlx_conn.rs"
    commit_messages "Switch from diesel to sqlx"
    session_duration_minutes 120
  }
}

test analyze_refactoring_session {
  functions [AnalyzeSession]
  args {
    session_logs #"
      2026-03-10 09:00:00 [session-start] Starting refactoring session
      2026-03-10 09:15:00 [claude] Reviewing hexagonal architecture plan
      2026-03-10 09:45:00 [code] Extracting domain services from adapters
      2026-03-10 10:30:00 [test] Writing tests for domain services
      2026-03-10 11:00:00 [test] All tests passing
      2026-03-10 11:15:00 [git] Committed: Extract BranchAnalysisService
      2026-03-10 11:45:00 [git] Committed: Add domain service tests
      2026-03-10 12:00:00 [session-end] Session completed
    "#
    git_diff_summary "Added: components/src/domain/services/branch_analysis_service.rs, Added: tests/domain_service_test.rs, Modified: 5 files"
    commit_messages #"
      Extract BranchAnalysisService
      Add domain service tests
    "#
    session_duration_minutes 180
  }
}

// ============================================================================
// ERROR PATTERN DETECTION
// ============================================================================
// Identify recurring errors across sessions to find systemic issues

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

function AnalyzeErrorPatterns(
  error_logs: string,
  time_range_days: int
) -> ErrorAnalysis {
  client CustomSonnet4
  prompt #"
    You are analyzing error patterns across {{ time_range_days }} days of development sessions.

    ERROR LOGS:
    {{ error_logs }}

    Your analysis should:
    1. Group similar errors into patterns (e.g., all "unused import" errors are one pattern)
    2. Identify chronic issues (errors that recur frequently across multiple sessions)
    3. Determine typical resolution strategies if patterns emerge
    4. Recommend systemic fixes to prevent recurrence (e.g., add pre-commit hooks, update CI)

    Focus on actionable insights that address root causes, not just symptoms.
    Distinguish between one-off errors and recurring patterns.

    {{ ctx.output_format }}
  "#
}

test analyze_build_errors {
  functions [AnalyzeErrorPatterns]
  args {
    error_logs #"
      [2026-03-08 14:23] Session abc: cargo build failed - unused import in main.rs
      [2026-03-09 10:15] Session def: cargo build failed - unused import in lib.rs
      [2026-03-09 15:30] Session ghi: cargo build failed - unused variable in test.rs
      [2026-03-10 11:45] Session jkl: cargo build failed - unused import in api.rs
      [2026-03-10 14:20] Session mno: cargo build failed - unused import in models.rs
    "#
    time_range_days 3
  }
}

test analyze_test_failures {
  functions [AnalyzeErrorPatterns]
  args {
    error_logs #"
      [2026-03-08] Session s1: test test_auth failed - assertion failed
      [2026-03-08] Session s2: test test_auth failed - assertion failed
      [2026-03-09] Session s3: test test_database failed - connection timeout
      [2026-03-09] Session s4: test test_auth failed - assertion failed
      [2026-03-10] Session s5: test test_auth failed - assertion failed
    "#
    time_range_days 3
  }
}

test analyze_dependency_conflicts {
  functions [AnalyzeErrorPatterns]
  args {
    error_logs #"
      [2026-03-07] Session x1: cargo build - tokio version conflict (1.32 vs 1.35)
      [2026-03-08] Session x2: cargo build - tokio version conflict (1.32 vs 1.35)
      [2026-03-09] Session x3: cargo update failed - resolver error
      [2026-03-10] Session x4: cargo build - tokio version conflict (1.32 vs 1.35)
    "#
    time_range_days 4
  }
}

// ============================================================================
// LOG PARSING UTILITIES
// ============================================================================
// Basic utilities for parsing DevLoop log entries into structured format

class ParsedLogEntry {
  timestamp string @description("ISO 8601 timestamp")
  log_level "DEBUG" | "INFO" | "WARN" | "ERROR" @description("Log severity level")
  source string @description("Component that generated the log (module, service, function)")
  message string @description("Main log message")
  metadata LogMetadata? @description("Additional structured data if present")
}

class LogMetadata {
  session_id string? @description("Session identifier if present")
  branch_name string? @description("Git branch if mentioned")
  file_path string? @description("File path if mentioned")
  line_number int? @description("Line number if present")
  error_code string? @description("Error code or status code")
  duration_ms int? @description("Duration in milliseconds if present")
}

function ParseLogEntry(raw_log_line: string) -> ParsedLogEntry {
  client CustomGPT5Mini
  prompt #"
    Parse this raw log line into structured components.

    Raw Log:
    {{ raw_log_line }}

    Extract:
    - Timestamp (convert to ISO 8601 format: YYYY-MM-DDTHH:MM:SSZ)
    - Log level (DEBUG, INFO, WARN, or ERROR)
    - Source component (service name, module, or function that logged this)
    - Main message (the actual log content)
    - Any metadata present (session IDs, file paths, error codes, durations, etc.)

    Be precise with timestamp parsing. If timezone is missing, assume UTC.

    {{ ctx.output_format }}
  "#
}

test parse_error_log {
  functions [ParseLogEntry]
  args {
    raw_log_line "2026-03-10 14:23:45 ERROR [cli::analyze] Failed to connect to GKG server (session_id=abc-123, timeout=30s)"
  }
}

test parse_info_log {
  functions [ParseLogEntry]
  args {
    raw_log_line "[2026-03-10T14:23:45Z] INFO cli::main - Starting DevLoop CLI v0.2.0"
  }
}

test parse_build_error_log {
  functions [ParseLogEntry]
  args {
    raw_log_line "2026-03-10 10:15:30 ERROR [cargo] build failed in src/main.rs:42 - unused import (error[E0412])"
  }
}

test parse_session_start_log {
  functions [ParseLogEntry]
  args {
    raw_log_line "[2026-03-10 09:00:00] INFO [session] Starting development session (branch=feature/hexagonal, session_id=s-2026-03-10-09:00)"
  }
}

// ============================================================================
// PRODUCTIVITY SUMMARY
// ============================================================================
// Generate daily/weekly productivity summaries across multiple sessions

class ProductivityMetrics {
  time_period string @description("e.g., 'March 10, 2026' or 'Week of March 4-10, 2026'")
  total_sessions int @description("Number of development sessions")
  total_time_minutes int @description("Total time spent in sessions")
  average_productivity_score float @description("Average productivity score across sessions")
  total_commits int @description("Total commits made")
  primary_activities string[] @description("Most common activities")
  common_blockers string[] @description("Most frequent types of blockers")
  key_achievements string[] @description("Major accomplishments during this period")
  areas_for_improvement string[] @description("Patterns suggesting needed improvements")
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
    3. Primary activities (what the developer spent most time on)
    4. Common blockers (recurring issues)
    5. Key achievements (what was accomplished)
    6. Areas for improvement (patterns suggesting optimization opportunities)

    Be encouraging but honest. Focus on trends and patterns, not just totals.

    {{ ctx.output_format }}
  "#
}

test summarize_daily_productivity {
  functions [SummarizeProductivity]
  args {
    session_summaries #"
      Session 1 (09:00-11:00, 120min): Refactoring, productivity=0.85, commits=2, blockers=none
      Session 2 (14:00-16:30, 150min): Feature development, productivity=0.72, commits=3, blockers=build_error(resolved)
      Session 3 (19:00-20:00, 60min): Bug fixing, productivity=0.90, commits=1, blockers=none
    "#
    time_period "March 10, 2026"
  }
}

test summarize_weekly_productivity {
  functions [SummarizeProductivity]
  args {
    session_summaries #"
      Mon: 3 sessions, 6 hours, 7 commits, avg_productivity=0.78, blockers=dependency_issues
      Tue: 2 sessions, 4 hours, 4 commits, avg_productivity=0.82, blockers=none
      Wed: 4 sessions, 7 hours, 9 commits, avg_productivity=0.75, blockers=test_failures
      Thu: 3 sessions, 5 hours, 6 commits, avg_productivity=0.88, blockers=none
      Fri: 2 sessions, 3 hours, 3 commits, avg_productivity=0.70, blockers=design_decisions
    "#
    time_period "Week of March 4-8, 2026"
  }
}
