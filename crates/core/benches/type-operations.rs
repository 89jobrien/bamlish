//! Benchmarks construction and cloning of representative generated BAML types.

#![allow(dead_code)] // criterion bench fns are called via criterion_group!/criterion_main! macros

use std::hint::black_box;

use bamlish::*;
use criterion::{Criterion, criterion_group, criterion_main};

// Benchmarks for BAML type creation and cloning

fn benchmark_branch_insight_creation(c: &mut Criterion) {
    c.bench_function("create BranchInsight struct", |b| {
        b.iter(|| {
            black_box(BranchInsight {
                branch_name: "feature/test-branch".to_string(),
                summary: "Working on implementing a new feature with tests".to_string(),
                health_score: 0.85,
                recommendations: vec![
                    CitedFinding {
                        finding: "Add more integration tests".to_string(),
                        source: "benchmark".to_string(),
                    },
                    CitedFinding {
                        finding: "Update documentation".to_string(),
                        source: "benchmark".to_string(),
                    },
                    CitedFinding {
                        finding: "Consider refactoring the data layer".to_string(),
                        source: "benchmark".to_string(),
                    },
                ],
                patterns: vec![
                    "rapid iteration".to_string(),
                    "test-driven development".to_string(),
                    "feature development".to_string(),
                ],
            });
        });
    });
}

fn benchmark_branch_insight_clone(c: &mut Criterion) {
    let insight = BranchInsight {
        branch_name: "feature/test-branch".to_string(),
        summary: "Working on implementing a new feature with tests".to_string(),
        health_score: 0.85,
        recommendations: vec![
            CitedFinding {
                finding: "Add more integration tests".to_string(),
                source: "benchmark".to_string(),
            },
            CitedFinding {
                finding: "Update documentation".to_string(),
                source: "benchmark".to_string(),
            },
            CitedFinding {
                finding: "Consider refactoring the data layer".to_string(),
                source: "benchmark".to_string(),
            },
        ],
        patterns: vec![
            "rapid iteration".to_string(),
            "test-driven development".to_string(),
            "feature development".to_string(),
        ],
    };

    c.bench_function("clone BranchInsight struct", |b| {
        b.iter(|| {
            black_box(insight.clone());
        });
    });
}

fn benchmark_user_intent_creation(c: &mut Criterion) {
    c.bench_function("create UserIntent struct", |b| {
        b.iter(|| {
            black_box(UserIntent {
                user_message: "Implement authentication system".to_string(),
                intent: "Build OAuth-based authentication".to_string(),
                task_type: "feature".to_string(),
                is_system_generated: false,
                should_skip: false,
                skip_reason: None,
            });
        });
    });
}

fn benchmark_timeline_answer_creation(c: &mut Criterion) {
    c.bench_function("create TimelineAnswer struct", |b| {
        b.iter(|| {
            black_box(TimelineAnswer {
                answer: "You've been working on the authentication system, focusing on OAuth integration and token refresh logic.".to_string(),
                confidence: 0.95,
                related_commits: vec![
                    "feat: add OAuth setup".to_string(),
                    "feat: implement token refresh".to_string(),
                    "fix: token expiration bug".to_string(),
                ],
                suggestions: vec![
                    "Review security best practices for token storage".to_string(),
                    "Add rate limiting to auth endpoints".to_string(),
                ],
            });
        });
    });
}

fn benchmark_timeline_answer_clone(c: &mut Criterion) {
    let answer = TimelineAnswer {
        answer: "You've been working on the authentication system.".to_string(),
        confidence: 0.95,
        related_commits: vec!["feat: OAuth".to_string(), "fix: tokens".to_string()],
        suggestions: vec!["Review security".to_string()],
    };

    c.bench_function("clone TimelineAnswer struct", |b| {
        b.iter(|| {
            black_box(answer.clone());
        });
    });
}

fn benchmark_complex_branch_insight(c: &mut Criterion) {
    c.bench_function("create complex BranchInsight with long data", |b| {
        b.iter(|| {
            black_box(BranchInsight {
                branch_name: "feature/ratatui-conversion-with-streaming-support".to_string(),
                summary: "Long-running feature branch implementing a complete TUI conversion using ratatui framework with real-time streaming support, WebSocket integration, and advanced state management patterns.".to_string(),
                health_score: 0.92,
                recommendations: vec![
                    CitedFinding { finding: "Add comprehensive integration tests for streaming components".to_string(), source: "benchmark".to_string() },
                    CitedFinding { finding: "Document the state management architecture".to_string(), source: "benchmark".to_string() },
                    CitedFinding { finding: "Refactor event loop for better performance".to_string(), source: "benchmark".to_string() },
                    CitedFinding { finding: "Add benchmarks for rendering performance".to_string(), source: "benchmark".to_string() },
                    CitedFinding { finding: "Implement graceful shutdown for background tasks".to_string(), source: "benchmark".to_string() },
                    CitedFinding { finding: "Review memory usage patterns".to_string(), source: "benchmark".to_string() },
                ],
                patterns: vec![
                    "rapid iteration".to_string(),
                    "systematic refactoring".to_string(),
                    "bug fixing".to_string(),
                    "performance optimization".to_string(),
                    "feature development".to_string(),
                    "testing focus".to_string(),
                    "documentation improvements".to_string(),
                ],
            });
        });
    });
}

criterion_group!(
    benches,
    benchmark_branch_insight_creation,
    benchmark_branch_insight_clone,
    benchmark_user_intent_creation,
    benchmark_timeline_answer_creation,
    benchmark_timeline_answer_clone,
    benchmark_complex_branch_insight,
);
criterion_main!(benches);
