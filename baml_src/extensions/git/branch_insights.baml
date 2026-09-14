// Branch analysis for git worktree navigation

// CitedFinding is defined in core/council_insights.baml (BAML classes are global)

// AI-powered insights about a branch's activity and health
class BranchInsight {
  branch_name string @description("Name of the branch being analyzed")
  summary string @description("Natural language summary of branch activity and purpose")
  health_score float @description("0-1 score indicating branch health (0=stale/problematic, 1=active/healthy)")
  recommendations CitedFinding[] @description("Actionable next steps or suggestions, each citing the evidence that prompted it")
  patterns string[] @description("Detected patterns in commits and sessions (e.g., rapid iteration, bug fixing, exploratory work)")
}

// Code structure insights from GKG analysis
class CodeStructureInsight {
  architectural_patterns string[] @description("Detected architectural patterns from code structure")
  complexity_hotspots string[] @description("Files or modules with high complexity")
  dependency_issues string[] @description("Problematic dependencies or circular references")
  code_health_score float @description("0-1 score based on code structure quality")
}

// Unified branch insight combining git history, sessions, and code structure
class UnifiedBranchInsight {
  branch_name string @description("Name of the branch being analyzed")
  summary string @description("Natural language summary combining code and activity context")
  health_score float @description("0-1 overall health score combining code structure and activity")
  code_structure CodeStructureInsight @description("Insights from code structure analysis")
  recommendations CitedFinding[] @description("Actionable next steps based on code and activity, each citing evidence")
  patterns string[] @description("Detected work patterns and architectural decisions")
  modified_components string[] @description("Key components/modules modified on this branch")
  architectural_impact string @description("How this branch affects overall architecture")
}

// Analyze a git branch based on its commits and Claude sessions
function AnalyzeBranch(
  branch_name: string,
  commits: string,
  sessions: string,
  commit_count: int,
  session_count: int
) -> BranchInsight {
  client Smart
  prompt #"
    Analyze this git branch activity:

    Branch: {{ branch_name }}
    Total commits: {{ commit_count }}
    Total Claude sessions: {{ session_count }}

    Recent commits:
    {{ commits }}

    Claude sessions:
    {{ sessions }}

    For each recommendation, cite the specific commit, file, or session from the input that supports it.

    Provide:
    1. Summary: What is being built/fixed on this branch? (1-2 sentences)
    2. Health score: 0.0-1.0 based on:
       - Activity level (recent vs stale)
       - Work patterns (focused vs scattered)
       - Progress indicators (commit messages suggest forward progress)
       - Use 0.9+ for very active/healthy, 0.7-0.8 for normal, 0.5-0.6 for concerning, below 0.5 for stale/problematic
    3. Recommendations: 2-4 actionable next steps
    4. Patterns: What working patterns do you detect?
       Examples: "rapid iteration", "bug fixing", "exploratory work", "feature development", "refactoring", "testing focus"

    {{ ctx.output_format }}
  "#
}

// Test: Analyze an active feature branch
test analyze_active_branch {
  functions [AnalyzeBranch]
  args {
    branch_name "feature/auth"
    commits "OAuth setup, token refresh implementation, fix token expiration bug"
    sessions "OAuth integration (3h ago), debugging token issues (1h ago)"
    commit_count 3
    session_count 2
  }
}

// Test: Analyze a stale branch
test analyze_stale_branch {
  functions [AnalyzeBranch]
  args {
    branch_name "feature/old-experiment"
    commits "Initial experiment (2 months ago)"
    sessions ""
    commit_count 1
    session_count 0
  }
}

// ============================================================================
// UNIFIED GKG + BAML ANALYSIS
// ============================================================================

