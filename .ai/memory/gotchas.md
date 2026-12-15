# Gotchas and Lessons Learned

## 1. Rustc and Clippy Lint Interactions

- **`#[must_use]` on types vs functions (`clippy::double_must_use`):**
  When a return type (`Error`, `Limit`, `OutputMode`, `Config`, `Report`, or
  `Result`) is already annotated with `#[must_use]`, do **not** add a bare
  `#[must_use]` to functions returning that type. Clippy's `double_must_use`
  lint rejects redundant `#[must_use]` annotations under `-D warnings`, matching
  Google's Rust Style Guide (`#must-use-on-functions`).
- **Consuming builder methods vs `&self` getters (`E0592`):**
  A struct cannot define both a consuming builder `pub fn limit(mut self, ...)`
  and a getter `pub const fn limit(&self) -> Limit` with the same identifier.
  Name consuming builders with descriptive action/noun phrases (`output_mode`,
  `max_items`, `prefix`) and getters after the field (`mode`, `limit`,
  `prefix_str`), plus `set_*`, `replace_*`, `take_*`, and `with_*` accessors.
- **No `assert!` or `panic!` inside `Result`-returning functions (`clippy::panic_in_result_fn`):**
  Workspace lints enable `clippy::panic_in_result_fn = "warn"` (`-D warnings`).
  Functions returning `Result` must report all failure paths via `Err(...)`.
  Keep invariants at construction boundaries: `Engine::process` validates
  items once, so formatting a `Report` need not validate them again.
- **`unreachable_pub` on leaf-module constants and types:**
  Workspace lints enable `unreachable_pub = "warn"`. Because leaf modules are
  declared as private `mod foo;` in `lib.rs`, any `pub` item in a leaf module
  must either be re-exported via `pub use` in `lib.rs` or narrowed to
  `pub(crate)`.

## 2. Packaging and Cross-Platform Script Gotchas

- **PowerShell launchers:** Use [run-python.ps1](../../scripts/run-python.ps1)
  to select a working Python 3.9+ rather than trusting a Windows Store alias.
  On Windows use the native PowerShell hook for fixtures; `bash.exe` can be
  a WSL launcher without a configured distribution.
- **Binary target `doc = false` when CLI binary matches library name:**
  When `crates/<name>-cli` defines `[[bin]] name = "<name>"`, set `doc = false`
  on the `[[bin]]` target so `cargo doc --workspace --no-deps --locked` does not
  collide on `target/doc/<name>/index.html`.
- **Package verification uses Cargo's target directory:**
  [verify-package.py](../../scripts/verify-package.py) reads `target_directory`
  from `cargo metadata` and checks the actual tar entries. Keep the consumer
  build isolated from the workspace and never clear a caller's output directory.
- **Excluding externalized unit tests from published crates:**
  Every published library crate's `Cargo.toml` must include `!/src/tests.rs` and
  `!/src/**/*_tests.rs` in `package.include` so unit test fixtures never bloat
  the `.crate` archive downloaded by consumers.
- **Bootstrap is for fresh template copies only:**
  Both shells use [init-project.py](../../scripts/init-project.py). Its
  `template_files()` defines the rename scope; extend it when adding a new
  kind of file that embeds a starter name. Do not scan a whole checkout or
  format unrelated Markdown during initialization.
- **Keeping `Cargo.lock` synchronized before `--locked` gates:**
  Whenever workspace version numbers, crate names, or dependencies change (such
  as during `scripts/init-project.{sh,ps1}`), run `cargo generate-lockfile
  --offline` (or `cargo check`) before running `--locked` verification commands.

## 3. Markdown Linting (`rumdl`) & Agent Hook Gotchas

- **[.rumdl.toml](../../.rumdl.toml) strict formatting rules:**
  - `MD041`: Every `.md` file must start with an `# H1` heading on line 1 (or a
    YAML frontmatter block in `.github/{skills,instructions,agents,prompts}/`).
  - `MD029`: Ordered lists must use `1.` for every item (never `1.`, `2.`, `3.`).
  - `MD060`: Markdown tables must have aligned pipe columns with a single space
    of padding around cell contents.
  - Always run `rumdl check . .github .ai` (or `rumdl fmt . .github .ai`) after
    creating or editing any Markdown file.
- **Parse tool names in `PreToolUse` hooks & avoid `SubagentStop` gates:**
  - `PreToolUse` receives JSON for *every* tool invocation (`edit`, `create`,
    `view`, `bash`). Always parse `tool_name` and inspect `tool_input.command`
    only for shell/terminal tools so editing files that mention git commands is
    never falsely blocked.
  - Run `stop-gate` on top-level `Stop` rather than `SubagentStop` so read-only
    subagents (`explore`, `google-rust-reviewer`) are not blocked when the
    parent agent has work-in-progress edits in the working tree.
