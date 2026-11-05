#!/usr/bin/env bash
# Bootstrap a new Rust project from `rust-template`.
#
# Usage:
#   bash ./scripts/init-project.sh <new-kebab-name> [--org <github-org>] [--dry-run]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if (( $# < 1 )); then
  echo "Usage: $0 <new-kebab-name> [--org <github-org>] [--dry-run]" >&2
  exit 1
fi

NEW_NAME="$1"
shift
ORG="tuyen-foundation"
DRY_RUN=0

while (( $# > 0 )); do
  case "$1" in
    --org)
      ORG="${2:?missing value for --org}"
      shift 2
      ;;
    --dry-run)
      DRY_RUN=1
      shift
      ;;
    *)
      echo "Unknown option: $1" >&2
      exit 1
      ;;
  esac
done

if [[ ! "$NEW_NAME" =~ ^[a-z][a-z0-9-]*$ ]]; then
  echo "error: project name '$NEW_NAME' must be kebab-case (^[a-z][a-z0-9-]*$)" >&2
  exit 1
fi

if [[ ! "$ORG" =~ ^[a-zA-Z0-9][a-zA-Z0-9._-]*$ ]]; then
  echo "error: organization '$ORG' must match ^[a-zA-Z0-9][a-zA-Z0-9._-]*$" >&2
  exit 1
fi

python3 - "$NEW_NAME" "$ORG" "$DRY_RUN" <<'PY'
import os, pathlib, re, shutil, subprocess, sys

new_kebab = sys.argv[1]
new_snake = new_kebab.replace("-", "_")
org = sys.argv[2]
dry_run = sys.argv[3] == "1"

cargo_toml = pathlib.Path("Cargo.toml").read_text(encoding="utf-8")
repo_match = re.search(
    r'^repository\s*=\s*"https://github\.com/([^/\s"]+)/([^/\s"]+)"',
    cargo_toml,
    re.M,
)
if not repo_match:
    raise SystemExit("error: could not parse repository = \"https://github.com/<org>/<name>\" from Cargo.toml")

old_org, old_kebab = repo_match.group(1), repo_match.group(2)
old_snake = old_kebab.replace("-", "_")

skip_dirs = {".git", ".istari", "target", ".rumdl_cache", "__pycache__"}
changed_files = []

for root, dirs, files in os.walk("."):
    dirs[:] = [d for d in sorted(dirs) if d not in skip_dirs]
    for fname in sorted(files):
        path = pathlib.Path(root) / fname
        rel = path.as_posix().lstrip("./")
        if rel == "Cargo.lock":
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        updated = (
            text.replace(f"{old_org}/{old_kebab}", f"{org}/{new_kebab}")
            .replace(old_kebab, new_kebab)
            .replace(old_snake, new_snake)
        )
        if updated != text:
            changed_files.append(rel)
            if not dry_run:
                path.write_text(updated, encoding="utf-8")

dir_moves = []
for suffix in ("", "-cli"):
    src = pathlib.Path("crates") / f"{old_kebab}{suffix}"
    dst = pathlib.Path("crates") / f"{new_kebab}{suffix}"
    if src.exists() and src != dst:
        dir_moves.append((src.as_posix(), dst.as_posix()))
        if not dry_run:
            shutil.move(str(src), str(dst))

mode = "DRY RUN" if dry_run else "APPLIED"
print(f"[{mode}] Project rename: {old_kebab} ({old_snake}) -> {new_kebab} ({new_snake}), org: {org}")
for src, dst in dir_moves:
    print(f"  move {src} -> {dst}")
print(f"  updated {len(changed_files)} file(s)")

if not dry_run:
    subprocess.run(["cargo", "generate-lockfile", "--offline"], check=True)
    if shutil.which("rumdl"):
        subprocess.run(["rumdl", "fmt", ".", ".github", ".ai"], check=True)
PY
