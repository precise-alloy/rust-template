//! Structural and Google Rust Style Guide hygiene gates for workspace Rust sources.
//!
//! Enforces suppression ratchets (`BUDGET`), strictly flat `crates/*/src/` layout
//! (`#small-crates`, `#structure`), non-leaf root modules (`#non-leaf-modules`),
//! externalized unit tests (`tests.rs` / `*_tests.rs`), Google Rust Style static checks
//! (`#use-statement`, `#type-inference`, `#catch-unwind`, `#formatting-other`), `< 20 KB`
//! single-read caps across all `.rs` files, `<= 2,000`-line test file caps, and `AGENTS.md`
//! Section 2 module-map parity. See `tests/workflow.rs` for Markdown, AI customization,
//! config, and CI workflow gates.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

const MAX_SINGLE_READ_BYTES: usize = 20 * 1024;
const MAX_TEST_FILE_LINES: usize = 2_000;

/// Reviewed suppression budget: `(lint, cap, justification)`.
const BUDGET: &[(&str, usize, &str)] = &[
    ("dead_code", 0, "denied"),
    ("clippy::too_many_lines", 0, "<= 200 lines"),
    ("clippy::too_many_arguments", 0, "<= 7 params"),
    ("unsafe_code", 0, "forbidden"),
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn read_path(path: &Path) -> String {
    fs::read_to_string(path).expect("read file")
}

fn read_rel(rel: &str) -> String {
    read_path(&repo_root().join(rel))
}

fn rel_of(path: &Path) -> String {
    path.strip_prefix(repo_root())
        .expect("under root")
        .to_string_lossy()
        .replace('\\', "/")
}

fn collect_ext(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read dir") {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            collect_ext(&path, ext, out);
        } else if path.extension() == Some(OsStr::new(ext)) {
            out.push(path);
        }
    }
}

fn files_with_ext(rel_dir: &str, ext: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    collect_ext(&repo_root().join(rel_dir), ext, &mut files);
    files.sort();
    files
}

fn workspace_rs_files() -> Vec<PathBuf> {
    files_with_ext("crates", "rs")
}

fn scanned_files() -> Vec<PathBuf> {
    workspace_rs_files()
        .into_iter()
        .filter(|p| p.file_name() != Some(OsStr::new("hygiene.rs")))
        .collect()
}

fn is_extracted_test_file(rel: &str) -> bool {
    let path = Path::new(rel);
    let name = path.file_name().and_then(OsStr::to_str).unwrap_or("");
    path.components()
        .any(|c| c.as_os_str() == OsStr::new("tests"))
        || matches!(name, "tests.rs" | "oracle_tests.rs")
        || name.ends_with("_tests.rs")
}

fn allowed_families(line: &str) -> Vec<&str> {
    let trimmed = line.trim_start();
    let rest = trimmed
        .strip_prefix("#[allow(")
        .or_else(|| trimmed.strip_prefix("#![allow("))
        .unwrap_or("");
    let Some((inside, _)) = rest.split_once(")]") else {
        return Vec::new();
    };
    inside
        .split(',')
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .collect()
}

fn discovered_families() -> BTreeMap<String, Vec<String>> {
    let mut found = BTreeMap::<String, Vec<String>>::new();
    for path in scanned_files() {
        let rel = rel_of(&path);
        for (idx, line) in read_path(&path).lines().enumerate() {
            for family in allowed_families(line) {
                found
                    .entry(family.to_owned())
                    .or_default()
                    .push(format!("{rel}:{}", idx + 1));
            }
        }
    }
    found
}

#[test]
fn every_suppression_family_is_budgeted() {
    let budgeted: BTreeSet<&str> = BUDGET.iter().map(|(lint, _, _)| *lint).collect();
    for (family, sites) in discovered_families() {
        assert!(
            budgeted.contains(family.as_str()),
            "unbudgeted #[allow({family})]: {}",
            sites.join(", ")
        );
    }
}

#[test]
fn no_suppression_family_exceeds_its_budget() {
    let mut families = discovered_families();
    for (lint, cap, why) in BUDGET {
        let sites = families.remove(*lint).unwrap_or_default();
        assert!(sites.len() <= *cap, "{lint} > {cap} ({why})");
    }
}

