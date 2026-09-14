// Consolidates taskit's structured merge-conflict resolver contract.
enum MergeResolutionStrategy {
  TAKE_OURS @alias("take ours")
  TAKE_THEIRS @alias("take theirs")
  COMBINE @alias("combine both changes")
  REWRITE @alias("rewrite to preserve both intents")
  HUMAN_REQUIRED @alias("human review required")
  @@dynamic
}

class MergeConflictInput {
  path string @description("Repository-relative file path")
  ours string @description("Content from the current branch")
  theirs string @description("Content from the incoming branch")
  base string? @description("Common ancestor content or conflict-marked content")
}

class ResolvedMergeConflict {
  path string @description("Must exactly match an input path")
  content string @description("Complete resolved content without conflict markers")
  confidence float @description("Confidence from 0.0 to 1.0")
  strategy MergeResolutionStrategy @stream.done @stream.not_null
  rationale string @description("Concise explanation of how both intents were handled")
  @@dynamic
}

class MergeConflictResolution {
  resolved (ResolvedMergeConflict @stream.done)[]
  needs_human string[] @description("Input paths that cannot be resolved with confidence")
  @@dynamic
}

function ResolveMergeConflicts(files: MergeConflictInput[]) -> MergeConflictResolution {
  client Smart
  prompt #"
    Resolve these Git merge conflicts while preserving the intent of both sides. Return
    complete valid file content and never emit conflict markers. Escalate a path to
    needs_human instead of guessing when confidence is below 0.7.

    Files:
    {{ files }}

    {{ ctx.output_format }}
  "#
}

test extension_resolve_merge_conflicts_ollama {
  functions [ResolveMergeConflicts]
  args {
    files [
      {
        path "src/lib.rs"
        ours "pub fn status() -> &'static str { \"ready\" }"
        theirs "pub fn status() -> &'static str { \"healthy\" }"
        base "pub fn status() -> &'static str { \"ok\" }"
      }
    ]
  }
  @@assert( {{ this.resolved|length + this.needs_human|length == 1 }} )
  @@assert( {{ this.resolved|length == 0 or this.resolved[0].path == "src/lib.rs" }} )
  @@assert( {{ this.needs_human|length == 0 or this.needs_human[0] == "src/lib.rs" }} )
  @@assert( {{ this.resolved|length == 0 or not ("<<<<<<<" in this.resolved[0].content) }} )
  @@assert( {{ this.resolved|length == 0 or not ("=======" in this.resolved[0].content) }} )
  @@assert( {{ this.resolved|length == 0 or not (">>>>>>>" in this.resolved[0].content) }} )
}
