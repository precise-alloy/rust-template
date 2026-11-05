---
name: "Google Rust Style Guide"
description: "Use when writing, refactoring, or reviewing any Rust (.rs) source file. Enforces the Google Rust Style Guide, flat crate layout, module-granularity imports, API design, ownership, and lint budgets."
applyTo: "**/*.rs"
---

# Google Rust Style Guide Rules

Every `.rs` file in this workspace must follow the
[Google Rust Style Guide](https://github.com/google/styleguide/blob/gh-pages/rustguide.md),
the official [Rust Style Guide](https://doc.rust-lang.org/nightly/style-guide/),
and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

## 1. Code Organization & Module Structure

- **Prefer small crates (`#small-crates`) & strictly flat `src/` layout (`#structure`):**
  - Keep all `.rs` files for a crate in a single flat `crates/<crate>/src/`
    directory with **zero subdirectories**.
  - If a crate grows large enough to need subdirectories, split the new
    abstraction into a separate workspace crate under `crates/`.
  - Keep every production `.rs` file under **20 KB (`20,480` bytes)** so agents
    and reviewers can read the entire file in one call.
- **Name leaf modules after their primary item (`#userdefined-item`):**
  - Name `src/foo.rs` (`mod foo;`) after its primary user-defined type `Foo`
    (for example, `error.rs` -> `Error`, `config.rs` -> `Config`,
    `engine.rs` -> `Engine`).
- **Don't implement APIs in non-leaf modules (`#non-leaf-modules`):**
  - `lib.rs` and `main.rs` may contain **only** crate-level `//!` docs,
    attributes, `mod` declarations, `pub use` re-exports, and in `main.rs` the
    minimal `fn main() -> std::process::ExitCode { cli::run_cli() }` entrypoint.
  - Place all structs, enums, traits, functions, and `impl` blocks in leaf
    modules.
- **Externalize unit tests:**
  - Never place inline `mod tests { ... }` blocks inside production `.rs` files.
  - Place unit tests in `src/tests.rs` or `src/<module>_tests.rs` (excluded from
    published packages via `!/src/tests.rs` and `!/src/**/*_tests.rs`).

## 2. Imports & Qualification

- **No glob imports (`#glob-imports`):**
  - Never write `use foo::*;` in production modules (enforced by
    `clippy::wildcard_imports`).
- **Module-granularity `use` statements (`#use-statement`):**
  - Never nest `::` inside `use { ... }` braces (enforced by `tests/hygiene.rs`).
  - Good:

    ```rust
    use std::collections::{BTreeMap, BTreeSet};
    use std::io::{self, Write};
    ```

  - Bad:

    ```rust
    use std::{collections::BTreeMap, io::Write};
    ```

- **Import types unqualified; qualify cross-module free functions (`#type-names`, `#toplevel-functions`):**
  - Import structs, enums, and traits by name (`use crate::Config;`) and use
    them unqualified (`Config::new()`).
  - Import parent modules for free functions (`use std::mem;`) and call them
    qualified (`mem::replace(...)`, `cli::run_cli()`).
- **Prefer locally-scoped trait imports (`#prefer-local-trait-imports`):**
  - When a trait is used in only one or two functions (e.g., `std::fmt::Write`
    or `std::str::FromStr`), import `use std::fmt::Write;` inside the function
    body rather than at module scope.

## 3. Ownership, Inputs, Outputs & Error Reporting

- **Avoid `Rc` and `Arc` (`#avoid-rc-arc`) & prefer borrows (`#prefer-borrows`):**
  - Prefer unique ownership and `&T` borrows over reference-counted smart
    pointers or unnecessary `.clone()` deep copies.
- **Accept flexible references (`#flexible-references`):**
  - Accept `&T` instead of `&Box<T>`, `&[T]` instead of `&Vec<T>`, `&str`
    instead of `&String`, and `Option<&T>` instead of `&Option<T>` (enforced by
    `clippy::borrowed_box` and `clippy::ptr_arg`).
- **Iterators in parameters and return types (`#accept-iterators`, `#return-iterators`):**
  - In reusable library APIs, accept `impl IntoIterator` when only iteration is
    needed and return `impl Iterator` from collection accessors instead of
    allocating a new `Vec<T>`.
- **Prefer `enum` over `bool` in APIs (`#enum-vs-bool`):**
  - Use a descriptive `#[non_exhaustive]` enum (`OutputMode`) instead of `bool`
    arguments whose meaning is unclear at call sites.
- **Error reporting (`#reporting-errors`):**
  - Use `Option` when the cause of absence is obvious.
  - Use `Result<T, Error>` for recoverable failures where callers need context.
  - Use `panic!` / `assert!` only for bugs and violated invariants—never inside
    a function returning `Result` (`clippy::panic_in_result_fn`).

## 4. Types, Traits, Naming & Attributes

- **Newtypes and named fields (`#newtypes-vs-type-aliases`, `#prefer-named-fields`):**
  - Use newtypes (`pub struct Limit(NonZeroUsize);`) to enforce domain
    invariants and type safety.
  - Prefer structs with named fields over multi-element tuples.
- **Important traits (`#important-traits`, `#derive`, `#from-impls`, `#options-should-implement-default`):**
  - Use `#[derive(...)]` whenever possible.
  - Implement `Copy` on `Error` types whenever all payloads are `Copy`.
  - Implement `Hash`, `Eq`, and `Ord` on types likely to be used as map keys.
  - Pair important `From` implementations with an explicit `from_*` constructor.
  - Implement `Default` on option/configuration structs and types with `new()`.
  - Implement `is_empty()` whenever `len()` is defined (`#expected-api-sets`).
- **Constructor, getter, setter & extension-trait naming (`#naming`):**
  - Constructors: `new()`, `new_with_foo()`, or `try_new()` when returning
    `Result` (`#naming-initialization-functions`).
  - Accessors (`#getters-and-setters`): `foo()`, `foo_mut()`, `take_foo()`,
    `set_foo()`, `replace_foo()`, and `with_foo()` / `with_mut_foo()` for
    closure accessors (`#closure-accessors`).
  - Suffix extension traits with `Ext` (`ForeignTypeExt`, `#extension-traits`).
  - Avoid cryptic abbreviations (`#avoid-abbreviations`).
- **`#[non_exhaustive]` and `#[must_use]` (`#non-exhaustive-enums`, `#must-use-on-functions`, `#must-use-on-types`):**
  - Mark public enums and public-field structs `#[non_exhaustive]`.
  - Mark pure functions and error/config/report types `#[must_use]`, omitting
    redundant `#[must_use]` on functions whose return type is already
    `#[must_use]` (`clippy::double_must_use`).

## 5. Implementation & Documentation Rules

- **Explicit types on `collect()` (`#type-inference`):**
  - Write `let items: Vec<String> = iter.collect();` instead of
    `.collect::<Vec<_>>()` turbofishes (enforced by `tests/hygiene.rs`).
- **Pattern matching and `expect` (`#dont-check-then-unwrap`, `#expect-over-unwrap`, `#non-exhaustive-enum-matching`):**
  - Never use `.unwrap()` (`clippy::unwrap_used`); use pattern matching (`if let`,
    `let ... else`) or `.expect("invariant reason")`.
  - List all known variants explicitly when matching on `#[non_exhaustive]`
    enums (`Variant::Last | _ => ...`).
- **Assertions, loops, strings & panics (`#assertion-context`, `#combinator-chains`, `#catch-unwind`, `#prefer-format-or-write`):**
  - Include a descriptive format string in `assert!(cond, "why: {val:?}")`.
  - Prefer clear `for` loops over side-effecting combinator chains or
    `.for_each()` (`clippy::needless_for_each`); assign multi-step iterator
    chains to a named variable before a `for` loop.
  - Use `format!` / `write!` instead of chained `+` string concatenation.
  - Never call `panic::catch_unwind` or run code before `main()`.
- **Documentation (`#writing-doc`):**
  - Document all public items with `///` and modules with `//!`
    (`#![warn(missing_docs)]`), documenting `# Errors` and `# Panics` where
    applicable.
