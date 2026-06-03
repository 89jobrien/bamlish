//! bamlish — thin CLI for invoking BAML functions from shell scripts and hooks.
//!
//! Usage:
//!   bamlish quick-summarize < input.json
//!   bamlish extract-decisions < input.json
//!   bamlish summarize-conversation < input.json
//!
//! Input is JSON on stdin matching the function's parameters.
//! Output is the function result as JSON on stdout.
//! Exits 0 on success, 1 on error (message on stderr).

use std::io::Read;
use std::process::ExitCode;

use bamlish::B;

fn usage() {
    eprintln!(
        "Usage: bamlish <function>\n\n\
         Functions:\n  \
           quick-summarize        QuickSummarize(first_messages, last_messages, tool_count)\n  \
           extract-decisions      ExtractKeyDecisions(conversation_excerpt)\n  \
           summarize-conversation SummarizeConversation(transcript_excerpt, session_id, \
                                  total_messages, total_tool_uses)\n\n\
         Input: JSON object on stdin with the function's parameters.\n\
         Output: function result as JSON on stdout."
    );
}

fn read_stdin_json() -> Result<serde_json::Value, ExitCode> {
    let mut input = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut input) {
        eprintln!("error reading stdin: {e}");
        return Err(ExitCode::from(1));
    }
    serde_json::from_str(&input).map_err(|e| {
        eprintln!("invalid JSON on stdin: {e}");
        ExitCode::from(1)
    })
}

fn json_output<T: serde::Serialize>(value: &T) -> ExitCode {
    match serde_json::to_string(value) {
        Ok(s) => {
            println!("{s}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("serialization error: {e}");
            ExitCode::from(1)
        }
    }
}

async fn run_quick_summarize(json: &serde_json::Value) -> ExitCode {
    let first = json["first_messages"].as_str().unwrap_or("");
    let last = json["last_messages"].as_str().unwrap_or("");
    let tool_count = json["tool_count"].as_i64().unwrap_or(0);

    match B.QuickSummarize.call(first, last, tool_count).await {
        Ok(result) => {
            println!("{}", serde_json::json!({ "summary": result }));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("QuickSummarize failed: {e}");
            ExitCode::from(1)
        }
    }
}

async fn run_extract_decisions(json: &serde_json::Value) -> ExitCode {
    let excerpt = json["conversation_excerpt"].as_str().unwrap_or("");
    match B.ExtractKeyDecisions.call(excerpt).await {
        Ok(decisions) => json_output(&decisions),
        Err(e) => {
            eprintln!("ExtractKeyDecisions failed: {e}");
            ExitCode::from(1)
        }
    }
}

async fn run_summarize_conversation(json: &serde_json::Value) -> ExitCode {
    let excerpt = json["transcript_excerpt"].as_str().unwrap_or("");
    let session_id = json["session_id"].as_str().unwrap_or("");
    let total_messages = json["total_messages"].as_i64().unwrap_or(0);
    let total_tool_uses = json["total_tool_uses"].as_i64().unwrap_or(0);

    match B
        .SummarizeConversation
        .call(excerpt, session_id, total_messages, total_tool_uses)
        .await
    {
        Ok(summary) => json_output(&summary),
        Err(e) => {
            eprintln!("SummarizeConversation failed: {e}");
            ExitCode::from(1)
        }
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        usage();
        return ExitCode::from(1);
    }

    let json = match read_stdin_json() {
        Ok(v) => v,
        Err(code) => return code,
    };

    match args[1].as_str() {
        "quick-summarize" => run_quick_summarize(&json).await,
        "extract-decisions" => run_extract_decisions(&json).await,
        "summarize-conversation" => run_summarize_conversation(&json).await,
        other => {
            eprintln!("unknown function: {other}");
            usage();
            ExitCode::from(1)
        }
    }
}