#[test]
fn every_budget_cap_is_still_tight() {
    let mut families = discovered_families();
    for (lint, cap, _) in BUDGET {
        let actual = families.remove(*lint).unwrap_or_default().len();
        assert_eq!(actual, *cap, "lower BUDGET cap for {lint} to {actual}");
    }
}

#[test]
fn crate_src_directories_are_strictly_flat() {
    for entry in fs::read_dir(repo_root().join("crates")).expect("read crates") {
        let src = entry.expect("crate").path().join("src");
        if src.is_dir() {
            for child in fs::read_dir(&src).expect("read src") {
                let path = child.expect("child").path();
                assert!(!path.is_dir(), "subdir forbidden: {}", rel_of(&path));
            }
        }
    }
}

#[test]
fn no_extracted_test_file_outgrows_its_budget() {
    for path in workspace_rs_files() {
        let rel = rel_of(&path);
        if is_extracted_test_file(&rel) {
            let lines = read_path(&path).lines().count();
            assert!(lines <= MAX_TEST_FILE_LINES, "{rel}: {lines} lines");
        }
    }
}

#[test]
fn no_rust_file_exceeds_20kb_budget() {
    for path in workspace_rs_files() {
        let size = fs::metadata(&path).expect("metadata").len() as usize;
        assert!(size < MAX_SINGLE_READ_BYTES, "{} ({size} B)", rel_of(&path));
    }
}

fn is_untyped_let_start(trimmed: &str) -> bool {
    if !trimmed.starts_with("let ") {
        return false;
    }
    let lhs = trimmed.split('=').next().unwrap_or(trimmed);
    !lhs.replace("::", "").contains(':')
}

#[test]
fn non_leaf_modules_contain_only_declarations_and_reexports() {
    let prefixes = "fn |pub fn |pub const fn |pub(crate) fn |pub(super) fn |struct |pub struct |\
        pub(crate) struct |enum |pub enum |pub(crate) enum |trait |pub trait |impl |impl<|const |\
        pub const |static |pub static |type |pub type |macro_rules! ";
    for path in workspace_rs_files() {
        let rel = rel_of(&path);
        let name = path.file_name().and_then(OsStr::to_str).unwrap_or("");
        if is_extracted_test_file(&rel) || !matches!(name, "lib.rs" | "main.rs" | "mod.rs") {
            continue;
        }
        for (idx, line) in read_path(&path).lines().enumerate() {
            let t = line.trim();
            if name == "main.rs"
                && (t.starts_with("fn main()") || t == "cli::run_cli()" || t == "}")
            {
                continue;
            }
            let inline_mod = (t.starts_with("mod ")
                || t.starts_with("pub mod ")
                || t.starts_with("pub(crate) mod "))
                && t.ends_with('{');
            assert!(
                !inline_mod && !prefixes.split('|').any(|kw| t.starts_with(kw)),
                "non-leaf {rel}:{}: `{t}`",
                idx + 1
            );
        }
    }
}

#[test]
fn production_files_do_not_contain_inline_test_modules() {
    for path in workspace_rs_files() {
        let rel = rel_of(&path);
        if is_extracted_test_file(&rel) {
            continue;
        }
        for (idx, line) in read_path(&path).lines().enumerate() {
            let t = line.trim();
            assert!(
                !t.starts_with("mod tests {")
                    && !t.starts_with("pub mod tests {")
                    && !t.starts_with("#[cfg(test)] mod tests {"),
                "inline `mod tests` in {rel}:{}",
                idx + 1
            );
        }
    }
}

fn has_uppercase_hex_literal(line: &str) -> bool {
    let bytes = line.split("//").next().unwrap_or(line).as_bytes();
    let mut idx = 0;
    while idx + 2 < bytes.len() {
        if bytes[idx] == b'0' && matches!(bytes[idx + 1], b'x' | b'X') {
            if bytes[idx + 1] == b'X' {
                return true;
            }
            idx += 2;
            while idx < bytes.len() && (bytes[idx].is_ascii_hexdigit() || bytes[idx] == b'_') {
                if bytes[idx].is_ascii_uppercase() {
                    return true;
                }
                idx += 1;
            }
        } else {
            idx += 1;
        }
    }
    false
}