// Analyze branch with code structure context from GKG
function AnalyzeBranchWithCodeStructure(
  branch_name: string,
  commits: string,
  sessions: string,
  commit_count: int,
  session_count: int,
  gkg_definitions: string,
  gkg_references: string,
  gkg_repo_map: string,
  files_changed: string
) -> UnifiedBranchInsight {
  client Smart
  prompt #"
    You are an expert code analyst with access to both git history and code structure.

    Branch: {{ branch_name }}
    Total commits: {{ commit_count }}
    Total Claude sessions: {{ session_count }}

    Recent Commits:
    {{ commits }}

    Claude Sessions:
    {{ sessions }}

    Files Changed on This Branch:
    {{ files_changed }}

    Code Structure (from GKG analysis):

    Definitions Found:
    {{ gkg_definitions }}

    Code References:
    {{ gkg_references }}

    Repository Map:
    {{ gkg_repo_map }}

    For each recommendation, cite the specific commit, file, session, or code from the input that supports it.

    Provide comprehensive analysis combining git history and code structure:

    1. Summary: What is being built/fixed? How does it affect the codebase architecture? (2-3 sentences)

    2. Overall Health Score: 0.0-1.0 based on:
       - Activity level (recent vs stale)
       - Work patterns (focused vs scattered)
       - Code structure quality (complexity, dependencies)
       - Architectural impact
       Use 0.9+ for very healthy, 0.7-0.8 for normal, 0.5-0.6 for concerning, below 0.5 for problematic

    3. Code Structure Insights:
       - Architectural patterns: What patterns are evident from the code structure?
       - Complexity hotspots: Which files/modules show high complexity?
       - Dependency issues: Any circular dependencies or problematic imports?
       - Code health score: 0.0-1.0 based on structure quality

    4. Modified Components: List key components/modules changed (from definitions and file changes)

    5. Architectural Impact: How does this branch affect overall system architecture?

    6. Patterns: Work patterns and architectural decisions detected
       Examples: "hexagonal architecture refactoring", "bug fixing with tests", "feature addition with new module"

    7. Recommendations: 3-5 actionable next steps considering both activity and code structure

    {{ ctx.output_format }}
  "#
}

// Test: Unified analysis with code structure
test unified_analysis_with_code_structure {
  functions [AnalyzeBranchWithCodeStructure]
  args {
    branch_name "feature/api-authentication"
    commits #"
      feat: add JWT authentication middleware (2 days ago)
      feat: implement token refresh endpoint (1 day ago)
      fix: token expiration edge case (12h ago)
      test: add auth integration tests (6h ago)
    "#
    sessions #"
      JWT authentication design (2 days ago)
      Token refresh implementation (1 day ago)
      Testing and edge case fixes (8h ago)
    "#
    commit_count 4
    session_count 3
    gkg_definitions #"
      function verify_token(token: string) -> Result<Claims> in src/auth/jwt.rs:45-67
      function refresh_token(refresh_token: string) -> Result<TokenPair> in src/auth/jwt.rs:89-112
      struct AuthMiddleware in src/middleware/auth.rs:15-28
      impl AuthMiddleware in src/middleware/auth.rs:30-95
      struct TokenPair in src/auth/types.rs:10-14
    "#
    gkg_references #"
      src/main.rs:45 -> AuthMiddleware (use statement)
      src/api/users.rs:23 -> verify_token (calls)
      src/api/users.rs:67 -> refresh_token (calls)
      src/middleware/auth.rs:52 -> verify_token (calls)
    "#
    gkg_repo_map #"
      src/
        auth/
          jwt.rs (2 functions: verify_token, refresh_token)
          types.rs (2 structs: TokenPair, Claims)
        middleware/
          auth.rs (1 struct: AuthMiddleware with impl)
        api/
          users.rs (modified - added auth calls)
        main.rs (modified - added middleware)
    "#
    files_changed #"
      src/auth/jwt.rs (+120 lines)
      src/auth/types.rs (+45 lines)
      src/middleware/auth.rs (+98 lines)
      src/api/users.rs (+25 lines, modified endpoints)
      src/main.rs (+15 lines, added middleware)
      tests/integration/auth_test.rs (+156 lines, new test file)
    "#
  }
}

