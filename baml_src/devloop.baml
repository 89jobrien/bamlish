// DevLoop schemas for agent tasks, code analysis, and planning

// Task item in an agent workflow
class TaskItem {
  id string? @description("Unique task identifier")
  name string @description("Task name or description")
  status string @description("Task status: pending, in_progress, complete")
}

// Complete agent response with streaming support
class AgentResponse {
  title string? @description("Project or task title")
  description string? @description("Detailed description")
  items TaskItem[] @description("List of tasks to execute")
  completed bool @description("Whether all tasks are done")
}

// Code analysis result
class CodeAnalysis {
  file_path string @description("Path to the file")
  summary string @description("High-level summary")
  issues string[] @description("Potential issues or improvements")
  complexity string @description("Complexity assessment: low, medium, high")
}

// Agent plan for implementation
class AgentPlan {
  goal string @description("Overall goal")
  approach string @description("Implementation approach")
  steps string[] @description("Step-by-step plan")
  risks string[] @description("Potential risks or challenges")
  estimated_effort string @description("Effort estimate")
}

// Build an AI agent system with streaming task updates
function BuildAgentSystem(prompt: string) -> AgentResponse {
  client CustomGPT5
  prompt #"
    You are building an AI agent system based on this request:
    {{ prompt }}

    Break it down into concrete tasks with clear status tracking.
    Start with high-level architecture, then implementation steps.

    {{ ctx.output_format }}
  "#
}

// Analyze code for issues and improvements
function AnalyzeCode(code: string, language: string) -> CodeAnalysis {
  client CustomGPT5
  prompt #"
    Analyze this {{ language }} code:

    ```{{ language }}
    {{ code }}
    ```

    Identify issues, suggest improvements, and assess complexity.

    {{ ctx.output_format }}
  "#
}

// Create an implementation plan
function CreatePlan(requirement: string) -> AgentPlan {
  client CustomGPT5
  prompt #"
    Create a detailed implementation plan for:
    {{ requirement }}

    Include approach, steps, risks, and effort estimate.
    Be specific and actionable.

    {{ ctx.output_format }}
  "#
}

// Test: Build an agent system
test build_agent_test {
  functions [BuildAgentSystem]
  args {
    prompt "Build a task management system with real-time updates"
  }
}

// Test: Analyze code
test analyze_code_test {
  functions [AnalyzeCode]
  args {
    code "fn main() { println!(\"Hello\"); }"
    language "rust"
  }
}

// Test: Create plan
test create_plan_test {
  functions [CreatePlan]
  args {
    requirement "Add WebSocket streaming to desktop app"
  }
}
