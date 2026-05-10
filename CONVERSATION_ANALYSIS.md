# Claude Conversation Analysis with BAML

This document describes how to use the BAML conversation analysis schema to parse and analyze Claude Code conversation transcripts.

## Overview

Claude Code stores conversation transcripts as JSONL files at:

```
~/.claude/projects/<project-name>/<session-id>.jsonl
```

The `conversation_analysis.baml` schema provides:

- **Types** for all message formats (user, assistant, system, progress, queue-operation)
- **Functions** for analyzing conversations (summarization, tool usage, task tracking)
- **Tests** validating the schema with real conversation data

## File Structure

Each line in a `.jsonl` file is a JSON object representing an event:

```json
{
  "type": "user|assistant|system|progress|queue-operation|file-history-snapshot",
  "uuid": "unique-id",
  "timestamp": "2026-03-04T10:20:40.185Z",
  "sessionId": "session-uuid"
  //... type-specific fields
}
```

### Message Types

| Type                    | Count (typical) | Description                                   |
| ----------------------- | --------------- | --------------------------------------------- |
| `progress`              | Most common     | Hook execution, task updates, background jobs |
| `assistant`             | Common          | Claude's responses (text, thinking, tool_use) |
| `user`                  | Common          | User messages and commands                    |
| `file-history-snapshot` | Occasional      | File backup snapshots                         |
| `system`                | Occasional      | System messages (command output, logs)        |
| `queue-operation`       | Rare            | Background task notifications                 |

## BAML Schema Types

### Core Types

- **`TokenUsage`** - API call statistics (input/output tokens, cache hits)
- **`ToolUse`** - Tool invocation (name, ID, description, input summary)
- **`AssistantContentBlock`** - Content block (text, thinking, or tool_use)
- **`UserMessage`** - User message with metadata
- **`AssistantMessage`** - Assistant response with content blocks and usage
- **`SystemMessage`** - System events and logs
- **`ProgressEvent`** - Hook execution and progress tracking
- **`QueueOperation`** - Background task notifications

### Analysis Result Types

- **`ConversationSummary`** - High-level session overview with metrics
- **`ToolUsageAnalysis`** - Tool usage patterns and efficiency
- **`TaskProgressionAnalysis`** - Task completion and workflow analysis
- **`ConversationDecision`** - Key decisions with rationale
- **`ProblemSolution`** - Problems encountered and solutions

## BAML Functions

### 1. SummarizeConversation

Generate comprehensive conversation summary.

```rust
use baml_client::baml_client::SummarizeConversation;

let summary = SummarizeConversation::run(
 transcript_excerpt, // Key moments from conversation
 session_id, // UUID
 total_messages, // Count
 total_tool_uses // Count
).await?;

println!("Title: {}", summary.title);
println!("Accomplishments: {:#?}", summary.key_accomplishments);
println!("Next steps: {:#?}", summary.next_steps);
```

**Returns:** `ConversationSummary` with:

- Title and executive summary
- Key accomplishments
- Decisions made
- Tasks completed/pending
- Technologies used
- Files modified
- Session metrics
- Next steps

### 2. AnalyzeToolUsage

Analyze tool usage patterns and efficiency.

```rust
use baml_client::baml_client::AnalyzeToolUsage;

let analysis = AnalyzeToolUsage::run(
 tool_usage_json, // JSON with all tool invocations
 session_id // UUID
).await?;

println!("Efficiency: {}", analysis.efficiency_score);
println!("Most productive: {:#?}", analysis.most_productive_tools);
println!("Recommendations: {:#?}", analysis.recommendations);
```

**Returns:** `ToolUsageAnalysis` with:

- Total tool uses
- Per-tool patterns (count, success rate, use cases)
- Most/least productive tools
- Tool sequencing insights
- Efficiency score
- Recommendations

### 3. ExtractKeyDecisions

Extract architectural and strategic decisions.

```rust
use baml_client::baml_client::ExtractKeyDecisions;

let decisions = ExtractKeyDecisions::run(
 conversation_excerpt // Relevant decision-making moments
).await?;

for decision in decisions {
 println!("Decision: {}", decision.decision);
 println!("Rationale: {}", decision.rationale);
 println!("Alternatives: {:#?}", decision.alternatives_considered);
}
```

