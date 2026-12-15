# Agent Instructions (`rust-template`)

`rust-template` is a multi-crate Rust workspace template engineered for both
human maintainers and AI coding agents, enforcing the
[Google Rust Style Guide](https://github.com/google/styleguide/blob/gh-pages/rustguide.md)
and automated structural hygiene gates from day one.

## 1. On-Demand Context Routing & Maintenance Mandate

- **Load only what matches your task:** Consult the memory and instruction
  tables below (or [.ai/memory/README.md](.ai/memory/README.md)) and load
  **only** the matching workflow skill from `.github/skills/<skill-name>/SKILL.md`
  plus the relevant `.ai/memory/*.md` file before modifying code, scripts, or
  workflows.
- **Keep memory, maps & skills current in the same commit:** Whenever a change
  adds/renames/splits a module or crate, updates CLI flags, alters public APIs,
  or changes build/CI rules, update Section 2 below, `.ai/memory/*.md`, and
  `.github/skills/*/SKILL.md` in the same commit.
- **Lint Markdown:** Run `rumdl check . .github .ai` after editing any `.md`
  file ([.rumdl.toml](.rumdl.toml) enforces `1.` ordered lists, aligned tables,
  and H1 first lines).

| Memory File                                                                  | When to Read                                                                                                  |
| ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| [.ai/memory/architecture-decisions.md](.ai/memory/architecture-decisions.md) | Workspace crate split, flat module layout, error/config/engine API design, build profiles, and hygiene gates. |
| [.ai/memory/gotchas.md](.ai/memory/gotchas.md)                               | Non-obvious pitfalls in Clippy/rustc lints, builder vs getter naming, packaging exclusions, and `rumdl`.      |
| [.ai/memory/performance-notes.md](.ai/memory/performance-notes.md)           | Ownership/borrowing rules (`#avoid-rc-arc`, `#prefer-borrows`, `#flexible-references`), iterators & benches.  |

| Scoped Instruction File                                                                                              | Auto-Attached `applyTo` Glob    |
| -------------------------------------------------------------------------------------------------------------------- | ------------------------------- |
| [.github/instructions/rust-google-style.instructions.md](.github/instructions/rust-google-style.instructions.md)     | `**/*.rs`                       |
| [.github/instructions/testing-and-hygiene.instructions.md](.github/instructions/testing-and-hygiene.instructions.md) | `**/tests.rs, **/tests/**/*.rs` |
| [.github/instructions/markdown-and-docs.instructions.md](.github/instructions/markdown-and-docs.instructions.md)     | `**/*.md`                       |

## 2. Workspace & Module Map (All Production `.rs` Files `< 20 KB`)

Every crate uses a **strictly flat `src/` layout** (`#small-crates`,
`#structure` — zero subdirectories inside `src/`). Every production `.rs` file
is sized under 20 KB so `view` reads the full file in a single call without
`view_range` pagination. Unit tests live in externalized `tests.rs` or
`*_tests.rs` files (excluded from published crates via `!/src/tests.rs` and
`!/src/**/*_tests.rs`).

- `crates/rust-template/src/`:
  - `lib.rs`, `error.rs`, `config.rs`, `engine.rs` — Non-leaf root module
    re-exports, `Copy` + `#[non_exhaustive]` `Error`/`Result`, validated `Limit`
    newtype + `OutputMode` + `Config` builder/accessors, and `Engine`/`Report`
    processing pipeline with streaming `Display` output.
- `crates/rust-template-cli/src/{main,cli}.rs` — Non-leaf binary entrypoint and
  standalone CLI argument parser/runner.
- `crates/rust-template/tests/{hygiene,workflow}.rs` — Pure-Rust structural,
  Google Rust Style Guide, AI-customization, Markdown link, and CI workflow
  verification gates. `tests/support/mod.rs` shares workspace file discovery.
- `scripts/` — Cross-platform verification (`check.py`), package consumer
  verification (`verify-package.py`), stripped production packaging
  (`package.{sh,ps1}`), one-time project initializer (`init-project.py` via
  Bash/PowerShell, exercised by `test-bootstrap.py`), and
  deterministic agent lifecycle hooks (`hooks/{pre-tool-use,stop-gate}.{sh,ps1}`).
  PowerShell entrypoints share `run-python.ps1` for interpreter selection.

## 3. Core Invariants

1. **Strictly flat `src/` layout & small crates (`#small-crates`, `#structure`):**
   Never create subdirectories under `crates/*/src/`. If a crate outgrows a
   single flat `src/` directory, split the abstraction into a new workspace
   crate under `crates/`.
1. **Non-leaf root modules & externalized unit tests (`#non-leaf-modules`):**
   `lib.rs` and `main.rs` contain only crate docs/attributes, `mod`
   declarations, `pub use` re-exports, and the one-line `fn main()` delegation.
   Production `.rs` files never contain inline `mod tests { ... }` blocks.
1. **No unsafe code & strict lints:** `unsafe_code = "forbid"`,
   `dead_code = "deny"`, `unused_imports = "deny"`, `missing_docs = "warn"`, and
   `clippy::all = "warn"` (`-D warnings` in all gates).
1. **Size, complexity & suppression budgets:** [clippy.toml](clippy.toml) caps
   functions at `<= 200` lines and signatures at `<= 7` parameters;
   [crates/rust-template/tests/hygiene.rs](crates/rust-template/tests/hygiene.rs)
   and [crates/rust-template/tests/workflow.rs](crates/rust-template/tests/workflow.rs)
   ratchet `#[allow(...)]` suppressions (`BUDGET`), cap `.rs` and `.md` files
   below 20 KB, cap test `.rs` files at `<= 2,000` lines, and verify Section 2's
   module map and relative Markdown links.
1. **Google's Rust Style Guide:** Follow
   `https://github.com/google/styleguide/blob/gh-pages/rustguide.md`:
   - Name leaf modules after their primary user-defined item (`#userdefined-item`).
   - Use module-granularity imports without nested `::` inside `use { ... }`;
     import types unqualified, qualify cross-module free functions (`module::fn`),
     and scope single-use trait imports locally.
   - Use `try_new` for fallible constructors, `#[must_use]`, `#[non_exhaustive]`
     on public enums/structs, `enum` instead of `bool` in APIs, `Default` on
     option structs, and `len()` + `is_empty()` together.
   - Prefer `.expect("...")` / `.expect_err("...")` over `.unwrap()`, explicit
     `let x: Type = ...collect()` over `.collect::<...>()` turbofishes, lowercase
     hex literals, and descriptive context strings on `assert!`.
   - Never call `std::panic::catch_unwind` in production code (`#catch-unwind`).
1. **Permissive provenance & supply-chain security:** Dual-licensed under
   `MIT OR Apache-2.0`, enforced via [deny.toml](deny.toml), `cargo-audit`, and
   40-char SHA-pinned GitHub Actions with `persist-credentials: false`.

## 4. Workflow Skills, Custom Agents, Prompts & Verification Gate

| Skill                                                                                       | When to Load                                                                                        |
| ------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| [project-bootstrap](.github/skills/project-bootstrap/SKILL.md)                              | Initializing a new repository from `rust-template` via `scripts/init-project.{sh,ps1}`.             |
| [module-and-crate-scaffolding](.github/skills/module-and-crate-scaffolding/SKILL.md)        | Adding a flat leaf module (`src/<item>.rs` + `tests.rs`) or splitting a crate in the workspace.     |
| [codebase-consolidation](.github/skills/codebase-consolidation/SKILL.md)                    | Running `survey.sh`, auditing Google Rust style / budgets, or editing `tests/hygiene.rs`.           |
| [release-and-packaging](.github/skills/release-and-packaging/SKILL.md)                      | Running `verify-package.{sh,ps1}`, `package.{sh,ps1}`, `cargo deny`, or tag-based publishing.       |

| Custom Agent / Prompt / Hook                                                      | Purpose                                                                                      |
| --------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| [google-rust-reviewer](.github/agents/google-rust-reviewer.agent.md)              | Specialist reviewer auditing diffs and modules against Google Rust Style Guide & `hygiene`.  |
| [rust-architect](.github/agents/rust-architect.agent.md)                          | Specialist architect for small-crate boundaries, borrowed APIs, and `.ai/memory/` updates.   |
| [init-project](.github/prompts/init-project.prompt.md) (`/init-project`)          | Slash prompt to rename and customize the template for a new project.                         |
| [new-module](.github/prompts/new-module.prompt.md) (`/new-module`)                | Slash prompt to scaffold a Google-style leaf module or workspace crate.                      |
| [consolidate](.github/prompts/consolidate.prompt.md) (`/consolidate`)             | Slash prompt to execute the 7-lens codebase consolidation sweep.                             |
| [guardrails.json](.github/hooks/guardrails.json)                                  | Deterministic `PreToolUse` and `Stop` lifecycle guardrails.                                  |

While iterating, use `bash ./scripts/check.sh --quick` or
`pwsh -NoProfile -File ./scripts/check.ps1 -Quick` (also used by Stop on dirty
trees). Run `bash ./scripts/check.sh` (or `pwsh -NoProfile -File ./scripts/check.ps1`)
before every commit to verify formatting, workspace builds, unit/doc/hygiene
tests, `clippy -D warnings`, rustdoc warnings, survey fixtures, package consumer
parity, and installed `cargo-deny` and `rumdl` tools.
