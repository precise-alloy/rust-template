---
name: "Markdown and Documentation Standards"
description: "Use when creating or editing Markdown (.md) files in root, .github/, or .ai/. Enforces rumdl rules, 20 KB single-read file limits, frontmatter conventions, and cross-link accuracy."
applyTo: "**/*.md"
---

# Markdown and Documentation Standards

All Markdown files in the workspace, `.github/`, and `.ai/` are linted by
`rumdl` ([.rumdl.toml](../../.rumdl.toml)) and checked by
[crates/rust-template/tests/workflow.rs](../../crates/rust-template/tests/workflow.rs).

## 1. Formatting Rules (`.rumdl.toml`)

1. **First line H1 (`MD041`, `MD025`):** Every Markdown file must begin with a
   single `# Heading` (or YAML frontmatter followed by a blank line and a single
   `# Heading`).
1. **Ordered lists use `1.` (`MD029`):** Always use `1.` for every ordered list
   item—never `2.`, `3.`, etc.
1. **Unordered lists use `-` (`MD004`, `MD007`):** Use `-` with 2-space
   indentation for nested items.
1. **Aligned tables (`MD055`, `MD058`, `MD060`):** Use leading and trailing
   pipes (`| col |`), surround tables with blank lines, and align column pipes.
1. **Fenced code blocks (`MD046`, `MD048`):** Always use triple backticks
   (`` ``` ``) with an explicit language tag (`rust`, `bash`, `powershell`,
   `toml`, `yaml`, `json`).
1. **Blank lines (`MD012`, `MD022`):** Surround headings with a single blank
   line and never leave more than one consecutive blank line.

## 2. Size Budget & Maintenance

- **Keep every `.md` file under 20 KB (`20,480` bytes):** This guarantees that
  AI agents can read any documentation, skill, or memory file in a single `view`
  call without truncation.
- **Verify after every edit:** Run `rumdl check . .github .ai` (or
  `rumdl fmt . .github .ai`) before finishing any documentation change.
