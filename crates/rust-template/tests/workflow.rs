//! Repository workflow, AI customization, Markdown link, and CI security gates.
//!
//! Complements `tests/hygiene.rs` by validating non-Rust repository invariants in pure Rust
//! without requiring Node.js:
//!
//! 1. **Markdown budgets & links:** Every `.md` file stays `< 20 KB` (`20,480` bytes), begins
//!    with a top-level `# ` heading, and has valid relative file/directory links.
//! 2. **AI customization & hooks:** Verifies `.ai/memory/*`, `.github/skills/*/SKILL.md`,
//!    `.github/instructions/*.instructions.md`, `.github/agents/*.agent.md`,
//!    `.github/prompts/*.prompt.md`, and `.github/hooks/guardrails.json`.
//! 3. **Workspace configuration & MSRV parity:** Verifies `Cargo.toml`, `clippy.toml`,
//!    `rustfmt.toml`, `.editorconfig`, and `.github/workflows/verify.yml` toolchain matrix.
//! 4. **CI & release hardening:** Verifies license parity and test exclusions across all
//!    publishable crates, 40-char SHA action pinning, `persist-credentials: false`, and
//!    `publish.yml` step ordering.

mod support;

use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use support::MAX_SINGLE_READ_BYTES;

fn parse_frontmatter(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix("---\n")?.split_once("\n---\n")
}

fn markdown_link_targets(line: &str) -> Vec<&str> {
    let mut targets: Vec<&str> = Vec::new();
    let mut rest = line;
    while let Some(open) = rest.find("](") {
        let after = &rest[open + 2..];
        let Some(close) = after.find(')') else {
            break;
        };
        let target = &after[..close];
        if !target.contains(' ') && !target.contains('`') {
            targets.push(target);
        }
        rest = &after[close + 1..];
    }
    targets
}

#[test]
fn markdown_files_stay_under_20kb_and_have_valid_headings_and_links() {
    let root = support::repo_root();
    let mut md_files = Vec::new();
    for entry in fs::read_dir(root).expect("read workspace root") {
        let path = entry.expect("root entry").path();
        if path.extension() == Some(OsStr::new("md")) && path.is_file() {
            md_files.push(path);
        }
    }
    for dir in [".ai", ".github", "crates", "docs"] {
        if root.join(dir).is_dir() {
            md_files.extend(support::files_with_ext(dir, "md"));
        }
    }
    let hygiene_src = include_str!("hygiene.rs");
    let workflow_src = include_str!("workflow.rs");

    let mut broken_links: Vec<String> = Vec::new();
    for path in md_files {
        let rel = support::rel_of(&path);
        let text = support::read_path(&path);
        assert!(
            text.len() < MAX_SINGLE_READ_BYTES,
            "{rel} ({} bytes) exceeds the 20 KB single-read limit",
            text.len()
        );
        let body = parse_frontmatter(&text)
            .map_or(text.as_str(), |(_, b)| b)
            .trim_start();
        assert!(
            body.starts_with("# "),
            "{rel} must begin with a top-level `# ` heading"
        );

        let parent = path.parent().expect("markdown parent directory");
        let mut in_fence = false;
        for (idx, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("```") {
                in_fence = !in_fence;
                continue;
            }
            if !in_fence {
                for target in markdown_link_targets(line) {
                    let clean = target.split('#').next().unwrap_or(target).trim();
                    if !clean.is_empty()
                        && !clean.starts_with("http://")
                        && !clean.starts_with("https://")
                        && !clean.starts_with("mailto:")
                        && !parent.join(clean).exists()
                    {
                        broken_links.push(format!("{rel}:{}: `{target}`", idx + 1));
                    }
                }
            }
        }

        let mut rest = text.as_str();
        while let Some(open) = rest.find('`') {
            let after = &rest[open + 1..];
            let Some(close) = after.find('`') else {
                break;
            };
            let code = &after[..close];
            rest = &after[close + 1..];
            if let Some(fn_name) = code.strip_prefix("hygiene::") {
                assert!(
                    hygiene_src.contains(&format!("fn {fn_name}(")),
                    "{rel} cites non-existent test `hygiene::{fn_name}`"
                );
            } else if let Some(fn_name) = code.strip_prefix("workflow::") {
                assert!(
                    workflow_src.contains(&format!("fn {fn_name}(")),
                    "{rel} cites non-existent test `workflow::{fn_name}`"
                );
            }
        }
    }
    assert!(
        broken_links.is_empty(),
        "broken relative Markdown links found:\n  {}",
        broken_links.join("\n  ")
    );
}

