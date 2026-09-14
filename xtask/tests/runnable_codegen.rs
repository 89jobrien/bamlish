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
}
