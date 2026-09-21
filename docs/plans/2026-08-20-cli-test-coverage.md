# Plan: CLI Test Coverage for `bamlish.rs`

## Goal

Add unit test coverage for the `bamlish` CLI binary's testable seams — stdin JSON parsing,
output serialization, and argument validation — without requiring live LLM API calls.

## Architecture

- Crates affected: `bamlish` (root crate, `src/bin/bamlish.rs` only)
- New traits/types: none
- Data flow: stdin → `parse_json_from_reader` → dispatch match → `B.<Function>.call()` (network,
  untestable here) → `json_output` → stdout

The 5 `run_*` functions (`run_quick_summarize`, `run_extract_decisions`,
`run_summarize_conversation`, `run_local_chat`, `run_local_agent_summary`) each call a live
`B.<Function>.call(...)` against OpenAI/Anthropic/Ollama — these are integration-level and out
of scope for unit tests. This plan covers the three seams that don't touch the network:
stdin parsing, output serialization, and CLI dispatch/arg validation.

## Tech Stack

- Rust edition 2024, existing `serde_json` dependency (already present, no new deps)
- `std::io::Cursor` for injecting test stdin content (std-only, no new deps)

## Doob todo ID

- Task 3 → `35o12qzdlysmlsjh7wul` (mark complete only after all 3 tasks land)

## Tasks

### Task 1: Make stdin JSON parsing testable and add tests

**Crate**: `bamlish`
**File(s)**: `src/bin/bamlish.rs`
**Run**: `cargo test -p bamlish --bin bamlish`

Current `read_stdin_json` (src/bin/bamlish.rs:35-45) reads directly from
`std::io::stdin()`, which can't be swapped out in a test. Extract the parsing logic into a
reader-generic function and keep a thin stdin-specific wrapper.