#[test]
fn ai_customizations_and_hooks_are_valid() {
    let root = support::repo_root();
    let agents_md = support::read_rel("AGENTS.md");
    let mem_index = support::read_rel(".ai/memory/README.md");

    let mem_files = support::files_with_ext(".ai/memory", "md");
    assert!(
        mem_files.len() >= 4,
        "expected README.md plus topic files in .ai/memory/"
    );
    for path in mem_files {
        let name = path.file_name().and_then(OsStr::to_str).expect("filename");
        if name != "README.md" {
            assert!(
                agents_md.contains(name) && mem_index.contains(name),
                "{name} must be indexed in both AGENTS.md and .ai/memory/README.md"
            );
        }
    }

    let skills: Vec<_> = fs::read_dir(root.join(".github/skills"))
        .expect("read skills")
        .map(|entry| entry.expect("skill directory").path())
        .filter(|path| path.is_dir())
        .map(|dir| dir.join("SKILL.md"))
        .collect();
    assert!(!skills.is_empty(), ".github/skills must not be empty");
    for file in skills {
        let rel = support::rel_of(&file);
        let folder = file
            .parent()
            .and_then(Path::file_name)
            .and_then(OsStr::to_str)
            .expect("skill directory name");
        assert!(agents_md.contains(&rel), "AGENTS.md must reference {rel}");
        let content = support::read_path(&file);
        let (yaml, _) = parse_frontmatter(&content).expect("SKILL.md must have YAML frontmatter");
        assert!(
            yaml.contains(&format!("name: {folder}")),
            "{rel} frontmatter `name:` must match folder `{folder}`"
        );
        assert!(
            yaml.contains("description: \"") && yaml.len() > 40,
            "{rel} must define a descriptive frontmatter description"
        );
    }

    for (dir_name, suffix) in [
        (".github/instructions", ".instructions.md"),
        (".github/agents", ".agent.md"),
        (".github/prompts", ".prompt.md"),
    ] {
        let files = support::files_with_ext(dir_name, "md");
        assert!(!files.is_empty(), "{dir_name} must not be empty");
        for file in files {
            let rel = support::rel_of(&file);
            assert!(rel.ends_with(suffix), "{rel} must end with `{suffix}`");
            assert!(agents_md.contains(&rel), "AGENTS.md must reference {rel}");
            let content = support::read_path(&file);
            let (yaml, _) =
                parse_frontmatter(&content).unwrap_or_else(|| panic!("{rel} missing frontmatter"));
            assert!(
                yaml.contains("description:") && yaml.contains("name:"),
                "{rel} must include `name:` and `description:` in YAML frontmatter"
            );
        }
    }

    let hooks = support::read_rel(".github/hooks/guardrails.json");
    assert!(
        hooks.contains("\"PreToolUse\"") && hooks.contains("\"Stop\""),
        "guardrails.json must configure PreToolUse and Stop hooks"
    );
    assert!(
        !hooks.contains("\"SubagentStop\""),
        "guardrails.json must not configure SubagentStop"
    );
    for ext in ["sh", "ps1"] {
        for stem in ["pre-tool-use", "stop-gate"] {
            let script = format!("scripts/hooks/{stem}.{ext}");
            assert!(
                hooks.contains(&script) && root.join(&script).is_file(),
                "hook script {script} must exist and be referenced in guardrails.json"
            );
        }
    }
}

#[test]
fn workspace_configs_and_msrv_are_consistent() {
    let cargo_toml = support::read_rel("Cargo.toml");
    for required in [
        "edition = \"2024\"",
        "resolver = \"3\"",
        "unsafe_code = \"forbid\"",
        "dead_code = \"deny\"",
        "unused_imports = \"deny\"",
        "missing_docs = \"warn\"",
        "unwrap_used = \"warn\"",
        "panic_in_result_fn = \"warn\"",
        "exhaustive_enums = \"warn\"",
        "must_use_candidate = \"warn\"",
        "wildcard_imports = \"warn\"",
        "[profile.production]",
    ] {
        assert!(
            cargo_toml.contains(required),
            "root Cargo.toml missing `{required}`"
        );
    }

    let clippy = support::read_rel("clippy.toml");
    assert!(
        clippy.contains("too-many-lines-threshold = 200")
            && clippy.contains("too-many-arguments-threshold = 7"),
        "clippy.toml must enforce <= 200 lines and <= 7 arguments"
    );

    let rustfmt = support::read_rel("rustfmt.toml");
    assert!(
        rustfmt.contains("edition = \"2024\"") && rustfmt.contains("max_width = 100"),
        "rustfmt.toml must enforce edition 2024 and max_width = 100"
    );
    assert!(
        support::repo_root().join(".editorconfig").is_file(),
        ".editorconfig must exist at repository root"
    );

    let verify = support::read_rel(".github/workflows/verify.yml");
    let msrv = env!("CARGO_PKG_RUST_VERSION");
    assert!(!msrv.is_empty(), "inherit workspace.package.rust-version");
    let toolchain = if msrv.matches('.').count() == 1 {
        format!("{msrv}.0")
    } else {
        msrv.to_owned()
    };
    assert!(
        verify.contains(&format!("toolchain: ['{toolchain}', stable]")),
        "verify.yml toolchain matrix must test MSRV {toolchain} and stable"
    );
    assert!(
        verify.contains("os: [windows-latest, ubuntu-latest, macos-latest]"),
        "verify.yml OS matrix must cover Windows, Ubuntu, and macOS"
    );
}

