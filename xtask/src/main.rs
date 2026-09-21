//! Runs workspace generation, quality, test, conformance, and project-analysis tasks.

mod conformance;
mod mcp_codegen;
mod project;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

const BAML_VERSION: &str = "0.221.0";
const BAML_SRC: &str = "baml_src";

/// bamlish workspace maintenance tasks
#[derive(Parser)]
#[command(name = "xtask", about = "bamlish workspace maintenance tasks")]
struct Cli {
    #[command(subcommand)]
    task: Task,
}

#[derive(Subcommand)]
enum Task {
    /// Install the local CLI, optionally including the MCP server
    Install {
        /// Also install the bamlish-mcp binary
        #[arg(long)]
        mcp: bool,
    },
    /// Run complex BAML workflows against a local project
    Project {
        #[command(subcommand)]
        command: ProjectTask,
    },
    /// BAML typecheck + cargo check — primary inner-loop command
    Check,
    /// Regenerate baml_client from schemas, fmt, then verify it compiles
    Generate,
    /// Apply cargo fmt to the whole workspace
    Fmt,
    /// Pre-commit gate: fmt check, clippy (-D warnings), cargo check, BAML typecheck
    PreCommit,
    /// Full CI gate: pre-commit + tests + cargo-deny + cargo-machete + conformance
    Ci,
    /// Run conformance checks and write artifacts/conformance/report.md
    Conformance,
    /// Run deterministic extension tests through a local fake LLM client
    TestFake,
    /// Run extension BAML tests against local Ollama, serially
    TestOllama,
    /// Run the CI gate as a crux pipeline (pipelines/crux/ci.crux) instead of inline
    CruxCi,
}

#[derive(Debug, Subcommand)]
pub(crate) enum ProjectTask {
    /// Run multi-role branch analysis and synthesize the findings
    Council {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value = "main")]
        base: String,
        #[arg(long)]
        extended: bool,
    },
    /// Run a council review over a public whole-project snapshot
    Audit {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        extended: bool,
    },
    /// Summarize recent project activity and productivity
    Productivity {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value_t = 7)]
        days: u32,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.task {
        Task::Install { mcp } => install(mcp),
        Task::Project { command } => project::run(command).await,
        Task::Check => check(),
        Task::Generate => generate(),
        Task::Fmt => fmt(),
        Task::PreCommit => pre_commit(),
        Task::Ci => ci(),
        Task::Conformance => run_conformance(),
        Task::TestFake => test_fake(),
        Task::TestOllama => test_ollama(),
        Task::CruxCi => crux_ci(),
    }
}

const CLI_INSTALL_ARGS: &[&str] = &[
    "install",
    "--path",
    "crates/cli",
    "--bin",
    "bamlish",
    "--locked",
    "--force",
];
const MCP_INSTALL_ARGS: &[&str] = &[
    "install",
    "--path",
    "crates/mcp",
    "--bin",
    "bamlish-mcp",
    "--locked",
    "--force",
];

/// Install workspace binaries into Cargo's local binary directory.
fn install(mcp: bool) -> Result<()> {
    cargo(CLI_INSTALL_ARGS)?;
    if mcp {
        cargo(MCP_INSTALL_ARGS)?;
    }
    Ok(())
}

/// BAML typecheck + cargo check. Primary inner-loop command.
fn check() -> Result<()> {
    baml_check()?;
    cargo(&["check", "--workspace", "--all-targets"])
}

/// Regenerate baml_client from schemas, apply fmt, then verify Rust compiles.
fn generate() -> Result<()> {
    println!("==> baml-cli generate");
    run(
        "uvx",
        &[
            "--from",
            &format!("baml-py@{BAML_VERSION}"),
            "baml-cli",
            "generate",
            "--from",
            BAML_SRC,
        ],
    )?;
    mcp_codegen::generate(
        Path::new("crates/core/baml_client"),
        Path::new(BAML_SRC),
        Path::new("crates/core/src/generated/runnables.rs"),
    )?;
    cargo(&["fmt", "--all"])?;
    cargo(&["check", "--workspace"])
}

