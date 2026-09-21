//! Verifies the virtual workspace and its core, CLI, and MCP package layout.

use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask must live below the workspace root")
        .to_path_buf()
}

#[test]
fn workspace_uses_core_cli_and_mcp_crates() {
    let root = workspace_root();
    let manifest = fs::read_to_string(root.join("Cargo.toml")).expect("read root manifest");

    assert!(manifest.contains("[workspace]"));
    assert!(!manifest.contains("[package]"));

    for (directory, package) in [
        ("crates/core", "bamlish"),
        ("crates/cli", "bamlish-cli"),
        ("crates/mcp", "bamlish-mcp"),
    ] {
        let crate_manifest = fs::read_to_string(root.join(directory).join("Cargo.toml"))
            .unwrap_or_else(|error| panic!("read {directory}/Cargo.toml: {error}"));
        assert!(
            crate_manifest.contains(&format!("name = \"{package}\"")),
            "{directory} must contain package {package}"
        );
    }
}
