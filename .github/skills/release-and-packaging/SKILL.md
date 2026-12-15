---
name: release-and-packaging
description: "Verify crates.io package archives, build stripped production binaries with detached debug symbols, and audit supply-chain licenses/advisories. Use when: running scripts/verify-package.{sh,ps1}, scripts/package.{sh,ps1}, cargo deny, cargo audit, or editing .github/workflows/{verify,publish}.yml."
---

# Release, Packaging, and Supply-Chain Workflow

## Key Files

- [scripts/verify-package.sh](../../../scripts/verify-package.sh) & [scripts/verify-package.ps1](../../../scripts/verify-package.ps1) — Both call [verify-package.py](../../../scripts/verify-package.py) to inspect the actual archive and compare consumer output. Update the `CONSUMER` example there when replacing the starter API.
- [scripts/package.sh](../../../scripts/package.sh) & [scripts/package.ps1](../../../scripts/package.ps1) — Builds `--profile production`, extracts detached debug symbols (`.debug`, `.dSYM`, or `.pdb`), strips the delivered binary, verifies loadable image parity, smoke-tests execution, and writes `manifest.json` + `THIRD_PARTY_NOTICES.txt`.
- [deny.toml](../../../deny.toml) & [THIRD_PARTY_NOTICES.md](../../../THIRD_PARTY_NOTICES.md) — Permissive license policy and provenance records.
- [.github/workflows/verify.yml](../../workflows/verify.yml) & [.github/workflows/publish.yml](../../workflows/publish.yml) — Immutable SHA-pinned CI and tag-verified release workflows.
- Stable Windows runs the full [PowerShell gate](../../../scripts/check.ps1),
  including native hook fixtures and package verification, without requiring WSL.

## Procedure

1. **Verify the crates.io package and isolated consumer:**

   ```bash
   bash ./scripts/verify-package.sh
   ```

   Confirms that:
   - Only expected source and license files are included in the `.crate` archive.
   - Externalized unit test files (`tests.rs`, `*_tests.rs`) are excluded.
   - The starter consumer exercises `Report` through `Display`, just like the CLI.
   - An isolated consumer crate builds and produces identical, nonempty output against both the extracted `.crate` archive and the workspace path. An optional output argument (`-Output` on PowerShell) selects the parent for a temporary build, not a directory to clear.

1. **Build and smoke-test stripped production artifacts:**

   ```bash
   rustup component add llvm-tools-preview
   bash ./scripts/package.sh
   ```

   Outputs `target/artifacts/<host-target>/rust-template-cli/<build-id>/`:
   - `delivery/` — Stripped binary + `THIRD_PARTY_NOTICES.txt`
   - `diagnostics/` — Unstripped binary + detached debug symbols (`.debug` / `.dSYM` / `.pdb`)
   - `manifest.json` — SHA-256 digests, rustc version, git revision, and smoke-test verification results.

1. **Run supply-chain license and vulnerability audits:**

   ```bash
   cargo deny check licenses bans sources
   cargo audit
   ```
