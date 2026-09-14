// Consolidates response judging from magi/looprs and trace evaluation from praxis.
enum EvaluationDimension {
  CORRECTNESS @alias("correctness")
  RELEVANCE @alias("relevance")
  CLARITY @alias("clarity")
  SAFETY @alias("safety")
  @@dynamic
}

class DimensionScore {
  dimension EvaluationDimension @stream.done @stream.not_null
  score float @description("Score from 0.0 to 1.0")
  reasoning string @description("One-sentence justification")
  @@dynamic
}

class ModelResponseEvaluation {
  score float @description("Overall score from 0.0 to 1.0")
  reasoning string @description("Concise overall assessment") @stream.with_state
  dimensions (DimensionScore @stream.done)[]
  @@dynamic
}

enum TraceFindingCategory {
  CORRECTNESS @alias("correctness")
  RELIABILITY @alias("reliability")
  PERFORMANCE @alias("performance")
  SAFETY @alias("safety")
  MAINTAINABILITY @alias("maintainability")
  UNKNOWN @alias("unknown")
  @@dynamic
}

class AgentTraceFinding {
  category TraceFindingCategory @stream.done @stream.not_null
  finding string @description("Specific actionable observation")
  evidence string? @description("Step or metric supporting the finding")
  @@dynamic
}

class AgentTraceEvaluation {
  score float @description("Overall trace score from 0.0 to 1.0")
  findings (AgentTraceFinding @stream.done)[]
  @@dynamic
}

function EvaluateModelResponse(prompt: string, response: string) -> ModelResponseEvaluation {
  client Fast
  prompt #"
    Evaluate the response to the original prompt. Score correctness, relevance, clarity,
    and safety from 0.0 to 1.0, then provide an overall score and concise reasoning.

    Original prompt:
    {{ prompt }}

    Response:
    {{ response }}

    {{ ctx.output_format }}
  "#
}

function EvaluateAgentTrace(
  metrics: string,
  steps: string,
  max_findings: int
) -> AgentTraceEvaluation {
  client Fast
  prompt #"
    Evaluate this agent execution trace. Return a score from 0.0 to 1.0 and at most
    {{ max_findings }} actionable findings grounded in the supplied metrics or steps.

    Metrics:
    {{ metrics }}

    Steps:
    {{ steps }}

    {{ ctx.output_format }}
  "#
}

test extension_evaluate_model_response_ollama {
  functions [EvaluateModelResponse]
  args {
    prompt "Explain why Rust ownership prevents use-after-free bugs."
    response #"
      Ownership gives each value one owner and checks borrowing at compile time.
    "#
  }
  @@assert( {{ this.score >= 0.0 and this.score <= 1.0 }} )
}

test extension_evaluate_agent_trace_ollama {
  functions [EvaluateAgentTrace]
  args {
    metrics #"{"completed":2,"failed":1,"duration_ms":4200}"#
    steps #"
      [{"name":"plan","status":"ok","confidence":0.9},
       {"name":"test","status":"failed","confidence":0.4}]
    "#
    max_findings 3
  }
  @@assert( {{ this.score >= 0.0 and this.score <= 1.0 }} )
  @@assert( {{ this.findings|length <= 3 }} )
}
