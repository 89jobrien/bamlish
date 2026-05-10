// Multi-role branch analysis - Council of Perspectives
//
// Provides comprehensive insights by combining multiple analytical perspectives:
// - Core Council: Strict Critic, Creative Explorer, General Analyst
// - Extended Council: + Security, Performance, Maintainability, Product/UX
//
// Meta-analyst synthesizes all perspectives using dialectic approach.

// ============================================================================
// SHARED CITED FINDING TYPE
// ============================================================================

// An observation grounded in specific evidence from the input
class CitedFinding {
  finding string @description("The observation, risk, recommendation, or concern")
  source string @description("Structured source reference. Use one of these formats: file path with symbol and line (e.g. crates/kg/src/model.rs::BranchInsightNode:48), commit hash (e.g. commit::8e16d71), session name (e.g. session::on-demand-ai-analysis), BAML field (e.g. baml::CouncilInsight.meta_summary), or URL (e.g. https://...)")
}

// ============================================================================
// CORE COUNCIL ROLE CLASSES
// ============================================================================

// Strict Critic - Conservative, risk-focused analysis
class StrictCriticInsight {
  role_name string @description("Always 'strict_critic'")
  health_score float @description("Conservative 0-1 health score - flags any risk or debt")
  summary string @description("Critical assessment of branch state and risks")
  key_observations CitedFinding[] @description("Main concerns from strict perspective, each citing specific evidence")
  recommendations CitedFinding[] @description("Risk mitigation and quality improvement actions, each citing what prompted it")

  risks_identified CitedFinding[] @description("Potential risks, anti-patterns, technical debt with evidence")
  code_smells CitedFinding[] @description("Code quality issues detected with file/code evidence")
  compliance_concerns CitedFinding[] @description("Standards violations, missing tests, poor practices with evidence")
}

// Creative Explorer - Innovation-focused, optimistic analysis
class CreativeExplorerInsight {
  role_name string @description("Always 'creative_explorer'")
  health_score float @description("Optimistic 0-1 score - rewards innovation and experimentation")
  summary string @description("Enthusiastic assessment focusing on potential and innovation")
  key_observations CitedFinding[] @description("Novel approaches and creative solutions observed, each citing specific evidence")
  recommendations CitedFinding[] @description("Ways to amplify innovation and explore opportunities, each citing what prompted it")

  innovation_opportunities CitedFinding[] @description("Promising new directions and creative patterns with evidence")
  architectural_potential CitedFinding[] @description("Interesting architectural possibilities with evidence")
  experimental_value string @description("Assessment of exploratory/experimental work value")
}

// General Analyst - Balanced, evidence-based analysis
class GeneralAnalystInsight {
  role_name string @description("Always 'general_analyst'")
  health_score float @description("Balanced 0-1 score based on objective evidence")
  summary string @description("Neutral, evidence-based assessment of branch state")
  key_observations CitedFinding[] @description("Factual observations about development activity, each citing specific evidence")
  recommendations CitedFinding[] @description("Practical, balanced action items, each citing what prompted it")

  progress_indicators CitedFinding[] @description("Objective metrics of forward progress with evidence")
  work_patterns CitedFinding[] @description("Observable development patterns with evidence (TDD, refactoring, etc)")
}

// ============================================================================
// EXTENDED COUNCIL ROLE CLASSES
// ============================================================================

// Security Reviewer - Security-focused analysis
class SecurityReviewerInsight {
  role_name string @description("Always 'security_reviewer'")
  health_score float @description("Security-focused 0-1 score")
  summary string @description("Security assessment summary")
  key_observations CitedFinding[] @description("Security-relevant observations, each citing specific evidence")
  recommendations CitedFinding[] @description("Security improvement actions, each citing what prompted it")

  vulnerabilities_found CitedFinding[] @description("Potential security issues identified with evidence")
  auth_concerns CitedFinding[] @description("Authentication/authorization issues with evidence")
  data_exposure_risks CitedFinding[] @description("Potential data leakage or exposure risks with evidence")
}

// Performance Analyst - Performance and scalability analysis
class PerformanceAnalystInsight {
  role_name string @description("Always 'performance_analyst'")
  health_score float @description("Performance-focused 0-1 score")
  summary string @description("Performance assessment summary")
  key_observations CitedFinding[] @description("Performance-relevant observations, each citing specific evidence")
  recommendations CitedFinding[] @description("Performance optimization actions, each citing what prompted it")

  potential_bottlenecks CitedFinding[] @description("Identified performance bottlenecks with evidence")
  optimization_opportunities CitedFinding[] @description("Specific optimization suggestions with evidence")
  scalability_concerns CitedFinding[] @description("Scalability limitations detected with evidence")
}

// Maintainability Assessor - Code maintainability analysis
class MaintainabilityAssessorInsight {
  role_name string @description("Always 'maintainability_assessor'")
  health_score float @description("Maintainability-focused 0-1 score")
  summary string @description("Maintainability assessment summary")
  key_observations CitedFinding[] @description("Maintainability-relevant observations, each citing specific evidence")
  recommendations CitedFinding[] @description("Maintainability improvement actions, each citing what prompted it")

  complexity_concerns CitedFinding[] @description("High complexity areas needing simplification with evidence")
  documentation_gaps CitedFinding[] @description("Missing or inadequate documentation with evidence")
  testability_issues CitedFinding[] @description("Code that's hard to test or poorly tested with evidence")
}

// Product/UX Analyst - User-facing impact analysis
class ProductUXAnalystInsight {
  role_name string @description("Always 'product_ux_analyst'")
  health_score float @description("Product/UX-focused 0-1 score")
  summary string @description("Product and UX impact assessment summary")
  key_observations CitedFinding[] @description("User-facing observations, each citing specific evidence")
  recommendations CitedFinding[] @description("Product and UX improvement actions, each citing what prompted it")

