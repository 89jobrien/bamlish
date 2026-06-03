use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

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
        println!("\n{:<30} {}", "Check", "Result");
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
        check_retry_invariant(baml_src)?,
        check_function_coverage(baml_src)?,
    ];
    Ok(Report { checks })
}

// ── checks ────────────────────────────────────────────────────────────────────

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
        .ok_or_else(|| anyhow::anyhow!("baml dependency not found in Cargo.toml"))?;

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

/// CustomGPT5 and CustomGPT5Mini must have `retry_policy` in clients.baml.
fn check_retry_invariant(baml_src: &Path) -> Result<Check> {
    let schema = fs::read_to_string(baml_src.join("clients.baml"))?;
    let clients = ["CustomGPT5", "CustomGPT5Mini"];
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
        "CustomGPT5 and CustomGPT5Mini both have `retry_policy` configured.".into()
    } else {
        format!(
            "Missing `retry_policy` on: {}.\n\
             Council roles run in parallel — without backoff a single 429 fails the whole council.",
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

    for entry in fs::read_dir(baml_src)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("baml") {
            continue;
        }
        let filename = path
            .file_name()
            .unwrap_or_default()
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
    if !name.is_empty() && name.chars().next().map_or(false, |c| c.is_uppercase()) {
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

// ── helpers ───────────────────────────────────────────────────────────────────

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
