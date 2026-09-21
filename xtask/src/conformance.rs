//! Checks BAML layout, version pins, retry policies, and function test coverage.

use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

// ── public surface ────────────────────────────────────────────────────────────

pub struct Report {
    pub checks: Vec<Check>,
}

pub struct Check {
    pub name: &'static str,
    pub passed: bool,
    pub detail: String,
}

impl Report {
    /// Returns whether every conformance check passed.
    pub fn all_passed(&self) -> bool {
        self.checks.iter().all(|c| c.passed)
    }

    /// Render as Markdown suitable for `artifacts/conformance/report.md`.
    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "# Conformance Report\n");
        for check in &self.checks {
            let icon = if check.passed { "✅" } else { "❌" };
            let _ = writeln!(out, "## {icon} {}\n", check.name);
            let _ = writeln!(out, "{}\n", check.detail.trim());
        }
        out
    }

    /// Print a compact table to stdout.
    pub fn print_summary(&self) {
        println!("\n{:<30} Result", "Check");
        println!("{}", "─".repeat(40));
        for check in &self.checks {
            let status = if check.passed { "PASS" } else { "FAIL" };
            println!("{:<30} {}", check.name, status);
        }
        println!();
        if !self.all_passed() {
            for check in self.checks.iter().filter(|c| !c.passed) {
                println!("FAIL — {}:\n{}\n", check.name, check.detail.trim());
            }
        }
    }
}

/// Run all conformance checks against `baml_src/`.
pub fn run(baml_src: &Path) -> Result<Report> {
    let checks = vec![
        check_version_pin(baml_src)?,
        check_source_layout(baml_src)?,
        check_retry_invariant(baml_src)?,
        check_function_coverage(baml_src)?,
    ];
    Ok(Report { checks })
}

// Individual checks for the BAML source tree.

/// Only clients, generators, and main may remain directly under `baml_src/`.
fn check_source_layout(baml_src: &Path) -> Result<Check> {
    const ALLOWED: [&str; 3] = ["clients.baml", "generators.baml", "main.baml"];
    let mut misplaced = fs::read_dir(baml_src)?
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|extension| extension.to_str()) == Some("baml"))
        .filter_map(|path| path.file_name()?.to_str().map(str::to_owned))
        .filter(|name| !ALLOWED.contains(&name.as_str()))
        .collect::<Vec<_>>();
    misplaced.sort();

    let passed = misplaced.is_empty();
    let detail = if passed {
        "Top-level baml_src contains only clients.baml, generators.baml, and main.baml.".into()
    } else {
        format!(
            "Move top-level schemas into baml_src/core or baml_src/extensions: {}",
            misplaced.join(", ")
        )
    };

    Ok(Check {
        name: "source-layout",
        passed,
        detail,
    })
}

/// generators.baml `version` must match `baml = "X"` in Cargo.toml.
fn check_version_pin(baml_src: &Path) -> Result<Check> {
    let generators = fs::read_to_string(baml_src.join("generators.baml"))?;
    let cargo_toml = fs::read_to_string("Cargo.toml")?;

    let gen_ver = extract_quoted(&generators, "version")
        .ok_or_else(|| anyhow::anyhow!("version not found in generators.baml"))?;

    let cargo_ver = cargo_toml
        .lines()
        .find(|l| l.trim_start().starts_with("baml") && l.contains('"'))
        .and_then(|l| extract_quoted(l, "baml"))
        // fallback: baml = "X.Y.Z" style
        .or_else(|| {
            cargo_toml.lines().find_map(|l| {
                let l = l.trim();
                if l.starts_with("baml") && l.contains('=') {
                    l.split('"').nth(1).map(|s| s.to_string())
                } else {
                    None
                }
            })
        })
        .ok_or_else(|| anyhow::anyhow!("baml dependency not found in Cargo.toml"))?
        .trim_start_matches('=')
        .to_string();

    let passed = gen_ver == cargo_ver;
    let detail = if passed {
        format!("generators.baml and Cargo.toml both pin baml `{gen_ver}`.")
    } else {
        format!(
            "generators.baml pins `{gen_ver}` but Cargo.toml has `{cargo_ver}`.\n\
             Run `cargo xtask generate` to sync."
        )
    };

    Ok(Check {
        name: "version-pin",
        passed,
        detail,
    })
}

