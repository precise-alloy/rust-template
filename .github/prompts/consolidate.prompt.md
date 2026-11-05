---
name: "consolidate"
description: "Run the 7-lens codebase consolidation and Google Rust Style Guide hygiene sweep"
argument-hint: "[optional: section or crate]"
agent: "agent"
tools: [read, edit, search, execute]
---

# Codebase Consolidation Sweep

Follow the [codebase-consolidation](../skills/codebase-consolidation/SKILL.md)
skill to audit and tighten the workspace:

1. Run `bash .github/skills/codebase-consolidation/survey.sh` and
   `bash .github/skills/codebase-consolidation/survey_test.sh`.
1. Run `cargo test --test hygiene --test workflow --locked`.
1. Evaluate all 7 consolidation lenses (Comprehension, Reuse, Deletion,
   Simplicity, Navigation, Guardrail Health, Documentation).
1. Fix any style, budget, duplication, or navigation drift and run
   `bash ./scripts/check.sh`.
