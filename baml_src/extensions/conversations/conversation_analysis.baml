// ============================================================================
// Claude Conversation Transcript Analysis
// ============================================================================
//
// BAML schema for parsing and analyzing Claude Code conversation transcripts
// stored in JSONL format at ~/.claude/projects/<project>/<session-id>.jsonl
//
// Message types: user, assistant, system, progress, queue-operation, file-history-snapshot

// ============================================================================
// Core Message Types
// ============================================================================

/// Usage statistics for API calls
class TokenUsage {
  input_tokens int @description("Tokens in the request")
  output_tokens int @description("Tokens in the response")
  cache_creation_input_tokens int? @description("Tokens used to create cache")
  cache_read_input_tokens int? @description("Tokens read from cache")
}

/// Tool invocation in assistant message
class ToolUse {
  tool_name string @description("Name of the tool used (Bash, Read, Write, Edit, etc.)")
  tool_id string @description("Unique ID for this tool invocation")
  description string? @description("User-facing description of what the tool does")
  input_summary string @description("Brief summary of the tool input/parameters")
}

/// Assistant message content block
class AssistantContentBlock {
  block_type "text" | "thinking" | "tool_use" @description("Type of content block")
  text_content string? @description("Text content if block_type is text")
  thinking_content string? @description("Thinking content if block_type is thinking")
  tool_use ToolUse? @description("Tool use details if block_type is tool_use")
}

/// User message in conversation
// TODO: Connect the raw message DTO graph to an analysis function or remove the unused types.
class UserMessage {
  uuid string @description("Unique message identifier")
  timestamp string @description("ISO 8601 timestamp")
  content string @description("User's message content")
  is_meta bool @description("Whether this is a meta message (system-generated)")
  parent_uuid string? @description("Parent message UUID if this is a response")
}

/// Assistant message in conversation
class AssistantMessage {
  uuid string @description("Unique message identifier")
  timestamp string @description("ISO 8601 timestamp")
  model string @description("Model used (e.g., claude-sonnet-4-5-20250929)")
  content_blocks AssistantContentBlock[] @description("Content blocks in the message")
  usage TokenUsage? @description("Token usage for this message")
  stop_reason string? @description("Why generation stopped (end_turn, max_tokens, etc.)")
  parent_uuid string? @description("Parent message UUID if this is a response")
}

/// System message (command output, logs, etc.)
class SystemMessage {
  uuid string @description("Unique message identifier")
  timestamp string @description("ISO 8601 timestamp")
  subtype string @description("System message subtype (local_command, etc.)")
  content string @description("System message content")
  level "info" | "warning" | "error" @description("Log level")
  parent_uuid string? @description("Parent message UUID")
}

/// Progress event (hook execution, task updates, etc.)
class ProgressEvent {
  uuid string @description("Unique event identifier")
  timestamp string @description("ISO 8601 timestamp")
  progress_type string @description("Type of progress (hook_progress, etc.)")
  hook_event string? @description("Hook event name if applicable")
  hook_name string? @description("Hook name if applicable")
  command string? @description("Command being executed")
  parent_tool_use_id string? @description("Parent tool use ID if applicable")
}

/// Task/background operation notification
class QueueOperation {
  timestamp string @description("ISO 8601 timestamp")
  operation "enqueue" | "dequeue" | "completed" @description("Queue operation type")
  task_id string? @description("Task identifier")
  tool_use_id string? @description("Associated tool use ID")
  status string? @description("Task status (running, completed, failed)")
  summary string? @description("Human-readable summary")
}

// ============================================================================
// Conversation Analysis Results
// ============================================================================

/// Key decision or choice made during conversation
class ConversationDecision {
  timestamp string @description("When the decision was made")
  decision string @description("What was decided")
  rationale string @description("Why this decision was made")
  alternatives_considered string[] @description("Other options that were considered")
}

/// Tool usage pattern and statistics
class ToolUsagePattern {
  tool_name string @description("Name of the tool")
  usage_count int @description("Number of times used")
  success_rate float @description("Percentage of successful uses (0.0-1.0)")
  common_use_cases string[] @description("Common patterns for using this tool")
  average_description_length int @description("Average length of tool descriptions")
}

