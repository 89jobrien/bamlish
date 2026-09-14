// Doob integration - AI-powered analysis for todo/task management
// Path: ~/dev/doob
// Generated from doob.openapi.yaml (mcpipe --cli doob --gen-openapi)

// ============================================================================
// Response Classes
// ============================================================================

// TODO: Expose these Doob DTOs through typed function signatures or remove the disconnected schema.
class TodoItem {
  id string @description("Short ID or UUID")
  content string @description("Task description")
  status string @description("pending, in_progress, done, archived")
  priority string @description("P0, P1, P2, P3, or none")
  project string @description("Project name if assigned")
  tags string[] @description("Applied tags")
  due_date string? @description("Due date in YYYY-MM-DD or null")
  created_at string @description("ISO 8601 creation timestamp")
}

class NoteItem {
  id string @description("Short ID or UUID")
  content string @description("Note body text")
  project string @description("Project name if assigned")
  tags string[] @description("Applied tags")
  created_at string @description("ISO 8601 creation timestamp")
}

class SearchResult {
  kind string @description("todo or note")
  id string @description("Item ID")
  content string @description("Matched content")
  project string @description("Project if assigned")
  score float @description("Relevance score 0-1")
}

class DoobStats {
  total_todos int @description("Total todo count")
  pending int @description("Pending todo count")
  in_progress int @description("In-progress todo count")
  done int @description("Done todo count")
  overdue int @description("Overdue todo count")
  total_notes int @description("Total note count")
  projects string[] @description("Active project names")
  completion_rate float @description("Done / total ratio 0-1")
}

class HandoffItem {
  id string @description("Handoff item ID (e.g. mcpipe-14)")
  name string @description("Kebab-case slug")
  priority string @description("P0, P1, P2")
  status string @description("open, done, parked, blocked")
  title string @description("One-line title")
  description string? @description("Detailed description if present")
}

class DepsView {
  id string @description("Root todo ID")
  blocks string[] @description("IDs this todo blocks")
  blocked_by string[] @description("IDs that block this todo")
}

// ============================================================================
// Analysis functions use the shared resilient client pools.
// ============================================================================

// Summarize current todo state for a project
function SummarizeProjectTodos(
  project: string,
  todos_json: string
) -> string {
  client Smart
  prompt #"
    Summarize the current state of the "{{ project }}" project based on
    these todos (JSON):

    {{ todos_json }}

    Provide:
    1. One-sentence status overview
    2. Count by status (pending/in-progress/done)
    3. Top priority items needing attention
    4. Any overdue items

    Keep it concise — 3-5 lines max.
  "#
}

// Triage and prioritize open todos
function TriageOpenTodos(
  project: string,
  todos_json: string,
  context: string
) -> string {
  client Smart
  prompt #"
    Triage these open todos for project "{{ project }}":

    {{ todos_json }}

    Context about current work:
    {{ context }}

    For each todo, recommend:
    - Priority adjustment (if needed)
    - Suggested order of execution
    - Any blockers or dependencies you can infer

    Be direct. No filler.
  "#
}

// Analyze search results for relevance
function AnalyzeSearchResults(
  query: string,
  results_json: string
) -> string {
  client Fast
  prompt #"
    The user searched for: "{{ query }}"

    Results (JSON):
    {{ results_json }}

    Summarize:
    1. Most relevant results and why
    2. Any patterns across results
    3. Suggested follow-up actions

    Keep it to 3-5 lines.
  "#
}

// Interpret project stats and trends
function InterpretStats(
  project: string,
  stats_json: string
) -> string {
  client Fast
  prompt #"
    Interpret these doob stats for project "{{ project }}":

    {{ stats_json }}

    Provide:
    1. Health assessment (on track / falling behind / blocked)
    2. Completion velocity observation
    3. One actionable recommendation

    Two sentences max.
  "#
}

// Summarize handoff state for session start
function SummarizeHandoff(
  project: string,
  items_json: string
) -> string {
  client Smart
  prompt #"
    Summarize the handoff state for project "{{ project }}":

    {{ items_json }}

    Provide:
    1. Open items count and top priorities
    2. Any blocked items and their blockers
    3. Recommended first action for this session

    Three lines max.
  "#
}

// Generate a natural-language daily standup from doob data
function GenerateStandup(
  project: string,
  completed_json: string,
  open_json: string,
  stats_json: string
) -> string {
  client Smart
  prompt #"
    Generate a concise daily standup for "{{ project }}":

    Completed recently:
    {{ completed_json }}

    Still open:
    {{ open_json }}

    Stats:
    {{ stats_json }}

    Format as:
    **Done:** (1-2 bullets)
    **Today:** (1-2 bullets, highest priority open items)
    **Blockers:** (any, or "None")
  "#
}

// ============================================================================
// Tests
// ============================================================================

test summarize_project_todos {
  functions [SummarizeProjectTodos]
  args {
    project "bamlish"
    todos_json #"[{"id":"1","content":"Run CI","status":"pending","priority":"P1"}]"#
  }
}

test triage_open_todos {
  functions [TriageOpenTodos]
  args {
    project "bamlish"
    todos_json #"[{"id":"1","content":"Fix conformance","status":"pending","priority":"P1"}]"#
    context "The CI conformance gate is failing."
  }
}

test analyze_search_results {
  functions [AnalyzeSearchResults]
  args {
    query "conformance"
    results_json #"[{"kind":"todo","id":"1","content":"Fix conformance","score":0.95}]"#
  }
}

test interpret_stats {
  functions [InterpretStats]
  args {
    project "bamlish"
    stats_json #"{"total_todos":4,"pending":1,"in_progress":1,"done":2,"overdue":0}"#
  }
}

test summarize_handoff {
  functions [SummarizeHandoff]
  args {
    project "bamlish"
    items_json #"[{"id":"bamlish-1","priority":"P1","status":"open","title":"Fix CI"}]"#
  }
}

test generate_standup {
  functions [GenerateStandup]
  args {
    project "bamlish"
    completed_json #"[{"content":"Fixed Clippy warnings"}]"#
    open_json #"[{"content":"Fix conformance","priority":"P1"}]"#
    stats_json #"{"pending":1,"in_progress":0,"done":1,"overdue":0}"#
  }
}