// Test: Unified analysis showing refactoring impact
test unified_analysis_refactoring_impact {
  functions [AnalyzeBranchWithCodeStructure]
  args {
    branch_name "refactor/extract-database-layer"
    commits #"
      refactor: create database port trait (3 days ago)
      refactor: implement postgres adapter (2 days ago)
      refactor: move queries to repository (1 day ago)
      test: add database layer tests (12h ago)
    "#
    sessions #"
      Database abstraction planning (3 days ago)
      Implementing repository pattern (2 days ago)
      Testing and migration (10h ago)
    "#
    commit_count 4
    session_count 3
    gkg_definitions #"
      trait DatabasePort in src/domain/ports/database.rs:8-25
      struct PostgresAdapter in src/adapters/postgres.rs:15-22
      impl DatabasePort for PostgresAdapter in src/adapters/postgres.rs:24-145
      struct UserRepository in src/repositories/users.rs:10-18
      impl UserRepository in src/repositories/users.rs:20-89
    "#
    gkg_references #"
      src/api/users.rs:15 -> UserRepository (use)
      src/api/posts.rs:18 -> PostRepository (use)
      src/repositories/users.rs:45 -> DatabasePort (calls)
      src/repositories/posts.rs:52 -> DatabasePort (calls)
      src/main.rs:30 -> PostgresAdapter (instantiates)
    "#
    gkg_repo_map #"
      src/
        domain/
          ports/
            database.rs (trait DatabasePort)
        adapters/
          postgres.rs (impl DatabasePort)
        repositories/
          users.rs (UserRepository using port)
          posts.rs (PostRepository using port)
        api/ (modified to use repositories)
    "#
    files_changed #"
      src/domain/ports/database.rs (+87 lines, new trait)
      src/adapters/postgres.rs (+245 lines, new adapter)
      src/repositories/users.rs (+156 lines, extracted from api)
      src/repositories/posts.rs (+178 lines, extracted from api)
      src/api/users.rs (-89 lines, refactored to use repository)
      src/api/posts.rs (-95 lines, refactored to use repository)
      src/main.rs (+35 lines, wiring)
      tests/unit/repositories_test.rs (+289 lines, new tests)
    "#
  }
}

// Extract user intent from claude-mem observation entries
class UserIntent {
  user_message string @description("The actual user message or request extracted from the entry")
  intent string @description("Brief description of what the user was trying to accomplish")
  task_type string @description("Type of task: feature, bugfix, refactor, research, documentation, etc.")
  is_system_generated bool @description("True if this is a system/claude-mem generated entry with no real user message")
  should_skip bool @description("True if claude-mem determined this should be skipped (no meaningful work)")
  skip_reason string? @description("Reason for skipping if should_skip is true")
}

// Parse claude-mem observation entries to extract the actual user message
                                                                                                                                             function ExtractUserIntent(
  entry_text: string
) -> UserIntent {
  client Fast
  prompt #"
    Parse this message and extract what the user was actually doing, removing any "Claude-Mem" system wrapper text:

    Entry: {{ entry_text }}

    Instructions:
    - If this contains "Claude-Mem", "observing", "documenting", "memory agent" etc., extract what was being observed
    - Remove all wrapper phrases like "Claude-Mem observing and documenting", "memory agent", etc.
    - Extract the core action/task that was happening
    - Determine if this should be skipped based on claude-mem criteria:
      * Skip routine operations (simple questions, status checks)
      * Skip if there's no meaningful work (no building, fixing, deployment, configuration)
      * Focus on deliverables and capabilities
      * Skip pure system events
    - If it's pure system observation with no real task, mark is_system_generated as true
    - Set should_skip to true if this meets skip criteria, with a brief skip_reason

    Examples:
    Input: "Claude-Mem observing and documenting DevLoop codebase analysis and timeline view feature development"
    Output: user_message: "DevLoop codebase analysis and timeline view feature development", intent: "analyze codebase and develop timeline view", task_type: "feature", is_system_generated: false, should_skip: false, skip_reason: null

    Input: "Design and implement collapsed timeline view as Dashboard tab with individual entry-level collapsing"
    Output: user_message: "Design and implement collapsed timeline view as Dashboard tab", intent: "implement collapsible timeline view", task_type: "feature", is_system_generated: false, should_skip: false, skip_reason: null

    Input: "what was our last convo about?"
    Output: user_message: "what was our last convo about?", intent: "recall previous conversation", task_type: "question", is_system_generated: false, should_skip: true, skip_reason: "routine question with no meaningful work - no building, fixing, deployment, or configuration"

    Input: "Claude-Mem session started"
    Output: user_message: "", intent: "", task_type: "system", is_system_generated: true, should_skip: true, skip_reason: "system event with no user action"

    {{ ctx.output_format }}
  "#
}

