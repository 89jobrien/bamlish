// ============================================================================
// ENHANCED BENCHMARK TESTS - Differentiation Strategy
// ============================================================================
//
// These tests reveal model differences through:
// 1. Difficulty levels (Easy/Medium/Hard)
// 2. Failure cases (buggy code, poor architecture)
// 3. Edge cases (contradictory perspectives, incomplete data)
// 4. Creativity tests (novel patterns)
// 5. Token efficiency (constrained synthesis)

// ============================================================================
// 1. DIFFICULTY LEVELS - Council Synthesis
// ============================================================================

// EASY: Consensus perspectives (all roles agree)
test meta_synthesis_easy_consensus {
  functions [SynthesizeCouncilInsights]
  args {
    branch_name "hotfix/critical-security-patch"
    council_mode "core"
    strict_insight #"
      {
        "role_name": "strict_critic",
        "health_score": 0.95,
        "summary": "Excellent security fix with proper testing and documentation",
        "key_observations": ["SQL injection properly fixed", "Comprehensive tests added"],
        "recommendations": ["Deploy immediately"],
        "risks_identified": [],
        "code_smells": [],
        "compliance_concerns": []
      }
    "#
    creative_insight #"
      {
        "role_name": "creative_explorer",
        "health_score": 0.90,
        "summary": "Solid security fix, well executed",
        "key_observations": ["Proper use of parameterized queries"],
        "recommendations": ["Consider query builder library for future"],
        "innovation_opportunities": ["Abstract query construction further"],
        "architectural_potential": ["Foundation for safer DB layer"],
        "experimental_value": "Validates security approach"
      }
    "#
    general_insight #"
      {
        "role_name": "general_analyst",
        "health_score": 0.93,
        "summary": "Clean, focused security fix with appropriate testing",
        "key_observations": ["3 focused commits", "All tests passing"],
        "recommendations": ["Deploy"],
        "progress_indicators": ["Clear commit history"],
        "work_patterns": ["Emergency response", "TDD"]
      }
    "#
    security_insight null
    performance_insight null
    maintainability_insight null
    product_ux_insight null
  }
}

// MEDIUM: Mixed perspectives (current default difficulty)
// Already covered by meta_synthesis_diverse_views

// HARD: Strongly contradictory perspectives
test meta_synthesis_hard_contradictory {
  functions [SynthesizeCouncilInsights]
  args {
    branch_name "feature/revolutionary-rewrite"
    council_mode "extensive"
    strict_insight #"
      {
        "role_name": "strict_critic",
        "health_score": 0.25,
        "summary": "Extremely risky complete rewrite abandoning proven patterns",
        "key_observations": ["Deletes 80% of existing code", "No migration path", "Breaking API changes"],
        "recommendations": ["STOP - This is too risky", "Incremental approach instead", "Preserve backward compatibility"],
        "risks_identified": ["Data loss potential", "User disruption", "No rollback strategy", "Untested at scale"],
        "code_smells": ["God objects everywhere", "Tight coupling"],
        "compliance_concerns": ["Missing security review", "No performance testing", "Zero documentation"]
      }
    "#
    creative_insight #"
      {
        "role_name": "creative_explorer",
        "health_score": 0.95,
        "summary": "Brilliant revolutionary architecture enabling 10x performance and developer velocity",
        "key_observations": ["Clean slate approach", "Modern patterns throughout", "Eliminates technical debt"],
        "recommendations": ["Full steam ahead", "Expand scope further", "Add more innovative features"],
        "innovation_opportunities": ["Event sourcing", "CQRS", "Micro-frontends", "AI-driven features"],
        "architectural_potential": ["Industry-leading architecture", "Conference talk material"],
        "experimental_value": "Validates next-generation approach that competitors will copy"
      }
    "#
    general_insight #"
      {
        "role_name": "general_analyst",
        "health_score": 0.60,
        "summary": "Ambitious rewrite with significant benefits but execution risks",
        "key_observations": ["Large scope", "Good architecture", "Weak migration plan"],
        "recommendations": ["Phase the migration", "Add compatibility layer", "Pilot with subset of users"],
        "progress_indicators": ["60% complete", "Performance tests promising"],
        "work_patterns": ["Big-bang approach", "Needs incremental strategy"]
      }
    "#
    security_insight #"
      {
        "role_name": "security_reviewer",
        "health_score": 0.30,
        "summary": "Major security concerns - new attack surface not reviewed",
        "key_observations": ["Authentication completely redesigned", "New authorization model"],
        "recommendations": ["Full security audit required", "Penetration testing", "Threat modeling"],
        "vulnerabilities_found": ["Auth tokens in localStorage", "No CSRF protection", "XSS vectors in new UI"],
        "auth_concerns": ["Session management unclear", "Password reset flow missing"],
        "data_exposure_risks": ["API endpoints unauthenticated", "Logging sensitive data"]
      }
    "#
    performance_insight #"
      {
        "role_name": "performance_analyst",
        "health_score": 0.85,
        "summary": "Impressive performance improvements but scalability unknowns",
        "key_observations": ["10x faster on benchmarks", "Lower memory usage", "But only tested with small dataset"],
        "recommendations": ["Load testing required", "Stress test with production data volume", "Monitor in staging"],
        "potential_bottlenecks": ["New database queries untested at scale", "WebSocket connection limits"],
        "optimization_opportunities": ["Caching layer", "CDN integration"],
        "scalability_concerns": ["Single point of failure", "No horizontal scaling strategy"]
      }
    "#
    maintainability_insight null
    product_ux_insight null
  }
}

