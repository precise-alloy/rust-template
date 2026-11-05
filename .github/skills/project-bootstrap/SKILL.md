---
name: project-bootstrap
description: "Initialize and rename a new Rust workspace derived from rust-template. Use when: starting a new project from this template, renaming rust-template / rust-template-cli, updating repository org/URLs, or running scripts/init-project.{sh,ps1}."
---

# Project Bootstrap Workflow

## Key Files

- [scripts/init-project.sh](../../../scripts/init-project.sh) & [scripts/init-project.ps1](../../../scripts/init-project.ps1) — Cross-platform bootstrap scripts that rename crates, module imports, CLI binary names, and repository URLs.
- [Cargo.toml](../../../Cargo.toml) — Workspace metadata, members, and lints.
- [AGENTS.md](../../../AGENTS.md) & [.ai/memory/README.md](../../../.ai/memory/README.md) — Agent navigation map and persistent memory index.

## Procedure

1. **Validate inputs and preview the rename with `--dry-run`:**
   - The new project name must be kebab-case (`^[a-z][a-z0-9-]*$`, e.g., `my-engine`).
   - Run the dry run first:

     ```bash
     bash ./scripts/init-project.sh <project-name> --org <github-org> --dry-run
     ```

     Or on Windows PowerShell:

     ```powershell
     pwsh -NoProfile -File ./scripts/init-project.ps1 -Name <project-name> -Org <github-org> -DryRun
     ```

1. **Apply the bootstrap rename:**

   ```bash
   bash ./scripts/init-project.sh <project-name> --org <github-org>
   ```

   This renames:
   - `crates/rust-template` -> `crates/<project-name>` (library symbol `rust_template` -> `<project_name>`)
   - `crates/rust-template-cli` -> `crates/<project-name>-cli` (binary `rust-template` -> `<project-name>`)
   - All references in `Cargo.toml`, `crates/**`, `AGENTS.md`, `.ai/memory/**`, `.github/**`, `scripts/**`, and `README.md`.
   - Regenerates `Cargo.lock` offline.

1. **Verify the bootstrapped workspace:**

   ```bash
   bash ./scripts/check.sh
   ```

1. **Record initial domain architecture:**
   - Update [README.md](../../../README.md), [AGENTS.md](../../../AGENTS.md), and [.ai/memory/architecture-decisions.md](../../../.ai/memory/architecture-decisions.md) with the new project's domain invariants, then run `rumdl check . .github .ai`.