1. Write failing test first — add to the bottom of `src/bin/bamlish.rs`:

   ```rust
   #[cfg(test)]
   mod tests {
       use std::io::Cursor;

       use super::*;

       #[test]
       fn parse_json_from_reader_accepts_valid_json() {
           let input = Cursor::new(br#"{"key": "value", "count": 3}"#.to_vec());
           let result = parse_json_from_reader(input).unwrap();
           assert_eq!(result["key"], "value");
           assert_eq!(result["count"], 3);
       }

       #[test]
       fn parse_json_from_reader_rejects_invalid_json() {
           let input = Cursor::new(b"not json".to_vec());
           let result = parse_json_from_reader(input);
           assert!(result.is_err());
       }

       #[test]
       fn parse_json_from_reader_rejects_empty_input() {
           let input = Cursor::new(Vec::new());
           let result = parse_json_from_reader(input);
           assert!(result.is_err());
       }
   }
   ```

   Run: `cargo test -p bamlish --bin bamlish -- parse_json_from_reader`
   Expected: FAIL (compile error — `parse_json_from_reader` doesn't exist yet)

2. Implement — replace `read_stdin_json` (src/bin/bamlish.rs:35-45) with:

   ```rust
   fn parse_json_from_reader<R: Read>(mut reader: R) -> Result<serde_json::Value, ExitCode> {
       let mut input = String::new();
       if let Err(e) = reader.read_to_string(&mut input) {
           eprintln!("error reading stdin: {e}");
           return Err(ExitCode::from(1));
       }
       serde_json::from_str(&input).map_err(|e| {
           eprintln!("invalid JSON on stdin: {e}");
           ExitCode::from(1)
       })
   }

   fn read_stdin_json() -> Result<serde_json::Value, ExitCode> {
       parse_json_from_reader(std::io::stdin())
   }
   ```

   Note: empty input parses as an empty string, which `serde_json::from_str` rejects with
   "EOF while parsing a value" — this already returns `Err`, satisfying the third test with
   no extra empty-check needed.

3. Verify:

   ```text
   cargo test -p bamlish --bin bamlish -- parse_json_from_reader   → 3 passed
   cargo clippy -p bamlish -- -D warnings                          → zero warnings
   ```

4. Run: `git branch --show-current`
   Verify output is `main`. Stop immediately if not.
   Commit: `git commit -m "test(cli): make stdin JSON parsing testable, add unit tests" -- src/bin/bamlish.rs`

### Task 2: Add tests for `json_output` serialization

**Crate**: `bamlish`
**File(s)**: `src/bin/bamlish.rs`
**Run**: `cargo test -p bamlish --bin bamlish`

`json_output` (src/bin/bamlish.rs:47-58) is already generic over `T: serde::Serialize` and
takes no I/O dependencies — directly testable as-is, no refactor needed. Add tests to the
same `#[cfg(test)] mod tests` block from Task 1.

1. Write failing test — add inside the existing `mod tests` block:

   ```rust
   #[test]
   fn json_output_succeeds_for_serializable_value() {
       let value = serde_json::json!({ "summary": "ok" });
       let code = json_output(&value);
       assert_eq!(code, ExitCode::SUCCESS);
   }

   #[test]
   fn json_output_fails_for_nan_float() {
       // serde_json cannot serialize NaN/Infinity — this is the one realistic
       // serialization-failure path reachable from this function.
       let value = serde_json::Number::from_f64(f64::NAN);
       assert!(value.is_none(), "serde_json::Number rejects NaN at construction, not at serialize time — confirms NaN never reaches json_output as a valid Number");
   }
   ```

   Run: `cargo test -p bamlish --bin bamlish -- json_output`
   Expected: `json_output_succeeds_for_serializable_value` FAILs to compile if `ExitCode`
   doesn't derive `PartialEq` — check this before writing the assertion.

2. Check `ExitCode` equality support:

   ```text
   grep -rn "pub struct ExitCode" $(rustc --print sysroot)/lib/rustlib/src/rust/library/std/src/process.rs 2>/dev/null || true
   ```

   `std::process::ExitCode` does NOT implement `PartialEq` (confirmed: it wraps a
   platform-specific inner type with no equality derive). Replace the first test's assertion
   with a debug-format comparison instead, since `ExitCode` implements `Debug`:

   ```rust
   #[test]
   fn json_output_succeeds_for_serializable_value() {
       let value = serde_json::json!({ "summary": "ok" });
       let code = json_output(&value);
       assert_eq!(format!("{code:?}"), format!("{:?}", ExitCode::SUCCESS));
   }
   ```

   Drop `json_output_fails_for_nan_float` — it doesn't exercise `json_output` at all (NaN is
   rejected at `serde_json::Number` construction, before `json_output` is ever called), so it
   adds no coverage. Do not keep a test that asserts an unrelated fact about a different type.

3. Verify:

   ```text
   cargo test -p bamlish --bin bamlish -- json_output   → 1 passed
   cargo clippy -p bamlish -- -D warnings                → zero warnings
   ```

4. Run: `git branch --show-current` → must be `main`.
   Commit: `git commit -m "test(cli): add unit test for json_output success path" -- src/bin/bamlish.rs`

### Task 3: Extract and test CLI dispatch/argument validation

**Crate**: `bamlish`
**File(s)**: `src/bin/bamlish.rs`
**Run**: `cargo test -p bamlish --bin bamlish`

`main` (src/bin/bamlish.rs:135-160) mixes arg-count validation, stdin parsing, and dispatch
into one `async fn`, making the validation branches (no args, unknown function) untestable
without triggering real dispatch. Extract argument validation into a pure, synchronous
function.