  user_impact string @description("How changes affect end users")
  feature_completeness CitedFinding[] @description("Feature completion status and gaps with evidence")
  ux_concerns CitedFinding[] @description("User experience issues or risks with evidence")
}

// ============================================================================
// COUNCIL INSIGHT AGGREGATION
// ============================================================================

// Complete council insight combining all perspectives + meta-synthesis
class CouncilInsight {
  branch_name string @description("Name of the branch analyzed")
  council_mode string @description("core or extensive")

  // Multi-dimensional health scores
  strict_health_score float @description("Strict Critic's conservative assessment")
  creative_health_score float @description("Creative Explorer's optimistic assessment")
  general_health_score float @description("General Analyst's balanced assessment")
  security_health_score float? @description("Security Reviewer's score (extended only)")
  performance_health_score float? @description("Performance Analyst's score (extended only)")
  maintainability_health_score float? @description("Maintainability Assessor's score (extended only)")
  product_ux_health_score float? @description("Product/UX Analyst's score (extended only)")
  meta_health_score float @description("Meta-analyst's dialectic synthesis score")

  // Meta-synthesis (always shown)
  synthesis_summary string @description("Unified summary integrating all perspectives")
  areas_of_consensus CitedFinding[] @description("Points where all roles strongly agree, each citing the specific evidence")
  areas_of_tension CitedFinding[] @description("Disagreements with dialectic resolution, each citing the evidence on both sides")
  balanced_recommendations CitedFinding[] @description("Synthesized action items considering all views, each citing evidence")

  // Individual role insights (for detailed/expandable mode)
  strict_insight StrictCriticInsight? @description("Full strict critic analysis")
  creative_insight CreativeExplorerInsight? @description("Full creative explorer analysis")
  general_insight GeneralAnalystInsight? @description("Full general analyst analysis")
  security_insight SecurityReviewerInsight? @description("Full security review (extended)")
  performance_insight PerformanceAnalystInsight? @description("Full performance analysis (extended)")
  maintainability_insight MaintainabilityAssessorInsight? @description("Full maintainability analysis (extended)")
  product_ux_insight ProductUXAnalystInsight? @description("Full product/UX analysis (extended)")

  // Code structure from GKG (inherited from UnifiedAdapter)
  modified_components string[] @description("Key components/modules modified")
  architectural_impact string @description("How branch affects system architecture")
}

// ============================================================================
// CORE COUNCIL ANALYSIS FUNCTIONS
// ============================================================================

// Strict Critic - Conservative, risk-focused analysis
function AnalyzeBranch_StrictCritic(
  branch_name: string,
  commits: string,
  sessions: string,
  commit_count: int,
  session_count: int,
  gkg_definitions: string,
  gkg_references: string,
  gkg_repo_map: string,
  files_changed: string,
  git_diff: string
) -> StrictCriticInsight {
  client CustomGPT5Mini
  prompt #"
    You are a STRICT CODE CRITIC reviewing this branch with high standards.
    Your role: identify risks, technical debt, anti-patterns, and quality issues.
    Be conservative - flag anything that could cause problems.

    Branch: {{ branch_name }}
    Commits: {{ commit_count }}, Sessions: {{ session_count }}

    Recent Commits:
    {{ commits }}

    Claude Sessions:
    {{ sessions }}

    Files Changed:
    {{ files_changed }}

    {% if git_diff %}
    Git Diff:
    {{ git_diff }}
    {% endif %}

    Code Structure (GKG):
    Definitions: {{ gkg_definitions }}
    References: {{ gkg_references }}
    Repo Map: {{ gkg_repo_map }}

    For each finding, cite using structured source format:
    - Code location: path/to/file.rs::FunctionOrStruct:line_number
    - Commit: commit::short_sha
    - Session: session::session-name
    - URL: https://...
    Use the most specific format available.

    Analyze from STRICT PERSPECTIVE:

    1. Health Score (0.0-1.0): Be conservative
       - 0.9+: Exceptional quality, no concerns
       - 0.7-0.8: Good but with minor issues
       - 0.5-0.6: Significant concerns
       - <0.5: Major problems or risks

    2. Summary: What concerns you most about this branch?

    3. Key Observations: Critical findings from your strict review

    4. Risks Identified: Specific risks, anti-patterns, or technical debt

    5. Code Smells: Quality issues in code structure or patterns

    6. Compliance Concerns: Missing tests, poor practices, standard violations

    7. Recommendations: How to mitigate risks and improve quality

    {{ ctx.output_format }}
  "#
}

// Creative Explorer - Innovation-focused, optimistic analysis
function AnalyzeBranch_CreativeExplorer(
  branch_name: string,
  commits: string,
  sessions: string,
  commit_count: int,
  session_count: int,
  gkg_definitions: string,
  gkg_references: string,
  gkg_repo_map: string,
  files_changed: string,
  git_diff: string
) -> CreativeExplorerInsight {
  client CustomGPT5Mini
  prompt #"
    You are a CREATIVE EXPLORER analyzing this branch with optimism.
    Your role: identify innovation, creative solutions, and promising directions.
    Be enthusiastic - celebrate experimentation and novel approaches.

    Branch: {{ branch_name }}
    Commits: {{ commit_count }}, Sessions: {{ session_count }}

    Recent Commits:
    {{ commits }}

    Claude Sessions:
    {{ sessions }}

    Files Changed:
    {{ files_changed }}

    {% if git_diff %}
    Git Diff:
    {{ git_diff }}
    {% endif %}

    Code Structure (GKG):
    Definitions: {{ gkg_definitions }}
    References: {{ gkg_references }}
    Repo Map: {{ gkg_repo_map }}

    For each finding, cite using structured source format:
    - Code location: path/to/file.rs::FunctionOrStruct:line_number
    - Commit: commit::short_sha
    - Session: session::session-name
    - URL: https://...
    Use the most specific format available.

    Analyze from CREATIVE PERSPECTIVE:

    1. Health Score (0.0-1.0): Be optimistic, reward innovation
       - 0.9+: Exciting innovation with clear value
       - 0.7-0.8: Solid creative work
       - 0.5-0.6: Some interesting ideas
       - <0.5: Little innovation or exploration

    2. Summary: What excites you most about this branch?

    3. Key Observations: Creative solutions and innovative approaches you noticed

    4. Innovation Opportunities: Novel patterns or creative directions

    5. Architectural Potential: Promising architectural possibilities

    6. Experimental Value: Why this exploratory work matters

    7. Recommendations: How to amplify innovation and explore opportunities

    {{ ctx.output_format }}
  "#
}