/// Task or goal identified in conversation
class ConversationTask {
  task_id string? @description("Task ID if using task management")
  task_name string @description("Name or description of the task")
  status "pending" | "in_progress" | "completed" | "blocked" @description("Current status")
  started_at string? @description("When work started")
  completed_at string? @description("When completed")
  blocked_by string[] @description("What's blocking this task")
  related_tools string[] @description("Tools used for this task")
}

/// Session metadata and metrics
class SessionMetrics {
  session_id string @description("Unique session identifier")
  project_path string @description("Project working directory")
  git_branch string @description("Git branch during session")
  start_time string @description("Session start timestamp")
  end_time string @description("Session end timestamp")
  duration_minutes float @description("Session duration in minutes")
  total_messages int @description("Total message count")
  user_messages int @description("Number of user messages")
  assistant_messages int @description("Number of assistant responses")
  system_messages int @description("Number of system messages")
  total_tool_uses int @description("Total tool invocations")
  unique_tools_used string[] @description("List of unique tools used")
  total_input_tokens int @description("Total input tokens consumed")
  total_output_tokens int @description("Total output tokens generated")
  cache_hit_tokens int @description("Tokens read from cache")
}

/// High-level conversation summary
class ConversationSummary {
  session_id string @description("Unique session identifier")
  title string @description("Brief title summarizing the conversation (max 100 chars)")
  executive_summary string @description("2-3 sentence overview of what was accomplished")
  key_accomplishments string[] @description("List of main achievements")
  decisions_made ConversationDecision[] @description("Important decisions during session")
  tasks_completed string[] @description("Tasks that were finished")
  tasks_pending string[] @description("Tasks still in progress or not started")
  technologies_used string[] @description("Programming languages, frameworks, tools mentioned")
  files_modified string[] @description("Files that were edited or created")
  next_steps string[] @description("Recommended next actions")
  metrics SessionMetrics @description("Session statistics")
}

/// Detailed tool usage analysis
class ToolUsageAnalysis {
  session_id string @description("Session being analyzed")
  total_tool_uses int @description("Total number of tool invocations")
  tool_patterns ToolUsagePattern[] @description("Usage patterns for each tool")
  most_productive_tools string[] @description("Tools that accomplished the most work")
  error_prone_tools string[] @description("Tools with high failure rates")
  tool_sequencing_insights string[] @description("Common sequences of tool usage")
  efficiency_score float @description("Overall tool usage efficiency (0.0-1.0)")
  recommendations string[] @description("Suggestions for better tool usage")
}

/// Identified problems and solutions
class ProblemSolution {
  problem string @description("Description of the problem encountered")
  timestamp string @description("When the problem was identified")
  solution string @description("How it was solved")
  tools_used string[] @description("Tools used to solve it")
  time_to_resolve_minutes float? @description("How long it took to resolve")
}

/// Task progression analysis
class TaskProgressionAnalysis {
  session_id string @description("Session being analyzed")
  tasks ConversationTask[] @description("All tasks identified in conversation")
  completion_rate float @description("Percentage of tasks completed (0.0-1.0)")
  average_task_duration_minutes float @description("Average time per completed task")
  blockers_identified string[] @description("Common blockers encountered")
  problem_solutions ProblemSolution[] @description("Problems encountered and solved")
  workflow_efficiency string @description("Assessment of workflow efficiency")
  improvement_suggestions string[] @description("Ways to improve task execution")
}

// ============================================================================
// Analysis Functions
// ============================================================================

/// Summarize a Claude conversation from JSONL transcript
function SummarizeConversation(
  transcript_excerpt: string,
  session_id: string,
  total_messages: int,
  total_tool_uses: int
) -> ConversationSummary {
  client Smart
  prompt #"
    You are analyzing a Claude Code conversation transcript.

    Session ID: {{ session_id }}
    Total messages: {{ total_messages }}
    Total tool uses: {{ total_tool_uses }}

    Transcript excerpt (beginning, key moments, and end):
    {{ transcript_excerpt }}

    Analyze this conversation and provide a comprehensive summary including:
    - A concise title capturing the main theme
    - Executive summary of what was accomplished
    - Key achievements and decisions
    - Tasks completed vs pending
    - Technologies/tools used
    - Files modified
    - Recommended next steps
    - Session metrics

    Focus on actionable insights and concrete outcomes.

    {{ ctx.output_format }}
  "#
}