/// Physical OpenAI and Ollama clients must own retry policies.
fn check_retry_invariant(baml_src: &Path) -> Result<Check> {
    let schema = fs::read_to_string(baml_src.join("clients.baml"))?;
    let clients = ["OpenAIFast", "OpenAISmart", "OllamaFast", "OllamaSmart"];
    let mut missing: Vec<&str> = vec![];

    for client in clients {
        let decl = format!("client<llm> {client}");
        if let Some(start) = schema.find(&decl) {
            let after = &schema[start..];
            let block_end = after[decl.len()..]
                .find("client<llm>")
                .map(|i| i + decl.len())
                .unwrap_or(after.len());
            if !after[..block_end].contains("retry_policy") {
                missing.push(client);
            }
        } else {
            missing.push(client);
        }
    }

    let passed = missing.is_empty();
    let detail = if passed {
        "All physical OpenAI and Ollama clients have `retry_policy` configured.".into()
    } else {
        format!(
            "Missing `retry_policy` on: {}.\n\
             Physical providers must retry before logical pools advance to fallback providers.",
            missing.join(", ")
        )
    };

    Ok(Check {
        name: "retry-invariant",
        passed,
        detail,
    })
}

/// Every `function Foo(` declaration must have ≥1 `test` block with `functions [... Foo ...]`.
fn check_function_coverage(baml_src: &Path) -> Result<Check> {
    let mut declared: Vec<(String, String)> = vec![];
    let mut covered: HashSet<String> = HashSet::new();
    let mut test_counts: HashMap<String, usize> = HashMap::new();

    for path in baml_files(baml_src)? {
        let filename = path
            .strip_prefix(baml_src)
            .unwrap_or(&path)
            .to_string_lossy()
            .to_string();
        let src = fs::read_to_string(&path)?;
        parse_baml_file(
            &src,
            &filename,
            &mut declared,
            &mut covered,
            &mut test_counts,
        );
    }

    let uncovered: Vec<&(String, String)> = declared
        .iter()
        .filter(|(name, _)| !covered.contains(name))
        .collect();

    let passed = uncovered.is_empty();
    let detail = coverage_detail(&declared, &uncovered, &test_counts);

    Ok(Check {
        name: "function-coverage",
        passed,
        detail,
    })
}

fn baml_files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect_baml_files(root, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect_baml_files(directory: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    let mut entries = fs::read_dir(directory)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.path());

    for entry in entries {
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            collect_baml_files(&path, files)?;
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("baml") {
            files.push(path);
        }
    }

    Ok(())
}

/// Parse a single `.baml` file, updating `declared`, `covered`, and `test_counts`.
///
/// Skips content inside raw string literals (`#"..."#`) to avoid false matches on test data.
fn parse_baml_file(
    src: &str,
    filename: &str,
    declared: &mut Vec<(String, String)>,
    covered: &mut HashSet<String>,
    test_counts: &mut HashMap<String, usize>,
) {
    let mut in_raw_string = false;
    for line in src.lines() {
        let opens = line.matches("#\"").count();
        let closes = line.matches("\"#").count();

        if in_raw_string {
            if closes > 0 {
                in_raw_string = false;
            }
            continue;
        }

        let trimmed = line.trim();
        collect_declaration(trimmed, filename, declared, test_counts);
        collect_covered(trimmed, covered, test_counts);

        if opens > closes {
            in_raw_string = true;
        }
    }
}

fn collect_declaration(
    trimmed: &str,
    filename: &str,
    declared: &mut Vec<(String, String)>,
    test_counts: &mut HashMap<String, usize>,
) {
    let Some(rest) = trimmed.strip_prefix("function ") else {
        return;
    };
    let Some(name) = rest.split('(').next() else {
        return;
    };
    let name = name.trim().to_string();
    if !name.is_empty() && name.chars().next().is_some_and(|c| c.is_uppercase()) {
        declared.push((name.clone(), filename.to_string()));
        test_counts.entry(name).or_insert(0);
    }
}

