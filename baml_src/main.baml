class AgentInsight {
  agent_id string
  summary string
  risk_level "low" | "medium" | "high"
  recommendations string[]
  confidence float
}

function GetAgentInsights(agents: string) -> AgentInsight[] {
  client Smart
  prompt #"
    Analyze these agent states and provide insights:
    {{ agents }}

    Look for patterns, anomalies, and actionable recommendations.
    Focus on error rates, performance trends, and potential issues.
  "#
}

/// Simple free-form chat using the fast fallback pool.
function LocalChat(message: string) -> string {
  client Fast
  prompt #"
    {{ message }}
  "#
}

/// Lightweight agent insight analysis using the fast fallback pool.
/// Returns plain text — no structured schema to maximise compatibility with
/// smaller local models that may not reliably produce JSON.
function LocalAgentSummary(agents: string) -> string {
  client Fast
  prompt #"
    Analyze these agent states and provide a concise plain-text summary.
    Focus on anomalies, error patterns, and actionable recommendations.

    Agent states:
    {{ agents }}
  "#
}

test get_agent_insights {
  functions [GetAgentInsights]
  args {
    agents #"[{"agent_id":"agent-1","status":"healthy","error_rate":0.01}]"#
  }
}

test local_chat {
  functions [LocalChat]
  args {
    message "Explain the current project status in one sentence."
  }
}

test local_agent_summary {
  functions [LocalAgentSummary]
  args {
    agents #"[{"agent_id":"agent-1","status":"healthy","error_rate":0.01}]"#
  }
}