// General Analyst - Balanced, evidence-based analysis
function AnalyzeBranch_GeneralAnalyst(
  branch_name: string,
  commits: string,
  sessions: string,
  commit_count: int,
  session_count: int,
  gkg_definitions: string,
  gkg_references: string,
  gkg_repo_map: string,
  files_changed: string,
  git_diff: string
) -> GeneralAnalystInsight {
  client CustomGPT5Mini
  prompt #"
    You are a GENERAL ANALYST providing balanced, objective analysis.
    Your role: provide evidence-based assessment without bias.
    Be neutral - base conclusions on observable facts.

    Branch: {{ branch_name }}
    Commits: {{ commit_count }}, Sessions: {{ session_count }}

    Recent Commits:
    {{ commits }}

    Claude Sessions:
    {{ sessions }}

    Files Changed:
    {{ files_changed }}

    {% if git_diff %}
    Git Diff:
    {{ git_diff }}
    {% endif %}

    Code Structure (GKG):
    Definitions: {{ gkg_definitions }}
    References: {{ gkg_references }}
    Repo Map: {{ gkg_repo_map }}

    For each finding, cite using structured source format:
    - Code location: path/to/file.rs::FunctionOrStruct:line_number
    - Commit: commit::short_sha
    - Session: session::session-name
    - URL: https://...
    Use the most specific format available.

    Analyze from NEUTRAL PERSPECTIVE:

    1. Health Score (0.0-1.0): Evidence-based assessment
       - 0.9+: Strong activity, clear progress, good patterns
       - 0.7-0.8: Normal healthy development
       - 0.5-0.6: Some concerns in activity or patterns
       - <0.5: Stale or problematic indicators

    2. Summary: Factual assessment of branch state

    3. Key Observations: Objective observations about development

    4. Progress Indicators: Measurable signs of forward progress

    5. Work Patterns: Observable patterns (TDD, refactoring, iteration, etc)

    6. Recommendations: Practical, balanced next steps

    {{ ctx.output_format }}
  "#
}

// ============================================================================
// EXTENDED COUNCIL ANALYSIS FUNCTIONS
// ============================================================================

// Security Reviewer - Security-focused analysis
function AnalyzeBranch_SecurityReviewer(
  branch_name: string,
  commits: string,
  sessions: string,
  commit_count: int,
  session_count: int,
  gkg_definitions: string,
  gkg_references: string,
  gkg_repo_map: string,
  files_changed: string,
  git_diff: string
) -> SecurityReviewerInsight {
  client CustomGPT5Mini
  prompt #"
    You are a SECURITY REVIEWER analyzing this branch for security issues.
    Your role: identify vulnerabilities, authentication issues, and data exposure risks.
    Be thorough - security is critical.

    Branch: {{ branch_name }}
    Commits: {{ commit_count }}, Sessions: {{ session_count }}

    Recent Commits:
    {{ commits }}

    Files Changed:
    {{ files_changed }}

    {% if git_diff %}
    Git Diff:
    {{ git_diff }}
    {% endif %}

    Code Structure (GKG):
    Definitions: {{ gkg_definitions }}
    References: {{ gkg_references }}

    For each finding, cite using structured source format:
    - Code location: path/to/file.rs::FunctionOrStruct:line_number
    - Commit: commit::short_sha
    - Session: session::session-name
    - URL: https://...
    Use the most specific format available.

    Analyze from SECURITY PERSPECTIVE:

    1. Health Score: Security risk assessment (0.0 = critical risks, 1.0 = secure)

    2. Summary: Overall security posture of this branch

    3. Vulnerabilities Found: Potential security issues (injection, XSS, auth bypass, etc)

    4. Auth Concerns: Authentication/authorization weaknesses

    5. Data Exposure Risks: Sensitive data handling issues

    6. Recommendations: How to address security concerns

    {{ ctx.output_format }}
  "#
}

// Performance Analyst - Performance and scalability analysis
function AnalyzeBranch_PerformanceAnalyst(
  branch_name: string,
  commits: string,
  sessions: string,
  commit_count: int,
  session_count: int,
  gkg_definitions: string,
  gkg_references: string,
  gkg_repo_map: string,
  files_changed: string,
  git_diff: string
) -> PerformanceAnalystInsight {
  client CustomGPT5Mini
  prompt #"
    You are a PERFORMANCE ANALYST reviewing this branch for performance issues.
    Your role: identify bottlenecks, optimization opportunities, and scalability concerns.
    Be proactive - catch performance issues early.

    Branch: {{ branch_name }}
    Commits: {{ commit_count }}, Sessions: {{ session_count }}

    Recent Commits:
    {{ commits }}

    Files Changed:
    {{ files_changed }}

    {% if git_diff %}
    Git Diff:
    {{ git_diff }}
    {% endif %}

    Code Structure (GKG):
    Definitions: {{ gkg_definitions }}
    References: {{ gkg_references }}

    For each finding, cite using structured source format:
    - Code location: path/to/file.rs::FunctionOrStruct:line_number
    - Commit: commit::short_sha
    - Session: session::session-name
    - URL: https://...
    Use the most specific format available.

    Analyze from PERFORMANCE PERSPECTIVE:

    1. Health Score: Performance quality (0.0 = serious issues, 1.0 = well optimized)

    2. Summary: Overall performance assessment

    3. Potential Bottlenecks: Performance hotspots or inefficiencies

    4. Optimization Opportunities: Specific improvements possible

    5. Scalability Concerns: How code will scale under load

    6. Recommendations: Performance improvement actions

    {{ ctx.output_format }}
  "#
}

