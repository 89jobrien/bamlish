// Maestro integration - AI-powered analysis for development session orchestration
// Path: ~/dev/maestro

// ============================================================================
// Maestro Session Analysis
// ============================================================================

// Session execution pattern and health
class SessionAnalysis {
  session_id string @description("Maestro session UUID")
  isolation_mode string @description("Isolation mode used: clone, worktree, workspace, or direct")
  summary string @description("Natural language summary of session activity")
  health_score float @description("0-1 score indicating session health and productivity")
  container_status string @description("Container health: healthy, degraded, failing, stopped")
  task_patterns string[] @description("Detected task execution patterns (testing, building, debugging, etc.)")
  recommendations string[] @description("Actionable suggestions for session optimization")
  resource_usage string @description("Resource consumption assessment: low, moderate, high, excessive")
}

// Analyze a Maestro session's execution and health
function AnalyzeMaestroSession(
  session_id: string,
  isolation_mode: string,
  task_history: string,
  execution_time: string,
  container_logs: string
) -> SessionAnalysis {
  client CustomGPT5Mini
  prompt #"
    Analyze this Maestro development session:

    Session ID: {{ session_id }}
    Isolation Mode: {{ isolation_mode }}
    Total Execution Time: {{ execution_time }}

    Task History:
    {{ task_history }}

    Container Logs (last 50 lines):
    {{ container_logs }}

    Provide:
    1. Summary: What work was accomplished in this session? (1-2 sentences)
    2. Health score: 0.0-1.0 based on:
       - Task success rate
       - Container stability
       - Resource efficiency
       - Progress indicators
    3. Container status: healthy, degraded, failing, or stopped
    4. Task patterns: Detected work patterns (e.g., "TDD cycle", "debugging", "refactoring")
    5. Resource usage: low, moderate, high, or excessive
    6. Recommendations: 2-4 actionable optimizations

    {{ ctx.output_format }}
  "#
}

// ============================================================================
// Maestro Code Architecture Analysis
// ============================================================================

// Architecture analysis for Maestro codebase
class MaestroArchitectureInsight {
  component string @description("Component being analyzed: cli, api, runtime, etc.")
  purpose string @description("High-level purpose of this component")
  design_patterns string[] @description("Detected design patterns and architectural styles")
  dependencies string[] @description("Key dependencies and their roles")
  complexity string @description("Complexity assessment: low, medium, high, very-high")
  test_coverage string @description("Test coverage assessment: poor, fair, good, excellent")
  suggestions string[] @description("Architecture improvement suggestions")
}

// Analyze Maestro component architecture
function AnalyzeMaestroArchitecture(
  component: string,
  code_structure: string,
  dependencies: string,
  test_structure: string
) -> MaestroArchitectureInsight {
  client CustomGPT5
  prompt #"
    Analyze the architecture of this Maestro component:

    Component: {{ component }}

    Code Structure:
    {{ code_structure }}

    Dependencies:
    {{ dependencies }}

    Test Structure:
    {{ test_structure }}

    Provide architectural analysis:
    1. Purpose: What is this component's role in the system?
    2. Design patterns: What patterns are used? (e.g., hexagonal, repository, factory)
    3. Dependencies: Key dependencies and why they're needed
    4. Complexity: low, medium, high, or very-high
    5. Test coverage: poor, fair, good, or excellent
    6. Suggestions: 2-5 architecture improvement recommendations

    {{ ctx.output_format }}
  "#
}

// ============================================================================
// Multi-Session Orchestration Analysis
// ============================================================================

// Analysis of multiple concurrent sessions
class MultiSessionInsight {
  total_sessions int @description("Number of concurrent sessions")
  isolation_distribution string @description("Distribution of isolation modes across sessions")
  resource_conflicts string[] @description("Detected resource conflicts or bottlenecks")
  parallel_efficiency float @description("0-1 score of parallel execution efficiency")
  suggested_optimizations string[] @description("Optimization suggestions for multi-session setup")
  session_summaries string[] @description("Brief summary of each active session")
}