// Test: Extract from meaningful work (should not skip)
test extract_meaningful_work {
  functions [ExtractUserIntent]
  args {
    entry_text "Design and implement collapsed timeline view as Dashboard tab with individual entry-level collapsing"
  }
}

// Test: Skip routine question with no meaningful work
test skip_routine_question {
  functions [ExtractUserIntent]
  args {
    entry_text "what was our last convo about?"
  }
}

// Test: Skip system event
test skip_system_event {
  functions [ExtractUserIntent]
  args {
    entry_text "Claude-Mem session started"
  }
}

// Answer to a question about the development timeline/commits
class TimelineAnswer {
  answer string @description("Natural language answer to the user's question")
  confidence float @description("0-1 confidence in the answer based on available data")
  related_commits string[] @description("Commit hashes or summaries relevant to this answer")
  suggestions string[] @description("Follow-up questions or areas to explore")
}

// RAG-powered question answering about development timeline
function AnswerTimelineQuestion(
  question: string,
  timeline_context: string,
  branch_name: string,
  commit_count: int,
  session_count: int
) -> TimelineAnswer {
  client Smart
  prompt #"
    You are a development timeline analyst with access to git commit history and Claude AI session data.

    Branch: {{ branch_name }}
    Total commits: {{ commit_count }}
    Total Claude sessions: {{ session_count }}

    Recent timeline (commits and sessions):
    {{ timeline_context }}

    User question: {{ question }}

    Provide:
    1. A clear, concise answer based on the timeline data
    2. Confidence score (0.0-1.0):
       - 1.0 if the answer is directly evident in the data
       - 0.7-0.9 if the answer requires reasonable inference
       - 0.4-0.6 if the answer is speculative
       - 0.0-0.3 if the data doesn't support an answer
    3. List of related commits (reference by summary or hash)
    4. Suggestions for follow-up questions or areas to explore

    If the question cannot be answered from the available data, say so clearly
    and suggest what information would be needed.

    {{ ctx.output_format }}
  "#
}

// Test: Question about recent work
test answer_recent_work {
  functions [AnswerTimelineQuestion]
  args {
    question "What have I been working on recently?"
    timeline_context "feat: add user authentication (2h ago), fix: token expiration bug (1h ago), SESSION: debugging auth flow (30m ago)"
    branch_name "feature/auth"
    commit_count 5
    session_count 2
  }
}

// Test: Question about specific feature
test answer_feature_status {
  functions [AnswerTimelineQuestion]
  args {
    question "Is the authentication system complete?"
    timeline_context "feat: OAuth setup, feat: token refresh, fix: token expiration, test: add auth tests, docs: update auth docs"
    branch_name "feature/auth"
    commit_count 5
    session_count 2
  }
}

// ============================================================================
// COMPLEX TEST CASES - Real-world scenarios
// ============================================================================

// Test: Branch with merge conflicts and resolution work
test analyze_conflicted_branch {
  functions [AnalyzeBranch]
  args {
    branch_name "feature/database-migration"
    commits #"
      Initial migration setup (3 days ago)
      Add user table schema (3 days ago)
      Merge main into feature (2 days ago)
      Fix merge conflicts in schema.rs (2 days ago)
      Revert accidental changes (2 days ago)
      Add indexes and constraints (1 day ago)
      Fix failing migration tests (1 day ago)
      Optimize query performance (12h ago)
    "#
    sessions #"
      Database schema design (3 days ago)
      Debugging merge conflicts (2 days ago)
      Performance investigation (18h ago)
      Final testing and optimization (10h ago)
    "#
    commit_count 8
    session_count 4
  }
}