#[test]
fn imports_collect_catch_unwind_and_hex_literals_follow_google_style() {
    for path in scanned_files() {
        let rel = rel_of(&path);
        let is_test = is_extracted_test_file(&rel);
        let mut in_use = false;
        let mut in_untyped_let = false;
        for (idx, line) in read_path(&path).lines().enumerate() {
            let t = line.trim();
            if t.starts_with("//") {
                continue;
            }
            if t.starts_with("use ")
                || t.starts_with("pub use ")
                || t.starts_with("pub(crate) use ")
            {
                if let Some((_, inside)) = t.split_once('{') {
                    assert!(!inside.split('}').next().unwrap_or(inside).contains("::"));
                    in_use = !inside.contains('}');
                }
            } else if in_use {
                assert!(
                    !t.split('}').next().unwrap_or(t).contains("::"),
                    "{rel}:{}",
                    idx + 1
                );
                in_use = !t.contains('}');
            }
            if is_untyped_let_start(t) {
                in_untyped_let = true;
            }
            if in_untyped_let {
                assert!(!t.contains(".collect::<"), "{rel}:{}: `{t}`", idx + 1);
                if t.ends_with(';') {
                    in_untyped_let = false;
                }
            }
            if !is_test {
                assert!(
                    !t.contains("catch_unwind") && !has_uppercase_hex_literal(t),
                    "{rel}"
                );
            }
        }
    }
}

fn expand_brace_pattern(pattern: &str) -> Vec<String> {
    if let Some(open) = pattern.find('{')
        && let Some(close) = pattern[open..].find('}')
    {
        let close = open + close;
        let (prefix, suffix) = (&pattern[..open], &pattern[close + 1..]);
        return pattern[open + 1..close]
            .split(',')
            .flat_map(|part| expand_brace_pattern(&format!("{prefix}{part}{suffix}")))
            .collect();
    }
    vec![pattern.to_owned()]
}

#[test]
fn agents_md_module_map_matches_workspace_sources() {
    let root = repo_root();
    let mut mapped = BTreeSet::new();
    let mut prefix = String::new();
    for line in read_rel("AGENTS.md").lines() {
        let t = line.trim();
        if t.starts_with("- `crates/") && t.ends_with("/src/`:") {
            prefix = t[3..t.len() - 2].to_owned();
            continue;
        }
        if t.starts_with("- `crates/") || t.starts_with("- `scripts/") {
            prefix.clear();
        }
        let mut rest = t;
        while let Some(start) = rest.find('`') {
            let after = &rest[start + 1..];
            let Some(end) = after.find('`') else {
                break;
            };
            let code = &after[..end];
            rest = &after[end + 1..];
            if Path::new(code)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("rs"))
            {
                let full = if code.starts_with("crates/") {
                    code.to_owned()
                } else if !prefix.is_empty() {
                    format!("{prefix}{code}")
                } else {
                    continue;
                };
                for expanded in expand_brace_pattern(&full) {
                    if !is_extracted_test_file(&expanded) {
                        mapped.insert(expanded);
                    }
                }
            }
        }
    }
    for path in &mapped {
        assert!(root.join(path).is_file(), "missing `{path}`");
    }
    let actual: BTreeSet<String> = workspace_rs_files()
        .into_iter()
        .map(|p| rel_of(&p))
        .filter(|rel| !is_extracted_test_file(rel))
        .collect();
    assert_eq!(actual, mapped, "AGENTS.md Section 2 module map drift");
}

#[test]
fn the_scan_reads_the_attribute_spellings_it_claims_to() {
    assert_eq!(allowed_families("#[allow(dead_code)]"), ["dead_code"]);
    assert_eq!(
        allowed_families("#[allow(clippy::too_many_lines, dead_code)]"),
        ["clippy::too_many_lines", "dead_code"]
    );
    assert_eq!(
        allowed_families("#![allow(unused_imports)]"),
        ["unused_imports"]
    );
    for non_attr in ["// #[allow(dead_code)]", "#[deny(dead_code)]", "fn f() {}"] {
        assert!(allowed_families(non_attr).is_empty());
    }
    assert!(has_uppercase_hex_literal("let x = 0x1A2b;"));
    assert!(!has_uppercase_hex_literal("let x = 0x1a2b_3c4d; // 0xABCD"));
    assert!(is_untyped_let_start(
        "let args = std::env::args().collect::<Vec<_>>();"
    ));
    assert!(!is_untyped_let_start(
        "let args: Vec<String> = std::env::args().collect();"
    ));
}
