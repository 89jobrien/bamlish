//! bamlish — thin CLI for invoking BAML functions from shell scripts and hooks.
//!
//! Usage:
//!   bamlish quick-summarize < input.json
//!   bamlish extract-decisions < input.json
//!   bamlish summarize-conversation < input.json
//!   bamlish local-chat < input.json
//!   bamlish local-agent-summary < input.json
//!
//! Input is JSON on stdin matching the function's parameters.
//! Output is the function result as JSON on stdout.
//! Exits 0 on success, 1 on error (message on stderr).

use std::io::{BufReader, Read};
use std::process::ExitCode;

use bamlish::B;

use invoker::BamlFunctionInvoker;
use protocol::run_jsonl_worker;

#[path = "bamlish/invoker.rs"]
mod invoker;
#[path = "bamlish/protocol.rs"]
mod protocol;

fn usage() {
    eprintln!(
        "Usage: bamlish <function>\n       bamlish serve [--max-in-flight N] (default: 8)\n\n\
         Cloud functions (require OPENAI_API_KEY or ANTHROPIC_API_KEY):\n  \
           quick-summarize        QuickSummarize(first_messages, last_messages, tool_count)\n  \
           extract-decisions      ExtractKeyDecisions(conversation_excerpt)\n  \
           summarize-conversation SummarizeConversation(transcript_excerpt, session_id, \
                                  total_messages, total_tool_uses)\n\n\
         Local functions (require Ollama running at localhost:11434):\n  \
           local-chat             LocalChat(message)\n  \
           local-agent-summary    LocalAgentSummary(agents)\n\n\
         Input: JSON object on stdin with the function's parameters.\n\
         Output: function result as JSON on stdout."
    );
}

fn parse_json_from_reader<R: Read>(mut reader: R) -> Result<serde_json::Value, ExitCode> {
    let mut input = String::new();
    if let Err(e) = reader.read_to_string(&mut input) {
        eprintln!("error reading stdin: {e}");
        return Err(ExitCode::from(1));
    }
    serde_json::from_str(&input).map_err(|e| {
        eprintln!("invalid JSON on stdin: {e}");
        ExitCode::from(1)
    })
}