/// Apply cargo fmt to the whole workspace.
fn fmt() -> Result<()> {
    cargo(&["fmt", "--all"])
}

/// Pre-commit gate: fmt check, clippy (warnings denied), cargo check, BAML typecheck.
fn pre_commit() -> Result<()> {
    cargo(&["fmt", "--all", "--check"])?;
    cargo(&[
        "clippy",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ])?;
    cargo(&["check", "--workspace", "--all-targets"])?;
    baml_check()
}

/// Full CI gate: pre-commit + tests + cargo-deny + cargo-machete + conformance.
fn ci() -> Result<()> {
    pre_commit()?;
    cargo(&["test", "--workspace"])?;
    run("cargo", &["deny", "check"])?;
    run("cargo-machete", &[])?;
    run_conformance()
}

/// Run conformance checks and write report to artifacts/conformance/report.md.
fn run_conformance() -> Result<()> {
    println!("==> conformance checks");
    let report = conformance::run(Path::new(BAML_SRC))?;
    report.print_summary();

    // Write artifact
    fs::create_dir_all("artifacts/conformance").context("create artifacts/conformance")?;
    fs::write("artifacts/conformance/report.md", report.to_markdown())
        .context("write conformance report")?;
    println!("Report written to artifacts/conformance/report.md");

    if !report.all_passed() {
        bail!("conformance checks failed");
    }
    Ok(())
}

fn test_fake() -> Result<()> {
    cargo(fake_test_args())
}

fn fake_test_args() -> &'static [&'static str] {
    &["test", "--test", "extensions_fake"]
}

fn test_ollama() -> Result<()> {
    let version = format!("baml-py@{BAML_VERSION}");
    let mut args = vec!["--from", version.as_str(), "baml-cli"];
    args.extend_from_slice(ollama_test_args());
    let status = Command::new("uvx")
        .args(&args)
        .env_remove("OPENAI_API_KEY")
        .status()
        .context("failed to launch Ollama extension tests")?;
    if !status.success() {
        bail!("Ollama extension tests exited with {status}");
    }
    Ok(())
}

fn ollama_test_args() -> &'static [&'static str] {
    &[
        "test",
        "--from",
        BAML_SRC,
        "--include",
        "::extension_*_ollama",
        "--parallel",
        "1",
    ]
}

/// Run the `ci` gate as a crux pipeline (pipelines/crux/ci.crux) via the
/// sibling ../crux checkout's crux CLI, instead of the inline
/// sequence in `ci()`. Requires a sibling `../crux` checkout.
fn crux_ci() -> Result<()> {
    run("cargo", crux_ci_args())
}

fn crux_ci_args() -> &'static [&'static str] {
    &[
        "run",
        "--quiet",
        "--manifest-path",
        "../crux/Cargo.toml",
        "-p",
        "crux-cli",
        "--bin",
        "crux",
        "--",
        "run",
        "pipelines/crux/ci.crux",
    ]
}

// Command helpers for BAML checks and subprocess execution.

fn baml_check() -> Result<()> {
    println!("==> baml-cli check ({BAML_SRC})");
    run(
        "uvx",
        &[
            "--from",
            &format!("baml-py@{BAML_VERSION}"),
            "baml-cli",
            "check",
            "--from",
            BAML_SRC,
        ],
    )
}

fn cargo(args: &[&str]) -> Result<()> {
    println!("==> cargo {}", args.join(" "));
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    run(&cargo, args)
}

