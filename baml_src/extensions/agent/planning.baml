// Consolidates parallel planning from minibox and objective decomposition from cod/crux.
enum ParallelAgentTool {
  READ @alias("Read")
  GLOB @alias("Glob")
  GREP @alias("Grep")
  BASH @alias("Bash")
  WRITE @alias("Write")
  EDIT @alias("Edit")
  @@dynamic
}

enum ObjectiveLabel {
  BUG @alias("bug")
  FEATURE @alias("feature")
  IMPROVEMENT @alias("improvement")
  REFACTOR @alias("refactor")
  DOCUMENTATION @alias("documentation")
  TESTING @alias("testing")
  @@dynamic
}

class ParallelAgentSpec {
  name string @description("Unique kebab-case agent name")
  role string @description("One sentence describing the independent concern")
  instructions string @alias("prompt") @description("Complete self-contained prompt")
  tools (ParallelAgentTool @stream.done)[]
  @@dynamic
}

class ParallelAgentPlan {
  agents (ParallelAgentSpec @stream.done)[] @description("Two to five non-overlapping agents")
  @@dynamic
}

class NamedAgentResult {
  agent_name string
  result string @alias("output")
  error_message string? @alias("error")
}

class ParallelAgentFinding {
  finding string
  source_agents string[]
  @@dynamic
}

class ParallelAgentAction {
  action string
  rationale string
  source_agents string[]
  @@dynamic
}

class ParallelAgentSynthesis {
  summary string @stream.with_state
  key_findings (ParallelAgentFinding @stream.done)[]
  recommended_actions (ParallelAgentAction @stream.done)[]
  open_questions string[]
  @@dynamic
}

class ObjectiveTask {
  title string
  description string
  labels (ObjectiveLabel @stream.done)[]
  acceptance_criteria string[]
  @@dynamic
}

function DesignParallelAgents(
  task: string,
  repo_context: string,
  sdk_context: string
) -> ParallelAgentPlan {
  client Smart
  prompt #"
    Design the smallest set of two to five parallel agents needed for this task.
    Each agent must own a distinct concern, have a self-contained prompt, and receive
    only the tools it needs. Do not create a synthesis agent.

    Task:
    {{ task }}

    {% if repo_context %}Repository context:
    {{ repo_context }}
    {% endif %}

    {% if sdk_context %}Agent runtime context:
    {{ sdk_context }}
    {% endif %}

    {{ ctx.output_format }}
  "#
}

function SynthesizeParallelAgentResults(
  task: string,
  results: NamedAgentResult[]
) -> ParallelAgentSynthesis {
  client Smart
  prompt #"
    Reconcile these independent agent results into one coherent report. Deduplicate
    findings, preserve disagreements, rank actions, and identify unresolved questions.

    Original task:
    {{ task }}

    Agent results:
    {{ results }}

    {{ ctx.output_format }}
  "#
}

function DecomposeObjective(objective: string, repo_context: string) -> ObjectiveTask[] {
  client Smart
  prompt #"
    Decompose the objective into atomic, independently verifiable tasks. Include concrete
    acceptance criteria and only labels supported by the output schema.

    Objective:
    {{ objective }}

    {% if repo_context %}Repository context:
    {{ repo_context }}
    {% endif %}

    {{ ctx.output_format }}
  "#
}

test extension_design_parallel_agents_ollama {
  functions [DesignParallelAgents]
  args {
    task "Review a Rust API migration and its documentation in parallel."
    repo_context "Rust workspace with library and docs crates."
    sdk_context "Agents receive only their prompt and granted tools."
  }
  @@assert( {{ this.agents|length >= 2 and this.agents|length <= 5 }} )
}

test extension_synthesize_parallel_results_ollama {
  functions [SynthesizeParallelAgentResults]
  args {
    task "Review a Rust API migration."
    results [
      {
        agent_name "api"
        result "One breaking rename needs migration notes."
        error_message null
      }
      {
        agent_name "docs"
        result "README still uses the old method name."
        error_message null
      }
    ]
  }
  @@assert( {{ this.summary|length > 0 }} )
}

test extension_decompose_objective_ollama {
  functions [DecomposeObjective]
  args {
    objective "Add a versioned JSON export with tests and release notes."
    repo_context "Rust CLI using serde and cargo xtask."
  }
  @@assert( {{ this|length > 0 }} )
}
