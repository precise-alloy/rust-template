# Architecture Decisions and Invariants

## 1. Small-Crate Workspace & Strictly Flat Module Layout

- **Library + CLI crate split (`#small-crates`, `#api-design-context`):**
  - `crates/rust-template` is the published, reusable library crate where Google
    Rust Style Guide API rules are binding.
  - `crates/rust-template-cli` (`publish = false`) is the application binary
    crate (`rust-template`) that parses CLI flags and invokes `rust_template`.
- **Strictly flat `src/` layout (`#structure`):**
  - Every crate keeps all `.rs` source files directly inside `crates/<crate>/src/`
    with **zero subdirectories**.
  - When a crate grows complex enough that subdirectory grouping feels tempting,
    split the new abstraction into a separate workspace crate under `crates/`.
- **Non-leaf root modules & externalized unit tests (`#non-leaf-modules`):**
  - `lib.rs` and `main.rs` are non-leaf root modules containing only crate
    documentation, attributes, `mod` declarations, `pub use` re-exports, and the
    one-line `fn main()` delegation to `cli::run_cli()`.
  - All implementation code lives in leaf `.rs` files named after their primary
    user-defined item (`error.rs` -> `Error`, `config.rs` -> `Config`,
    `engine.rs` -> `Engine`, `cli.rs` -> `CliAction`/`run_cli`).
  - All unit tests live in externalized `tests.rs` or `*_tests.rs` files
    (excluded from published `.crate` archives via `!/src/tests.rs` and
    `!/src/**/*_tests.rs`).

## 2. Public API Design Patterns (Google Rust Style Guide)

- **Error design (`#reporting-errors`, `#important-traits`, `#must-use-on-types`):**
  - Use `Option` when failure has a single obvious cause; use `Result<T, Error>`
    when callers need context; reserve `panic!` / `assert!` for violated bugs
    and internal invariants (never inside `Result`-returning functions).
  - Implement `Copy` on `Error` whenever all error payloads are `Copy`, and mark
    public error enums `#[non_exhaustive]` and `#[must_use]`.
- **Newtypes, enums, and option builders (`#newtypes-vs-type-aliases`, `#enum-vs-bool`):**
  - Wrap domain numbers with invariants in newtypes (`Limit(NonZeroUsize)`) with
    fallible `try_new()` constructors (`#naming-initialization-functions`) and
    paired `From` + `from_*` constructors (`#from-impls`).
  - Use `#[non_exhaustive]` enums (`OutputMode`) instead of `bool` parameters.
  - Implement `Default` on option/config structs (`#options-should-implement-default`)
    and follow standard getter/setter/closure-accessor naming (`mode()`,
    `set_mode()`, `replace_mode()`, `take_prefix()`, `with_prefix()`).
- **Flexible inputs & iterator outputs (`#flexible-references`, `#return-iterators`):**
  - Accept `&str`, `&[T]`, `Option<&T>`, or `impl IntoIterator<Item = S>`
    (`S: AsRef<str>`) rather than `&String`, `&Vec<T>`, or `&Option<T>`.
  - Return `impl Iterator<Item = &str>` from collection accessors (`Report::items`)
    and provide both `len()` and `is_empty()` (`#expected-api-sets`).

## 3. Release & Production Artifact Profiles

- **`[profile.release]`:** Uses `lto = "thin"`, `codegen-units = 1`, and
  `strip = "debuginfo"` for compact local release binaries.
- **`[profile.production]`:** Inherits from `release` with `debug = 2` and
  `strip = "none"` so `scripts/package.{sh,ps1}` can extract full detached debug
  symbols (`.debug` via `llvm-objcopy` on Linux, `.dSYM` via `dsymutil` on
  macOS, `.pdb` on Windows) before stripping the delivered executable and
  verifying byte-identical runtime output.

## 4. Pure-Rust Hygiene & Verification Gate

- **One command list:** [check.py](../../scripts/check.py) owns the full gate
  and the quick subset used by both shells, the survey and dirty-tree Stop
  hooks. Change the feature matrix there when the application outgrows
  `--all-features` and keep the native CI jobs consistent. Stop prints a
  bounded log tail on failure, not the whole test transcript.
- **No Node.js dependency required:** Unlike repositories that need JS oracles,
  `rust-template` validates all structural, style, AI-customization, Markdown
  link, and CI workflow invariants directly in
  [crates/rust-template/tests/hygiene.rs](../../crates/rust-template/tests/hygiene.rs)
  and [crates/rust-template/tests/workflow.rs](../../crates/rust-template/tests/workflow.rs).
  Both use [tests/support](../../crates/rust-template/tests/support/mod.rs) for
  workspace-relative paths and sorted file discovery. Hygiene shares a lazy
  inventory across tests; a map-only run doesn't read Rust file contents.
  Workflow compares the CI matrix with Cargo's inherited package MSRV.
- **Enforced budgets:**
  - Function length `<= 200` lines and signature `<= 7` parameters
    ([clippy.toml](../../clippy.toml)).
  - Production `.rs` files `< 20 KB` (`20,480` bytes), test `.rs` files
    `<= 2,000` lines, and `.md` files `< 20 KB`.
  - Zero unbudgeted `#[allow(...)]` attributes (`BUDGET` ratchet in `hygiene.rs`).
