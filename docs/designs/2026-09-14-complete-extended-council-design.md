# Design: Complete Extended Council

## Goal

Complete Maintainability and Product/UX perspectives for branch and project councils and include
their results in extended synthesis.

## Approved Approach

Add the four missing BAML role functions, extend project output, and consume role results by name
rather than positional index.

## Crate Ownership

- **Owner**: BAML schemas in `baml_src/core/` own role prompts and typed outputs.
- **Affected component**: `xtask/src/project.rs` orchestrates concurrent role calls and synthesis.

## Public API

```baml
function AnalyzeBranch_MaintainabilityAssessor(
  branch_name: string,
  commits: string,
  sessions: string,
  commit_count: int,
  session_count: int,
  gkg_definitions: string,
  gkg_references: string,
  gkg_repo_map: string,
  files_changed: string,
  git_diff: string
) -> MaintainabilityAssessorInsight

function AnalyzeBranch_ProductUXAnalyst(
  branch_name: string,
  commits: string,
  sessions: string,
  commit_count: int,
  session_count: int,
  gkg_definitions: string,
  gkg_references: string,
  gkg_repo_map: string,
  files_changed: string,
  git_diff: string
) -> ProductUXAnalystInsight

function AnalyzeProject_MaintainabilityAssessor(
  project_name: string,
  repository_ref: string,
  recent_commits: string,
  commit_count: int,
  repository_map: string,
  sampled_project_files: string
) -> MaintainabilityAssessorInsight

function AnalyzeProject_ProductUXAnalyst(
  project_name: string,
  repository_ref: string,
  recent_commits: string,
  commit_count: int,
  repository_map: string,
  sampled_project_files: string
) -> ProductUXAnalystInsight
```

`ProjectCouncilInsight` gains optional maintainability/product scores and typed insights.
`SynthesizeProjectCouncilInsights` gains optional serialized inputs for both roles.

## Data Flow

1. Extended mode dispatches seven named roles concurrently.
2. Results enter a role-keyed map and are serialized with the existing size bound.
3. Branch or project synthesis receives all seven role results and returns optional extended fields.

## Integration Points

- Add both branch names and both project names to extended role arrays.
- Increase extended mode from six to eight model calls including synthesis.
- Expand project sampling to include HTML, CSS, JSX/TSX, Vue, Svelte, and template files while
  retaining existing file and byte caps.
- Prompts must say sampled evidence cannot prove absence or complete coverage.

## Out of Scope

- New council role types beyond the two already declared.
- Sequential role execution or cross-role debate before synthesis.
- Increasing evidence byte budgets or file-count caps.

## Risk

- [x] Four generated functions and four optional project fields are additive public API.
- [x] Extended mode cost rises from six to eight model calls.
- [x] Role-keyed lookup replaces fragile positional extraction.
- [x] Product/UX findings remain limited by sampled public repository evidence.
