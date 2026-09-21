//! Benchmarks initial and cached access to the generated BAML runtime.

#![allow(dead_code)] // criterion bench fns are called via criterion_group!/criterion_main! macros

use std::hint::black_box;

use bamlish::baml_client;
use criterion::{Criterion, criterion_group, criterion_main};

fn benchmark_runtime_initialization(c: &mut Criterion) {
    c.bench_function("baml_client::init", |b| {
        b.iter(|| {
            baml_client::init();
            black_box(());
        });
    });
}

fn benchmark_get_runtime(c: &mut Criterion) {
    // Initialize once to warm up
    baml_client::init();

    c.bench_function("get_runtime (cached)", |b| {
        b.iter(|| {
            // This measures the performance of accessing an already-initialized runtime
            baml_client::init();
            black_box(());
        });
    });
}

criterion_group!(
    benches,
    benchmark_runtime_initialization,
    benchmark_get_runtime
);
criterion_main!(benches);