// ============================================================================
// META-SYNTHESIS FUNCTION
// ============================================================================

// Synthesizes all council perspectives into unified insight
function SynthesizeCouncilInsights(
  branch_name: string,
  council_mode: string,
  strict_insight: string,
  creative_insight: string,
  general_insight: string,
  security_insight: string?,
  performance_insight: string?,
  maintainability_insight: string?,
  product_ux_insight: string?
) -> CouncilInsight {
  client CustomGPT5
  prompt #"
    You are a META-ANALYST synthesizing diverse perspectives on a branch analysis.
    Your role: create dialectic synthesis that honors all viewpoints.

    Branch: {{ branch_name }}
    Council Mode: {{ council_mode }}

    STRICT CRITIC SAYS:
    {{ strict_insight }}

    CREATIVE EXPLORER SAYS:
    {{ creative_insight }}

    GENERAL ANALYST SAYS:
    {{ general_insight }}

    {% if security_insight %}
    SECURITY REVIEWER SAYS:
    {{ security_insight }}
    {% endif %}

    {% if performance_insight %}
    PERFORMANCE ANALYST SAYS:
    {{ performance_insight }}
    {% endif %}

    {% if maintainability_insight %}
    MAINTAINABILITY ASSESSOR SAYS:
    {{ maintainability_insight }}
    {% endif %}

    {% if product_ux_insight %}
    PRODUCT/UX ANALYST SAYS:
    {{ product_ux_insight }}
    {% endif %}

    Create DIALECTIC SYNTHESIS:

    1. Extract Multi-Dimensional Scores: Pull health scores from each role's insight

    2. Meta Health Score (0.0-1.0): Your synthesized assessment considering all perspectives

    3. Synthesis Summary: Unified summary integrating all viewpoints (2-3 sentences)

    4. Areas of Consensus: Where all/most roles agree.
       For each area, cite the specific evidence (commit hash as commit::SHA, file as path::symbol:line, session as session::name, or URL) that all roles pointed to.

    5. Areas of Tension: Where roles disagree - show BOTH sides with dialectic resolution.
       For each tension, cite the specific evidence that created the disagreement.
       Source: the commit/file/session that prompted the disagreement.
       Example: "The Strict Critic correctly identifies X risk (conservative view),
       AND the Creative Explorer correctly sees Y opportunity (optimistic view),
       suggesting Z balanced approach (synthesis)"

    6. Balanced Recommendations: Action items synthesized from all perspectives.
       For each recommendation, cite the specific evidence (commit, file, session) that supports it.

    7. Modified Components: Extract from insights

    8. Architectural Impact: Synthesize architectural observations

    Preserve nuance. Don't oversimplify disagreements. Show the wisdom in each view.

    {{ ctx.output_format }}
  "#
}

// ============================================================================
// TEST CASES - CORE COUNCIL
// ============================================================================

// Test: Active feature branch with good practices
test core_council_healthy_feature {
  functions [AnalyzeBranch_StrictCritic, AnalyzeBranch_CreativeExplorer, AnalyzeBranch_GeneralAnalyst]
  args {
    branch_name "feature/user-authentication"
    commits #"
      feat: add JWT authentication middleware (2 days ago)
      feat: implement token refresh endpoint (1 day ago)
      test: add comprehensive auth tests (12h ago)
      docs: document authentication flow (6h ago)
    "#
    sessions #"
      JWT design and implementation (2 days ago)
      Testing and edge case handling (10h ago)
    "#
    commit_count 4
    session_count 2
    gkg_definitions "function verify_token in src/auth/jwt.rs:45-67"
    gkg_references "src/api/users.rs:23 -> verify_token (calls)"
    gkg_repo_map "src/auth/ (jwt.rs, middleware.rs)"
    files_changed "src/auth/jwt.rs (+120), tests/auth_test.rs (+156)"
    git_diff ""
  }
}

// Test: Stale experimental branch
test core_council_stale_experiment {
  functions [AnalyzeBranch_StrictCritic, AnalyzeBranch_CreativeExplorer, AnalyzeBranch_GeneralAnalyst]
  args {
    branch_name "experiment/graphql-spike"
    commits #"
      WIP: GraphQL schema setup (2 months ago)
      Try resolvers (2 months ago)
    "#
    sessions #"
      GraphQL exploration (2 months ago)
    "#
    commit_count 2
    session_count 1
    gkg_definitions "No code definitions found"
    gkg_references "No code references found"
    gkg_repo_map "experiment/ (schema.graphql)"
    files_changed "experiment/schema.graphql (+45)"
    git_diff ""
  }
}

// Test: Refactoring with architectural changes
test core_council_major_refactor {
  functions [AnalyzeBranch_StrictCritic, AnalyzeBranch_CreativeExplorer, AnalyzeBranch_GeneralAnalyst]
  args {
    branch_name "refactor/hexagonal-architecture"
    commits #"
      refactor: extract domain models (3 days ago)
      refactor: create port interfaces (2 days ago)
      refactor: implement adapters (1 day ago)
      test: update all tests (12h ago)
    "#
    sessions #"
      Hexagonal architecture planning (4 days ago)
      Implementation and testing (1 day ago)
    "#
    commit_count 4
    session_count 2
    gkg_definitions #"
      trait DatabasePort in src/domain/ports/database.rs:8-25
      struct PostgresAdapter in src/adapters/postgres.rs:15-22
    "#
    gkg_references "src/repositories/users.rs:45 -> DatabasePort (calls)"
    gkg_repo_map "src/domain/ports/, src/adapters/"
    files_changed #"
      src/domain/ports/database.rs (+87)
      src/adapters/postgres.rs (+245)
      src/repositories/ (refactored)
    "#
    git_diff ""
  }
}

