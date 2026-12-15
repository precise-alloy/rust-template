//! Structural and Google Rust Style Guide hygiene gates for workspace Rust sources.
//!
//! Enforces suppression ratchets (`BUDGET`), strictly flat `crates/*/src/` layout
//! (`#small-crates`, `#structure`), non-leaf root modules (`#non-leaf-modules`),
//! externalized unit tests (`tests.rs` / `*_tests.rs`), Google Rust Style static checks
//! (`#use-statement`, `#type-inference`, `#catch-unwind`, `#formatting-other`), `< 20 KB`
//! single-read caps across all `.rs` files, `<= 2,000`-line test file caps, and `AGENTS.md`
//! Section 2 module-map parity. See `tests/workflow.rs` for Markdown, AI customization,
//! config, and CI workflow gates.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, OnceLock};

use support::MAX_SINGLE_READ_BYTES;

const MAX_TEST_FILE_LINES: usize = 2_000;

/// Reviewed suppression budget: `(lint, cap, justification)`.
const BUDGET: &[(&str, usize, &str)] = &[
    ("dead_code", 0, "denied"),
    ("clippy::too_many_lines", 0, "<= 200 lines"),
    ("clippy::too_many_arguments", 0, "<= 7 params"),
    ("unsafe_code", 0, "forbidden"),
];

struct Source {
    path: PathBuf,
    rel: String,
    is_test: bool,
    text: OnceLock<String>,
}

impl Source {
    fn text(&self) -> &str {
        self.text.get_or_init(|| support::read_path(&self.path))
    }
}

fn sources() -> &'static [Source] {
    static FILES: LazyLock<Vec<Source>> = LazyLock::new(|| {
        support::files_with_ext("crates", "rs")
            .into_iter()
            .map(|path| {
                let rel = support::rel_of(&path);
                Source {
                    path,
                    is_test: is_extracted_test_file(&rel),
                    rel,
                    text: OnceLock::new(),
                }
            })
            .collect()
    });
    &FILES
}

fn is_extracted_test_file(rel: &str) -> bool {
    let path = Path::new(rel);
    let name = path.file_name().and_then(OsStr::to_str).unwrap_or("");
    path.components()
        .any(|c| c.as_os_str() == OsStr::new("tests"))
        || name == "tests.rs"
        || name.ends_with("_tests.rs")
}

fn allowed_families(text: &str) -> Vec<(usize, &str)> {
    let mut sites = Vec::new();
    let mut start = None;
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        let rest = if let Some(rest) = trimmed
            .strip_prefix("#[allow(")
            .or_else(|| trimmed.strip_prefix("#![allow("))
        {
            start = Some(idx + 1);
            rest
        } else if start.is_some() {
            trimmed
        } else {
            continue;
        };
        let args = rest.split_once("//").map_or(rest, |(code, _)| code);
        for arg in args.split(',').map(str::trim) {
            if arg.starts_with("reason") && arg.contains('=') {
                start = None;
                break;
            }
            let family = arg
                .split(')')
                .next()
                .expect("split yields at least one part")
                .trim();
            if !family.is_empty() {
                sites.push((start.expect("within allow attribute"), family));
            }
            if arg.contains(')') {
                start = None;
                break;
            }
        }
    }
    sites
}

#[test]
fn every_suppression_family_is_budgeted() {
    let mut found = BTreeMap::<&str, Vec<String>>::new();
    for source in sources() {
        for (line, family) in allowed_families(source.text()) {
            found
                .entry(family)
                .or_default()
                .push(format!("{}:{line}", source.rel));
        }
    }
    for &(lint, cap, why) in BUDGET {
        let sites = found.remove(lint).unwrap_or_default();
        assert!(
            sites.len() <= cap,
            "{lint} exceeds cap {cap} ({why}): {}",
            sites.join(", ")
        );
        assert_eq!(
            sites.len(),
            cap,
            "lower BUDGET cap for {lint} to {}",
            sites.len()
        );
    }
    assert!(found.is_empty(), "unbudgeted #[allow] sites: {found:#?}");
}

#[test]
fn crate_src_directories_are_strictly_flat() {
    for entry in fs::read_dir(support::repo_root().join("crates")).expect("read crates") {
        let src = entry.expect("crate").path().join("src");
        if src.is_dir() {
            for child in fs::read_dir(&src).expect("read src") {
                let path = child.expect("child").path();
                assert!(
                    !path.is_dir() && path.file_name() != Some(OsStr::new("mod.rs")),
                    "flat src/ forbids subdirectories and mod.rs: {}",
                    support::rel_of(&path)
                );
            }
        }
    }
}