#[test]
fn ci_workflows_and_licenses_are_hardened() {
    let root = support::repo_root();
    let root_mit = support::read_rel("LICENSE-MIT");
    let root_apache = support::read_rel("LICENSE-APACHE");

    let mut published = 0;
    for entry in fs::read_dir(root.join("crates")).expect("read crates") {
        let dir = entry.expect("crate entry").path();
        let manifest_path = dir.join("Cargo.toml");
        if !manifest_path.is_file() {
            continue;
        }
        let manifest = support::read_path(&manifest_path);
        if manifest.contains("publish = false") {
            continue;
        }
        published += 1;
        let rel_dir = support::rel_of(&dir);
        assert!(
            manifest.contains("!/src/tests.rs") && manifest.contains("!/src/**/*_tests.rs"),
            "{rel_dir}/Cargo.toml must exclude externalized unit tests from package archive"
        );
        assert_eq!(
            support::read_path(&dir.join("LICENSE-MIT")),
            root_mit,
            "{rel_dir}/LICENSE-MIT must match root LICENSE-MIT"
        );
        assert_eq!(
            support::read_path(&dir.join("LICENSE-APACHE")),
            root_apache,
            "{rel_dir}/LICENSE-APACHE must match root LICENSE-APACHE"
        );
    }
    assert!(
        published >= 1,
        "workspace must contain at least one publishable library crate"
    );

    for wf in [
        ".github/workflows/verify.yml",
        ".github/workflows/publish.yml",
    ] {
        let text = support::read_rel(wf);
        assert!(
            text.contains("permissions:\n  contents: read"),
            "{wf} must enforce read-only contents permission"
        );
        assert!(
            !text.contains("pull_request_target") && text.contains("timeout-minutes:"),
            "{wf} must avoid pull_request_target and specify timeout-minutes"
        );
        assert!(
            text.contains("persist-credentials: false"),
            "{wf} must disable checkout credential persistence"
        );
        for line in text.lines() {
            let t = line.trim();
            if let Some(act) = t
                .strip_prefix("- uses: ")
                .or_else(|| t.strip_prefix("uses: "))
            {
                let (_, sha) = act.split_once('@').expect("pinned action");
                assert!(
                    sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()),
                    "{wf}: action `{act}` must be pinned to a 40-char commit SHA"
                );
            }
        }
    }

    let publish = support::read_rel(".github/workflows/publish.yml");
    let steps = [
        "Check tag matches crate version",
        "Test crate",
        "Verify packaged consumer",
        "Check publication sources are clean",
        "Publish dry run",
        "- name: Publish\n",
    ];
    let positions: Vec<usize> = steps.iter().map(|s| publish.find(s).expect(s)).collect();
    assert!(
        positions.windows(2).all(|w| w[0] < w[1]),
        "publish.yml steps must run in order: tag check -> test -> verify-package -> clean -> dry-run -> publish"
    );
    let tok_lines = publish
        .lines()
        .filter(|l| l.contains("CARGO_REGISTRY_TOKEN"))
        .count();
    assert_eq!(
        tok_lines, 1,
        "CARGO_REGISTRY_TOKEN must only be exposed on one line in the final Publish step"
    );
    assert!(publish[positions[5]..].contains("CARGO_REGISTRY_TOKEN"));
}

#[test]
fn the_markdown_link_scanner_extracts_relative_targets() {
    assert_eq!(
        markdown_link_targets("See [guide](AGENTS.md) and [sec](README.md#top)."),
        ["AGENTS.md", "README.md#top"]
    );
    let sample = "---\nname: demo\ndescription: \"test\"\n---\n\n# Heading\n";
    let (yaml, body) = parse_frontmatter(sample).expect("valid frontmatter");
    assert!(yaml.contains("name: demo") && body.trim_start().starts_with("# Heading"));
}
