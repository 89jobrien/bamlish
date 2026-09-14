# Design: Public Project Analysis Xtasks

## Goal

Add native xtask workflows that run Bamlish council and productivity analysis exclusively against
content already published in a verified public GitHub repository.

## Approved Approach

Use native typed recipes with three commands: branch council, whole-project audit, and productivity.
Every workflow fails closed unless `gh` verifies the origin repository is public, and every prompt is
built only from local remote-tracking Git objects representing content published on GitHub.

## Command Surface

```text
cargo xtask project council [PATH] [--base BRANCH] [--extended]
cargo xtask project audit [PATH] [--extended]
cargo xtask project productivity [PATH] [--days DAYS]
```

`PATH` defaults to `.`, `--base` defaults to `main`, `--days` defaults to `7`, and council commands
use the three-role core mode unless `--extended` adds security and performance reviewers.

## Crate Ownership

- **Owner crate**: `xtask` - it owns workspace orchestration and local process execution.
- **Dependency**: `bamlish` - provides generated function dispatch and structured outputs.
- **Required executables**: `git`, `gh`, and `redact` - respectively read published Git objects,
  verify GitHub visibility, and remove residual secrets or PII before provider calls.

## Public API

The new items are crate-private because xtask is a binary crate.

### Traits

```rust
trait CommandRunner {
    fn output(
        &self,
        cwd: &Path,
        program: &str,
        args: &[&str],
        max_bytes: usize,
    ) -> Result<String>;

    fn output_with_input(
        &self,
        cwd: &Path,
        program: &str,
        args: &[&str],
        input: &[u8],
        max_bytes: usize,
    ) -> Result<String>;
}
```

### Types

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CouncilMode {
    Core,
    Extended,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct PublicProject {
    root: PathBuf,
    github_slug: String,
    branch: String,
    remote_branch: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ProjectContext {
    project: PublicProject,
    commits: String,
    commit_count: i64,
    definitions: String,
    references: String,
    repo_map: String,
    files_changed: String,
    source_excerpt: String,
}

#[derive(Debug, Subcommand)]
enum ProjectTask {
    Council {
        path: PathBuf,
        base: String,
        extended: bool,
    },
    Audit {
        path: PathBuf,
        extended: bool,
    },
    Productivity {
        path: PathBuf,
        days: u32,
    },
}
```

### Functions

```rust
async fn run(task: ProjectTask) -> Result<()>;
fn verify_public_project(runner: &impl CommandRunner, path: &Path) -> Result<PublicProject>;
fn collect_branch_context(
    runner: &impl CommandRunner,
    project: PublicProject,
    base: &str,
) -> Result<ProjectContext>;
fn collect_audit_context(
    runner: &impl CommandRunner,
    project: PublicProject,
) -> Result<ProjectContext>;
fn collect_productivity_context(
    runner: &impl CommandRunner,
    project: PublicProject,
    days: u32,
) -> Result<ProjectContext>;
fn redact_context(runner: &impl CommandRunner, context: ProjectContext) -> Result<ProjectContext>;
async fn analyze_council(context: &ProjectContext, mode: CouncilMode) -> Result<Value>;
async fn analyze_productivity(context: &ProjectContext, days: u32) -> Result<Value>;
```

## Public Data Invariant

1. `git remote get-url origin` must identify `github.com/<owner>/<repo>`.
2. `gh repo view <owner>/<repo> --json visibility --jq .visibility` must return `PUBLIC`.
3. The current branch must have an existing `refs/remotes/origin/<branch>` remote-tracking ref.
4. Branch council reads only `origin/<base>...origin/<branch>`; option-like revisions are rejected
   and revisions are resolved to commit IDs before use.
5. Audit reads manifests, documentation, repository maps, and representative source excerpts only
   through `git ls-tree` and `git show` at the verified remote branch.
6. Productivity uses `git log --since=<days> days ago` on the verified remote branch.
7. Local diffs, untracked files, unpushed commits, filesystem source reads, DevLoop sessions, and GKG
   state are never included in provider input.

## Data Flow

1. Clap parses the project workflow and target path.
2. `ProcessCommandRunner` verifies the public GitHub repository and resolves safe remote commits.
3. A workflow collector reads only bounded public Git objects; external Git diff/textconv drivers are
   disabled.
4. `redact --profile full` processes every text field; redaction failure stops the workflow.
5. Council roles run concurrently and synthesis receives bounded structured role results.
6. The final BAML result is pretty-printed as JSON on stdout; diagnostics use stderr.

## Hexagonal Boundaries

- **Port**: `CommandRunner` isolates bounded process execution and redaction input for tests.
- **Adapter**: `ProcessCommandRunner` executes fixed-argv Git, GitHub CLI, and redaction commands with
  bounded stdout/stderr and a timeout.
- **LLM boundary**: the generated Bamlish runtime owns provider routing and typed output parsing.

## Input Bounds

- Every subprocess stdout/stderr is drained with a fixed memory ceiling and 30-second timeout.
- Commits and source excerpts: 16 KiB each.
- Definitions, references, and changed files: 8 KiB each.
- Repository map: 12 KiB.
- Individual council results are truncated before synthesis.

## Files Changed

- `xtask/src/main.rs`
- `xtask/src/project.rs`
- `xtask/Cargo.toml`
- `Cargo.lock`
- `README.md`
- `AGENTS.md`

## Out of Scope

- Sending private repository content or local-only development state to providers.
- Fetching or mutating target repositories.
- Running GKG or DevLoop against local files.
- Persisting reports in target repositories.
- Supporting arbitrary generated BAML functions through this command group.

## Risk

- [x] Breaking API changes: no; commands are additive.
- [x] New third-party crate: no; xtask adds existing workspace dependencies.
- [x] Public-data disclosure: fail-closed GitHub visibility and remote-ref checks.
- [x] Secret disclosure: fail-closed full-profile redaction before provider calls.
- [x] Target mutation: no; fixed read-only Git/GitHub commands only.
- [x] Resource exhaustion: bounded process reads, provider inputs, and timeouts.
