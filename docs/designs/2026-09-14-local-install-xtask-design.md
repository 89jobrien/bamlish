# Design: Local Install Xtask

## Goal

Add a workspace command that replaces the locally installed `bamlish` CLI and optionally installs
the MCP server from the same checkout.

## Approved Approach

`cargo xtask install` installs the CLI, while `cargo xtask install --mcp` installs the CLI and MCP
server.

## Crate Ownership

- **Owner crate**: `xtask` - workspace maintenance commands already live here.
- **Affected crates**: `bamlish-cli` and optionally `bamlish-mcp` are installation targets only.

## Public API

No library API changes are required. The CLI surface gains:

```text
cargo xtask install [--mcp]
```

Private command helpers expose the exact Cargo argument lists for focused unit tests.

## Data Flow

1. Clap parses `install` and the optional `--mcp` flag.
2. The xtask installs `crates/cli` as the `bamlish` binary with Cargo's locked, forced install.
3. When requested, the xtask then installs `crates/mcp` as the `bamlish-mcp` binary the same way.

## Hexagonal Boundaries

No new boundary is needed: process execution already flows through xtask's private `cargo` and
`run` helpers.

## Out of Scope

- Installing generated libraries or BAML tooling.
- Changing Cargo's installation root.
- Installing the MCP server unless `--mcp` is passed.

## Risk

- [x] Breaking API changes: no.
- [x] New external dependency: no.
- [x] Feature flag required: no.
- [x] Existing local binaries are intentionally replaced with `--force`.