/// Analyze tool usage patterns in conversation
function AnalyzeToolUsage(
  tool_usage_data: string,
  session_id: string
) -> ToolUsageAnalysis {
  client Smart
  prompt #"
    You are analyzing tool usage patterns in a Claude Code conversation.

    Session ID: {{ session_id }}

    Tool usage data:
    {{ tool_usage_data }}

    Analyze the tool usage and provide insights on:
    - Usage frequency and patterns for each tool
    - Success rates and error patterns
    - Most productive tools (accomplished the most work)
    - Common tool sequences and workflows
    - Efficiency assessment
    - Recommendations for better tool usage

    Consider both quantitative metrics and qualitative patterns.

    {{ ctx.output_format }}
  "#
}

/// Extract key decisions from conversation
function ExtractKeyDecisions(
  conversation_excerpt: string
) -> ConversationDecision[] {
  client Fast
  prompt #"
    You are extracting key decisions from a Claude Code conversation.

    Conversation excerpt:
    {{ conversation_excerpt }}

    Identify all significant decisions made during this conversation including:
    - Architectural choices
    - Technology selections
    - Implementation approaches
    - Workflow decisions
    - Problem-solving strategies

    For each decision, capture:
    - What was decided
    - Why (rationale)
    - What alternatives were considered
    - When it was decided

    {{ ctx.output_format }}
  "#
}

/// Analyze task progression and workflow
function AnalyzeTaskProgression(
  task_messages: string,
  tool_usage_summary: string,
  session_id: string
) -> TaskProgressionAnalysis {
  client Smart
  prompt #"
    You are analyzing task progression and workflow efficiency in a Claude Code session.

    Session ID: {{ session_id }}

    Task-related messages:
    {{ task_messages }}

    Tool usage summary:
    {{ tool_usage_summary }}

    Analyze:
    - All tasks identified (explicit via TaskCreate and implicit from conversation)
    - Task status progression (pending → in_progress → completed)
    - Completion rates and average durations
    - Blockers and how they were resolved
    - Problems encountered and solutions applied
    - Workflow efficiency assessment
    - Suggestions for improvement

    Provide actionable insights for optimizing future sessions.

    {{ ctx.output_format }}
  "#
}

/// Generate comprehensive session report
function GenerateSessionReport(
  full_summary: ConversationSummary,
  tool_analysis: ToolUsageAnalysis,
  task_analysis: TaskProgressionAnalysis
) -> string {
  client Smart
  prompt #"
    You are generating a comprehensive session report for a Claude Code conversation.

    Conversation Summary:
    {{ full_summary }}

    Tool Usage Analysis:
    {{ tool_analysis }}

    Task Progression Analysis:
    {{ task_analysis }}

    Generate a well-formatted markdown report that includes:

    # Session Report: [Title]

    ## Executive Summary
    [2-3 paragraphs overview]

    ## Key Accomplishments
    [Bulleted list]

    ## Decisions Made
    [Table or list with rationale]

    ## Task Summary
    [Completion stats, blockers, workflow insights]

    ## Tool Usage Insights
    [Patterns, efficiency, recommendations]

    ## Metrics
    [Session statistics]

    ## Next Steps
    [Recommended actions]

    ## Recommendations
    [Improvement suggestions]

    Make the report clear, actionable, and suitable for sharing with team members.

    Return ONLY the markdown report, no additional commentary.
  "#
}

// ============================================================================
// Quick Analysis Functions
// ============================================================================

/// Quick summary from minimal context
function QuickSummarize(
  first_messages: string,
  last_messages: string,
  tool_count: int
) -> string {
  client Fast
  prompt #"
    Generate a 2-3 sentence summary of this Claude Code session.

    Session start:
    {{ first_messages }}

    Session end:
    {{ last_messages }}

    Tools used: {{ tool_count }}

    Focus on: what was the goal, what was accomplished, what's the current state.

    Return only the summary text, no formatting.
  "#
}

/// Extract session title from conversation
function GenerateSessionTitle(
  first_user_messages: string,
  key_accomplishments: string
) -> string {
  client Fast
  prompt #"
    Generate a concise title (max 80 chars) for this Claude Code session.

    Initial requests:
    {{ first_user_messages }}

    Key accomplishments:
    {{ key_accomplishments }}

    Make it descriptive and action-oriented.
    Examples:
    - "Implement hexagonal architecture for payment processing"
    - "Debug and fix authentication middleware errors"
    - "Design BAML schema for conversation analysis"

    Return only the title text, no quotes or formatting.
  "#
}

