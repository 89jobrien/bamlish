# Conformance Report

## ✅ version-pin

generators.baml and Cargo.toml both pin baml `0.221.0`.

## ✅ retry-invariant

CustomGPT5 and CustomGPT5Mini both have `retry_policy` configured.

## ❌ function-coverage

8 of 34 functions have no test coverage:

- `SummarizeProjectTodos` (doob.baml)
- `TriageOpenTodos` (doob.baml)
- `AnalyzeSearchResults` (doob.baml)
- `InterpretStats` (doob.baml)
- `SummarizeHandoff` (doob.baml)
- `GenerateStandup` (doob.baml)
- `GetAgentInsights` (main.baml)
- `GenerateSessionReport` (conversation_analysis.baml)

Add a `test` block to the relevant `.baml` file with `functions [SummarizeProjectTodos]`.
