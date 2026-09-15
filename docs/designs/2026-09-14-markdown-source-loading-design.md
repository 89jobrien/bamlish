# Design: Markdown Source Loading

## Goal

Allow every generated Markdown runnable to resolve input from inline content, any explicit local
file path, or a guarded remote HTTPS URL before invoking its existing BAML function.

## Approved Approach

Keep BAML functions content-based because BAML v0.221 has no arbitrary text-file input type. Extend
the generated runnable/MCP/worker boundary with a backward-compatible source union that resolves real
content in Rust and then calls the existing generated BAML client.

## External Input Contract

Existing inline calls remain valid:

```json
{ "markdown": "# Guide" }
```

Local and remote source calls use a tagged union:

```json
{"source":{"kind":"path","path":"/absolute/or/relative/guide.md"}}
{"source":{"kind":"url","url":"https://example.com/guide.md"}}
```

Exactly one of `markdown` or `source` is required for every Markdown runnable.

## Crate Ownership

- **Core library**: `crates/core/src/markdown_source.rs` owns source types, policy, bounded loading,
  errors, and HTTP adapter behavior.
- **Runnable generator**: `xtask/src/mcp_codegen.rs` generates the source-aware input schema and
  resolves content before generated BAML calls.
- **BAML schema**: `baml_src/extensions/documents/markdown_analysis.baml` documents that runtime
  callers may resolve sources while direct generated BAML clients continue to receive content.

## Public API

```rust
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum MarkdownSource {
    Path { path: PathBuf },
    Url { url: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedMarkdown {
    content: String,
    source_label: Option<String>,
    requires_local_provider: bool,
}

impl LoadedMarkdown {
    pub fn content(&self) -> &str;
    pub fn source_label(&self) -> Option<&str>;
    pub fn requires_local_provider(&self) -> bool;
}

#[derive(Debug, Error)]
pub enum MarkdownSourceError {
    InvalidInput(String),
    Path(String),
    Url(String),
    UnsupportedContentType(String),
    TooLarge,
    InvalidUtf8,
}

pub async fn resolve_markdown_input(
    markdown: Option<String>,
    source: Option<MarkdownSource>,
) -> Result<LoadedMarkdown, MarkdownSourceError>;
```

## Local Path Policy

- Accept any explicitly supplied absolute or relative path.
- Canonicalize before reading and require a regular file.
- Reject control characters, paths longer than 4 KiB, files over 1 MiB, and non-UTF-8 content.
- Resolve relative paths against the invoking process working directory.
- Do not enumerate directories or infer paths.
- Force path-loaded content onto the matching local BAML provider without cloud fallback.

## Remote URL Policy

- Accept HTTPS only, with no username/password and port 443 only.
- Resolve DNS before each request and reject loopback, private, link-local, multicast, unspecified,
  documentation, and reserved IP ranges for IPv4 and IPv6.
- Disable automatic redirects; validate each redirect with the same policy and stop after three.
- Use ten-second connect/read timeouts.
- Accept Markdown/plain-text content types only.
- Enforce Content-Length when present and stream at most 1 MiB plus one detection byte.
- Reject non-UTF-8 response bodies.

## Data Flow

1. Generated input deserialization accepts optional `markdown` and optional `source`.
2. Runtime validation requires exactly one.
3. `resolve_markdown_input` returns bounded UTF-8 content and a source label.
4. Generated dispatch fills `source_path` from the source label when the caller omitted it.
5. Existing Markdown validation and BAML calls receive resolved content, not an unread path or URL.

## Boundaries

- `MarkdownSource` separates caller intent from resolved content.
- Source policy and bounded readers remain separate from generated BAML invocation dispatch.
- Ureq performs HTTPS transport with pinned DNS results and automatic decompression disabled.

## Files Changed

- `Cargo.toml`
- `Cargo.lock`
- `crates/core/Cargo.toml`
- `crates/core/src/lib.rs`
- `crates/core/src/markdown_source.rs`
- `xtask/src/mcp_codegen.rs`
- `xtask/tests/runnable_codegen.rs`
- `baml_src/extensions/documents/markdown_analysis.baml`
- `crates/core/tests/extensions_fake.rs`
- `README.md`
- Generated files under `crates/core/baml_client/`
- `crates/core/src/generated/runnables.rs`

## Out of Scope

- Native BAML filesystem or HTTP I/O, which BAML v0.221 does not support for arbitrary text files.
- Directory/glob loading.
- HTTP, FTP, `file://`, authenticated URLs, custom ports, or private-network URLs.
- Automatically redacting Markdown, which would alter document evidence and line references.

## Risk

- [x] Backward compatibility: inline `markdown` input remains accepted.
- [x] SSRF: fail-closed URL, DNS, redirect, port, timeout, and size policy.
- [x] Local disclosure: arbitrary explicit paths are intentionally allowed per user decision.
- [x] Resource exhaustion: metadata checks plus bounded streaming reads.
- [x] Provider disclosure: path-loaded content is forced local; inline and remote content follows
      configured provider routing.
