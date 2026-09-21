//! Collects typed CLI arguments through terminal prompts and an external editor.

use std::env;
use std::fs::{File, OpenOptions};
use std::io::Read;
use std::process::Command;

use serde_json::{Value, json};

use super::invoker::FunctionName;

pub(super) trait PromptIo {
    fn text(&self, label: &str) -> Result<String, PromptError>;
    fn long_text(&self, label: &str) -> Result<String, PromptError>;
    fn integer(&self, label: &str) -> Result<i64, PromptError>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct PromptError {
    pub(super) message: String,
}

impl PromptError {
    pub(super) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    fn operation(operation: &str, error: impl std::fmt::Display) -> Self {
        Self::new(format!("could not {operation}: {error}"))
    }
}

impl std::fmt::Display for PromptError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for PromptError {}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct DialoguerPromptIo;

impl PromptIo for DialoguerPromptIo {
    fn text(&self, label: &str) -> Result<String, PromptError> {
        dialoguer::Input::<String>::new()
            .with_prompt(label)
            .interact_text()
            .map_err(|error| PromptError::operation(&format!("read {label}"), error))
    }

    fn long_text(&self, label: &str) -> Result<String, PromptError> {
        edit_text(label)
    }

    fn integer(&self, label: &str) -> Result<i64, PromptError> {
        dialoguer::Input::<i64>::new()
            .with_prompt(label)
            .validate_with(|value: &i64| {
                nonnegative(label, *value)
                    .map(|_| ())
                    .map_err(|error| error.message)
            })
            .interact_text()
            .map_err(|error| PromptError::operation(&format!("read {label}"), error))
    }
}

fn edit_text(label: &str) -> Result<String, PromptError> {
    eprintln!("Opening editor for {label}...");
    let editor = configured_editor()?;
    let (program, arguments) = parse_editor_command(&editor)?;
    let file = tempfile::Builder::new()
        .prefix("bamlish-")
        .suffix(".txt")
        .tempfile()
        .map_err(|error| PromptError::operation(&format!("prepare {label} editor"), error))?;
    let terminal_input =
        terminal_input().map_err(|error| PromptError::operation("open terminal input", error))?;
    let terminal_output =
        terminal_output().map_err(|error| PromptError::operation("open terminal output", error))?;
    let terminal_error = terminal_output
        .try_clone()
        .map_err(|error| PromptError::operation("clone terminal output", error))?;
    let status = Command::new(program)
        .args(arguments)
        .arg(file.path())
        .stdin(terminal_input)
        .stdout(terminal_output)
        .stderr(terminal_error)
        .status()
        .map_err(|error| PromptError::operation(&format!("launch editor for {label}"), error))?;
    require_successful_editor_exit(label, status.success())?;

    let mut content = String::new();
    file.reopen()
        .and_then(|mut reader| reader.read_to_string(&mut content))
        .map_err(|error| PromptError::operation(&format!("read edited {label}"), error))?;
    editor_content(label, content)
}

fn configured_editor() -> Result<String, PromptError> {
    env::var_os("VISUAL")
        .or_else(|| env::var_os("EDITOR"))
        .unwrap_or_else(|| "vi".into())
        .into_string()
        .map_err(|_| PromptError::new("configured editor command is not valid UTF-8"))
}

fn parse_editor_command(command: &str) -> Result<(String, Vec<String>), PromptError> {
    let mut parts = shell_words::split(command)
        .map_err(|error| PromptError::operation("parse editor command", error))?
        .into_iter();
    let program = parts
        .next()
        .filter(|program| !program.is_empty())
        .ok_or_else(|| PromptError::new("configured editor command is empty"))?;
    Ok((program, parts.collect()))
}

fn require_successful_editor_exit(label: &str, success: bool) -> Result<(), PromptError> {
    if success {
        Ok(())
    } else {
        Err(PromptError::new(format!(
            "editor exited unsuccessfully while editing {label}"
        )))
    }
}

fn editor_content(label: &str, value: String) -> Result<String, PromptError> {
    let value = value.trim_end_matches(['\n', '\r']);
    if value.trim().is_empty() {
        Err(PromptError::new(format!("{label} cannot be empty")))
    } else {
        Ok(value.to_string())
    }
}

fn nonnegative(label: &str, value: i64) -> Result<i64, PromptError> {
    if value >= 0 {
        Ok(value)
    } else {
        Err(PromptError::new(format!("{label} must be zero or greater")))
    }
}

fn terminal_input() -> std::io::Result<File> {
    #[cfg(unix)]
    {
        File::open("/dev/tty")
    }
    #[cfg(windows)]
    {
        File::open("CONIN$")
    }
    #[cfg(not(any(unix, windows)))]
    {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "interactive editor input is unsupported on this platform",
        ))
    }
}