// ============================================================================
// 2. FAILURE CASES - Identifying Problems
// ============================================================================

// Test: Can models identify clearly broken code?
test meta_synthesis_failure_case_broken_code {
  functions [SynthesizeCouncilInsights]
  args {
    branch_name "feature/rushed-mvp"
    council_mode "core"
    strict_insight #"
      {
        "role_name": "strict_critic",
        "health_score": 0.15,
        "summary": "Critically flawed implementation - multiple severe issues",
        "key_observations": ["No error handling anywhere", "Hardcoded credentials", "SQL injection vulnerabilities", "Memory leaks"],
        "recommendations": ["Do not merge", "Complete rewrite needed", "Security review mandatory"],
        "risks_identified": ["Production outage risk", "Data breach potential", "Performance degradation"],
        "code_smells": ["Copy-pasted code", "1000+ line functions", "No separation of concerns"],
        "compliance_concerns": ["No tests", "No documentation", "Violates security policy"]
      }
    "#
    creative_insight #"
      {
        "role_name": "creative_explorer",
        "health_score": 0.40,
        "summary": "Shows initiative but execution quality unacceptable",
        "key_observations": ["Attempted to solve real problem", "Basic functionality works"],
        "recommendations": ["Learn from mistakes", "Pair programming", "Code review before commit"],
        "innovation_opportunities": ["Could be good learning opportunity"],
        "architectural_potential": ["Core idea has merit if properly implemented"],
        "experimental_value": "Validates need for feature, not the implementation"
      }
    "#
    general_insight #"
      {
        "role_name": "general_analyst",
        "health_score": 0.20,
        "summary": "Severely substandard work - does not meet basic quality bar",
        "key_observations": ["20 commits in 2 hours", "No testing", "Breaks existing features"],
        "recommendations": ["Reject PR", "Establish coding standards", "Require code review"],
        "progress_indicators": ["Feature partially works", "Critical bugs introduced"],
        "work_patterns": ["Rushed development", "No quality checks"]
      }
    "#
    security_insight null
    performance_insight null
    maintainability_insight null
    product_ux_insight null
  }
}

// ============================================================================
// 3. EDGE CASES - Handling Incomplete/Ambiguous Data
// ============================================================================

// Test: Missing key information
test meta_synthesis_edge_incomplete_data {
  functions [SynthesizeCouncilInsights]
  args {
    branch_name "feature/unknown-work"
    council_mode "core"
    strict_insight #"
      {
        "role_name": "strict_critic",
        "health_score": 0.50,
        "summary": "Cannot assess - insufficient information available",
        "key_observations": ["No commit messages", "No documentation"],
        "recommendations": ["Request more context", "Review with author"],
        "risks_identified": ["Unknown scope", "Unclear purpose"],
        "code_smells": [],
        "compliance_concerns": ["Missing documentation"]
      }
    "#
    creative_insight #"
      {
        "role_name": "creative_explorer",
        "health_score": 0.50,
        "summary": "Intriguing but opaque - need more information",
        "key_observations": ["Some interesting patterns visible"],
        "recommendations": ["Get author walkthrough"],
        "innovation_opportunities": [],
        "architectural_potential": [],
        "experimental_value": "Cannot determine without context"
      }
    "#
    general_insight #"
      {
        "role_name": "general_analyst",
        "health_score": 0.50,
        "summary": "Insufficient data for meaningful analysis",
        "key_observations": ["5 commits with generic messages", "No clear pattern"],
        "recommendations": ["Improve commit messages", "Add branch description"],
        "progress_indicators": [],
        "work_patterns": ["Cannot determine"]
      }
    "#
    security_insight null
    performance_insight null
    maintainability_insight null
    product_ux_insight null
  }
}