**Returns:** `Vec<ConversationDecision>` with:

- What was decided
- Why (rationale)
- Alternatives considered
- When it was decided

### 4. AnalyzeTaskProgression

Analyze task workflow and completion.

```rust
use baml_client::baml_client::AnalyzeTaskProgression;

let task_analysis = AnalyzeTaskProgression::run(
 task_messages, // TaskCreate, TaskUpdate messages
 tool_usage_summary, // Tools used per task
 session_id // UUID
).await?;

println!("Completion rate: {}", task_analysis.completion_rate);
println!("Avg duration: {} min", task_analysis.average_task_duration_minutes);
println!("Blockers: {:#?}", task_analysis.blockers_identified);
```

**Returns:** `TaskProgressionAnalysis` with:

- All tasks (status, duration)
- Completion rate
- Average task duration
- Blockers identified
- Problems and solutions
- Workflow efficiency assessment
- Improvement suggestions

### 5. GenerateSessionReport

Generate comprehensive markdown report.

```rust
use baml_client::baml_client::GenerateSessionReport;

let report_markdown = GenerateSessionReport::run(
 conversation_summary, // From SummarizeConversation
 tool_analysis, // From AnalyzeToolUsage
 task_analysis // From AnalyzeTaskProgression
).await?;

std::fs::write("session_report.md", report_markdown)?;
```

**Returns:** Markdown-formatted report with:

- Executive summary
- Key accomplishments
- Decisions made
- Task summary
- Tool usage insights
- Session metrics
- Next steps
- Recommendations

### 6. QuickSummarize

Fast summary from first/last messages.

```rust
use baml_client::baml_client::QuickSummarize;

let summary = QuickSummarize::run(
 first_messages, // First 5-10 messages
 last_messages, // Last 5-10 messages
 tool_count // Number of tools used
).await?;

println!("{}", summary); // 2-3 sentence summary
```

**Returns:** Simple string summary (2-3 sentences).

### 7. GenerateSessionTitle

Generate concise session title.

```rust
use baml_client::baml_client::GenerateSessionTitle;

let title = GenerateSessionTitle::run(
 first_user_messages, // First 2-3 user messages
 key_accomplishments // What was accomplished
).await?;

println!("Session: {}", title); // Max 80 chars
```

**Returns:** Concise, action-oriented title (max 80 chars).

## Example: Full Session Analysis

```rust
use std::fs;
use serde_json::Value;

async fn analyze_session(jsonl_path: &str) -> Result<String, Box<dyn std::error::Error>> {
 // 1. Parse JSONL file
 let content = fs::read_to_string(jsonl_path)?;
 let lines: Vec<Value> = content.lines()
.filter_map(|line| serde_json::from_str(line).ok())
.collect();

 // 2. Extract metrics
 let session_id = lines[0]["sessionId"].as_str().unwrap();
 let total_messages = lines.len();

 let tool_uses: Vec<&Value> = lines.iter()
.filter(|msg| msg["type"] == "assistant")
.flat_map(|msg| msg["message"]["content"].as_array())
.flatten()
.filter(|block| block["type"] == "tool_use")
.collect();

 // 3. Build excerpts
 let first_msgs = format_messages(&lines[..10]);
 let last_msgs = format_messages(&lines[lines.len()-10..]);
 let transcript_excerpt = format!(
 "=== START ===\n{}\n\n=== END ===\n{}",
 first_msgs, last_msgs
 );

 // 4. Analyze
 let summary = SummarizeConversation::run(
 &transcript_excerpt,
 session_id,
 total_messages as i64,
 tool_uses.len() as i64
 ).await?;

 let tool_data = serde_json::to_string(&tool_uses)?;
 let tool_analysis = AnalyzeToolUsage::run(&tool_data, session_id).await?;

 // 5. Generate report
 let task_msgs = extract_task_messages(&lines);
 let task_analysis = AnalyzeTaskProgression::run(
 &task_msgs,
 &format_tool_summary(&tool_uses),
 session_id
 ).await?;

 let report = GenerateSessionReport::run(
 &summary,
 &tool_analysis,
 &task_analysis
 ).await?;

 Ok(report)
}
```

