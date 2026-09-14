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

use std::io::{BufReader, IsTerminal, Read};
use std::num::NonZeroUsize;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use invoker::{BamlFunctionInvoker, ErrorCode, FunctionInvoker, InvocationError};
use prompt::{DialoguerPromptIo, PromptIo, prompt_params};
use protocol::run_jsonl_worker;

#[path = "bamlish/invoker.rs"]
mod invoker;
#[path = "bamlish/prompt.rs"]
mod prompt;
#[path = "bamlish/protocol.rs"]
mod protocol;

/// Invoke typed BAML functions from a terminal or automation.
#[derive(Debug, Parser)]
#[command(name = "bamlish", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Subcommand)]
enum Command {
    /// Summarize the beginning and end of a message sequence.
    ///
    /// Interactive fields: First messages (editor), Last messages (editor), Tool count.
    /// Piped JSON: {"first_messages":"...","last_messages":"...","tool_count":0}
    QuickSummarize,
    /// Extract key decisions from a conversation excerpt.
    ///
    /// Interactive field: Conversation excerpt (editor).
    /// Piped JSON: {"conversation_excerpt":"..."}
    ExtractDecisions,
    /// Produce a structured conversation summary.
    ///
    /// Interactive fields: Transcript excerpt (editor), Session ID, Total messages, Total tool
    /// uses. Piped JSON: {"transcript_excerpt":"...","session_id":"...","total_messages":0,
    /// "total_tool_uses":0}
    SummarizeConversation,
    /// Send a message to the local Ollama-backed model.
    ///
    /// Interactive field: Message.
    /// Piped JSON: {"message":"..."}
    LocalChat,
    /// Summarize local agent activity.
    ///
    /// Interactive field: Agent activity (editor).
    /// Piped JSON: {"agents":"..."}
    LocalAgentSummary,
    /// Process concurrent version 1 JSONL requests from stdin.
    Serve {
        /// Maximum number of provider calls to run concurrently.
        #[arg(long, default_value = "8")]
        max_in_flight: NonZeroUsize,
    },
}

impl Command {
    fn function_name(self) -> Option<invoker::FunctionName> {
        match self {
            Self::QuickSummarize => Some(invoker::FunctionName::QuickSummarize),
            Self::ExtractDecisions => Some(invoker::FunctionName::ExtractKeyDecisions),
            Self::SummarizeConversation => Some(invoker::FunctionName::SummarizeConversation),
            Self::LocalChat => Some(invoker::FunctionName::LocalChat),
            Self::LocalAgentSummary => Some(invoker::FunctionName::LocalAgentSummary),
            Self::Serve { .. } => None,
        }
    }

    fn stable_name(self) -> Option<&'static str> {
        match self {
            Self::QuickSummarize => Some("quick-summarize"),
            Self::ExtractDecisions => Some("extract-decisions"),
            Self::SummarizeConversation => Some("summarize-conversation"),
            Self::LocalChat => Some("local-chat"),
            Self::LocalAgentSummary => Some("local-agent-summary"),
            Self::Serve { .. } => None,
        }
    }

    fn provider_hint(self) -> Option<&'static str> {
        match self {
            Self::QuickSummarize | Self::ExtractDecisions | Self::SummarizeConversation => {
                Some("set OPENAI_API_KEY or ANTHROPIC_API_KEY")
            }
            Self::LocalChat | Self::LocalAgentSummary => {
                Some("ensure Ollama is running at http://localhost:11434")
            }
            Self::Serve { .. } => None,
        }
    }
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

fn read_one_shot_params<R: Read>(
    function: invoker::FunctionName,
    stdin_is_terminal: bool,
    reader: R,
    prompt_io: &impl PromptIo,
) -> Result<serde_json::Value, ExitCode> {
    if stdin_is_terminal {
        prompt_params(prompt_io, function).map_err(|error| {
            eprintln!("input error: {error}");
            ExitCode::from(1)
        })
    } else {
        parse_json_from_reader(reader)
    }
}

