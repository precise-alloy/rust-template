---
name: module-and-crate-scaffolding
description: "Add a new leaf module or split a workspace crate while complying with the Google Rust Style Guide and tests/hygiene.rs. Use when: creating a new .rs file under crates/*/src/, adding a new workspace crate under crates/, or refactoring a module approaching the 20 KB cap."
---

# Module and Crate Scaffolding Workflow

## Key Files

- [AGENTS.md](../../../AGENTS.md) — Section 2 Workspace & Module Map (verified against disk by `tests/hygiene.rs`).
- [.github/instructions/rust-google-style.instructions.md](../../instructions/rust-google-style.instructions.md) — Google Rust Style Guide rules.
- [crates/rust-template/tests/hygiene.rs](../../../crates/rust-template/tests/hygiene.rs) — Enforces strictly flat `src/` layout, non-leaf `lib.rs`/`main.rs`, externalized `tests.rs`, and `< 20 KB` production file size.

## 1. Adding a Leaf Module to an Existing Crate

1. **Keep `src/` strictly flat (`#structure`):**
   - Create `crates/<crate>/src/<item>.rs` directly in `src/` (never create a subdirectory `src/<item>/`).
   - Name the file after its primary user-defined type (`#userdefined-item`).
1. **Declare and re-export in the non-leaf root module (`#non-leaf-modules`):**
   - In `crates/<crate>/src/lib.rs`, add `mod <item>;` and `pub use <item>::PrimaryType;`.
   - Do **not** place structs, enums, traits, or functions in `lib.rs` or `main.rs`.
1. **Externalize unit tests:**
   - Add unit tests to `crates/<crate>/src/tests.rs` (or a dedicated `crates/<crate>/src/<item>_tests.rs` wired via `#[cfg(test)] mod <item>_tests;` in `lib.rs`).
   - Never add an inline `mod tests { ... }` block inside `crates/<crate>/src/<item>.rs`.
1. **Update navigation map in the same commit:**
   - Add `<item>.rs` to [AGENTS.md](../../../AGENTS.md) Section 2.
   - Run `cargo test --test hygiene --test workflow --locked` and `rumdl check . .github .ai`.

## 2. Splitting a Crate When `src/` Grows (`#small-crates`)

When a crate's flat `src/` directory accumulates multiple distinct abstractions or approaches the 20 KB per-file budget:

1. Create `crates/<new-crate>/Cargo.toml` inheriting `.workspace = true` metadata and `[lints] workspace = true`.
1. If the new crate is publishable, copy `LICENSE-MIT` and `LICENSE-APACHE` into `crates/<new-crate>/` and include `!/src/tests.rs` and `!/src/**/*_tests.rs` in `package.include`.
1. Create `crates/<new-crate>/src/lib.rs` (non-leaf declarations + re-exports only), leaf `.rs` files, and `crates/<new-crate>/src/tests.rs`.
1. Register `"crates/<new-crate>"` in root [Cargo.toml](../../../Cargo.toml) `[workspace].members` and `[workspace.dependencies]`.
1. Document the new crate and its production `.rs` files in [AGENTS.md](../../../AGENTS.md) Section 2 and [.ai/memory/architecture-decisions.md](../../../.ai/memory/architecture-decisions.md).
1. Run `bash ./scripts/check.sh`.
