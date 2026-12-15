---
name: "init-project"
description: "Bootstrap and rename this template repository for a new Rust project"
argument-hint: "<project-name> [--org <github-org>]"
agent: "agent"
tools: [read, edit, search, execute]
---

# Bootstrap New Project from Template

Follow the [project-bootstrap](../skills/project-bootstrap/SKILL.md) skill to
rename and initialize this workspace for the requested project:

1. Use a fresh template copy, never an existing project. Choose a portable,
   lowercase kebab-case name that isn't a Rust keyword.
1. Run `bash ./scripts/init-project.sh <project-name> --org <github-org> --dry-run`
   (or `scripts/init-project.ps1 -DryRun`) to preview all file and directory
   renames.
1. Execute the rename script without `--dry-run`.
1. Tailor [README.md](../../README.md), [AGENTS.md](../../AGENTS.md), and
   [.ai/memory/architecture-decisions.md](../../.ai/memory/architecture-decisions.md)
   to the new project's domain if additional context was provided.
1. Run `bash ./scripts/check.sh` to verify formatting, builds, tests, `hygiene`,
   packaging, and `rumdl`.