// Test: Long-running feature with multiple iterations
test analyze_iterative_feature {
  functions [AnalyzeBranch]
  args {
    branch_name "feature/ratatui-conversion"
    commits #"
      WIP: initial ratatui setup (2 weeks ago)
      feat: add basic TUI layout (13 days ago)
      refactor: extract widget components (12 days ago)
      fix: TUI rendering glitches (10 days ago)
      feat: add keyboard navigation (9 days ago)
      test: add widget unit tests (8 days ago)
      refactor: improve state management (7 days ago)
      fix: memory leak in event loop (5 days ago)
      feat: add streaming support (3 days ago)
      fix: suppress BAML debug output (1 day ago)
      docs: add streaming module docs (12h ago)
    "#
    sessions #"
      Ratatui TUI design exploration (14 days ago)
      Widget component implementation (11 days ago)
      Debugging rendering issues (9 days ago)
      State management refactoring (6 days ago)
      Memory leak investigation (4 days ago)
      Streaming integration (2 days ago)
      Polish and documentation (8h ago)
    "#
    commit_count 11
    session_count 7
  }
}

// Test: Bug investigation with systematic debugging
test analyze_bug_investigation {
  functions [AnalyzeBranch]
  args {
    branch_name "bugfix/timeline-crash"
    commits #"
      Reproduce timeline crash bug (6h ago)
      Add debug logging (5h ago)
      Try fixing null pointer (4h ago)
      Revert - wrong approach (4h ago)
      Add boundary checks (3h ago)
      Still crashing - add more logs (2h ago)
      Found it: off-by-one in pagination (1h ago)
      Add regression test (45m ago)
      Clean up debug code (30m ago)
    "#
    sessions #"
      Timeline crash investigation (6h ago)
      Systematic debugging with logs (3h ago)
      Root cause analysis (1h ago)
    "#
    commit_count 9
    session_count 3
  }
}

// Test: Systematic refactoring branch
test analyze_refactoring_branch {
  functions [AnalyzeBranch]
  args {
    branch_name "refactor/hexagonal-architecture"
    commits #"
      docs: add refactoring plan (1 week ago)
      refactor: extract domain models (6 days ago)
      refactor: create port interfaces (5 days ago)
      refactor: implement adapters (4 days ago)
      test: update tests for new structure (3 days ago)
      refactor: move CLI logic to application layer (2 days ago)
      fix: broken imports after refactor (1 day ago)
      docs: update architecture docs (12h ago)
    "#
    sessions #"
      Architecture planning (7 days ago)
      Domain layer implementation (5 days ago)
      Adapter layer implementation (3 days ago)
      Testing and documentation (1 day ago)
    "#
    commit_count 8
    session_count 4
  }
}

// Test: Extract complex debugging task
test extract_debugging_session {
  functions [ExtractUserIntent]
  args {
    entry_text #"
      Investigating intermittent WebSocket connection failures in production.
      Added extensive logging, discovered race condition in connection pool.
      Implemented proper synchronization with tokio Mutex.
    "#
  }
}

// Test: Extract multi-step feature with context
test extract_complex_feature {
  functions [ExtractUserIntent]
  args {
    entry_text #"
      Claude-Mem observing: Implementing real-time collaborative editing feature.
      Integrated operational transformation algorithm, WebSocket broadcasting,
      conflict resolution, and cursor position synchronization across clients.
    "#
  }
}

// Test: Extract performance optimization work
test extract_performance_work {
  functions [ExtractUserIntent]
  args {
    entry_text #"
      Performance investigation: Timeline view taking 3+ seconds to load with 1000+ entries.
      Profiled with cargo flamegraph, identified N+1 query in session loading.
      Optimized with batch loading and caching, reduced to <100ms.
    "#
  }
}

// Test: Extract refactoring with architectural changes
test extract_refactoring {
  functions [ExtractUserIntent]
  args {
    entry_text #"
      Refactoring CLI to hexagonal architecture pattern. Separating domain logic
      from infrastructure, creating port/adapter boundaries, improving testability.
    "#
  }
}

// Test: Extract mixed work (should not skip - real deliverables)
test extract_mixed_work {
  functions [ExtractUserIntent]
  args {
    entry_text #"
      Fixed authentication token expiration bug, added refresh token logic,
      updated tests, improved error messages, documented API changes.
    "#
  }
}

