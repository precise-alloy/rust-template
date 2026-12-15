---
name: codebase-consolidation
description: "Run periodic codebase health and Google Rust Style Guide sweeps across the workspace — checking file/function/test budgets, suppression ratchets, flat leaf-module structure, duplication, churn, and AGENTS.md/skill/memory navigation drift. Use when: auditing codebase hygiene, planning or executing a consolidation pass, or updating crates/rust-template/tests/hygiene.rs, crates/rust-template/tests/workflow.rs, clippy.toml, or .github/skills/codebase-consolidation/**."
---

# Codebase Consolidation and Google Rust Style Hygiene

## Key Files

- [crates/rust-template/tests/hygiene.rs](../../../crates/rust-template/tests/hygiene.rs) & [crates/rust-template/tests/workflow.rs](../../../crates/rust-template/tests/workflow.rs) — Structural, Google Rust Style Guide, AI-customization, Markdown link, and CI workflow test gates (suppression ratchet, strictly flat `src/` layout, non-leaf root modules, externalized `tests.rs`, 20 KB `.rs`/`.md` caps, 2,000-line test file cap, and [AGENTS.md](../../../AGENTS.md) module-map verification).
- [clippy.toml](../../../clippy.toml) & [Cargo.toml](../../../Cargo.toml) — Compile-time function length (`<= 200` lines), parameter count (`<= 7` arguments), visibility (`unreachable_pub`, `unused_qualifications`), documentation (`missing_docs`), and panic (`clippy::unwrap_used`, `clippy::panic_in_result_fn`) lints.
- [rustfmt.toml](../../../rustfmt.toml) — `edition = "2024"`, `max_width = 100`, `newline_style = "Unix"`, and shorthand rules.
- [.github/skills/codebase-consolidation/survey.sh](survey.sh), [survey_lib.py](survey_lib.py), [survey_test.py](survey_test.py), & [survey_test.sh](survey_test.sh) — Read-only health survey and fixture tests.

## 1. Running the Survey and Hygiene Gate

1. **Run the read-only survey:**

   ```bash
   bash .github/skills/codebase-consolidation/survey.sh
   bash .github/skills/codebase-consolidation/survey_test.sh
   ```

   - Sections: `gate`, `functions`, `files`, `complexity`, `duplication`, `navigation`, `churn`, `suppressions`, `debt`.
   - `gate` runs `bash scripts/check.sh --quick`. A full survey reuses those
     test results for `navigation`; `survey.sh navigation` runs both Rust gates
     directly. Failures exit nonzero.
1. **Run the structural and workflow hygiene test suites:**

   ```bash
   cargo test --test hygiene --test workflow --locked
   ```

## 2. Enforced Budgets and Google Rust Style Rules

| Rule / Budget                                         | Enforced By                                                                                                   |
| ----------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| Strictly flat `crates/*/src/` layout (`#structure`)   | `hygiene::crate_src_directories_are_strictly_flat`                                                            |
| Workspace `.rs` file `< 20 KB` (`20,480` bytes)       | `hygiene::no_rust_file_exceeds_20kb_budget`                                                                   |
| Markdown `.md` file `< 20 KB` & valid relative links  | `workflow::markdown_files_stay_under_20kb_and_have_valid_headings_and_links`                                  |
| Extracted test file `<= 2,000` physical lines         | `hygiene::no_extracted_test_file_outgrows_its_budget`                                                         |
| Function body `<= 200` lines                          | [clippy.toml](../../../clippy.toml) (`clippy::too_many_lines`)                                                |
| Function signature `<= 7` parameters                  | [clippy.toml](../../../clippy.toml) (`clippy::too_many_arguments`)                                            |
| Suppression ratchet (`#[allow(...)]`)                 | `hygiene::every_suppression_family_is_budgeted` (unlisted, over-budget and stale caps)                        |
| Non-leaf root modules (`#non-leaf-modules`)           | `hygiene::non_leaf_modules_contain_only_declarations_and_reexports`                                           |
| Externalized unit tests (`tests.rs` / `*_tests.rs`)   | `hygiene::production_files_do_not_contain_inline_test_modules`                                                |
| Module-granularity imports, no `collect::<T>()`, hex  | `hygiene::imports_collect_catch_unwind_and_hex_literals_follow_google_style`                                  |
| No `.unwrap()` or panics in `Result` functions        | [Cargo.toml](../../../Cargo.toml) (`clippy::unwrap_used`, `clippy::panic_in_result_fn`)                       |
| Public API docs, `#[must_use]`, `#[non_exhaustive]`   | [Cargo.toml](../../../Cargo.toml) (`missing_docs`, `must_use_candidate`, `exhaustive_enums`)                  |
| [AGENTS.md](../../../AGENTS.md) module map & AI files | `hygiene::agents_md_module_map_matches_workspace_sources` & `workflow::ai_customizations_and_hooks_are_valid` |
| Workspace configs, MSRV matrix & CI release hardening | `workflow::workspace_configs_and_msrv_are_consistent` & `workflow::ci_workflows_and_licenses_are_hardened`    |

## 3. Seven Consolidation Lenses

1. **Comprehension:** Keep every `.rs` and `.md` file under 20 KB so `view` reads the full file in one call, and every function `<= 200` lines.
1. **Reuse:** Check `survey.sh duplication` for identical or `>= 85%` similar functions, while applying the **over-abstraction guard** (rule of three, no boolean mode flags, locality beats indirection).
1. **Deletion:** `dead_code = "deny"` and `unused_imports = "deny"` reject unused items immediately; lower `BUDGET` in [crates/rust-template/tests/hygiene.rs](../../../crates/rust-template/tests/hygiene.rs) in the same commit whenever a suppression is removed.
1. **Simplicity:** Keep every `crates/*/src/` directory strictly flat (`#small-crates`, `#structure`), prefer named context/config structs over long parameter lists, and keep `lib.rs` / `main.rs` restricted to module declarations and re-exports.
1. **Navigation:** Whenever a file is added, renamed, or split in `crates/*/src/`, update [AGENTS.md](../../../AGENTS.md) Section 2 and the relevant `.github/skills/*/SKILL.md` in the same commit. Run `cargo test --test hygiene agents_md_module_map --locked` for the exact paths to add or remove; examples outside Section 2 do not count.
1. **Guardrail Health:** Never bypass a lint with an unbudgeted `#[allow(...)]`; fix the code shape instead.
1. **Documentation:** Keep `missing_docs` and `rustdoc` warnings clean across the workspace and run `rumdl check . .github .ai` after editing any `.md` file.
