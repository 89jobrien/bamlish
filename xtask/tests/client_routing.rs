//! Verifies approved provider declarations and function-to-client routing.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask must live under the workspace root")
        .to_path_buf()
}

fn baml_files(root: &Path) -> Vec<PathBuf> {
    fn collect(directory: &Path, files: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(directory).expect("read BAML source directory") {
            let entry = entry.expect("read BAML source entry");
            let path = entry.path();
            if path.is_dir() {
                collect(&path, files);
            } else if path.extension().and_then(|extension| extension.to_str()) == Some("baml") {
                files.push(path);
            }
        }
    }

    let mut files = Vec::new();
    collect(root, &mut files);
    files.sort();
    files
}

#[test]
fn client_routing_defines_only_the_approved_clients() {
    let source = fs::read_to_string(workspace_root().join("baml_src/clients.baml"))
        .expect("read clients.baml");
    let actual = source
        .lines()
        .filter_map(|line| line.trim().strip_prefix("client<llm> "))
        .filter_map(|declaration| declaration.split_whitespace().next())
        .collect::<BTreeSet<_>>();
    let expected = BTreeSet::from([
        "Fast",
        "OllamaFast",
        "OllamaSmart",
        "OpenAIFast",
        "OpenAISmart",
        "PdfFast",
        "PdfSmart",
        "Smart",
    ]);

    assert_eq!(actual, expected);
    let normalized = source.to_ascii_lowercase();
    assert!(!normalized.contains("anthropic"));
    assert!(!normalized.contains("claude"));
    assert!(!normalized.contains("anthropic_api_key"));
    assert!(source.contains("strategy [OpenAIFast, OllamaFast, OllamaSmart]"));
    assert!(source.contains("strategy [OpenAISmart, OllamaSmart, OllamaFast]"));
    assert!(source.contains("client<llm> PdfFast"));
    assert!(source.contains("strategy [OpenAIFast]"));
    assert!(source.contains("client<llm> PdfSmart"));
    assert!(source.contains("strategy [OpenAISmart]"));
}

#[test]
fn client_routing_assigns_every_function_to_fast_or_smart() {
    let source_root = workspace_root().join("baml_src");
    let mut invalid = Vec::new();

    for path in baml_files(&source_root) {
        if path.file_name().and_then(|name| name.to_str()) == Some("clients.baml") {
            continue;
        }
        let source = fs::read_to_string(&path).expect("read BAML source");
        for (line_index, line) in source.lines().enumerate() {
            let Some(reference) = line.trim().strip_prefix("client ") else {
                continue;
            };
            let name = reference.split_whitespace().next().unwrap_or_default();
            let relative = path
                .strip_prefix(&source_root)
                .expect("BAML file must be below source root");
            let approved = if relative.ends_with("extensions/documents/pdf_analysis.baml") {
                matches!(name, "PdfFast" | "PdfSmart")
            } else {
                matches!(name, "Fast" | "Smart")
            };
            if !approved {
                invalid.push(format!(
                    "{}:{} references {name}",
                    relative.display(),
                    line_index + 1
                ));
            }
        }
    }

    assert!(
        invalid.is_empty(),
        "functions must use only Fast or Smart:\n{}",
        invalid.join("\n")
    );
}
