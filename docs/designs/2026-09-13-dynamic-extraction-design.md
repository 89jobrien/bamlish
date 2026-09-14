# Design: Dynamic Extraction

## Goal

Allow Rust library consumers to supply an extraction schema at runtime while reusing Bamlish's
model routing and generated client.

## Approved Approach

Add one focused dynamic extraction function backed by an empty `@@dynamic` output class and the
existing generated `TypeBuilder` API.

## Context Map

### Files to Modify

| File                      | Purpose                         | Changes Needed                                            |
| ------------------------- | ------------------------------- | --------------------------------------------------------- |
| `baml_src/core/meta.baml` | Meta-schema functions and tests | Add the dynamic contract, function, and type-builder test |
| `README.md`               | Public Rust usage guide         | Document runtime schema construction and invocation       |
| `baml_client/`            | Generated Rust client           | Regenerate from the updated BAML schema                   |

### Dependencies

| File                    | Relationship                                                                 |
| ----------------------- | ---------------------------------------------------------------------------- |
| `src/lib.rs`            | Already re-exports `B`, generated types, and `TypeBuilder`; no edit required |
| `baml_src/clients.baml` | Defines the existing `Fast` route used by the new function                   |
| `xtask/src/main.rs`     | Owns generation and validation commands; no edit required                    |

### Test Coverage

| Test                                                   | Covers                                                                              |
| ------------------------------------------------------ | ----------------------------------------------------------------------------------- |
| `extract_dynamic_contact` in `baml_src/core/meta.baml` | Nested runtime classes, enum aliases, field descriptions, and dynamic output fields |
| `cargo xtask conformance`                              | Function-to-test coverage and schema conformance                                    |

### Reference Patterns

| Source                                        | Pattern to Follow                                                       |
| --------------------------------------------- | ----------------------------------------------------------------------- |
| BoundaryML `dynamic_tests.baml` at `v0.221.0` | Test-local `type_builder` declarations and `dynamic class` augmentation |
| BoundaryML `dynamic.baml` at `v0.221.0`       | Empty `@@dynamic` output class and `ctx.output_format` prompt rendering |

## Crate Ownership

- **Owner crate:** `bamlish` - it owns both the BAML schema and generated public client.
- **Affected crates:** `bamlish` only.

## Public API

### BAML Type

```baml
class DynamicExtraction {
  @@dynamic
}
```

### BAML Function

```baml
function ExtractDynamicData(text: string) -> DynamicExtraction
```

Generation adds the corresponding function object to `B` and generated dynamic result type. Rust
callers use the existing public `TypeBuilder` and the generated function object's
`with_type_builder` method; no hand-written Rust API is added.

## Data Flow

1. Source: a Rust caller creates a `TypeBuilder` and adds BAML class and enum declarations.
2. Transform: `ExtractDynamicData` renders the caller's runtime output format and asks
   `Fast` to extract matching data from the input text.
3. Sink: the generated BAML client returns the runtime-shaped dynamic result to the caller.

## Hexagonal Boundaries

- **Port:** the existing generated `TypeBuilder` and `with_type_builder` call option form the
  runtime schema boundary.
- **Adapter:** the existing BAML runtime and `Fast` client pool execute the provider call.
- No new trait or adapter is required.

## Out of Scope

- Passing dynamic schemas through the CLI or JSONL worker protocol.
- Converting existing literal unions into dynamic enums.
- Replacing `GetMetaBamlFunctions`, `GetMetaBamlClasses`, or `GetMetaBamlEnums`.

## Risk

- [x] Breaking API changes: no; the generated function and type are additive.
- [x] Serialization format changes: no existing result type changes.
- [x] New external dependency: no.
- [x] Feature flag required: no.
- [x] Version parity: `Cargo.toml` and `baml_src/generators.baml` remain pinned to `0.221.0`.
