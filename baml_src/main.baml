client<llm> GPT4 {
  provider openai
  options {
    model "gpt-4o-mini"
    api_key env.OPENAI_API_KEY
  }
}

class AgentInsight {
  agent_id string
  summary string
  risk_level "low" | "medium" | "high"
  recommendations string[]
  confidence float
}

function GetAgentInsights(agents: string) -> AgentInsight[] {
  client GPT4
  prompt #"
    Analyze these agent states and provide insights:
    {{ agents }}

    Look for patterns, anomalies, and actionable recommendations.
    Focus on error rates, performance trends, and potential issues.
  "#
}
