# Plan: Remaining gm-audit Cleanup Items

## Goal

Close out the 6 remaining doob todos from the bamlish `/gm-audit` + `/gm-deps` pass: the
criterion/itertools dependency reviews, the crate-wide clippy allow, stale `deny.toml`
license entries, missing `cargo-outdated` doc coverage, and a doc-drift check on
`CONVERSATION_ANALYSIS.md`/`AGENTS.md` vs `baml_src/`.

## Architecture

- Crates affected: `bamlish` (root crate only — no `baml_client` edits, it's generated)
- No new traits/types
- Data flow: N/A — this is dependency/doc/lint hygiene, not feature work

## Tech Stack

- Rust edition per `Cargo.toml`, `cargo-deny` for license/advisory checks
- No new runtime dependencies. `cargo-outdated` added as a documented dev prerequisite only.

## Doob todo IDs (for completion after each task)

- Task 1 → `ul8en4o33i2xezpkl8oy` (criterion review)
- Task 2 → `bmswbitqy09biwhxvpwf` (clippy allow scope)
- Task 3 → `62uwx09puushfjps569b` (itertools review)
- Task 4 → `p452b1jh0owz0inibc3l` (deny.toml cleanup)
- Task 5 → `81370akactejjzi04z5l` (cargo-outdated docs)
- Task 6 → `cook5jrcwwlv28i8c72s` (doc drift check)

## Tasks

### Task 1: Review criterion 0.5.1 → 0.8.2 and decide

**Crate**: `bamlish` (dev-dependency)
**File(s)**: `Cargo.toml`, `benches/*.rs`
**Run**: `cargo bench --no-run`

1. Check current dev-dependency line:

   ```text
   grep -n "^criterion" Cargo.toml
   ```

2. Fetch the changelog for the 0.6–0.8 range:

   ```text
   cargo info criterion --registry crates-io
   ```

   Read `https://github.com/bheisler/criterion.rs/blob/master/CHANGELOG.md` sections for
   0.6.0, 0.7.0, 0.8.0. criterion 0.6+ requires the `cargo_bench_support` default feature
   and drops the deprecated `Criterion::default().with_plots()` API — check `benches/*.rs`
   for any use of `with_plots`, `Criterion::sample_size` positional args, or the old
   `criterion_group!`/`criterion_main!` macro forms (these are stable across 0.5→0.8, low risk).

3. Decision gate: if no `benches/*.rs` file uses removed APIs, proceed to bump. Otherwise stop
   and file a follow-up todo instead of bumping blind.
4. If proceeding:

   ```text
   cargo update -p criterion --precise 0.8.2
   cargo update -p criterion-plot --precise 0.8.2
   ```

5. Verify:

   ```text
   cargo bench --no-run    → compiles clean
   cargo test --workspace  → all green
   cargo deny check advisories → advisories ok
   ```

6. Run: `git branch --show-current`
   Verify output is `main`. If clean bump: stage `Cargo.lock` only.
   Commit: `git commit -m "chore(deps): bump criterion 0.5.1 -> 0.8.2" -- Cargo.lock`
   If NOT proceeding (blocked by API usage): make no commit, leave todo open with a note.
7. Mark todo: `doob todo complete ul8en4o33i2xezpkl8oy` (only if bump landed; otherwise skip
   and report why to the user before closing it).

### Task 2: Scope `#![allow(clippy::all)]` to generated code only

**Crate**: `bamlish`
**File(s)**: `src/lib.rs:1`
**Run**: `cargo clippy --workspace -- -D warnings`

1. Current state — `src/lib.rs:1` has a crate-wide `#![allow(clippy::all)]`. The generated
   `baml_client` is included via `#[path = "../baml_client/mod.rs"] pub mod baml_client;`
   at `src/lib.rs:5`, so the allow can move onto that module declaration instead of the crate.
2. Edit `src/lib.rs`:

   ```rust
   // Include the generated client from the crate root (baml-cli places it alongside src/)
   #[path = "../baml_client/mod.rs"]
   #[allow(clippy::all)]
   pub mod baml_client;
   ```

   Remove the `#![allow(clippy::all)]` line at the top of the file entirely.

3. Verify:

   ```text
   cargo clippy --workspace -- -D warnings
   ```

   Expected: passes with zero warnings (generated code is still allowed; hand-written
   `src/lib.rs` and `src/bin/bamlish.rs` are now linted normally).
   If new warnings surface in hand-written code, fix them inline (they'll be small —
   `src/lib.rs` is 56 lines, `src/bin/bamlish.rs` is 160 lines).

4. Run:

   ```text
   cargo test --workspace   → all green
   cargo fmt --all --check  → clean
   ```

5. Run: `git branch --show-current` → must be `main`.
   Commit: `git commit -m "refactor(lint): scope clippy::all allow to generated baml_client only" -- src/lib.rs`
6. Mark todo: `doob todo complete bmswbitqy09biwhxvpwf`

### Task 3: Review itertools 0.10.5 → 0.13.0

**Crate**: `bamlish` (transitive only — not a direct dependency)
**File(s)**: none (investigation task)
**Run**: `cargo tree -i itertools`

1. Confirm `itertools` is not a direct dependency:

   ```text
   grep -n "itertools" Cargo.toml   → no match (confirmed during audit)
   ```

2. Trace what pulls it in:

   ```text
   cargo tree -i itertools
   ```

3. Since it's transitive, `bamlish` cannot pin it directly without adding an explicit
   `[dependencies] itertools = "0.13"` entry it doesn't otherwise need — that would be
   an unjustified new direct dependency. Decision: **no code change**. The transitive
   version is controlled by whichever upstream crate (criterion or baml) depends on it;
   it will move when that upstream crate is bumped.
4. No commit for this task — it's a documented decision, not a change.
5. Mark todo: `doob todo complete 62uwx09puushfjps569b` with the reasoning above (no bump
   needed; not actionable at this crate's level).

### Task 4: Clean up stale `deny.toml` license allowances

**Crate**: `bamlish`
**File(s)**: `deny.toml:11-21`
**Run**: `cargo deny check licenses`

1. Current `[licenses] allow` list (`deny.toml:11-21`):

   ```toml
   allow = [
       "MIT",
       "Apache-2.0",
       "Apache-2.0 WITH LLVM-exception",
       "BSD-3-Clause",
       "ISC",
       "Unicode-DFS-2016",
       "Unicode-3.0",
       "MPL-2.0",
       "CDLA-Permissive-2.0",
   ]
   ```

   `cargo deny check` flags `Unicode-DFS-2016` (line 17) and `MPL-2.0` (line 19) as
   `license-not-encountered` — no current dependency uses either license.

2. Edit `deny.toml` to remove the two unmatched entries:

   ```toml
   allow = [
       "MIT",
       "Apache-2.0",
       "Apache-2.0 WITH LLVM-exception",
       "BSD-3-Clause",
       "ISC",
       "Unicode-3.0",
       "CDLA-Permissive-2.0",
   ]
   ```

3. Verify:

   ```text
   cargo deny check licenses   → licenses ok, zero license-not-encountered warnings
   ```

   If either warning still fires (a dependency does use one of these after all — the
   audit snapshot may be stale), keep that specific entry and only remove the one that's
   actually unmatched.

4. Run: `git branch --show-current` → must be `main`.
   Commit: `git commit -m "chore(deny): drop unmatched license allowances (Unicode-DFS-2016, MPL-2.0)" -- deny.toml`
5. Mark todo: `doob todo complete p452b1jh0owz0inibc3l`

### Task 5: Add `cargo-outdated` to documented prerequisites

**Crate**: `bamlish`
**File(s)**: `README.md:88-92`
**Run**: none (docs only)

1. Current section (`README.md:88-92`):

   ````markdown
   ## Dev tooling prerequisites

   ```bash
   cargo install cargo-deny --locked
   ```
   ````

   ```text

   ```

2. Replace with:

   ````markdown
   ## Dev tooling prerequisites

   ```bash
   cargo install cargo-deny --locked
   cargo install cargo-outdated --locked
   cargo install cargo-nextest --locked
   ```
   ````

   ```text

   ```

3. No build/test verification needed (docs-only change). Sanity-check the commands are
   correct by confirming each binary name matches its crates.io package:
   `cargo-deny`, `cargo-outdated`, `cargo-nextest` — all match.
4. Run: `git branch --show-current` → must be `main`.
   Commit: `git commit -m "docs: add cargo-outdated and cargo-nextest to dev prerequisites" -- README.md`
5. Mark todo: `doob todo complete 81370akactejjzi04z5l`

### Task 6: Check CONVERSATION_ANALYSIS.md / AGENTS.md for drift vs baml_src/

**Crate**: `bamlish`
**File(s)**: `CONVERSATION_ANALYSIS.md`, `AGENTS.md`, `baml_src/*.baml`
**Run**: none (investigation + doc fix if drift found)

1. Read `CONVERSATION_ANALYSIS.md` in full and list every BAML function name it references.
2. Read `AGENTS.md` in full and list every BAML function name / CLI command it references.
3. Cross-reference each named function against `baml_src/*.baml` (use Grep for
   `function <Name>` across `baml_src/`) and against the 5 CLI commands wired in
   `src/bin/bamlish.rs:148-159` (`quick-summarize`, `extract-decisions`,
   `summarize-conversation`, `local-chat`, `local-agent-summary`).
4. For each mismatch found (function described but not in `baml_src/`, or vice versa;
   CLI command described but not wired, or vice versa), note the specific file:line.
5. If drift is found: fix the stale doc references directly in
   `CONVERSATION_ANALYSIS.md`/`AGENTS.md` (correct the function/command names or remove
   the stale mention — do not invent new content).
   If no drift is found: no edit needed, close the todo with that finding.
6. Run: `git branch --show-current` → must be `main`.
   If edits were made, commit: `git commit -m "docs: fix stale function/command references in CONVERSATION_ANALYSIS.md/AGENTS.md" -- CONVERSATION_ANALYSIS.md AGENTS.md`
7. Mark todo: `doob todo complete cook5jrcwwlv28i8c72s`

## Risk

- Task 1 (criterion bump) is the only task with real breaking-change risk — gated behind
  an explicit API-usage check before touching `Cargo.lock`. Do not bump blind.
- All other tasks are low-risk (lint scoping, doc-only, config cleanup, or a no-op
  investigation).
- Every task commits independently by explicit pathspec (`git commit ... -- <path>`) to
  avoid sweeping up unrelated staged files, per the mistake made earlier in this session
  where `git commit` with no pathspec picked up pre-staged unrelated work.
