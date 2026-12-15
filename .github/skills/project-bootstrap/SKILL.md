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
   - Use only on a fresh template copy. For existing applications, follow
     [incremental adoption](../../../README.md#adopting-in-an-existing-project).
   - Choose a lowercase kebab-case name (e.g., `my-engine`) of at most 60
     characters. [init-project.py](../../../scripts/init-project.py) validates
     both entrypoints, rejects occupied destinations and previews each edit.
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
   - Template references in manifests, starter sources, agent guidance,
     workflows, packaging scripts and root documentation.
   - Generates `Cargo.lock` offline and runs rustfmt in a temporary workspace
     before applying the rename. Run `python3 scripts/test-bootstrap.py` in the template to
     exercise both shells, rejected inputs and the renamed verification gate.

1. **Verify the bootstrapped workspace:**

   ```bash
   bash ./scripts/check.sh
   ```

1. **Record initial domain architecture:**
   - Update [README.md](../../../README.md), [AGENTS.md](../../../AGENTS.md), and [.ai/memory/architecture-decisions.md](../../../.ai/memory/architecture-decisions.md) with the new project's domain invariants, then run `rumdl check . .github .ai`.