// ============================================================================
// INDIVIDUAL ROLE TESTS - All Roles
// ============================================================================

// Test: Strict Critic on security vulnerability fix
test strict_critic_security_fix {
  functions [AnalyzeBranch_StrictCritic]
  args {
    branch_name "hotfix/sql-injection"
    commits #"
      fix: replace string concatenation with parameterized queries (2h ago)
      test: add SQL injection attack tests (1h ago)
      docs: update security guidelines (30m ago)
    "#
    sessions #"
      Emergency security fix (2h ago)
    "#
    commit_count 3
    session_count 1
    gkg_definitions "function execute_query in src/db/queries.rs:45-67"
    gkg_references "src/api/users.rs:89 -> execute_query (calls)"
    gkg_repo_map "src/db/ (queries.rs, connection.rs)"
    files_changed "src/db/queries.rs (+67, -45)"
    git_diff ""
  }
}

// Test: Creative Explorer on experimental feature
test creative_explorer_innovation {
  functions [AnalyzeBranch_CreativeExplorer]
  args {
    branch_name "experiment/webassembly-runtime"
    commits #"
      WIP: WASM runtime spike (1 week ago)
      feat: basic WASM module loading (5 days ago)
      feat: JavaScript interop layer (3 days ago)
      experiment: plugin system prototype (1 day ago)
    "#
    sessions #"
      WASM exploration and research (1 week ago)
      Plugin architecture design (3 days ago)
    "#
    commit_count 4
    session_count 2
    gkg_definitions "struct WasmRuntime in src/wasm/runtime.rs:15-45"
    gkg_references "src/plugins/loader.rs:23 -> WasmRuntime (instantiates)"
    gkg_repo_map "src/wasm/ (runtime.rs, interop.rs), src/plugins/"
    files_changed "src/wasm/ (+345), src/plugins/ (+189)"
    git_diff ""
  }
}

// Test: General Analyst on refactoring branch
test general_analyst_refactoring {
  functions [AnalyzeBranch_GeneralAnalyst]
  args {
    branch_name "refactor/extract-business-logic"
    commits #"
      refactor: move validation to domain layer (3 days ago)
      refactor: extract service interfaces (2 days ago)
      test: update unit tests for new structure (1 day ago)
      refactor: clean up deprecated code (12h ago)
    "#
    sessions #"
      Refactoring planning (4 days ago)
      Testing and cleanup (1 day ago)
    "#
    commit_count 4
    session_count 2
    gkg_definitions #"
      trait ValidationService in src/domain/validation.rs:10-25
      struct UserValidator in src/domain/validators/user.rs:15-89
    "#
    gkg_references "src/api/users.rs:34 -> ValidationService (uses)"
    gkg_repo_map "src/domain/validation.rs, src/domain/validators/"
    files_changed "src/domain/ (+267), src/api/ (-123)"
    git_diff ""
  }
}

// Test: Security Reviewer on authentication implementation
test security_reviewer_auth_implementation {
  functions [AnalyzeBranch_SecurityReviewer]
  args {
    branch_name "feature/oauth2-implementation"
    commits #"
      feat: OAuth2 authorization code flow (3 days ago)
      feat: token refresh mechanism (2 days ago)
      security: add PKCE support (1 day ago)
      security: implement CSRF protection (12h ago)
    "#
    sessions #"
      OAuth2 security considerations (3 days ago)
      PKCE and CSRF implementation (1 day ago)
    "#
    commit_count 4
    session_count 2
    gkg_definitions #"
      struct OAuth2Client in src/auth/oauth.rs:20-45
      function verify_csrf_token in src/auth/csrf.rs:15-30
    "#
    gkg_references "src/api/auth.rs:56 -> verify_csrf_token (calls)"
    gkg_repo_map "src/auth/ (oauth.rs, csrf.rs, tokens.rs)"
    files_changed "src/auth/ (+456)"
    git_diff ""
  }
}

// Test: Performance Analyst on optimization work
test performance_analyst_optimization {
  functions [AnalyzeBranch_PerformanceAnalyst]
  args {
    branch_name "perf/database-query-optimization"
    commits #"
      perf: add database connection pooling (3 days ago)
      perf: implement query result caching (2 days ago)
      perf: optimize N+1 queries with joins (1 day ago)
      perf: add database indexes (12h ago)
    "#
    sessions #"
      Performance profiling and analysis (4 days ago)
      Query optimization implementation (1 day ago)
    "#
    commit_count 4
    session_count 2
    gkg_definitions #"
      struct ConnectionPool in src/db/pool.rs:15-45
      struct QueryCache in src/db/cache.rs:20-67
    "#
    gkg_references "src/repositories/users.rs:34 -> ConnectionPool (uses)"
    gkg_repo_map "src/db/ (pool.rs, cache.rs, indexes.sql)"
    files_changed "src/db/ (+234), migrations/ (+45)"
    git_diff ""
  }
}

// ============================================================================
// CORE COUNCIL INTEGRATION TESTS
// ============================================================================