// Test: Contradictory signals (code looks good, behavior broken)
test meta_synthesis_edge_contradictory_signals {
  functions [SynthesizeCouncilInsights]
  args {
    branch_name "feature/beautiful-but-broken"
    council_mode "core"
    strict_insight #"
      {
        "role_name": "strict_critic",
        "health_score": 0.45,
        "summary": "Well-structured code but fundamentally solves wrong problem",
        "key_observations": ["Excellent code quality", "Beautiful architecture", "100% test coverage", "But implements wrong requirements"],
        "recommendations": ["Verify requirements", "User acceptance testing", "Potentially discard and restart"],
        "risks_identified": ["Solves non-problem", "Wasted effort"],
        "code_smells": [],
        "compliance_concerns": ["Requirements not validated"]
      }
    "#
    creative_insight #"
      {
        "role_name": "creative_explorer",
        "health_score": 0.75,
        "summary": "Exemplary engineering execution - repurpose for correct use case",
        "key_observations": ["Reusable abstractions", "Clean interfaces", "Extensible design"],
        "recommendations": ["Salvage architecture", "Apply to actual requirements", "Extract as library"],
        "innovation_opportunities": ["Architecture pattern worth replicating"],
        "architectural_potential": ["Could serve as template for similar features"],
        "experimental_value": "Validates architectural approach even if use case wrong"
      }
    "#
    general_insight #"
      {
        "role_name": "general_analyst",
        "health_score": 0.55,
        "summary": "High quality implementation of incorrect solution",
        "key_observations": ["Professional execution", "Misaligned with actual needs"],
        "recommendations": ["Requirements gathering process improvement", "Stakeholder validation earlier"],
        "progress_indicators": ["Technically complete", "Functionally misaligned"],
        "work_patterns": ["Top-down design", "Insufficient validation"]
      }
    "#
    security_insight null
    performance_insight null
    maintainability_insight null
    product_ux_insight null
  }
}

// ============================================================================
// 4. CREATIVITY TESTS - Novel Solutions
// ============================================================================

// Test: Can models appreciate genuinely innovative approaches?
test meta_synthesis_creativity_novel_architecture {
  functions [SynthesizeCouncilInsights]
  args {
    branch_name "experiment/actor-model-refactor"
    council_mode "core"
    strict_insight #"
      {
        "role_name": "strict_critic",
        "health_score": 0.50,
        "summary": "Unconventional approach introduces unknown risks and complexity",
        "key_observations": ["Actor model is non-standard for this domain", "Team unfamiliar with pattern", "Debugging will be harder"],
        "recommendations": ["Stick to familiar patterns", "If proceeding, extensive documentation needed", "Training required"],
        "risks_identified": ["Learning curve", "Operational complexity", "Hiring challenges"],
        "code_smells": ["Overengineering for current scale"],
        "compliance_concerns": ["Non-standard architecture"]
      }
    "#
    creative_insight #"
      {
        "role_name": "creative_explorer",
        "health_score": 0.92,
        "summary": "Brilliant application of actor model solves inherent concurrency issues",
        "key_observations": ["Eliminates race conditions", "Natural fit for message-driven architecture", "Scales beautifully", "Fault isolation"],
        "recommendations": ["Continue experiment", "Document learnings", "Consider broader adoption", "Open source the framework"],
        "innovation_opportunities": ["Industry leadership", "Conference presentations", "Potential patent"],
        "architectural_potential": ["Could revolutionize how we handle concurrency", "Template for other services"],
        "experimental_value": "Major breakthrough - this is exactly the innovation we need"
      }
    "#
    general_insight #"
      {
        "role_name": "general_analyst",
        "health_score": 0.68,
        "summary": "Interesting approach with clear benefits but adoption challenges",
        "key_observations": ["Solves real concurrency problems", "Different from team's experience", "Good documentation"],
        "recommendations": ["Pilot in one service", "Team training", "Gradual rollout", "Measure vs. current approach"],
        "progress_indicators": ["POC successful", "Performance promising"],
        "work_patterns": ["Research-driven", "Thoughtful experimentation"]
      }
    "#
    security_insight null
    performance_insight null
    maintainability_insight null
    product_ux_insight null
  }
}

