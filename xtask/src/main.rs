mod conformance;

use anyhow::{Context, Result, bail};
use std::fs;
use std::path::Path;
use std::process::{Command, ExitStatus};

const BAML_VERSION: &str = "0.221.0";
const BAML_SRC: &str = "baml_src";

fn main() -> Result<()> {
    let task = std::env::args().nth(1);
    match task.as_deref() {
        Some("check") => check(),
        Some("generate") => generate(),
        Some("fmt") => fmt(),
        Some("pre-commit") => pre_commit(),
        Some("ci") => ci(),
        Some("conformance") => run_conformance(),
        Some(other) => bail!(
            "unknown task: {other}\n\n\
             Available: check, generate, fmt, pre-commit, ci, conformance"
        ),
        None => bail!(
            "usage: cargo xtask <task>\n\n\
             Available: check, generate, fmt, pre-commit, ci, conformance"
        ),
    }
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
    run("cargo", &["machete"])?;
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

// ── helpers ───────────────────────────────────────────────────────────────────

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