// Analyze multiple concurrent Maestro sessions
function AnalyzeMultiSession(
  sessions_data: string,
  total_sessions: int,
  system_resources: string
) -> MultiSessionInsight {
  client CustomGPT5Mini
  prompt #"
    Analyze this multi-session Maestro orchestration:

    Total Sessions: {{ total_sessions }}

    Session Data:
    {{ sessions_data }}

    System Resources:
    {{ system_resources }}

    Provide:
    1. Isolation distribution: How are isolation modes used across sessions?
    2. Resource conflicts: Any detected resource bottlenecks or conflicts?
    3. Parallel efficiency: 0.0-1.0 score of how well sessions run in parallel
    4. Session summaries: Brief description of what each session is doing
    5. Suggested optimizations: 3-5 recommendations for better orchestration

    {{ ctx.output_format }}
  "#
}

// ============================================================================
// Task Execution Pattern Analysis
// ============================================================================

// Analysis of task execution patterns (Make, Just, Cargo, etc.)
class TaskExecutionInsight {
  task_runner string @description("Detected task runner: make, just, cargo, npm, poetry, etc.")
  common_tasks string[] @description("Most frequently executed tasks")
  execution_patterns string[] @description("Detected patterns: sequential, parallel, cached, etc.")
  failure_rate float @description("0-1 ratio of failed task executions")
  optimization_opportunities string[] @description("Task execution optimization suggestions")
  bottlenecks string[] @description("Identified performance bottlenecks")
}

// Analyze task execution patterns in Maestro sessions
function AnalyzeTaskExecution(
  task_history: string,
  task_runner: string,
  execution_times: string
) -> TaskExecutionInsight {
  client CustomGPT5Mini
  prompt #"
    Analyze task execution patterns in Maestro:

    Task Runner: {{ task_runner }}

    Task History:
    {{ task_history }}

    Execution Times:
    {{ execution_times }}

    Provide:
    1. Common tasks: What tasks are run most frequently?
    2. Execution patterns: Sequential, parallel, cached, etc.
    3. Failure rate: 0.0-1.0 ratio of failed executions
    4. Bottlenecks: What's slowing down task execution?
    5. Optimization opportunities: 3-5 ways to speed up tasks

    {{ ctx.output_format }}
  "#
}

// ============================================================================
// DevContainer Configuration Analysis
// ============================================================================

// Analysis of devcontainer.json configuration
class DevContainerInsight {
  features string[] @description("Installed devcontainer features")
  optimizations string[] @description("Configuration optimization suggestions")
  security_concerns string[] @description("Potential security issues in configuration")
  resource_allocation string @description("CPU/memory allocation assessment")
  missing_tools string[] @description("Commonly needed tools that are missing")
}

// Analyze devcontainer configuration
function AnalyzeDevContainer(
  config_json: string,
  dockerfile_content: string,
  usage_pattern: string
) -> DevContainerInsight {
  client CustomGPT5Mini
  prompt #"
    Analyze this devcontainer configuration:

    devcontainer.json:
    {{ config_json }}

    Dockerfile:
    {{ dockerfile_content }}

    Usage Pattern:
    {{ usage_pattern }}

    Provide:
    1. Features: What devcontainer features are installed?
    2. Resource allocation: Is CPU/memory appropriately configured?
    3. Security concerns: Any security issues in the configuration?
    4. Missing tools: Common tools that should be added
    5. Optimizations: 3-5 configuration improvements

    {{ ctx.output_format }}
  "#
}

// ============================================================================
// Session Isolation Mode Recommendation
// ============================================================================

// Recommendation for best isolation mode for a given scenario
class IsolationModeRecommendation {
  recommended_mode string @description("Recommended isolation mode: clone, worktree, workspace, or direct")
  rationale string @description("Why this mode is recommended")
  tradeoffs string[] @description("Tradeoffs of the recommended mode")
  alternative_modes string[] @description("Alternative modes and when to use them")
  performance_impact string @description("Expected performance impact: minimal, moderate, significant")
}

