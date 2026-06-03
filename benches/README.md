# BAML Benchmarks

This directory contains performance benchmarks for the devloop-baml crate.

## Benchmarks

### client_initialization.rs

Measures the performance of BAML runtime initialization:

- `baml_client::init` - Cold initialization of the BAML runtime
- `get_runtime (cached)` - Accessing an already-initialized runtime

### type_operations.rs

Measures the performance of BAML type operations:

**Serialization benchmarks:**

- `serialize BranchInsight to JSON` - Converting BranchInsight to JSON
- `serialize UserIntent to JSON` - Converting UserIntent to JSON
- `serialize TimelineAnswer to JSON` - Converting TimelineAnswer to JSON
- `serialize Resume to JSON` - Converting Resume to JSON

**Deserialization benchmarks:**

- `deserialize BranchInsight from JSON` - Parsing BranchInsight from JSON

**Type builder benchmarks:**

- `build BranchInsight with TypeBuilder` - Using TypeBuilder API to construct BranchInsight
- `build UserIntent with TypeBuilder` - Using TypeBuilder API to construct UserIntent

## Running Benchmarks

Run all benchmarks:

```bash
cargo bench -p devloop-baml
```

Run a specific benchmark:

```bash
cargo bench -p devloop-baml --bench client_initialization
cargo bench -p devloop-baml --bench type_operations
```

Run a specific test within a benchmark:

```bash
cargo bench -p devloop-baml --bench type_operations -- "serialize BranchInsight"
```

## Interpreting Results

Criterion outputs results in nanoseconds (ns), microseconds (μs), or milliseconds (ms):

- **ns (nanoseconds)**: 1/1,000,000,000 of a second
- **μs (microseconds)**: 1/1,000,000 of a second
- **ms (milliseconds)**: 1/1,000 of a second

Lower times are better. Criterion also provides statistical analysis including:

- Mean time
- Standard deviation
- Outliers
- Comparison with previous runs (if available)

## Benchmark Reports

Detailed HTML reports are generated in `target/criterion/` after running benchmarks.
