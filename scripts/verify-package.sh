#!/usr/bin/env bash
# Verify that the published `rust-template` crate archive contains only
# expected consumer files, excludes unit tests, and produces identical output
# when consumed from the packaged `.crate` archive vs the workspace source tree.
set -euo pipefail

OUTPUT="${1:-target/package-consumer}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION="$(python3 - <<'PY'
import json, subprocess
meta = json.loads(subprocess.check_output(
    ['cargo', 'metadata', '--format-version', '1', '--no-deps', '--locked'],
    text=True,
))
for pkg in meta['packages']:
    if pkg['name'] == 'rust-template':
        print(pkg['version'])
        break
PY
)"

mapfile -t FILES < <(cargo package --locked --allow-dirty -p rust-template --list | tr '\\' '/')

ALLOWED_RE='^(\.cargo_vcs_info\.json|Cargo\.lock|Cargo\.toml(\.orig)?|README\.md|LICENSE-(APACHE|MIT)|src/[^/]+\.rs)$'
for file in "${FILES[@]}"; do
  if [[ ! "$file" =~ $ALLOWED_RE ]] || [[ "$file" == "src/tests.rs" ]] || [[ "$file" == *_tests.rs ]]; then
    echo "error: package contains non-consumer file: $file" >&2
    exit 1
  fi
done

for required in README.md LICENSE-APACHE LICENSE-MIT src/lib.rs; do
  if ! printf '%s\n' "${FILES[@]}" | grep -qx "$required"; then
    echo "error: package omits required file: $required" >&2
    exit 1
  fi
done

cargo package --locked --allow-dirty -p rust-template
ARCHIVE="target/package/rust-template-${VERSION}.crate"
SIZE="$(wc -c <"$ARCHIVE" | tr -d ' ')"
if (( SIZE > 10 * 1024 * 1024 )); then
  echo "error: $ARCHIVE is $SIZE bytes, above the 10 MiB limit" >&2
  exit 1
fi

ABS_OUTPUT="$(python3 -c 'import os, sys; print(os.path.abspath(sys.argv[1]))' "$OUTPUT")"
rm -rf "$ABS_OUTPUT"
mkdir -p "$ABS_OUTPUT/crate"
tar -xzf "$ARCHIVE" -C "$ABS_OUTPUT/crate"
PACKAGED_DIR="$ABS_OUTPUT/crate/rust-template-${VERSION}"

write_consumer() {
  local dir="$1"
  local crate_path="$2"
  mkdir -p "$dir/src"
  cp "$ROOT/Cargo.lock" "$dir/Cargo.lock"
  cat >"$dir/Cargo.toml" <<EOF
[package]
name = "package-consumer"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
rust-template = { path = "${crate_path}" }
EOF
  cat >"$dir/src/main.rs" <<'EOF'
use rust_template::{Config, Engine, Limit, OutputMode};

fn main() -> rust_template::Result<()> {
    let limit = Limit::try_new(8)?;
    let config = Config::new()
        .output_mode(OutputMode::Detailed)
        .max_items(limit)
        .prefix("verify");
    let engine = Engine::new(config);
    let report = engine.process(["alpha", "beta"])?;
    println!("{}", report.render());
    Ok(())
}
EOF
}

run_consumer() {
  local dir="$1"
  (
    cd "$dir"
    CARGO_TARGET_DIR="$ABS_OUTPUT/target" cargo run --quiet --release --offline
  )
}

write_consumer "$ABS_OUTPUT/packaged" "$PACKAGED_DIR"
write_consumer "$ABS_OUTPUT/repository" "$ROOT/crates/rust-template"

FROM_PACKAGE="$(run_consumer "$ABS_OUTPUT/packaged")"
FROM_REPOSITORY="$(run_consumer "$ABS_OUTPUT/repository")"

if [[ -z "$FROM_PACKAGE" ]] || [[ "$FROM_PACKAGE" != "$FROM_REPOSITORY" ]]; then
  echo "error: packaged crate output differs from repository output" >&2
  exit 1
fi

echo "rust-template ${VERSION} package verified: ${SIZE} bytes"