fn run(program: &str, args: &[&str]) -> Result<()> {
    let status: ExitStatus = Command::new(program)
        .args(args)
        .status()
        .with_context(|| format!("failed to launch {program}"))?;
    if !status.success() {
        bail!("{program} exited with {status}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use clap::{CommandFactory, Parser};

    use super::{
        CLI_INSTALL_ARGS, Cli, MCP_INSTALL_ARGS, ProjectTask, Task, crux_ci_args, fake_test_args,
        ollama_test_args,
    };

    #[test]
    fn project_commands_parse_defaults() {
        let command = Cli::command();
        let project = command
            .find_subcommand("project")
            .expect("project command should exist");
        assert!(project.find_subcommand("council").is_some());
        assert!(project.find_subcommand("audit").is_some());
        assert!(project.find_subcommand("productivity").is_some());

        let cli = Cli::try_parse_from(["xtask", "project", "council"])
            .expect("project council should parse");
        assert!(matches!(
            cli.task,
            Task::Project {
                command: ProjectTask::Council {
                    path,
                    base,
                    extended: false,
                }
            } if path == std::path::Path::new(".") && base == "main"
        ));

        let cli =
            Cli::try_parse_from(["xtask", "project", "audit"]).expect("project audit should parse");
        assert!(matches!(
            cli.task,
            Task::Project {
                command: ProjectTask::Audit {
                    path,
                    extended: false,
                }
            } if path == std::path::Path::new(".")
        ));

        let cli = Cli::try_parse_from(["xtask", "project", "productivity"])
            .expect("project productivity should parse");
        assert!(matches!(
            cli.task,
            Task::Project {
                command: ProjectTask::Productivity { path, days: 7 }
            } if path == std::path::Path::new(".")
        ));
    }

    #[test]
    fn project_analysis_commands_are_documented() {
        let readme = include_str!("../../README.md");
        let agents = include_str!("../../AGENTS.md");

        for command in [
            "cargo xtask project council ../minibox --extended",
            "cargo xtask project audit ../minibox --extended",
            "cargo xtask project productivity ../devloop --days 7",
        ] {
            assert!(readme.contains(command), "README missing {command}");
        }
        assert!(readme.contains("provider usage and cost"));
        assert!(readme.contains("verified public GitHub"));
        assert!(readme.contains("AnalyzeProject_StrictCritic"));
        assert!(readme.contains("SynthesizeProjectCouncilInsights"));
        assert!(agents.contains("cargo xtask project council"));
        assert!(agents.contains("cargo xtask project audit"));
        assert!(agents.contains("cargo xtask project productivity"));
    }

    #[test]
    fn install_command_targets_cli_and_optional_mcp() {
        let command = Cli::command();
        let install = command
            .find_subcommand("install")
            .expect("install command should exist");

        assert!(
            install
                .get_arguments()
                .any(|argument| argument.get_id() == "mcp")
        );

        let cli = Cli::try_parse_from(["xtask", "install"]).expect("install should parse");
        assert!(matches!(cli.task, Task::Install { mcp: false }));

        let cli =
            Cli::try_parse_from(["xtask", "install", "--mcp"]).expect("install --mcp should parse");
        assert!(matches!(cli.task, Task::Install { mcp: true }));

        assert_eq!(
            CLI_INSTALL_ARGS,
            [
                "install",
                "--path",
                "crates/cli",
                "--bin",
                "bamlish",
                "--locked",
                "--force",
            ]
        );
        assert_eq!(
            MCP_INSTALL_ARGS,
            [
                "install",
                "--path",
                "crates/mcp",
                "--bin",
                "bamlish-mcp",
                "--locked",
                "--force",
            ]
        );
    }

    #[test]
    fn crux_ci_uses_smart_default_output() {
        let args = crux_ci_args();
        assert!(args.contains(&"crux-cli"));
        assert!(!args.contains(&"-v"));
        assert!(!args.contains(&"--json"));
    }

    #[test]
    fn fake_test_targets_deterministic_extension_suite() {
        assert_eq!(fake_test_args(), &["test", "--test", "extensions_fake"]);
    }

    #[test]
    fn ollama_test_targets_extension_cases_serially() {
        let args = ollama_test_args();
        assert!(args.contains(&"::extension_*_ollama"));
        assert!(args.windows(2).any(|pair| pair == ["--parallel", "1"]));
    }
}