fn print_invocation_error(command: Command, error: &InvocationError) {
    let name = command.stable_name().unwrap_or("bamlish");
    eprintln!("{name} failed: {}", error.message);
    if error.code == ErrorCode::ProviderFailure
        && let Some(hint) = command.provider_hint()
    {
        eprintln!("hint: {hint}");
    }
}

async fn run_one_shot(command: Command) -> ExitCode {
    let Some(function) = command.function_name() else {
        eprintln!("internal error: serve cannot run as a one-shot command");
        return ExitCode::from(1);
    };
    let Some(name) = command.stable_name() else {
        eprintln!("internal error: one-shot command has no stable name");
        return ExitCode::from(1);
    };
    let stdin = std::io::stdin();
    let is_terminal = stdin.is_terminal();
    let params = match read_one_shot_params(function, is_terminal, stdin.lock(), &DialoguerPromptIo)
    {
        Ok(params) => params,
        Err(code) => return code,
    };

    if is_terminal {
        eprintln!("Calling {name}...");
    }
    match BamlFunctionInvoker.invoke(name, params).await {
        Ok(result) => json_output(&result),
        Err(error) => {
            print_invocation_error(command, &error);
            ExitCode::from(1)
        }
    }
}

#[tokio::main(flavor = "multi_thread")]
async fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Serve { max_in_flight } => match run_jsonl_worker(
            BufReader::new(std::io::stdin()),
            std::io::stdout(),
            max_in_flight.get(),
            BamlFunctionInvoker,
        )
        .await
        {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("worker I/O error: {error}");
                ExitCode::from(1)
            }
        },
        command => run_one_shot(command).await,
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use clap::{CommandFactory, Parser, error::ErrorKind};

    use super::*;
    use crate::invoker::{ErrorCode, FunctionInvoker, FunctionName};
    use crate::prompt::{PromptError, PromptIo};

    struct LocalChatPrompt;

    impl PromptIo for LocalChatPrompt {
        fn text(&self, label: &str) -> Result<String, PromptError> {
            assert_eq!(label, "Message");
            Ok("hello from a prompt".to_string())
        }

        fn long_text(&self, label: &str) -> Result<String, PromptError> {
            panic!("unexpected long-text prompt: {label}")
        }

        fn integer(&self, label: &str) -> Result<i64, PromptError> {
            panic!("unexpected integer prompt: {label}")
        }
    }

    struct NoPrompt;

    impl PromptIo for NoPrompt {
        fn text(&self, label: &str) -> Result<String, PromptError> {
            panic!("unexpected text prompt: {label}")
        }

        fn long_text(&self, label: &str) -> Result<String, PromptError> {
            panic!("unexpected long-text prompt: {label}")
        }

        fn integer(&self, label: &str) -> Result<i64, PromptError> {
            panic!("unexpected integer prompt: {label}")
        }
    }

    struct CancelPrompt;

    impl PromptIo for CancelPrompt {
        fn text(&self, _label: &str) -> Result<String, PromptError> {
            Err(PromptError::new("prompt cancelled"))
        }

        fn long_text(&self, _label: &str) -> Result<String, PromptError> {
            Err(PromptError::new("prompt cancelled"))
        }

        fn integer(&self, _label: &str) -> Result<i64, PromptError> {
            Err(PromptError::new("prompt cancelled"))
        }
    }

    #[test]
    fn one_shot_params_uses_prompts_for_terminal_input() {
        let params = read_one_shot_params(
            FunctionName::LocalChat,
            true,
            Cursor::new(b"not JSON"),
            &LocalChatPrompt,
        )
        .unwrap();

        assert_eq!(params, serde_json::json!({"message":"hello from a prompt"}));
    }

    #[test]
    fn one_shot_params_reads_json_for_piped_input() {
        let params = read_one_shot_params(
            FunctionName::LocalChat,
            false,
            Cursor::new(br#"{"message":"hello from JSON"}"#),
            &NoPrompt,
        )
        .unwrap();

        assert_eq!(params, serde_json::json!({"message":"hello from JSON"}));
    }

    #[test]
    fn one_shot_params_stops_when_prompt_is_cancelled() {
        let result = read_one_shot_params(
            FunctionName::LocalChat,
            true,
            Cursor::new(Vec::new()),
            &CancelPrompt,
        );

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn one_shot_rejects_invalid_piped_params_before_provider_call() {
        for input in [
            br#"{}"#.as_slice(),
            br#"{"message":3}"#.as_slice(),
            br#"{"message":"hello","extra":true}"#.as_slice(),
        ] {
            let params = read_one_shot_params(
                FunctionName::LocalChat,
                false,
                Cursor::new(input),
                &NoPrompt,
            )
            .unwrap();
            let error = BamlFunctionInvoker
                .invoke("local-chat", params)
                .await
                .unwrap_err();

            assert_eq!(error.code, ErrorCode::InvalidParams);
        }
    }

    #[test]
    fn one_shot_provider_hints_match_command_kind() {
        assert_eq!(
            Command::QuickSummarize.provider_hint(),
            Some("set OPENAI_API_KEY or ANTHROPIC_API_KEY")
        );
        assert_eq!(
            Command::LocalChat.provider_hint(),
            Some("ensure Ollama is running at http://localhost:11434")
        );
        assert_eq!(
            Command::Serve {
                max_in_flight: NonZeroUsize::new(8).unwrap(),
            }
            .provider_hint(),
            None
        );
    }

    #[test]
    fn cli_parses_stable_commands() {
        let cases = [
            ("quick-summarize", Command::QuickSummarize),
            ("extract-decisions", Command::ExtractDecisions),
            ("summarize-conversation", Command::SummarizeConversation),
            ("local-chat", Command::LocalChat),
            ("local-agent-summary", Command::LocalAgentSummary),
        ];

        for (name, expected) in cases {
            let cli = Cli::try_parse_from(["bamlish", name]).unwrap();
            assert_eq!(cli.command, expected);
            assert_eq!(cli.command.stable_name(), Some(name));
            assert!(cli.command.function_name().is_some());
        }
    }

    #[test]
    fn cli_provides_help_and_version() {
        Cli::command().debug_assert();

        for args in [
            vec!["bamlish", "--help"],
            vec!["bamlish", "local-chat", "--help"],
        ] {
            let error = Cli::try_parse_from(args).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::DisplayHelp);
        }

        let error = Cli::try_parse_from(["bamlish", "--version"]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::DisplayVersion);

        let help = Cli::try_parse_from(["bamlish", "local-chat", "--help"])
            .unwrap_err()
            .to_string();
        assert!(help.contains("Message"));
        assert!(help.contains(r#"{"message":"..."}"#));
    }

    #[test]
    fn cli_parses_serve_concurrency() {
        let default = Cli::try_parse_from(["bamlish", "serve"]).unwrap();
        assert_eq!(
            default.command,
            Command::Serve {
                max_in_flight: NonZeroUsize::new(8).unwrap(),
            }
        );

        let custom = Cli::try_parse_from(["bamlish", "serve", "--max-in-flight", "3"]).unwrap();
        assert_eq!(
            custom.command,
            Command::Serve {
                max_in_flight: NonZeroUsize::new(3).unwrap(),
            }
        );

        for value in ["0", "-1", "many"] {
            assert!(Cli::try_parse_from(["bamlish", "serve", "--max-in-flight", value]).is_err());
        }
        assert!(Cli::try_parse_from(["bamlish", "serve", "--max-in-flight"]).is_err());
    }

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
    fn readme_documents_jsonl_worker_contract() {
        let readme = include_str!("../../../README.md");
        // TODO: Parse fenced examples as JSON and assert protocol semantics instead of formatting.
        for required in [
            "bamlish --help",
            "bamlish local-chat",
            "stdin is a terminal",
            "$EDITOR",
            "strict JSON object",
            "stdout",
            "stderr",
            "bamlish serve --max-in-flight 8",
            "\"version\":1",
            "\"id\":\"req-1\"",
            "\"function\":\"quick-summarize\"",
            "\"params\":{",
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