#[test]
fn no_extracted_test_file_outgrows_its_budget() {
    for source in sources().iter().filter(|s| s.is_test) {
        let lines = source.text().lines().count();
        assert!(
            lines <= MAX_TEST_FILE_LINES,
            "{}: {lines} lines",
            source.rel
        );
    }
}

#[test]
fn no_rust_file_exceeds_20kb_budget() {
    for source in sources() {
        let size = source.text().len();
        assert!(size < MAX_SINGLE_READ_BYTES, "{} ({size} B)", source.rel);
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
    for source in sources().iter().filter(|s| !s.is_test) {
        let rel = &source.rel;
        let name = source
            .path
            .file_name()
            .and_then(OsStr::to_str)
            .unwrap_or("");
        if !matches!(name, "lib.rs" | "main.rs" | "mod.rs") {
            continue;
        }
        for (idx, line) in source.text().lines().enumerate() {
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
    for source in sources().iter().filter(|s| !s.is_test) {
        let rel = &source.rel;
        for (idx, line) in source.text().lines().enumerate() {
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
    for source in sources() {
        let rel = &source.rel;
        let mut in_use = false;
        let mut in_untyped_let = false;
        for (idx, line) in source.text().lines().enumerate() {
            let t = line.trim();
            if t.starts_with("//") {
                continue;
            }
            if t.starts_with("use ")
                || t.starts_with("pub use ")
                || t.starts_with("pub(crate) use ")
            {
                if let Some((_, inside)) = t.split_once('{') {
                    assert!(
                        !inside.split('}').next().unwrap_or(inside).contains("::"),
                        "nested import at {rel}:{}: `{t}`",
                        idx + 1
                    );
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
            if !source.is_test {
                assert!(
                    !t.contains("catch_unwind") && !has_uppercase_hex_literal(t),
                    "{rel}:{}: `{t}`",
                    idx + 1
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

fn module_map(agents: &str) -> BTreeSet<String> {
    let mut mapped = BTreeSet::new();
    let mut prefix = String::new();
    let section = agents
        .lines()
        .skip_while(|line| !line.starts_with("## 2. "))
        .skip(1)
        .take_while(|line| !line.starts_with("## "));
    for line in section {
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
    mapped
}

#[test]
fn agents_md_module_map_matches_workspace_sources() {
    let mapped = module_map(&support::read_rel("AGENTS.md"));
    let actual: BTreeSet<String> = sources()
        .iter()
        .filter(|s| !s.is_test)
        .map(|s| s.rel.clone())
        .collect();
    let missing: Vec<_> = actual.difference(&mapped).collect();
    let stale: Vec<_> = mapped.difference(&actual).collect();
    assert!(
        missing.is_empty() && stale.is_empty(),
        "AGENTS.md Section 2: add {missing:?}; remove {stale:?}"
    );
}

#[test]
fn only_section_two_counts_toward_the_module_map() {
    let agents = "\
        ## 1. Routing\nSee `crates/a/src/example.rs`\n\
        ## 2. Workspace\n- `crates/a/src/`:\n  - `{lib,engine}.rs`, `tests.rs`\n\
        ## 3. Rules\nSee `crates/a/src/stale.rs`";
    assert_eq!(
        module_map(agents),
        BTreeSet::from([
            "crates/a/src/lib.rs".to_owned(),
            "crates/a/src/engine.rs".to_owned()
        ])
    );
}

#[test]
fn the_scan_reads_the_attribute_spellings_it_claims_to() {
    assert_eq!(allowed_families("#[allow(dead_code)]"), [(1, "dead_code")]);
    assert_eq!(
        allowed_families("#[allow(clippy::too_many_lines, dead_code)]"),
        [(1, "clippy::too_many_lines"), (1, "dead_code")]
    );
    assert_eq!(
        allowed_families("#![allow(unused_imports)]"),
        [(1, "unused_imports")]
    );
    assert_eq!(
        allowed_families(
            "\n#[allow(\n dead_code, // note\n clippy::ptr_arg,\n reason = \"why, here\"\n)]\nfn f() {}"
        ),
        [(2, "dead_code"), (2, "clippy::ptr_arg")]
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