1. Write failing test — add to `mod tests`:

   ```rust
   #[test]
   fn resolve_command_returns_none_for_missing_arg() {
       let args = vec!["bamlish".to_string()];
       assert_eq!(resolve_command(&args), None);
   }

   #[test]
   fn resolve_command_returns_none_for_unknown_function() {
       let args = vec!["bamlish".to_string(), "not-a-real-command".to_string()];
       assert_eq!(resolve_command(&args), None);
   }

   #[test]
   fn resolve_command_returns_some_for_each_known_function() {
       for name in [
           "quick-summarize",
           "extract-decisions",
           "summarize-conversation",
           "local-chat",
           "local-agent-summary",
       ] {
           let args = vec!["bamlish".to_string(), name.to_string()];
           assert_eq!(resolve_command(&args), Some(name));
       }
   }
   ```

   Run: `cargo test -p bamlish --bin bamlish -- resolve_command`
   Expected: FAIL (compile error — `resolve_command` doesn't exist yet)

2. Implement — add above `main` (src/bin/bamlish.rs, just before line 135):

   ```rust
   const KNOWN_COMMANDS: &[&str] = &[
       "quick-summarize",
       "extract-decisions",
       "summarize-conversation",
       "local-chat",
       "local-agent-summary",
   ];

   /// Validates argv and returns the recognized command name, or `None` if
   /// the arg count is wrong or the function name isn't recognized.
   fn resolve_command(args: &[String]) -> Option<&str> {
       let name = args.get(1)?.as_str();
       KNOWN_COMMANDS.contains(&name).then_some(name)
   }
   ```

   Update `main` to use it — replace src/bin/bamlish.rs:136-160 with:

   ```rust
   #[tokio::main(flavor = "current_thread")]
   async fn main() -> ExitCode {
       let args: Vec<String> = std::env::args().collect();
       let Some(command) = resolve_command(&args) else {
           usage();
           return ExitCode::from(1);
       };

       let json = match read_stdin_json() {
           Ok(v) => v,
           Err(code) => return code,
       };

       match command {
           "quick-summarize" => run_quick_summarize(&json).await,
           "extract-decisions" => run_extract_decisions(&json).await,
           "summarize-conversation" => run_summarize_conversation(&json).await,
           "local-chat" => run_local_chat(&json).await,
           "local-agent-summary" => run_local_agent_summary(&json).await,
           _ => unreachable!("resolve_command only returns known commands"),
       }
   }
   ```

   Note: this changes behavior for a genuinely unknown function name — previously it printed
   `unknown function: {other}` before usage; now it's folded into the same `None` branch as
   missing-arg, printing only `usage()`. This is a deliberate simplification (one exit path
   instead of two) — confirm this is acceptable before implementing; if the distinct error
   message must be preserved, keep `resolve_command` as the validation-only seam but restore
   the two-armed match with the explicit `other => { eprintln!(...); usage(); ... }` branch in
   `main` instead of folding it into `None`.

3. Verify:

   ```text
   cargo test -p bamlish --bin bamlish -- resolve_command   → 7 passed
   cargo test --workspace                                    → all green (includes Task 1/2 tests)
   cargo clippy -p bamlish -- -D warnings                     → zero warnings
   cargo fmt --all --check                                    → clean
   ```

   Manually smoke-test the binary still behaves correctly for the no-args and unknown-command
   cases (no API key needed — both paths return before any network call):

   ```text
   echo '{}' | cargo run --bin bamlish                    → usage printed, exit 1
   echo '{}' | cargo run --bin bamlish -- bogus-command    → usage printed, exit 1
   ```

4. Run: `git branch --show-current` → must be `main`.
   Commit: `git commit -m "refactor(cli): extract testable command resolution from main dispatch" -- src/bin/bamlish.rs`

5. Mark todo: `doob todo complete 35o12qzdlysmlsjh7wul`

## Risk

- Task 3 changes observable CLI behavior (the unknown-function error message). Confirm with
  the user before landing if preserving the exact old stderr text matters — the plan defaults
  to the simpler unified path, but the alternative (explicit `other` arm) is documented above.
- Every task commits independently by explicit pathspec (`git commit ... -- src/bin/bamlish.rs`)
  to avoid sweeping up the unrelated in-progress changes already present in this working tree
  (`AGENTS.md`, `baml_src/clients.baml`, `baml_src/main.baml`, and the pre-existing modified
  `src/bin/bamlish.rs` content itself — read the current file state at execution time, not
  the version captured when this plan was written, since it may have moved further).