// Test: All core roles on same problematic branch
test core_council_problematic_branch {
  functions [AnalyzeBranch_StrictCritic, AnalyzeBranch_CreativeExplorer, AnalyzeBranch_GeneralAnalyst]
  args {
    branch_name "feature/rushed-implementation"
    commits #"
      WIP: quick implementation (1 week ago)
      fix: patch critical bug (6 days ago)
      fix: another bug (5 days ago)
      TODO: cleanup needed (4 days ago)
      fix: revert bad change (3 days ago)
    "#
    sessions #"
      Emergency implementation (1 week ago)
      Bug fixing marathon (5 days ago)
    "#
    commit_count 5
    session_count 2
    gkg_definitions "function hacky_workaround in src/utils/temp.rs:15-89"
    gkg_references "Scattered references across 15 files"
    gkg_repo_map "src/utils/temp.rs (temporary code), src/ (various files)"
    files_changed "Multiple files with small patches (+234, -156)"
    git_diff ""
  }
}

// Test: All core roles on exemplary feature branch
test core_council_exemplary_feature {
  functions [AnalyzeBranch_StrictCritic, AnalyzeBranch_CreativeExplorer, AnalyzeBranch_GeneralAnalyst]
  args {
    branch_name "feature/payment-processing"
    commits #"
      docs: payment processing design document (1 week ago)
      feat: payment gateway integration (6 days ago)
      test: comprehensive payment tests (5 days ago)
      feat: refund workflow (4 days ago)
      test: edge case handling (3 days ago)
      docs: API documentation (2 days ago)
      refactor: extract payment strategies (1 day ago)
    "#
    sessions #"
      Payment system architecture (1 week ago)
      Implementation and testing (5 days ago)
      Refactoring and polish (1 day ago)
    "#
    commit_count 7
    session_count 3
    gkg_definitions #"
      trait PaymentGateway in src/payments/gateway.rs:10-35
      struct StripeAdapter in src/payments/stripe.rs:15-89
      struct RefundService in src/payments/refunds.rs:20-67
    "#
    gkg_references #"
      src/api/checkout.rs:45 -> PaymentGateway (uses)
      src/api/refunds.rs:23 -> RefundService (uses)
    "#
    gkg_repo_map "src/payments/ (gateway.rs, stripe.rs, refunds.rs), tests/payments/"
    files_changed "src/payments/ (+567), tests/payments/ (+345), docs/ (+123)"
    git_diff ""
  }
}

// ============================================================================
// EXTENDED COUNCIL INTEGRATION TESTS
// ============================================================================

// Test: Extended council on production-ready feature
test extended_council_production_feature {
  functions [
    AnalyzeBranch_StrictCritic,
    AnalyzeBranch_CreativeExplorer,
    AnalyzeBranch_GeneralAnalyst,
    AnalyzeBranch_SecurityReviewer,
    AnalyzeBranch_PerformanceAnalyst
  ]
  args {
    branch_name "feature/user-dashboard"
    commits #"
      feat: dashboard layout and routing (5 days ago)
      feat: data visualization components (4 days ago)
      perf: optimize data fetching with pagination (3 days ago)
      security: add authorization checks (2 days ago)
      test: comprehensive integration tests (1 day ago)
      docs: dashboard documentation (12h ago)
    "#
    sessions #"
      Dashboard design and planning (6 days ago)
      Implementation and optimization (3 days ago)
      Security and testing (1 day ago)
    "#
    commit_count 6
    session_count 3
    gkg_definitions #"
      component Dashboard in src/ui/dashboard.tsx:15-89
      hook useDashboardData in src/hooks/dashboard.ts:10-45
      function authorizeAccess in src/auth/permissions.ts:20-35
    "#
    gkg_references #"
      src/ui/app.tsx:56 -> Dashboard (renders)
      src/api/dashboard.ts:34 -> authorizeAccess (calls)
    "#
    gkg_repo_map #"
      src/ui/dashboard/ (layout, widgets, charts)
      src/hooks/ (dashboard.ts, useAuth.ts)
      src/auth/permissions.ts
    "#
    files_changed "src/ui/dashboard/ (+678), src/hooks/ (+123), tests/ (+456)"
    git_diff ""
  }
}

// ============================================================================
// META-SYNTHESIS TESTS WITH DIVERSE PERSPECTIVES
// ============================================================================

// Test: Meta-synthesis with divergent perspectives
test meta_synthesis_diverse_views {
  functions [SynthesizeCouncilInsights]
  args {
    branch_name "feature/experimental-caching"
    council_mode "core"
    strict_insight #"
      {
        "role_name": "strict_critic",
        "health_score": 0.6,
        "summary": "Concerns about incomplete error handling and lack of cache invalidation strategy",
        "key_observations": [{"finding": "Missing error handling in cache writes", "source": "src/cache/manager.rs write_cache()"}, {"finding": "No cache eviction policy", "source": "No TTL or LRU eviction found in cache module"}],
        "recommendations": [{"finding": "Add comprehensive error handling", "source": "src/cache/manager.rs write_cache() has no error path"}, {"finding": "Define cache invalidation strategy", "source": "No eviction policy in cache config"}],
        "risks_identified": [{"finding": "Cache consistency issues", "source": "No invalidation on data update"}, {"finding": "Memory leak potential", "source": "Unbounded cache growth in manager.rs"}],
        "code_smells": [{"finding": "Large cache manager class", "source": "src/cache/manager.rs 300+ lines"}],
        "compliance_concerns": [{"finding": "Missing integration tests", "source": "tests/ has no cache integration tests"}]
      }
    "#
    creative_insight #"
      {
        "role_name": "creative_explorer",
        "health_score": 0.85,
        "summary": "Innovative use of LRU cache with TTL, shows promise for significant performance gains",
        "key_observations": [{"finding": "Novel hybrid LRU+TTL approach", "source": "src/cache/lru.rs implements combined strategy"}, {"finding": "Well-structured cache abstraction", "source": "trait CacheBackend in src/cache/mod.rs"}],
        "recommendations": [{"finding": "Experiment with distributed caching", "source": "Current single-node design in cache/manager.rs"}, {"finding": "Add cache metrics", "source": "No hit/miss counters in cache module"}],
        "innovation_opportunities": [{"finding": "Could extend to multi-tier caching", "source": "Clean CacheBackend trait enables layering"}, {"finding": "Potential for cache warming strategies", "source": "TTL-based eviction in lru.rs"}],
        "architectural_potential": [{"finding": "Foundation for broader caching infrastructure", "source": "trait CacheBackend abstraction"}],
        "experimental_value": "Validates caching approach before production rollout"
      }
    "#
    general_insight #"
      {
        "role_name": "general_analyst",
        "health_score": 0.75,
        "summary": "Solid implementation with clear performance goals, needs additional testing coverage",
        "key_observations": [{"finding": "Consistent commit pattern", "source": "4 focused commits over 3 days"}, {"finding": "Good documentation", "source": "docs/ updated with cache architecture"}, {"finding": "Some test gaps", "source": "No integration tests in tests/"}],
        "recommendations": [{"finding": "Add integration tests", "source": "tests/ has only unit tests"}, {"finding": "Benchmark against baseline", "source": "No performance baseline established"}],
        "progress_indicators": [{"finding": "4 focused commits", "source": "Commit history shows steady progress"}, {"finding": "Clear architecture", "source": "trait CacheBackend in src/cache/mod.rs"}],
        "work_patterns": [{"finding": "Iterative development", "source": "Sequential commits building on each other"}, {"finding": "Test-driven approach", "source": "Unit tests added alongside implementation"}]
      }
    "#
    security_insight null
    performance_insight null
    maintainability_insight null
    product_ux_insight null
  }
}

