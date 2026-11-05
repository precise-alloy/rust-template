#!/usr/bin/env bash
# Complete workspace verification gate for local development and CI.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

echo "==> cargo fmt --all --check"
cargo fmt --all --check

echo "==> cargo build --workspace --all-targets --all-features --locked"
cargo build --workspace --all-targets --all-features --locked

echo "==> cargo test --workspace --all-features --locked"
cargo test --workspace --all-features --locked

echo "==> cargo clippy --workspace --all-targets --all-features --locked -- -D warnings"
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

echo "==> cargo doc --workspace --no-deps --locked"
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked

echo "==> bash -n shell syntax check"
bash -n scripts/*.sh scripts/hooks/*.sh .github/skills/codebase-consolidation/*.sh

echo "==> survey_test.sh"
bash .github/skills/codebase-consolidation/survey_test.sh

echo "==> verify-package.sh"
bash ./scripts/verify-package.sh

if command -v cargo-deny >/dev/null 2>&1; then
  echo "==> cargo deny check licenses bans sources"
  cargo deny check licenses bans sources
fi

if command -v rumdl >/dev/null 2>&1; then
  echo "==> rumdl check . .github .ai"
  rumdl check . .github .ai
fi

echo "All verification checks passed."