// ============================================================================
// Tests
// ============================================================================

test generate_session_report {
  functions [GenerateSessionReport]
  args {
    full_summary {
      session_id "test-session-report"
      title "Fix conformance coverage"
      executive_summary "Added missing BAML test coverage for the conformance gate."
      key_accomplishments ["Covered all declared functions"]
      decisions_made []
      tasks_completed ["Add BAML tests"]
      tasks_pending []
      technologies_used ["BAML", "Rust"]
      files_modified ["baml_src/extensions/todos/doob.baml"]
      next_steps ["Run CI"]
      metrics {
        session_id "test-session-report"
        project_path "/tmp/bamlish"
        git_branch "main"
        start_time "2026-09-04T00:00:00Z"
        end_time "2026-09-04T00:30:00Z"
        duration_minutes 30.0
        total_messages 10
        user_messages 4
        assistant_messages 4
        system_messages 2
        total_tool_uses 5
        unique_tools_used ["Read", "Edit", "Bash"]
        total_input_tokens 1000
        total_output_tokens 500
        cache_hit_tokens 250
      }
    }
    tool_analysis {
      session_id "test-session-report"
      total_tool_uses 5
      tool_patterns []
      most_productive_tools ["Edit"]
      error_prone_tools []
      tool_sequencing_insights ["Read before editing"]
      efficiency_score 0.9
      recommendations ["Keep verification focused"]
    }
    task_analysis {
      session_id "test-session-report"
      tasks []
      completion_rate 1.0
      average_task_duration_minutes 30.0
      blockers_identified []
      problem_solutions []
      workflow_efficiency "Efficient"
      improvement_suggestions []
    }
  }
}

test generate_session_title_for_baml_development {
  functions [GenerateSessionTitle]
  args {
    first_user_messages #"
      User: "analyze this file and the surrounding files to create a parser/analyzer in baml: /Users/joe/.claude/projects/-Users-joe--claude/3b69711b-9950-474f-909d-0b9ba77296e7.jsonl"
    "#
    key_accomplishments #"
      - Created baml_src/extensions/conversations/conversation_analysis.baml
      - Defined 15+ types for message parsing
      - Implemented 7 analysis functions
      - Added property-based tests
    "#
  }
}

test generate_session_title_for_architecture_review {
  functions [GenerateSessionTitle]
  args {
    first_user_messages #"
      User: "yes"
      User: "Task #1"
      User: "commit these changes"
    "#
    key_accomplishments #"
      - Extracted reusable test doubles module (eliminated 714 lines of duplicate code)
      - Split CodeAnalyzer trait into 5 focused interfaces (ISP compliance)
      - Implemented newtype pattern for domain identifiers
      - Added comprehensive property-based tests
    "#
  }
}

test quick_summarize_short_session {
  functions [QuickSummarize]
  args {
    first_messages #"
      [user] "push the commits"
      [assistant] "I'll push the commits to the remote repository."
      [assistant] Uses Bash tool: git push origin main
    "#
    last_messages #"
      [assistant] "Successfully pushed 3 commits to origin/main"
      [user] "thanks"
      [assistant] "You're welcome!"
    "#
    tool_count 2
  }
}

test quick_summarize_development_session {
  functions [QuickSummarize]
  args {
    first_messages #"
      [user] "Task #1"
      [assistant] "I'll work on Task #1: Extract reusable test doubles module"
      [assistant] Creates crates/components/src/test_support.rs
      [assistant] Updates 6 test files to use shared mocks
    "#
    last_messages #"
      [assistant] "All 162 tests passing. Ready to commit."
      [user] "commit these changes"
      [assistant] "Committed: test: extract reusable test doubles module"
      [user] "push"
      [assistant] "Successfully pushed to origin/main"
    "#
    tool_count 25
  }
}

