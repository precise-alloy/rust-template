# rust-template

Production-ready Rust workspace template engineered for both human maintainers
and AI coding agents, enforcing the
[Google Rust Style Guide](https://github.com/google/styleguide/blob/gh-pages/rustguide.md)
and automated structural hygiene gates out of the box.

## Key Capabilities

- **Strictly flat, small-crate workspace:** Splits reusable library logic
  (`crates/rust-template`) from the binary entrypoint (`crates/rust-template-cli`).
  Every crate keeps its `.rs` sources in a flat `src/` directory (`< 20 KB` per
  file for single-call agent reads) with externalized `tests.rs` unit tests.
- **Google Rust Style Guide enforcement:** Combines workspace `rustc`/`clippy`
  lints ([Cargo.toml](Cargo.toml), [clippy.toml](clippy.toml)), formatting rules
  ([rustfmt.toml](rustfmt.toml)), and pure-Rust structural and workflow test
  suites ([crates/rust-template/tests/hygiene.rs](crates/rust-template/tests/hygiene.rs)
  and [crates/rust-template/tests/workflow.rs](crates/rust-template/tests/workflow.rs)).
- **First-class AI agent customization:** Ships canonical routing in
  [AGENTS.md](AGENTS.md), persistent architectural memory in
  [.ai/memory/README.md](.ai/memory/README.md), scoped file instructions in
  `.github/instructions/`, workflow skills in `.github/skills/`, specialist
  agents in `.github/agents/`, slash prompts in `.github/prompts/`, and
  deterministic lifecycle hooks in [.github/hooks/guardrails.json](.github/hooks/guardrails.json).
- **Zero-dependency Rust starter:** Builds and tests using only `std`,
  with cross-platform verification, package consumer
  validation, stripped production artifact packaging, and bootstrap scripts in
  `scripts/` (`.sh` and `.ps1`).

## Quick Start

Use Rust 1.90 or newer with rustfmt and Clippy. The verification scripts need
Python 3.9+ (standard library only) and Bash or PowerShell 7. Install `rumdl`
and `cargo-deny` for the same Markdown and dependency checks as CI.

### 1. Bootstrap a New Project

Start from a **fresh template copy**. The initializer renames both crates,
the binary, repository metadata and documentation once. It is not a migration
tool. Choose a lowercase kebab-case name and review the preview before applying.

```bash
# Preview changes without modifying files
bash ./scripts/init-project.sh my-project --org my-org --dry-run

# Apply the rename, then verify the result
bash ./scripts/init-project.sh my-project --org my-org
bash ./scripts/check.sh
```

On Windows PowerShell:

```powershell
pwsh -NoProfile -File ./scripts/init-project.ps1 -Name my-project -Org my-org -DryRun
pwsh -NoProfile -File ./scripts/init-project.ps1 -Name my-project -Org my-org
pwsh -NoProfile -File ./scripts/check.ps1
```

### 2. Library Usage

```rust
use rust_template::{Config, Engine, Limit, OutputMode};

fn main() -> rust_template::Result<()> {
    let limit = Limit::try_new(10)?;
    let config = Config::new()
        .output_mode(OutputMode::Detailed)
        .max_items(limit)
        .prefix("item");

    let engine = Engine::new(config);
    let report = engine.process(["alpha", "beta"])?;
    assert_eq!(report.len(), 2);
    println!("{report}");
    Ok(())
}
```

### 3. CLI Usage

```bash
cargo run -p rust-template-cli -- --mode detailed --limit 5 --prefix item alpha beta
```

## Adopting in an Existing Project

Do **not** run the initializer or copy the starter over an existing checkout.
Adopt one independently verifiable change at a time:

1. Record today's build, tests and release commands. Keep existing package and
   binary names, MSRV, feature combinations and lockfile. For a desktop app,
   run Cargo from its Rust directory and keep frontend checks separate.
1. Merge lint settings and formatting rules incrementally. Put the commands
   that work for the project in its own check script and point CI and agents
   there. Test supported feature combinations rather than assuming all features
   can be enabled together.
1. Map existing entrypoints and domain boundaries in `AGENTS.md`. Extract
   reusable code into flat crates as you touch it. Scope the structural tests
   to migrated crates first; the starter assumes a root workspace, `crates/`
   and a publishable library. Review the Markdown size and heading checks
   for root files, `.ai/`, `.github/`, `crates/` and `docs/` before adopting
   them for changelogs or generated docs. Don't move an entire module tree
   to satisfy a test.
1. Keep existing release automation until you have a real consumer example
   and a representative CLI smoke command. Private apps don't need a crates.io
   publish workflow. Review hooks and their runtime before enabling them.

## Verification and Consolidation Gate

Choose the smallest useful check while iterating. Both shell entrypoints run
[the same checks](scripts/check.py). The agent Stop hook runs the quick set
only when the working tree is dirty.

```bash
cargo test -p rust-template --lib --locked       # library behavior
cargo test --test hygiene --test workflow --locked  # structure and docs
bash ./scripts/check.sh --quick  # fmt, workspace tests, Clippy and rumdl
# or: pwsh -NoProfile -File ./scripts/check.ps1 -Quick
```

Run the full gate before every commit. It also builds all targets, checks
rustdoc, runs script fixtures, verifies a packaged consumer and runs `cargo-deny`
when installed:

```bash
bash ./scripts/check.sh
# or on PowerShell:
pwsh -NoProfile -File ./scripts/check.ps1
```

Run the read-only codebase health survey at any time:

```bash
bash ./.github/skills/codebase-consolidation/survey.sh
```

## License

Dual-licensed under `MIT OR Apache-2.0` ([LICENSE-MIT](LICENSE-MIT) and
[LICENSE-APACHE](LICENSE-APACHE)).