// Test: Complex timeline question - bug investigation
test timeline_when_bug_introduced {
  functions [AnswerTimelineQuestion]
  args {
    question "When was the memory leak bug introduced, and what caused it?"
    timeline_context #"
      [2 weeks ago] feat: add event loop for TUI
      [13 days ago] refactor: improve event handling
      [10 days ago] feat: add WebSocket streaming
      [9 days ago] fix: TUI flickering issue
      [8 days ago] SESSION: Performance testing
      [5 days ago] feat: add background task spawning
      [3 days ago] SESSION: Memory usage investigation - noticed leak
      [2 days ago] fix: memory leak in event loop - was spawning tasks without cleanup
      [1 day ago] test: add memory leak regression test
    "#
    branch_name "feature/ratatui-conversion"
    commit_count 15
    session_count 5
  }
}

// Test: Timeline question about architectural decisions
test timeline_why_decision_made {
  functions [AnswerTimelineQuestion]
  args {
    question "Why did we switch from crossterm to ratatui?"
    timeline_context #"
      [3 weeks ago] feat: initial CLI with crossterm
      [2 weeks ago] SESSION: Evaluating TUI frameworks
      [2 weeks ago] docs: TUI framework comparison notes
      [13 days ago] refactor: switch from crossterm to ratatui - better widget system, active development
      [12 days ago] feat: implement ratatui widgets
      [10 days ago] SESSION: ratatui migration complete - much cleaner code
    "#
    branch_name "feature/ratatui-conversion"
    commit_count 20
    session_count 6
  }
}

// Test: Timeline question with insufficient data
test timeline_insufficient_data {
  functions [AnswerTimelineQuestion]
  args {
    question "What security vulnerabilities were fixed in the authentication system?"
    timeline_context #"
      [5 days ago] feat: add OAuth integration
      [3 days ago] feat: add token refresh
      [2 days ago] test: add auth tests
      [1 day ago] docs: update auth documentation
    "#
    branch_name "feature/auth"
    commit_count 4
    session_count 2
  }
}

// Test: Timeline question about cross-session context
test timeline_cross_session_context {
  functions [AnswerTimelineQuestion]
  args {
    question "How did the implementation approach evolve over time?"
    timeline_context #"
      [1 week ago] SESSION: Initial design - planned REST API approach
      [6 days ago] feat: start REST API implementation
      [5 days ago] SESSION: Performance testing - REST too slow for real-time
      [4 days ago] refactor: pivot to WebSocket approach
      [3 days ago] SESSION: WebSocket working but complex state management
      [2 days ago] refactor: simplify with event-driven architecture
      [1 day ago] SESSION: Final testing - much better performance and maintainability
      [12h ago] docs: document architecture decision and lessons learned
    "#
    branch_name "feature/real-time-updates"
    commit_count 12
    session_count 5
  }
}

// Test: Abandoned experiment branch (very low health score expected)
test analyze_abandoned_experiment {
  functions [AnalyzeBranch]
  args {
    branch_name "experiment/graphql-api"
    commits #"
      WIP: GraphQL schema setup (3 months ago)
      Add initial resolvers (3 months ago)
      Struggling with nested queries (3 months ago)
    "#
    sessions #"
      GraphQL exploration (3 months ago)
    "#
    commit_count 3
    session_count 1
  }
}

// Test: Hot branch with rapid iteration (very high health score expected)
test analyze_hot_branch {
  functions [AnalyzeBranch]
  args {
    branch_name "hotfix/production-crash"
    commits #"
      Reproduce production crash (2h ago)
      Add error handling (1h 45m ago)
      Fix null pointer dereference (1h 30m ago)
      Add logging (1h 15m ago)
      Test fix in staging (1h ago)
      Deploy to production (45m ago)
      Monitor metrics (30m ago)
      Add regression test (15m ago)
    "#
    sessions #"
      URGENT: Production crash investigation (2h ago)
      Deploy and monitor fix (1h ago)
      Post-mortem and testing (20m ago)
    "#
    commit_count 8
    session_count 3
  }
}