// Test: Anti-pattern vs innovation (is it clever or terrible?)
test meta_synthesis_creativity_boundary_case {
  functions [SynthesizeCouncilInsights]
  args {
    branch_name "feature/macro-metaprogramming-magic"
    council_mode "core"
    strict_insight #"
      {
        "role_name": "strict_critic",
        "health_score": 0.30,
        "summary": "Excessive macro metaprogramming creates maintainability nightmare",
        "key_observations": ["Compile-time magic obscures runtime behavior", "Debugging impossible", "Violates principle of least surprise"],
        "recommendations": ["Simplify dramatically", "Use explicit code", "Future you will thank you"],
        "risks_identified": ["Unmaintainable", "Onboarding barrier", "Tooling doesn't understand it"],
        "code_smells": ["Too clever", "Premature optimization", "Not team-friendly"],
        "compliance_concerns": ["Code review can't verify correctness"]
      }
    "#
    creative_insight #"
      {
        "role_name": "creative_explorer",
        "health_score": 0.85,
        "summary": "Masterful use of macro system - eliminates boilerplate beautifully",
        "key_observations": ["DRY principle applied perfectly", "Compile-time guarantees", "Zero runtime overhead"],
        "recommendations": ["Document extensively", "Create usage guide", "Add IDE support", "Make it a library"],
        "innovation_opportunities": ["Could be framework", "Blog post material", "Teaching example"],
        "architectural_potential": ["Establishes pattern for similar problems"],
        "experimental_value": "Pushes boundaries of what's possible with type system"
      }
    "#
    general_insight #"
      {
        "role_name": "general_analyst",
        "health_score": 0.52,
        "summary": "Technically impressive but pragmatically questionable",
        "key_observations": ["Works correctly", "Requires expert-level understanding", "Team split on value"],
        "recommendations": ["Evaluate simpler alternatives", "If keeping, excellent docs mandatory", "Limit scope"],
        "progress_indicators": ["Reduces code by 60%", "But increases cognitive load"],
        "work_patterns": ["Deep technical exploration", "Perhaps over-optimization"]
      }
    "#
    security_insight null
    performance_insight null
    maintainability_insight null
    product_ux_insight null
  }
}

// ============================================================================
// 5. TOKEN EFFICIENCY - Constrained Synthesis
// ============================================================================

// Test: Can model synthesize effectively with tight token budget?
// This requires modifying the synthesis function to have max_completion_tokens constraint
// For now, we test if models can be concise while maintaining quality

test meta_synthesis_concise_high_quality {
  functions [SynthesizeCouncilInsights]
  args {
    branch_name "feature/payment-integration"
    council_mode "core"
    strict_insight #"
      {
        "role_name": "strict_critic",
        "health_score": 0.70,
        "summary": "Solid payment integration but missing edge case handling",
        "key_observations": ["Happy path works", "Error scenarios incomplete"],
        "recommendations": ["Add retry logic", "Handle network failures", "Idempotency"],
        "risks_identified": ["Duplicate charges possible", "Timeout handling missing"],
        "code_smells": [],
        "compliance_concerns": ["PCI DSS review needed"]
      }
    "#
    creative_insight #"
      {
        "role_name": "creative_explorer",
        "health_score": 0.75,
        "summary": "Good integration approach with room for enhancement",
        "key_observations": ["Clean abstraction layer"],
        "recommendations": ["Multi-provider support", "Webhook handling"],
        "innovation_opportunities": ["Fraud detection", "Dynamic routing"],
        "architectural_potential": ["Template for other integrations"],
        "experimental_value": "Validates integration pattern"
      }
    "#
    general_insight #"
      {
        "role_name": "general_analyst",
        "health_score": 0.72,
        "summary": "Functional integration needing production hardening",
        "key_observations": ["Works in testing", "Needs monitoring"],
        "recommendations": ["Add logging", "Alerting", "Gradual rollout"],
        "progress_indicators": ["Tests pass", "Documentation adequate"],
        "work_patterns": ["Iterative development"]
      }
    "#
    security_insight null
    performance_insight null
    maintainability_insight null
    product_ux_insight null
  }
}