test extract_key_decisions_architecture_choices {
  functions [ExtractKeyDecisions]
  args {
    conversation_excerpt #"
      [assistant] "I recommend splitting CodeAnalyzer into 5 focused traits following ISP:
      - DefinitionSearcher
      - ReferenceAnalyzer
      - RepoMapper
      - ProjectIndexer
      - AvailabilityCheck

      This allows components to depend only on capabilities they need."

      [user] "yes that makes sense"

      [assistant] "For the newtype pattern, I'll use transparent serialization so BranchName
      serializes directly as a string rather than a wrapper object."

      [assistant] "I'm choosing proptest for property-based testing because it integrates well
      with cargo test and provides better shrinking than quickcheck."
    "#
  }
}

test analyze_tool_usage_heavy_development {
  functions [AnalyzeToolUsage]
  args {
    session_id "test-session-123"
    tool_usage_data #"
      {
        "tools": [
          {"name": "Read", "count": 45, "successes": 45, "failures": 0, "avg_description_length": 25},
          {"name": "Write", "count": 12, "successes": 12, "failures": 0, "avg_description_length": 35},
          {"name": "Edit", "count": 28, "successes": 27, "failures": 1, "avg_description_length": 40},
          {"name": "Bash", "count": 65, "successes": 62, "failures": 3, "avg_description_length": 30},
          {"name": "TaskCreate", "count": 9, "successes": 9, "failures": 0, "avg_description_length": 50},
          {"name": "TaskUpdate", "count": 18, "successes": 18, "failures": 0, "avg_description_length": 20}
        ],
        "sequences": [
          ["Read", "Edit", "Bash"],
          ["TaskCreate", "Read", "Write", "Bash", "TaskUpdate"],
          ["Glob", "Read", "Edit"]
        ]
      }
    "#
  }
}

test analyze_task_progression_multi_task_session {
  functions [AnalyzeTaskProgression]
  args {
    session_id "test-session-456"
    task_messages #"
      [10:00] TaskCreate #1: Extract reusable test doubles module
      [10:05] TaskUpdate #1: status=in_progress
      [10:45] TaskUpdate #1: status=completed
      [10:46] TaskCreate #2: Split CodeAnalyzer trait (ISP compliance)
      [10:50] TaskUpdate #2: status=in_progress
      [11:30] TaskUpdate #2: status=completed
      [11:31] TaskCreate #3: Implement newtype pattern
      [11:35] TaskUpdate #3: status=in_progress
      [12:15] TaskUpdate #3: status=completed
    "#
    tool_usage_summary #"
      - Task #1: Read(8), Write(1), Edit(6), Bash(12)
      - Task #2: Read(15), Write(0), Edit(12), Bash(8)
      - Task #3: Read(10), Write(4), Edit(8), Bash(15)
    "#
  }
}

test summarize_conversation_architecture_review {
  functions [SummarizeConversation]
  args {
    session_id "3b69711b-9950-474f-909d-0b9ba77296e7"
    total_messages 1933
    total_tool_uses 240
    transcript_excerpt #"
      === SESSION START ===
      [user] "yes" (to push commits)
      [assistant] "I'll push the commits to remote repository"
      [user] "Task #1"
      [assistant] "I'll work on Task #1: Extract reusable test doubles module. This will eliminate 714 lines of duplicate code across 6 test files."

      === KEY MOMENTS ===
      [assistant] Created crates/components/src/test_support.rs (430 lines)
      [assistant] Updated 6 test files to use shared mocks
      [assistant] Fixed compilation errors in test doubles
      [user] "commit these changes"
      [assistant] Committed: "test: extract reusable test doubles module"
      [user] "push"
      [assistant] Successfully pushed to origin/main

      [user] "Task #3"
      [assistant] "I'll work on Task #3: Implement newtype pattern for domain identifiers"
      [assistant] Created crates/components/src/domain/identifiers.rs
      [assistant] Added BranchName, ProjectPath, FilePath, CommitHash, SessionId types
      [user] "push"

      [user] "Task #5"
      [assistant] "I'll work on Task #5: Document architecture decisions"
      [assistant] Created ARCHITECTURE.md (699 lines)
      [user] "push"

      [user] "Task #9"
      [assistant] "I'll work on Task #9: Add property-based tests for validation"
      [assistant] Added proptest dependency
      [assistant] Created 21 property tests for validation invariants
      [assistant] All 162 tests passing

      === SESSION END ===
      [user] "analyze this file and the surrounding files to create a parser/analyzer in baml"
      [assistant] "I'll analyze the Claude conversation transcript and create a BAML schema"
    "#
  }
}
