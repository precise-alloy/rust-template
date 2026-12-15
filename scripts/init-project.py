"""Initialize a fresh copy of the starter workspace. Not a general project renamer."""

import argparse
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SOURCE = "rust-template"
RESERVED = set("""
    as async await break const continue crate dyn else enum extern false fn for if impl in
    let loop match mod move mut pub ref return self static struct super trait true type
    unsafe use where while abstract become box do final gen macro override priv try typeof
    unsized virtual yield alloc core proc_macro std test deps examples build incremental
    con prn aux nul
""".split())


def template_files():
    yield from map(Path, (
        "Cargo.toml", "README.md", "AGENTS.md", "THIRD_PARTY_NOTICES.md",
        "scripts/package.sh", "scripts/package.ps1", "scripts/verify-package.py",
        ".github/workflows/verify.yml", ".github/workflows/publish.yml",
    ))
    for suffix in ("", "-cli"):
        crate = Path("crates") / (SOURCE + suffix)
        yield crate / "Cargo.toml"
        for folder in ("src", "tests"):
            for path in (ROOT / crate / folder).rglob("*.rs"):
                yield path.relative_to(ROOT)
    for pattern in (
        ".ai/memory/*.md", ".github/agents/*.md", ".github/instructions/*.md",
        ".github/prompts/*.md", ".github/skills/*/SKILL.md",
        ".github/skills/codebase-consolidation/survey*.py",
    ):
        for path in ROOT.glob(pattern):
            yield path.relative_to(ROOT)


def check_path(path):
    for part in (path, *path.parents):
        if (ROOT / part).is_symlink():
            raise SystemExit(f"refusing to rename through symlink: {part}")


def plan(name, org):
    for path in (Path("Cargo.toml"), Path("Cargo.lock"), Path("crates")):
        check_path(path)
    manifest = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    repo = re.search(
        rf'^repository\s*=\s*"https://github\.com/([^/\s"]+)/{SOURCE}"', manifest, re.M
    )
    if not repo:
        raise SystemExit("expected a fresh template; do not run the initializer on an existing project")
    owner = repo[1]
    moves = {}
    for suffix in ("", "-cli"):
        src = Path("crates") / (SOURCE + suffix)
        dst = Path("crates") / (name + suffix)
        check_path(src)
        if not (ROOT / src / "Cargo.toml").is_file():
            raise SystemExit(f"missing template crate: {src}")
        if src != dst:
            if (ROOT / dst).exists() or (ROOT / dst).is_symlink():
                raise SystemExit(f"destination already exists: {dst}")
            moves[src] = dst

    replacements = {
        f"{owner}/{SOURCE}": f"{org or owner}/{name}",
        SOURCE: name,
        SOURCE.replace("-", "_"): name.replace("-", "_"),
    }
    tokens = re.compile("|".join(map(re.escape, replacements)))
    changes = {}
    files = sorted(template_files())
    for path in files:
        check_path(path)
        text = (ROOT / path).read_text(encoding="utf-8")
        updated = tokens.sub(lambda m: replacements[m[0]], text)
        if updated != text:
            changes[path] = updated.encode("utf-8")
    return files, moves, changes


def apply(files, moves, changes):
    # Validate the renamed manifests and generate the lockfile before touching the checkout.
    with tempfile.TemporaryDirectory() as temp:
        staging = Path(temp)
        for path in files:
            if path.suffix in (".rs", ".toml", ".md"):
                target = staging / path
                target.parent.mkdir(parents=True, exist_ok=True)
                if path in changes:
                    target.write_bytes(changes[path])
                else:
                    shutil.copyfile(ROOT / path, target)
        shutil.copyfile(ROOT / ".rumdl.toml", staging / ".rumdl.toml")
        if shutil.which("rumdl"):
            docs = [path for path in changes if path.suffix == ".md"]
            if docs:
                # The staging tree lacks link targets. The full gate checks the finished checkout.
                subprocess.run(
                    ["rumdl", "fmt", "--extend-disable", "MD057", *docs], cwd=staging, check=True
                )
                for path in docs:
                    changes[path] = (staging / path).read_bytes()
        if moves:
            shutil.copyfile(ROOT / "rustfmt.toml", staging / "rustfmt.toml")
            for src, dst in moves.items():
                (staging / src).rename(staging / dst)
            subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=staging, check=True)
            subprocess.run(["cargo", "fmt", "--all"], cwd=staging, check=True)
            for path in changes:
                if path.suffix == ".rs":
                    src = Path(*path.parts[:2])
                    changes[path] = (staging / moves[src] / path.relative_to(src)).read_bytes()
            changes[Path("Cargo.lock")] = (staging / "Cargo.lock").read_bytes()

    for path, content in changes.items():
        (ROOT / path).write_bytes(content)
    for src, dst in moves.items():
        (ROOT / src).rename(ROOT / dst)


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("name")
    parser.add_argument("--org")
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    if not re.fullmatch(r"[a-z][a-z0-9]*(?:-[a-z0-9]+)*", args.name):
        parser.error("use a lowercase kebab-case project name")
    if (
        args.name.replace("-", "_") in RESERVED
        or re.fullmatch(r"(?:com|lpt)[1-9]", args.name)
        or len(args.name) > 60
    ):
        parser.error("choose a portable, non-reserved crate name of at most 60 characters")
    if args.org is not None and not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]*", args.org):
        parser.error("invalid organization name")
    files, moves, changes = plan(args.name, args.org)
    for path in changes:
        print(f"  update {path.as_posix()}")
    for src, dst in moves.items():
        print(f"  move {src.as_posix()} -> {dst.as_posix()}")
    if moves:
        print("  regenerate Cargo.lock offline")
    if not args.dry_run:
        apply(files, moves, changes)
    print(f"[{'DRY RUN' if args.dry_run else 'APPLIED'}] {SOURCE} -> {args.name}")


if __name__ == "__main__":
    main()
