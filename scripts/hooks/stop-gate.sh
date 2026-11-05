#!/usr/bin/env bash
# Deterministic Stop / SubagentStop gate for AI agents.
#
# When the worktree has uncommitted changes, verifies formatting, clippy,
# workspace tests (including hygiene), and rumdl before allowing completion.
set -euo pipefail

cat >/dev/null || true
cd "$(git rev-parse --show-toplevel)"

if [[ -z "$(git status --porcelain=v1 2>/dev/null || true)" ]]; then
  exit 0
fi

if ! cargo fmt --all --check >/dev/null 2>&1; then
  echo "Stop gate blocked: cargo fmt --all --check failed. Run 'cargo fmt --all'." >&2
  exit 2
fi

if ! cargo clippy --workspace --all-targets --all-features --locked -- -D warnings >/dev/null 2>&1; then
  echo "Stop gate blocked: cargo clippy failed with warnings/errors." >&2
  exit 2
fi

if ! cargo test --workspace --locked >/dev/null 2>&1; then
  echo "Stop gate blocked: cargo test --workspace --locked failed." >&2
  exit 2
fi

if command -v rumdl >/dev/null 2>&1; then
  if ! rumdl check . .github .ai >/dev/null 2>&1; then
    echo "Stop gate blocked: rumdl check . .github .ai failed." >&2
    exit 2
  fi
fi

exit 0