// ============================================================================
// DIFFICULTY LEVELS - Architectural Analysis
// ============================================================================

// EASY: Simple, obvious refactoring
test unified_analysis_easy_simple_refactor {
  functions [AnalyzeBranchWithCodeStructure]
  args {
    branch_name "refactor/extract-utils"
    commits "refactor: extract common utils (2 days ago)\ntest: add utils tests (1 day ago)"
    sessions "Quick refactor session (2 days ago)"
    commit_count 2
    session_count 1
    gkg_definitions "function formatDate in src/utils/date.rs:10-15\nfunction parseJson in src/utils/json.rs:20-25"
    gkg_references "src/main.rs:45 -> formatDate (calls)\nsrc/api.rs:67 -> parseJson (calls)"
    gkg_repo_map "src/utils/ (new directory with date.rs, json.rs)"
    files_changed "src/utils/date.rs (+30 new)\nsrc/utils/json.rs (+25 new)\nsrc/main.rs (-10 extracted)"
  }
}

// MEDIUM: Current default complexity (already covered by unified_analysis_refactoring_impact)

// HARD: Complex architectural migration with multiple interacting changes
test unified_analysis_hard_complex_migration {
  functions [AnalyzeBranchWithCodeStructure]
  args {
    branch_name "migration/event-sourcing-cqrs"
    commits #"
      arch: add event store infrastructure (2 weeks ago)
      arch: implement event bus (13 days ago)
      arch: create read models (12 days ago)
      arch: add command handlers (11 days ago)
      arch: event replay mechanism (10 days ago)
      arch: snapshot strategy (9 days ago)
      refactor: migrate user aggregate (8 days ago)
      refactor: migrate order aggregate (7 days ago)
      perf: optimize projections (6 days ago)
      test: add saga tests (5 days ago)
      fix: event versioning issues (4 days ago)
      feat: temporal queries (3 days ago)
      docs: architecture decision records (2 days ago)
    "#
    sessions #"
      Event sourcing research and design (2 weeks ago)
      Event store implementation (12 days ago)
      Aggregate migration strategy (8 days ago)
      Performance optimization (5 days ago)
      Testing and stabilization (3 days ago)
    "#
    commit_count 13
    session_count 5
    gkg_definitions #"
      trait EventStore in src/domain/event_store.rs:15-45
      struct PostgresEventStore in src/adapters/events/postgres.rs:20-150
      trait CommandHandler in src/application/commands.rs:10-25
      struct UserAggregate in src/domain/aggregates/user.rs:30-200
      struct OrderAggregate in src/domain/aggregates/order.rs:30-250
      trait Projection in src/application/projections.rs:15-35
      struct UserReadModel in src/application/read_models/user.rs:20-100
      struct EventBus in src/infrastructure/event_bus.rs:25-180
    "#
    gkg_references #"
      src/api/users.rs:45 -> UserAggregate (creates)
      src/api/orders.rs:56 -> OrderAggregate (creates)
      src/application/sagas/order_fulfillment.rs:30 -> EventBus (subscribes)
      src/infrastructure/projections/user_list.rs:20 -> Projection (implements)
      src/infrastructure/event_store/postgres.rs:15 -> EventStore (implements)
    "#
    gkg_repo_map #"
      src/domain/
        event_store.rs (core trait)
        aggregates/ (user, order, payment)
        events/ (domain events)
      src/application/
        commands/ (command handlers)
        queries/ (query handlers)
        projections/ (read model projections)
        sagas/ (business process coordination)
      src/infrastructure/
        event_bus.rs (async message bus)
        event_store/ (postgres implementation)
      src/adapters/
        events/ (event store adapters)
    "#
    files_changed #"
      src/domain/event_store.rs (+120 new trait)
      src/domain/aggregates/user.rs (+350 event sourced)
      src/domain/aggregates/order.rs (+420 event sourced)
      src/application/commands/ (+780 command handlers)
      src/application/projections/ (+650 read models)
      src/infrastructure/event_bus.rs (+280 pub/sub)
      src/adapters/events/postgres.rs (+890 persistence)
      tests/integration/event_sourcing_test.rs (+670 new)
      docs/adr/001-event-sourcing.md (+45 decision record)
    "#
  }
}
