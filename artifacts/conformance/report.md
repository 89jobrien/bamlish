# Conformance Report

## ✅ version-pin

generators.baml and Cargo.toml both pin baml `0.221.0`.

## ✅ source-layout

Top-level baml_src contains only clients.baml, generators.baml, and main.baml.

## ✅ retry-invariant

All physical OpenAI and Ollama clients have `retry_policy` configured.

## ✅ function-coverage

All 79 functions have ≥1 test (181 total test references).

