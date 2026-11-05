---
name: "Testing and Hygiene Guidelines"
description: "Use when writing or updating unit tests, integration tests, crates/rust-template/tests/hygiene.rs, or crates/rust-template/tests/workflow.rs. Covers externalized tests.rs structure, assertion context strings, and suppression ratchets."
applyTo: "**/tests.rs, **/tests/**/*.rs"
---

# Testing and Structural Hygiene Guidelines

## 1. Test File Organization

- **Externalized unit tests (`src/tests.rs` or `src/<module>_tests.rs`):**
  - Declare `#[cfg(test)] mod tests;` in `lib.rs` or `main.rs` (or
    `#[cfg(test)] #[path = "foo_tests.rs"] mod tests;` in `foo.rs`).
  - Never embed inline `mod tests { ... }` blocks inside production `.rs` files
    (enforced by `hygiene::production_files_do_not_contain_inline_test_modules`).
  - Keep every test file at or below **2,000 physical lines**
    (`hygiene::no_extracted_test_file_outgrows_its_budget`).
- **Package exclusion:**
  - Ensure every published crate's `Cargo.toml` excludes `!/src/tests.rs` and
    `!/src/**/*_tests.rs` in `package.include`.

## 2. Writing High-Signal Tests

- **Use `.expect("...")` and `.expect_err("...")` over `.unwrap()`:**
  - `clippy::unwrap_used = "warn"` applies across `--all-targets` (including
    tests). Always explain why a setup call is valid (`Limit::try_new(4).expect("4 is non-zero")`).
- **Assertion context strings (`#assertion-context`):**
  - Add context messages to `assert!`, `assert_eq!`, and `assert_ne!` whenever
    the failure cause or expected invariant is not immediately obvious from the
    expression.
- **Explicit types on collected test vectors (`#type-inference`):**
  - Bind collected test results with explicit variable types
    (`let actual: Vec<&str> = report.items().collect();`) rather than
    `.collect::<Vec<_>>()`.

## 3. Structural Hygiene Ratchet (`tests/hygiene.rs`)

- **Never add unbudgeted `#[allow(...)]` attributes:**
  - `hygiene::every_suppression_family_is_budgeted` fails immediately if any
    unlisted `#[allow(...)]` or `#![allow(...)]` appears in the workspace.
  - Fix the underlying code shape (split long functions, group parameters into a
    struct, remove dead code) instead of suppressing lints.
  - Whenever an existing budgeted suppression is removed, lower its cap in
    `BUDGET` inside `crates/rust-template/tests/hygiene.rs` in the same commit.