// Recommend best isolation mode for a scenario
function RecommendIsolationMode(
  task_description: string,
  workspace_size: string,
  git_operations_needed: bool,
  resource_constraints: string
) -> IsolationModeRecommendation {
  client CustomGPT5Mini
  prompt #"
    Recommend the best Maestro isolation mode for this scenario:

    Task: {{ task_description }}
    Workspace Size: {{ workspace_size }}
    Git Operations Needed: {{ git_operations_needed }}
    Resource Constraints: {{ resource_constraints }}

    Available isolation modes:
    - clone: Full git clone (complete isolation, slower setup)
    - worktree: Git worktree (fast, shared git history)
    - workspace: Copy workspace files (no git, fastest)
    - direct: Mount workspace directly (no isolation, instant)

    Provide:
    1. Recommended mode: Which mode is best for this scenario?
    2. Rationale: Why is this mode the best choice?
    3. Tradeoffs: What are the downsides of this choice?
    4. Alternative modes: When would other modes be better?
    5. Performance impact: minimal, moderate, or significant

    {{ ctx.output_format }}
  "#
}

// ============================================================================
// Maestro API Integration Analysis
// ============================================================================

// Analysis of Maestro API usage and integration
class MaestroAPIInsight {
  endpoint_usage string[] @description("Most frequently used API endpoints")
  authentication_method string @description("Primary authentication method used")
  error_patterns string[] @description("Common API errors encountered")
  performance_metrics string @description("API performance assessment")
  integration_suggestions string[] @description("API integration improvement suggestions")
}

// Analyze Maestro API usage patterns
function AnalyzeMaestroAPI(
  api_logs: string,
  error_logs: string,
  endpoint_metrics: string
) -> MaestroAPIInsight {
  client CustomGPT5Mini
  prompt #"
    Analyze Maestro API usage:

    API Logs:
    {{ api_logs }}

    Error Logs:
    {{ error_logs }}

    Endpoint Metrics:
    {{ endpoint_metrics }}

    Provide:
    1. Endpoint usage: What endpoints are used most?
    2. Authentication method: How is the API authenticated?
    3. Error patterns: What errors occur frequently?
    4. Performance metrics: How well is the API performing?
    5. Integration suggestions: 3-5 improvements for API usage

    {{ ctx.output_format }}
  "#
}

// ============================================================================
// Test Suite Analysis for Maestro
// ============================================================================

// Analysis of Maestro test suite effectiveness
class MaestroTestInsight {
  test_types string[] @description("Types of tests: unit, integration, e2e, snapshot, etc.")
  coverage_gaps string[] @description("Areas with insufficient test coverage")
  flaky_tests string[] @description("Tests that fail intermittently")
  test_performance string @description("Test suite execution time assessment")
  improvement_suggestions string[] @description("Test suite improvement recommendations")
}

// Analyze Maestro test suite
function AnalyzeMaestroTests(
  test_results: string,
  coverage_report: string,
  test_structure: string
) -> MaestroTestInsight {
  client CustomGPT5
  prompt #"
    Analyze the Maestro test suite:

    Test Results:
    {{ test_results }}

    Coverage Report:
    {{ coverage_report }}

    Test Structure:
    {{ test_structure }}

    Provide:
    1. Test types: What types of tests are present?
    2. Coverage gaps: What areas lack testing?
    3. Flaky tests: Which tests fail intermittently?
    4. Test performance: How long does the suite take to run?
    5. Improvement suggestions: 4-6 ways to improve the test suite

    {{ ctx.output_format }}
  "#
}

// ============================================================================
// TESTS - Real-world Maestro scenarios
// ============================================================================

// Test: Analyze active development session
test analyze_active_maestro_session {
  functions [AnalyzeMaestroSession]
  args {
    session_id "maestro-abc123"
    isolation_mode "worktree"
    task_history #"
      [10:00] cargo build - SUCCESS (2.3s)
      [10:05] cargo test - SUCCESS (15.4s)
      [10:10] make lint - SUCCESS (3.1s)
      [10:15] cargo build - SUCCESS (1.8s)
      [10:20] cargo test - FAILED (12.7s)
      [10:22] cargo test - SUCCESS (13.1s)
      [10:30] make ci - SUCCESS (45.2s)
    "#
    execution_time "35 minutes"
    container_logs #"
      [INFO] Container started successfully
      [INFO] Claude Code initialized
      [INFO] Workspace mounted at /workspace
      [INFO] Running cargo build
      [INFO] Build completed successfully
      [INFO] Test suite running...
      [WARN] Test 'integration::test_docker' failed
      [INFO] Fixed test issue
      [INFO] All tests passing
    "#
  }
}

