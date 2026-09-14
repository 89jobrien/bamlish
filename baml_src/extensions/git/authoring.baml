// Consolidates commit/PR/changelog generation from minibox, langchainx, devkit, and crux.
enum CommitType {
  FEAT @alias("feat")
  FIX @alias("fix")
  DOCS @alias("docs")
  REFACTOR @alias("refactor")
  TEST @alias("test")
  CHORE @alias("chore")
  PERF @alias("perf")
  CI @alias("ci")
  @@dynamic
}

enum PullRequestChangeType {
  FEATURE @alias("feature")
  FIX @alias("fix")
  REFACTOR @alias("refactor")
  TEST @alias("test")
  DOCUMENTATION @alias("documentation")
  CI @alias("CI")
  OTHER @alias("other")
  @@dynamic
}

enum ChangelogCategory {
  ADDED @alias("Added")
  CHANGED @alias("Changed")
  FIXED @alias("Fixed")
  REMOVED @alias("Removed")
  SECURITY @alias("Security")
  @@dynamic
}

class GitCommitContext {
  branch string
  staged_diff string
  staged_stat string
  unstaged_stat string?
  recent_log string
  status string
}

class CommitMessage {
  commit_type CommitType @stream.done @stream.not_null
  scope string?
  description string @description("Imperative description without trailing period")
  body string?
  @@dynamic
}

class PullRequestContext {
  base_branch string
  commits string
  diff_stat string
  diff string
  repository_context string?
}

class PullRequestChange {
  change_type PullRequestChangeType @stream.done @stream.not_null
  description string
  files string[]
  @@dynamic
}

class PullRequestDescription {
  title string @description("Short pull-request title of at most 72 characters")
  summary string @description("Two to four sentences explaining what changed and why")
  changes (PullRequestChange @stream.done)[]
  test_plan string[]
  @@dynamic
}

class ChangelogEntry {
  category ChangelogCategory @stream.done @stream.not_null
  description string
  references string[] @description("Commit hashes, issue identifiers, or affected components")
  @@dynamic
}

class Changelog {
  title string
  summary string @stream.with_state
  entries (ChangelogEntry @stream.done)[]
  @@dynamic
}

function GenerateCommitMessage(context: GitCommitContext) -> CommitMessage {
  client Smart
  prompt #"
    Generate a conventional commit message for the staged changes. Match the recent
    repository style. Keep the rendered subject at most 72 characters, use imperative
    mood, and exclude co-author trailers.

    Branch: {{ context.branch }}
    Recent commits:
    {{ context.recent_log }}

    Status:
    {{ context.status }}

    Staged stat:
    {{ context.staged_stat }}

    Staged diff:
    ```diff
    {{ context.staged_diff }}
    ```

    {% if context.unstaged_stat %}Unstaged changes are not part of this commit:
    {{ context.unstaged_stat }}
    {% endif %}

    {{ ctx.output_format }}
  "#
}

function DraftPullRequest(context: PullRequestContext) -> PullRequestDescription {
  client Smart
  prompt #"
    Draft a pull-request description from the branch evidence. Explain why the change
    matters, group changes by type, cite affected files where visible, and provide a
    concrete verification plan.

    Base branch: {{ context.base_branch }}
    Commits:
    {{ context.commits }}

    Diff stat:
    {{ context.diff_stat }}

    Diff:
    ```diff
    {{ context.diff }}
    ```

    {% if context.repository_context %}Repository context:
    {{ context.repository_context }}
    {% endif %}

    {{ ctx.output_format }}
  "#
}

function GenerateChangelog(
  project: string,
  git_log: string,
  format: "conventional" | "prose"
) -> Changelog {
  client Smart
  prompt #"
    Generate a {{ format }} changelog for {{ project }} from this git history. Focus on
    user impact, consolidate duplicate commits, and retain useful issue or commit references.

    Git history:
    {{ git_log }}

    {{ ctx.output_format }}
  "#
}

test extension_generate_commit_message_ollama {
  functions [GenerateCommitMessage]
  args {
    context {
      branch "feature/dynamic-types"
      staged_diff "+class DynamicResult {\n+  @@dynamic\n+}"
      staged_stat "baml_src/result.baml | 3 +++"
      unstaged_stat null
      recent_log "feat(schema): add typed extraction"
      status "M baml_src/result.baml"
    }
  }
  @@assert( {{ this.description|length > 0 }} )
}

test extension_draft_pull_request_ollama {
  functions [DraftPullRequest]
  args {
    context {
      base_branch "main"
      commits "feat: add runtime-extensible extraction schemas"
      diff_stat "6 files changed, 240 insertions"
      diff "Adds dynamic enums, classes, tests, and generated clients."
      repository_context "Bamlish is a shared BAML schema library."
    }
  }
  @@assert( {{ this.title|length > 0 }} )
}

test extension_generate_changelog_ollama {
  functions [GenerateChangelog]
  args {
    project "bamlish"
    git_log "feat: add dynamic extraction\nfix: recursively scan extension schemas"
    format "conventional"
  }
  @@assert( {{ this.entries|length > 0 }} )
}