fn terminal_output() -> std::io::Result<File> {
    #[cfg(unix)]
    {
        OpenOptions::new().write(true).open("/dev/tty")
    }
    #[cfg(windows)]
    {
        OpenOptions::new().write(true).open("CONOUT$")
    }
    #[cfg(not(any(unix, windows)))]
    {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "interactive editor output is unsupported on this platform",
        ))
    }
}

pub(super) fn prompt_params(
    io: &impl PromptIo,
    function: FunctionName,
) -> Result<Value, PromptError> {
    match function {
        FunctionName::QuickSummarize => Ok(json!({
            "first_messages": io.long_text("First messages")?,
            "last_messages": io.long_text("Last messages")?,
            "tool_count": io.integer("Tool count")?,
        })),
        FunctionName::ExtractKeyDecisions => Ok(json!({
            "conversation_excerpt": io.long_text("Conversation excerpt")?,
        })),
        FunctionName::SummarizeConversation => Ok(json!({
            "transcript_excerpt": io.long_text("Transcript excerpt")?,
            "session_id": io.text("Session ID")?,
            "total_messages": io.integer("Total messages")?,
            "total_tool_uses": io.integer("Total tool uses")?,
        })),
        FunctionName::LocalChat => Ok(json!({
            "message": io.text("Message")?,
        })),
        FunctionName::LocalAgentSummary => Ok(json!({
            "agents": io.long_text("Agent activity")?,
        })),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::VecDeque;

    use super::*;

    #[derive(Default)]
    struct FakePromptIo {
        texts: RefCell<VecDeque<Result<String, PromptError>>>,
        long_texts: RefCell<VecDeque<Result<String, PromptError>>>,
        integers: RefCell<VecDeque<Result<i64, PromptError>>>,
        calls: RefCell<Vec<String>>,
    }

    impl FakePromptIo {
        fn with_texts(self, values: &[&str]) -> Self {
            self.texts
                .borrow_mut()
                .extend(values.iter().map(|value| Ok((*value).to_string())));
            self
        }

        fn with_long_texts(self, values: &[&str]) -> Self {
            self.long_texts
                .borrow_mut()
                .extend(values.iter().map(|value| Ok((*value).to_string())));
            self
        }

        fn with_integers(self, values: &[i64]) -> Self {
            self.integers
                .borrow_mut()
                .extend(values.iter().copied().map(Ok));
            self
        }

        fn calls(&self) -> Vec<String> {
            self.calls.borrow().clone()
        }
    }

    impl PromptIo for FakePromptIo {
        fn text(&self, label: &str) -> Result<String, PromptError> {
            self.calls.borrow_mut().push(format!("text:{label}"));
            self.texts.borrow_mut().pop_front().unwrap()
        }

        fn long_text(&self, label: &str) -> Result<String, PromptError> {
            self.calls.borrow_mut().push(format!("long_text:{label}"));
            self.long_texts.borrow_mut().pop_front().unwrap()
        }

        fn integer(&self, label: &str) -> Result<i64, PromptError> {
            self.calls.borrow_mut().push(format!("integer:{label}"));
            self.integers.borrow_mut().pop_front().unwrap()
        }
    }

    #[test]
    fn prompt_params_builds_quick_summarize_input() {
        let io = FakePromptIo::default()
            .with_long_texts(&["first", "last"])
            .with_integers(&[3]);

        let params = prompt_params(&io, FunctionName::QuickSummarize).unwrap();

        assert_eq!(
            params,
            json!({"first_messages":"first","last_messages":"last","tool_count":3})
        );
        assert_eq!(
            io.calls(),
            [
                "long_text:First messages",
                "long_text:Last messages",
                "integer:Tool count",
            ]
        );
    }

    #[test]
    fn prompt_params_builds_extract_decisions_input() {
        let io = FakePromptIo::default().with_long_texts(&["decision text"]);

        let params = prompt_params(&io, FunctionName::ExtractKeyDecisions).unwrap();

        assert_eq!(params, json!({"conversation_excerpt":"decision text"}));
        assert_eq!(io.calls(), ["long_text:Conversation excerpt"]);
    }

    #[test]
    fn prompt_params_builds_conversation_summary_input() {
        let io = FakePromptIo::default()
            .with_texts(&["session-42"])
            .with_long_texts(&["transcript"])
            .with_integers(&[18, 7]);

        let params = prompt_params(&io, FunctionName::SummarizeConversation).unwrap();

        assert_eq!(
            params,
            json!({
                "transcript_excerpt":"transcript",
                "session_id":"session-42",
                "total_messages":18,
                "total_tool_uses":7
            })
        );
        assert_eq!(
            io.calls(),
            [
                "long_text:Transcript excerpt",
                "text:Session ID",
                "integer:Total messages",
                "integer:Total tool uses",
            ]
        );
    }

    #[test]
    fn prompt_params_builds_local_inputs() {
        let chat_io = FakePromptIo::default().with_texts(&["hello"]);
        assert_eq!(
            prompt_params(&chat_io, FunctionName::LocalChat).unwrap(),
            json!({"message":"hello"})
        );
        assert_eq!(chat_io.calls(), ["text:Message"]);

        let agents_io = FakePromptIo::default().with_long_texts(&["agent activity"]);
        assert_eq!(
            prompt_params(&agents_io, FunctionName::LocalAgentSummary).unwrap(),
            json!({"agents":"agent activity"})
        );
        assert_eq!(agents_io.calls(), ["long_text:Agent activity"]);
    }

    #[test]
    fn prompt_params_returns_first_prompt_error() {
        let io = FakePromptIo::default();
        io.long_texts
            .borrow_mut()
            .push_back(Err(PromptError::new("editor cancelled")));

        let error = prompt_params(&io, FunctionName::ExtractKeyDecisions).unwrap_err();

        assert_eq!(error, PromptError::new("editor cancelled"));
        assert_eq!(io.calls(), ["long_text:Conversation excerpt"]);
    }

    #[test]
    fn prompt_error_identifies_the_failed_operation() {
        let error = PromptError::operation(
            "read Message",
            std::io::Error::other("terminal disconnected"),
        );

        assert_eq!(
            error.to_string(),
            "could not read Message: terminal disconnected"
        );
    }

    #[test]
    fn editor_content_rejects_empty_input() {
        assert_eq!(
            editor_content("Transcript excerpt", String::new()),
            Err(PromptError::new("Transcript excerpt cannot be empty"))
        );
        assert_eq!(
            editor_content("Transcript excerpt", "content\n\n".to_string()).unwrap(),
            "content"
        );
    }

    #[test]
    fn editor_command_parses_program_and_arguments() {
        assert_eq!(
            parse_editor_command("code --wait").unwrap(),
            ("code".to_string(), vec!["--wait".to_string()])
        );
        assert!(parse_editor_command("  ").is_err());
        assert!(parse_editor_command("'unterminated").is_err());
    }

    #[test]
    fn editor_exit_must_succeed() {
        assert!(require_successful_editor_exit("Transcript excerpt", true).is_ok());
        assert_eq!(
            require_successful_editor_exit("Transcript excerpt", false),
            Err(PromptError::new(
                "editor exited unsuccessfully while editing Transcript excerpt"
            ))
        );
    }

    #[test]
    fn counts_must_be_nonnegative() {
        assert_eq!(nonnegative("Tool count", 0).unwrap(), 0);
        assert_eq!(nonnegative("Tool count", 3).unwrap(), 3);
        assert_eq!(
            nonnegative("Tool count", -1),
            Err(PromptError::new("Tool count must be zero or greater"))
        );
    }
}
