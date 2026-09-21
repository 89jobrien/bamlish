//! Verifies generated runnable catalog coverage, schemas, and dispatch support.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask must live below the workspace root")
        .to_path_buf()
}

fn generated_function_names(source: &str) -> BTreeSet<String> {
    source
        .lines()
        .filter_map(|line| line.trim().strip_prefix("baml_function_async!("))
        .filter_map(|declaration| declaration.split_once('('))
        .map(|(name, _)| name.to_string())
        .collect()
}

fn catalog_function_names(source: &str) -> BTreeSet<String> {
    source
        .lines()
        .filter_map(|line| line.trim().strip_prefix("baml_name: \""))
        .filter_map(|value| value.split_once('"'))
        .map(|(name, _)| name.to_string())
        .collect()
}

#[test]
fn runnable_catalog_covers_every_generated_function() {
    let root = workspace_root();
    let client = fs::read_to_string(root.join("crates/core/baml_client/functions/async_client.rs"))
        .expect("read generated async client");
    let catalog = fs::read_to_string(root.join("crates/core/src/generated/runnables.rs"))
        .expect("read generated runnable catalog");

    let functions = generated_function_names(&client);
    assert!(!functions.is_empty());
    assert_eq!(catalog_function_names(&catalog), functions);
    assert!(catalog.contains("pub(super) async fn invoke_generated"));
    assert!(catalog.contains("input_schema:"));
    assert!(catalog.contains("output_schema:"));
    assert!(catalog.contains("struct PdfInput"));
    assert!(catalog.contains("fn into_pdf(self)"));
    assert!(catalog.contains("PDF payload must begin with a PDF signature"));
    assert!(catalog.contains("Markdown input exceeds the 1 MiB limit"));
    assert!(catalog.contains("Markdown path inventory exceeds the 2 MiB aggregate limit"));
    assert!(!catalog.contains("\"url\":{\"format\":\"uri\""));
    assert!(catalog.contains("class: RunnableClass::Fast"));
    assert!(catalog.contains("class: RunnableClass::Smart"));
    assert!(catalog.contains("limits: RunnableLimits::new("));
    assert!(catalog.contains("client_override: Option<&str>"));
    assert!(catalog.contains("with_client(client)"));
}

#[test]
fn project_council_functions_are_generated_and_runnable() {
    let root = workspace_root();
    let client = fs::read_to_string(root.join("crates/core/baml_client/functions/async_client.rs"))
        .expect("read generated async client");
    let catalog = fs::read_to_string(root.join("crates/core/src/generated/runnables.rs"))
        .expect("read generated runnable catalog");

    for function in [
        "AnalyzeProject_StrictCritic",
        "AnalyzeProject_CreativeExplorer",
        "AnalyzeProject_GeneralAnalyst",
        "AnalyzeProject_SecurityReviewer",
        "AnalyzeProject_PerformanceAnalyst",
        "SynthesizeProjectCouncilInsights",
    ] {
        assert!(
            client.contains(function),
            "generated client missing {function}"
        );
        assert!(
            catalog.contains(function),
            "runnable catalog missing {function}"
        );
    }
    assert!(client.contains("ProjectCouncilInsight"));
}

#[test]
fn ported_devkit_functions_are_generated_and_runnable() {
    let root = workspace_root();
    let client = fs::read_to_string(root.join("crates/core/baml_client/functions/async_client.rs"))
        .expect("read generated async client");
    let catalog = fs::read_to_string(root.join("crates/core/src/generated/runnables.rs"))
        .expect("read generated runnable catalog");

    for function in [
        "DraftArchitectureDecisionRecord",
        "ReviewSoftwareSpecification",
        "SynthesizeSoftwareSpecificationReview",
        "AnalyzePerformanceProfile",
        "AnalyzeRepositoryHealth",
    ] {
        assert!(
            client.contains(function),
            "generated client missing {function}"
        );
        assert!(
            catalog.contains(function),
            "runnable catalog missing {function}"
        );
    }
}

#[test]
fn markdown_runnables_accept_inline_path_or_url_sources() {
    let root = workspace_root();
    let catalog = fs::read_to_string(root.join("crates/core/src/generated/runnables.rs"))
        .expect("read generated runnable catalog");

    assert!(catalog.contains("markdown: Option<String>"));
    assert!(catalog.contains("source: Option<crate::MarkdownSource>"));
    assert!(catalog.contains("crate::resolve_markdown_input"));
    assert!(catalog.contains("loaded_markdown.content()"));
    assert!(catalog.contains("loaded_markdown.source_label().map(str::to_owned)"));
    assert!(catalog.contains("loaded_markdown.requires_local_provider()"));
    assert!(catalog.contains(r#""kind":{"const":"path""#));
    assert!(catalog.contains(r#""kind":{"const":"url""#));
    assert_eq!(catalog.matches("crate::resolve_markdown_input(").count(), 9);
}