fn collect_covered(
    trimmed: &str,
    covered: &mut HashSet<String>,
    test_counts: &mut HashMap<String, usize>,
) {
    let Some(rest) = trimmed.strip_prefix("functions [") else {
        return;
    };
    let Some(inner) = rest.strip_suffix(']') else {
        return;
    };
    for name in inner.split(',') {
        let name = name.trim().to_string();
        if !name.is_empty() {
            covered.insert(name.clone());
            *test_counts.entry(name).or_insert(0) += 1;
        }
    }
}

fn coverage_detail(
    declared: &[(String, String)],
    uncovered: &[&(String, String)],
    test_counts: &HashMap<String, usize>,
) -> String {
    if uncovered.is_empty() {
        let total: usize = test_counts.values().sum();
        return format!(
            "All {} functions have ≥1 test ({} total test references).",
            declared.len(),
            total
        );
    }

    let mut msg = format!(
        "{} of {} functions have no test coverage:\n",
        uncovered.len(),
        declared.len()
    );
    for (name, file) in uncovered {
        let _ = writeln!(msg, "  - `{name}` ({file})");
    }
    let _ = writeln!(
        msg,
        "\nAdd a `test` block to the relevant `.baml` file with `functions [{name}]`.",
        name = uncovered[0].0
    );
    msg
}

// Parsing helpers shared by the conformance checks.

/// Extract the first double-quoted string after `key` on the same line.
fn extract_quoted(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        if line.contains(key) {
            let mut parts = line.splitn(3, '"');
            parts.next()?; // before first quote
            parts.next().map(|s| s.to_string())
        } else {
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn function_coverage_scans_nested_baml_files() {
        let root = tempfile::tempdir().expect("create temporary schema root");
        let nested = root.path().join("extensions/git");
        fs::create_dir_all(&nested).expect("create nested schema directory");
        fs::write(
            root.path().join("top.baml"),
            "function Covered() -> string {\n}\ntest covered {\n  functions [Covered]\n}\n",
        )
        .expect("write covered top-level schema");
        fs::write(
            nested.join("uncovered.baml"),
            "function NestedUncovered() -> string {\n}\n",
        )
        .expect("write uncovered nested schema");

        let check = check_function_coverage(root.path()).expect("run function coverage");

        assert!(
            !check.passed,
            "nested uncovered function must fail coverage"
        );
        assert!(check.detail.contains("NestedUncovered"));
        assert!(check.detail.contains("extensions/git/uncovered.baml"));
    }

    #[test]
    fn ollama_suite_covers_every_extension_function() {
        let extension_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../baml_src/extensions");
        let mut declared = Vec::new();
        let mut covered = HashSet::new();
        let mut test_counts = HashMap::new();
        let mut ollama_tests = 0;

        for path in baml_files(&extension_root).expect("find extension schemas") {
            let source = fs::read_to_string(&path).expect("read extension schema");
            let file_ollama_tests = source
                .lines()
                .map(str::trim)
                .filter(|line| line.starts_with("test extension_") && line.ends_with("_ollama {"))
                .count();
            if file_ollama_tests == 0 {
                continue;
            }
            let filename = path.to_string_lossy();
            parse_baml_file(
                &source,
                &filename,
                &mut declared,
                &mut covered,
                &mut test_counts,
            );
            ollama_tests += file_ollama_tests;
        }

        assert_eq!(
            declared.len(),
            21,
            "update the expected core extension inventory"
        );
        assert_eq!(ollama_tests, declared.len());
        assert!(
            declared
                .iter()
                .all(|(function, _)| covered.contains(function))
        );
    }

    #[test]
    fn source_layout_rejects_unapproved_top_level_baml_files() {
        let root = tempfile::tempdir().expect("create temporary schema root");
        for allowed in ["clients.baml", "generators.baml", "main.baml"] {
            fs::write(root.path().join(allowed), "").expect("write allowed schema");
        }
        fs::write(root.path().join("legacy.baml"), "").expect("write misplaced schema");

        let check = check_source_layout(root.path()).expect("check schema layout");

        assert!(!check.passed);
        assert!(check.detail.contains("legacy.baml"));
    }
}
