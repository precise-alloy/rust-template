"""One verification sequence for local development, CI and agent Stop hooks."""

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SURVEY = Path(".github/skills/codebase-consolidation")


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--quick", action="store_true", help="format, test, Clippy and Markdown only")
    mode.add_argument("--stop", action="store_true", help="quiet quick check of a dirty checkout")
    args = parser.parse_args()
    os.chdir(ROOT)
    if args.stop:
        sys.stdin.buffer.read()
        status = subprocess.run(["git", "status", "--porcelain=v1"], stdout=subprocess.PIPE)
        if status.returncode:
            print("Stop gate blocked: git status failed", file=sys.stderr)
            sys.exit(2)
        if not status.stdout:
            return

    def run(*command, env=None):
        label = " ".join(map(str, command))
        if not args.stop:
            print(f"==> {label}", flush=True)
            result = subprocess.run(command, env=env)
            if result.returncode:
                sys.exit(f"Failed: {label}")
            return
        with tempfile.TemporaryFile() as log:
            result = subprocess.run(command, stdout=log, stderr=subprocess.STDOUT)
            if result.returncode:
                log.seek(max(0, log.tell() - 4096))
                print(f"Stop gate blocked: {label}", file=sys.stderr)
                print(log.read().decode(errors="replace"), file=sys.stderr)
                sys.exit(2)

    full = not (args.quick or args.stop)
    workspace = ("--workspace", "--all-features", "--locked")
    run("cargo", "fmt", "--all", "--check")
    if full:
        run("cargo", "build", *workspace, "--all-targets")
    run("cargo", "test", *workspace)
    run("cargo", "clippy", *workspace, "--all-targets", "--", "-D", "warnings")
    if full:
        run("cargo", "doc", *workspace, "--no-deps", env={**os.environ, "RUSTDOCFLAGS": "-D warnings"})
        if os.name != "nt" and shutil.which("bash"):
            for folder in (Path("scripts"), Path("scripts/hooks"), SURVEY):
                for script in sorted(folder.glob("*.sh")):
                    run("bash", "-n", script)
        run(sys.executable, "-B", SURVEY / "survey_test.py")
        run(sys.executable, "scripts/verify-package.py")
        if shutil.which("cargo-deny"):
            run("cargo", "deny", "check", "licenses", "bans", "sources")
        else:
            print("Skipped dependency policy: cargo-deny not installed", file=sys.stderr)
    if shutil.which("rumdl"):
        run("rumdl", "check", ".", ".github", ".ai")
    elif not args.stop:
        print("Skipped Markdown lint: rumdl not installed", file=sys.stderr)
    if not args.stop:
        print("Verification passed.")


if __name__ == "__main__":
    try:
        main()
    except OSError as error:
        print(f"Verification could not run: {error}", file=sys.stderr)
        sys.exit(2)