// Test: Analyze multi-session orchestration
test analyze_multi_maestro_sessions {
  functions [AnalyzeMultiSession]
  args {
    sessions_data #"
      Session 1 (worktree): maestro-cli feature development - ACTIVE
      Session 2 (clone): maestro-api bug investigation - ACTIVE
      Session 3 (workspace): documentation updates - IDLE
      Session 4 (direct): quick testing - STOPPED
    "#
    total_sessions 4
    system_resources #"
      CPU: 65% (16 cores)
      Memory: 24GB / 32GB used
      Docker: 4 containers running
      Disk I/O: moderate activity
    "#
  }
}

// Test: Recommend isolation mode for large refactoring
test recommend_isolation_for_refactoring {
  functions [RecommendIsolationMode]
  args {
    task_description "Large-scale refactoring of maestro-cli architecture to hexagonal pattern"
    workspace_size "250MB, 1200 files"
    git_operations_needed true
    resource_constraints "32GB RAM, SSD, moderate CPU"
  }
}

// Test: Analyze test suite with gaps
test analyze_maestro_test_gaps {
  functions [AnalyzeMaestroTests]
  args {
    test_results #"
      Unit tests: 245 passed, 3 failed
      Integration tests: 42 passed, 1 skipped
      E2E tests: 15 passed
      Snapshot tests: 67 passed
      Total time: 3m 42s
    "#
    coverage_report #"
      maestro-cli/src/commands: 87%
      maestro-cli/src/docker: 65%
      maestro-cli/src/isolation: 42%
      maestro-api/src/handlers: 91%
      maestro-runtime: 38%
    "#
    test_structure #"
      tests/unit/ - 245 tests
      tests/integration/ - 42 tests
      tests/e2e/ - 15 tests
      specs/*/test_*.rs - 67 snapshot tests
    "#
  }
}

// Test: Analyze task execution bottlenecks
test analyze_maestro_task_bottlenecks {
  functions [AnalyzeTaskExecution]
  args {
    task_history #"
      make build (avg: 45s) - run 15 times - 3 failures
      make test (avg: 2m 15s) - run 22 times - 1 failure
      make lint (avg: 8s) - run 30 times - 0 failures
      make fmt (avg: 2s) - run 12 times - 0 failures
      cargo nextest (avg: 1m 30s) - run 8 times - 2 failures
    "#
    task_runner "make"
    execution_times #"
      Total task time: 1h 23m
      Parallelizable: ~35% of tasks
      Cache hits: 45%
      Average wait time: 3.2s between tasks
    "#
  }
}

// Test: Analyze devcontainer configuration
test analyze_maestro_devcontainer {
  functions [AnalyzeDevContainer]
  args {
    config_json #"{
      "name": "Maestro Dev",
      "features": {
        "rust": "latest",
        "docker-in-docker": "latest"
      },
      "customizations": {
        "vscode": {
          "extensions": ["rust-lang.rust-analyzer"]
        }
      },
      "mounts": ["type=bind,src=/var/run/docker.sock,dst=/var/run/docker.sock"]
    }"#
    dockerfile_content #"
      FROM rust:1.83-slim
      RUN apt-get update && apt-get install -y git docker-cli
      WORKDIR /workspace
    "#
    usage_pattern "Heavy Docker usage, frequent cargo builds, occasional K8s operations"
  }
}

// Test: Edge case - stale session
test analyze_stale_maestro_session {
  functions [AnalyzeMaestroSession]
  args {
    session_id "maestro-old789"
    isolation_mode "clone"
    task_history #"
      [3 days ago] cargo build - SUCCESS
      [3 days ago] Initial exploration
      [No activity since]
    "#
    execution_time "20 minutes (3 days ago)"
    container_logs #"
      [INFO] Container stopped
      [WARN] Session idle for 72+ hours
    "#
  }
}

// Test: Edge case - resource-constrained environment
test recommend_isolation_low_resources {
  functions [RecommendIsolationMode]
  args {
    task_description "Quick bug fix in maestro-api"
    workspace_size "180MB, 800 files"
    git_operations_needed false
    resource_constraints "8GB RAM (6GB used), HDD, limited CPU"
  }
}