## Parsing Tips

### Extract User Messages

```rust
let user_msgs: Vec<&Value> = lines.iter()
.filter(|msg| msg["type"] == "user" && msg["isMeta"] == false)
.collect();
```

### Extract Tool Usage

```rust
let tools: Vec<(String, String)> = lines.iter()
.filter(|msg| msg["type"] == "assistant")
.flat_map(|msg| msg["message"]["content"].as_array())
.flatten()
.filter(|block| block["type"] == "tool_use")
.map(|tool| (
 tool["name"].as_str().unwrap().to_string(),
 tool["id"].as_str().unwrap().to_string()
 ))
.collect();
```

### Calculate Token Usage

```rust
let total_input: u64 = lines.iter()
.filter(|msg| msg["type"] == "assistant")
.filter_map(|msg| msg["message"]["usage"]["input_tokens"].as_u64())
.sum();

let total_output: u64 = lines.iter()
.filter(|msg| msg["type"] == "assistant")
.filter_map(|msg| msg["message"]["usage"]["output_tokens"].as_u64())
.sum();

let cache_hits: u64 = lines.iter()
.filter(|msg| msg["type"] == "assistant")
.filter_map(|msg| msg["message"]["usage"]["cache_read_input_tokens"].as_u64())
.sum();
```

### Extract Task Events

```rust
let task_events: Vec<&Value> = lines.iter()
.filter(|msg| msg["type"] == "assistant")
.flat_map(|msg| msg["message"]["content"].as_array())
.flatten()
.filter(|block| {
 block["type"] == "tool_use" &&
 (block["name"] == "TaskCreate" ||
 block["name"] == "TaskUpdate" ||
 block["name"] == "TaskList")
 })
.collect();
```

## Test Examples

The schema includes 7 comprehensive tests demonstrating usage:

1. **`generate_session_title_for_baml_development`** - Title generation for BAML work
2. **`generate_session_title_for_architecture_review`** - Title for architecture refactoring
3. **`quick_summarize_short_session`** - Fast summary of simple git push
4. **`quick_summarize_development_session`** - Summary of multi-task development
5. **`extract_key_decisions_architecture_choices`** - Decision extraction from design discussion
6. **`analyze_tool_usage_heavy_development`** - Tool analysis for intensive session
7. **`analyze_task_progression_multi_task_session`** - Task tracking across multiple completions
8. **`summarize_conversation_architecture_review`** - Full summary of architecture work

Run tests with:

```bash
cd crates/baml
npx @boundaryml/baml-cli test
```

## Environment Setup

Requires API key for AI analysis:

```bash
export OPENAI_API_KEY=sk-...
# or
export ANTHROPIC_API_KEY=sk-ant-...
```

The functions use:

- `CustomGPT5` (GPT-4o) - Complex analysis (SummarizeConversation, AnalyzeToolUsage, etc.)
- `CustomGPT5Mini` (GPT-4o-mini) - Simple extraction (QuickSummarize, GenerateSessionTitle)

## Future Enhancements

Potential additions:

- **Agent invocation tracking** - Analyze subagent usage patterns
- **Memory/context analysis** - Track context size, compression events
- **Cost analysis** - Calculate API costs based on token usage
- **Comparison analysis** - Compare sessions, identify patterns across time
- **Skill usage tracking** - Which skills are most/least used
- **Error pattern detection** - Identify common failure modes
- **Conversation threading** - Reconstruct conversation tree from parent UUIDs
- **Real-time monitoring** - Stream analysis as conversation progresses

## Related Files

- `crates/baml/baml_src/conversation_analysis.baml` - Schema definition
- `crates/baml/baml_client/types/classes.rs` - Generated Rust types
- `crates/baml/baml_client/functions/async_client.rs` - Generated async functions
- `~/.claude/projects/` - Conversation transcript storage