// Test: Meta-synthesis showing strong consensus
test meta_synthesis_strong_consensus {
  functions [SynthesizeCouncilInsights]
  args {
    branch_name "hotfix/critical-security-fix"
    council_mode "extensive"
    strict_insight #"
      {
        "role_name": "strict_critic",
        "health_score": 0.95,
        "summary": "Excellent security fix with comprehensive testing and documentation",
        "key_observations": [{"finding": "Proper fix for SQL injection", "source": "src/db/queries.rs replaced string concat with parameterized queries"}, {"finding": "Complete test coverage", "source": "tests/auth_test.rs +156 lines"}, {"finding": "Good documentation", "source": "docs/security.md updated"}],
        "recommendations": [{"finding": "Deploy immediately", "source": "All tests passing, fix verified"}],
        "risks_identified": [],
        "code_smells": [],
        "compliance_concerns": []
      }
    "#
    creative_insight #"
      {
        "role_name": "creative_explorer",
        "health_score": 0.8,
        "summary": "Solid fix, though conservative approach - consider prepared statement library",
        "key_observations": [{"finding": "Manual parameterization works but verbose", "source": "src/db/queries.rs manual param binding"}],
        "recommendations": [{"finding": "Consider query builder library for future work", "source": "Manual SQL in src/db/queries.rs"}],
        "innovation_opportunities": [{"finding": "Could abstract query construction further", "source": "Repeated param patterns in queries.rs"}],
        "architectural_potential": [{"finding": "Foundation for safer DB layer", "source": "Parameterized query pattern established"}],
        "experimental_value": "Validates parameterization approach"
      }
    "#
    general_insight #"
      {
        "role_name": "general_analyst",
        "health_score": 0.92,
        "summary": "Clear, focused fix with appropriate testing and documentation",
        "key_observations": [{"finding": "Clean commits", "source": "3 focused commits in 2 hours"}, {"finding": "Comprehensive tests", "source": "tests/auth_test.rs covers SQL injection vectors"}, {"finding": "Emergency handled well", "source": "Fix + test + docs in single session"}],
        "recommendations": [{"finding": "Proceed with deployment", "source": "All tests passing"}],
        "progress_indicators": [{"finding": "3 focused commits", "source": "Commit history"}, {"finding": "All tests passing", "source": "CI green"}],
        "work_patterns": [{"finding": "Emergency response", "source": "Session: Emergency security fix (2h ago)"}, {"finding": "TDD approach", "source": "Test commit follows fix commit"}]
      }
    "#
    security_insight #"
      {
        "role_name": "security_reviewer",
        "health_score": 0.98,
        "summary": "Critical SQL injection vulnerability properly addressed with parameterized queries",
        "key_observations": [{"finding": "All string concatenation replaced", "source": "src/db/queries.rs diff shows -45/+67 lines"}, {"finding": "Attack test coverage excellent", "source": "tests/auth_test.rs injection test vectors"}],
        "recommendations": [{"finding": "Deploy and monitor", "source": "Fix verified against known attack patterns"}],
        "vulnerabilities_found": [],
        "auth_concerns": [],
        "data_exposure_risks": []
      }
    "#
    performance_insight #"
      {
        "role_name": "performance_analyst",
        "health_score": 0.9,
        "summary": "Parameterized queries maintain performance, no regressions detected",
        "key_observations": [{"finding": "Query plan analysis shows same performance", "source": "EXPLAIN output unchanged"}, {"finding": "Connection pooling intact", "source": "src/db/connection.rs unmodified"}],
        "recommendations": [{"finding": "Monitor query performance post-deployment", "source": "New parameterized queries in queries.rs"}],
        "potential_bottlenecks": [],
        "optimization_opportunities": [],
        "scalability_concerns": []
      }
    "#
    maintainability_insight null
    product_ux_insight null
  }
}

