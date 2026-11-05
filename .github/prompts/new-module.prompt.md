---
name: "new-module"
description: "Scaffold a new Google-style flat leaf module or workspace crate with externalized unit tests"
argument-hint: "<crate-or-module-name> <primary-type-name>"
agent: "agent"
tools: [read, edit, search, execute]
---

# Scaffold Module or Workspace Crate

Follow the
[module-and-crate-scaffolding](../skills/module-and-crate-scaffolding/SKILL.md)
skill and [.github/instructions/rust-google-style.instructions.md](../instructions/rust-google-style.instructions.md):

1. Decide whether the new abstraction belongs as a flat leaf module
   (`crates/<crate>/src/<module>.rs`) or a new workspace crate
   (`crates/<new-crate>/`) under the `#small-crates` and `#structure` rules.
1. Implement the primary type with `///` doc comments, `#[must_use]`,
   `#[non_exhaustive]` (where applicable), and flexible borrowed inputs.
1. Re-export the public API from the non-leaf `lib.rs` and add unit tests to
   `src/tests.rs` (or `src/<module>_tests.rs`).
1. Register the new production `.rs` file in [AGENTS.md](../../AGENTS.md)
   Section 2.
1. Run `cargo test --test hygiene --test workflow --locked` and `bash ./scripts/check.sh`.