fn read_stdin_json() -> Result<serde_json::Value, ExitCode> {
    parse_json_from_reader(std::io::stdin())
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

async fn run_local_chat(json: &serde_json::Value) -> ExitCode {
    let message = json["message"].as_str().unwrap_or("");
    match B.LocalChat.call(message).await {
        Ok(response) => {
            println!("{}", serde_json::json!({ "response": response }));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("LocalChat failed: {e}");
            ExitCode::from(1)
        }
    }
}

async fn run_local_agent_summary(json: &serde_json::Value) -> ExitCode {
    let agents = json["agents"].as_str().unwrap_or("");
    match B.LocalAgentSummary.call(agents).await {
        Ok(summary) => {
            println!("{}", serde_json::json!({ "summary": summary }));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("LocalAgentSummary failed: {e}");
            ExitCode::from(1)
        }
    }
}

const KNOWN_COMMANDS: &[&str] = &[
    "quick-summarize",
    "extract-decisions",
    "summarize-conversation",
    "local-chat",
    "local-agent-summary",
];

/// Validates argv and returns the recognized command name, or `None` if
/// the arg count is wrong or the function name isn't recognized.
fn resolve_command(args: &[String]) -> Option<&str> {
    let name = args.get(1)?.as_str();
    KNOWN_COMMANDS.contains(&name).then_some(name)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CliMode<'a> {
    OneShot(&'a str),
    Serve { max_in_flight: usize },
}

fn resolve_mode(args: &[String]) -> Result<CliMode<'_>, String> {
    if args.get(1).is_some_and(|arg| arg == "serve") {
        return match args {
            [_, _] => Ok(CliMode::Serve { max_in_flight: 8 }),
            [_, _, flag, value] if flag == "--max-in-flight" => {
                let max_in_flight = value
                    .parse::<usize>()
                    .map_err(|_| "--max-in-flight must be a positive integer".to_string())?;
                if max_in_flight == 0 {
                    Err("--max-in-flight must be greater than zero".to_string())
                } else {
                    Ok(CliMode::Serve { max_in_flight })
                }
            }
            _ => Err("invalid serve options".to_string()),
        };
    }

    resolve_command(args)
        .map(CliMode::OneShot)
        .ok_or_else(|| match args.get(1) {
            Some(name) => format!("unknown function: {name}"),
            None => "missing function".to_string(),
        })
}

#[tokio::main(flavor = "multi_thread")]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let mode = match resolve_mode(&args) {
        Ok(mode) => mode,
        Err(error) => {
            eprintln!("{error}");
            usage();
            return ExitCode::from(1);
        }
    };

    if let CliMode::Serve { max_in_flight } = mode {
        return match run_jsonl_worker(
            BufReader::new(std::io::stdin()),
            std::io::stdout(),
            max_in_flight,
            BamlFunctionInvoker,
        )
        .await
        {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("worker I/O error: {error}");
                ExitCode::from(1)
            }
        };
    }

    let json = match read_stdin_json() {
        Ok(v) => v,
        Err(code) => return code,
    };

    let CliMode::OneShot(command) = mode else {
        unreachable!("serve mode returned before reading one-shot input")
    };
    match command {
        "quick-summarize" => run_quick_summarize(&json).await,
        "extract-decisions" => run_extract_decisions(&json).await,
        "summarize-conversation" => run_summarize_conversation(&json).await,
        "local-chat" => run_local_chat(&json).await,
        "local-agent-summary" => run_local_agent_summary(&json).await,
        _ => unreachable!("resolve_mode only returns known commands"),
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn parse_json_from_reader_accepts_valid_json() {
        let input = Cursor::new(br#"{"key": "value", "count": 3}"#.to_vec());
        let result = parse_json_from_reader(input).unwrap();
        assert_eq!(result["key"], "value");
        assert_eq!(result["count"], 3);
    }

    #[test]
    fn parse_json_from_reader_rejects_invalid_json() {
        let input = Cursor::new(b"not json".to_vec());
        let result = parse_json_from_reader(input);
        assert!(result.is_err());
    }

    #[test]
    fn parse_json_from_reader_rejects_empty_input() {
        let input = Cursor::new(Vec::new());
        let result = parse_json_from_reader(input);
        assert!(result.is_err());
    }

    #[test]
    fn json_output_succeeds_for_serializable_value() {
        let value = serde_json::json!({ "summary": "ok" });
        let code = json_output(&value);
        assert_eq!(format!("{code:?}"), format!("{:?}", ExitCode::SUCCESS));
    }

    #[test]
    fn resolve_command_returns_none_for_missing_arg() {
        let args = vec!["bamlish".to_string()];
        assert_eq!(resolve_command(&args), None);
    }

    #[test]
    fn resolve_command_returns_none_for_unknown_function() {
        let args = vec!["bamlish".to_string(), "not-a-real-command".to_string()];
        assert_eq!(resolve_command(&args), None);
    }

    #[test]
    fn resolve_command_returns_some_for_each_known_function() {
        for name in KNOWN_COMMANDS {
            let args = vec!["bamlish".to_string(), name.to_string()];
            assert_eq!(resolve_command(&args), Some(*name));
        }
    }

    #[test]
    fn resolve_mode_parses_serve_options() {
        assert_eq!(
            resolve_mode(&["bamlish".into(), "serve".into()]),
            Ok(CliMode::Serve { max_in_flight: 8 })
        );
        assert_eq!(
            resolve_mode(&[
                "bamlish".into(),
                "serve".into(),
                "--max-in-flight".into(),
                "3".into(),
            ]),
            Ok(CliMode::Serve { max_in_flight: 3 })
        );

        let invalid = [
            vec!["bamlish", "serve", "--max-in-flight", "0"],
            vec!["bamlish", "serve", "--max-in-flight", "-1"],
            vec!["bamlish", "serve", "--max-in-flight", "many"],
            vec!["bamlish", "serve", "--max-in-flight"],
            vec!["bamlish", "serve", "--unknown"],
            vec!["bamlish", "serve", "extra"],
            vec!["bamlish", "serve", "--max-in-flight", "3", "extra"],
        ];
        for args in invalid {
            let args = args.into_iter().map(str::to_string).collect::<Vec<_>>();
            assert!(resolve_mode(&args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn resolve_mode_preserves_one_shot_commands() {
        for name in KNOWN_COMMANDS {
            let args = vec!["bamlish".to_string(), name.to_string()];
            assert_eq!(resolve_mode(&args), Ok(CliMode::OneShot(name)));
        }
    }

    #[test]
    fn readme_documents_jsonl_worker_contract() {
        let readme = include_str!("../../README.md");
        for required in [
            "bamlish serve --max-in-flight 8",
            "\"version\": 1",
            "\"id\": \"req-1\"",
            "\"function\": \"quick-summarize\"",
            "\"params\": {",
            "\"ok\": true",
            "\"ok\": false",
            "quick-summarize",
            "extract-decisions",
            "summarize-conversation",
            "local-chat",
            "local-agent-summary",
            "baml:QuickSummarize",
            "baml:ExtractKeyDecisions",
            "baml:SummarizeConversation",
            "baml:LocalChat",
            "baml:LocalAgentSummary",
            "Responses may arrive out of order",
            "EOF",
        ] {
            assert!(readme.contains(required), "README missing {required:?}");
        }
    }
}