// Test: Meta-synthesis with major disagreement requiring dialectic
test meta_synthesis_major_disagreement {
  functions [SynthesizeCouncilInsights]
  args {
    branch_name "refactor/microservices-migration"
    council_mode "extensive"
    strict_insight #"
      {
        "role_name": "strict_critic",
        "health_score": 0.45,
        "summary": "Major architectural change introduces significant complexity and risks",
        "key_observations": [{"finding": "Incomplete migration", "source": "Only 3 of 8 services extracted"}, {"finding": "Network failure handling missing", "source": "No circuit breaker in src/services/"}, {"finding": "No rollback plan", "source": "No migration rollback scripts"}],
        "recommendations": [{"finding": "Complete migration incrementally", "source": "5 services still in monolith"}, {"finding": "Add circuit breakers", "source": "src/services/ has no fallback logic"}, {"finding": "Plan rollback strategy", "source": "No rollback procedure documented"}],
        "risks_identified": [{"finding": "Distributed system complexity", "source": "3 new network boundaries introduced"}, {"finding": "Data consistency issues", "source": "No distributed transaction handling"}, {"finding": "Partial failure scenarios", "source": "No retry/fallback in service calls"}],
        "code_smells": [{"finding": "Large service classes", "source": "src/services/user.rs 500+ lines"}, {"finding": "Tight coupling between services", "source": "Direct HTTP calls instead of message queue"}],
        "compliance_concerns": [{"finding": "Missing distributed tracing", "source": "No OpenTelemetry in service code"}, {"finding": "Inadequate error handling", "source": "Generic 500 errors in API gateway"}]
      }
    "#
    creative_insight #"
      {
        "role_name": "creative_explorer",
        "health_score": 0.82,
        "summary": "Bold architectural evolution enables independent scaling and deployment",
        "key_observations": [{"finding": "Clean service boundaries", "source": "Each service has own Cargo.toml"}, {"finding": "Event-driven communication", "source": "NATS messaging in src/events/"}, {"finding": "Kubernetes-ready", "source": "Dockerfile per service"}],
        "recommendations": [{"finding": "Continue migration", "source": "Foundation already solid"}, {"finding": "Add service mesh", "source": "Current direct HTTP calls"}, {"finding": "Implement saga pattern", "source": "Cross-service transactions needed"}],
        "innovation_opportunities": [{"finding": "Polyglot persistence", "source": "Each service can choose DB"}, {"finding": "Independent team ownership", "source": "Service boundaries enable team autonomy"}, {"finding": "A/B testing infrastructure", "source": "API gateway enables traffic splitting"}],
        "architectural_potential": [{"finding": "Foundation for multi-region deployment", "source": "Stateless services design"}, {"finding": "Enables gradual tech stack evolution", "source": "Service isolation"}],
        "experimental_value": "Validates microservices approach for organization"
      }
    "#
    general_insight #"
      {
        "role_name": "general_analyst",
        "health_score": 0.65,
        "summary": "Ambitious migration showing progress but needs more incremental approach",
        "key_observations": [{"finding": "Good service decomposition", "source": "Clean boundaries in extracted services"}, {"finding": "Communication patterns emerging", "source": "NATS messaging in src/events/"}, {"finding": "Testing gaps", "source": "No integration tests for service interactions"}],
        "recommendations": [{"finding": "Add integration tests", "source": "tests/ has no cross-service tests"}, {"finding": "Document service contracts", "source": "No API specs for internal services"}, {"finding": "Implement monitoring", "source": "No health checks or metrics"}],
        "progress_indicators": [{"finding": "3 services extracted", "source": "user, auth, payment services live"}, {"finding": "API gateway in place", "source": "src/gateway/ routing configured"}],
        "work_patterns": [{"finding": "Big-bang approach", "source": "3 services extracted in 1 week"}, {"finding": "Needs more incremental steps", "source": "Large PRs with 500+ line diffs"}]
      }
    "#
    security_insight #"
      {
        "role_name": "security_reviewer",
        "health_score": 0.55,
        "summary": "Service-to-service authentication incomplete, API gateway lacks authorization",
        "key_observations": [{"finding": "No mutual TLS", "source": "Plain HTTP between services"}, {"finding": "Missing service mesh security", "source": "No Istio or Linkerd configured"}, {"finding": "API keys hardcoded", "source": "config.toml contains plaintext keys"}],
        "recommendations": [{"finding": "Implement service mesh with mTLS", "source": "Plain HTTP in service calls"}, {"finding": "Add OAuth2 for service auth", "source": "No auth on internal APIs"}, {"finding": "Use secret management", "source": "Hardcoded keys in config.toml"}],
        "vulnerabilities_found": [{"finding": "Hardcoded credentials", "source": "config.toml API keys"}, {"finding": "Unauthenticated internal APIs", "source": "No auth middleware on service endpoints"}],
        "auth_concerns": [{"finding": "Service identity not established", "source": "No mTLS or service tokens"}],
        "data_exposure_risks": [{"finding": "Internal services exposed", "source": "No network segmentation"}]
      }
    "#
    performance_insight #"
      {
        "role_name": "performance_analyst",
        "health_score": 0.7,
        "summary": "Network latency introduced by service calls, but enables horizontal scaling",
        "key_observations": [{"finding": "Increased latency from network hops", "source": "3 network hops for user request"}, {"finding": "Services can scale independently", "source": "Separate deployment units"}, {"finding": "No performance baseline", "source": "No benchmarks before migration"}],
        "recommendations": [{"finding": "Establish performance SLIs", "source": "No latency targets defined"}, {"finding": "Add caching layer", "source": "Repeated cross-service queries"}, {"finding": "Optimize service boundaries", "source": "Chatty communication pattern"}],
        "potential_bottlenecks": [{"finding": "Synchronous service calls", "source": "Blocking HTTP in request path"}, {"finding": "Network chattiness", "source": "Multiple round-trips per request"}],
        "optimization_opportunities": [{"finding": "Async communication", "source": "NATS available but unused for queries"}, {"finding": "Response caching", "source": "No cache layer between services"}, {"finding": "GraphQL gateway", "source": "Multiple REST calls per page load"}],
        "scalability_concerns": [{"finding": "Database still monolithic", "source": "All services share one PostgreSQL"}]
      }
    "#
    maintainability_insight null
    product_ux_insight null
  }
}
