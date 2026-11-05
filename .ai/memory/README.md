# Repository Memory Index

Persistent architectural invariants, verified gotchas, and performance/ownership
guidelines for `rust-template`. See [AGENTS.md](../../AGENTS.md) for the
workspace module map and skill routing.

| File                                                   | Scope and Contents                                                                                                       |
| ------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------ |
| [architecture-decisions.md](architecture-decisions.md) | Small-crate workspace split, strictly flat `src/` layout, API design rules, build profiles, and automated hygiene gates. |
| [gotchas.md](gotchas.md)                               | Verified pitfalls across Clippy lints (`double_must_use`, `panic_in_result_fn`), packaging exclusions, and `rumdl`.      |
| [performance-notes.md](performance-notes.md)           | Ownership/borrowing patterns (`#avoid-rc-arc`, `#prefer-borrows`, `#flexible-references`), iterators, and benchmarking.  |
