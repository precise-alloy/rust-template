"""Exercise both bootstrap entrypoints in a disposable checkout."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def main():
    if not (ROOT / "crates/rust-template").is_dir():
        print("Not a starter workspace; skipping the one-time bootstrap smoke test.")
        return
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        paths = subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT).decode().split("\0")
        for path in filter(None, paths):
            (work / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / path, work / path)

        def run(*command, success=True, env=None):
            result = subprocess.run(command, cwd=work, capture_output=True, text=True, env=env)
            if (result.returncode == 0) != success:
                raise RuntimeError(f"{command}: {result.stdout}\n{result.stderr}")
            assert "[MD057]" not in result.stdout + result.stderr, "false broken links in staging"
            return result.stdout

        def snapshot():
            return {p: p.read_bytes() for p in work.rglob("*") if p.is_file()}

        note = work / "notes.txt"
        note.write_text("rust-template", encoding="utf-8")
        before = snapshot()
        name = "acme-engine-with-a-long-name-that-requires-rustfmt-to-wrap"
        bash = ["bash", "scripts/init-project.sh", name, "--org", "acme-corp"]
        ps = ["pwsh", "-NoProfile", "-File", "scripts/init-project.ps1", "-Name", name,
              "-Org", "acme-corp"]
        preview = run(*bash, "--dry-run")
        assert ".github/workflows/verify.yml" in preview
        with tempfile.TemporaryDirectory() as aliases:
            alias = Path(aliases) / "python3"
            alias.write_text("#!/bin/sh\necho 'no runtime'\nexit 1\n", encoding="utf-8")
            alias.chmod(0o755)
            env = {**os.environ, "PATH": aliases + os.pathsep + os.environ["PATH"]}
            assert preview == run(*ps, "-DryRun", env=env)
        run("bash", "scripts/init-project.sh", "async", success=False)
        run("pwsh", "-NoProfile", "-File", "scripts/init-project.ps1", "-Name", "MixedCase",
            success=False)
        cli = work / "crates" / f"{name}-cli"
        cli.mkdir()
        run(*bash, success=False)
        assert snapshot() == before, "preview or rejected input changed the checkout"
        cli.rmdir()

        run(*ps)
        assert note.read_bytes() == before[note]
        assert f"github.com/acme-corp/{name}" in (work / "Cargo.toml").read_text()
        assert (cli / "src/main.rs").is_file()
        run(*bash, success=False)
        subprocess.run(["bash", "scripts/check.sh"], cwd=work, check=True)


if __name__ == "__main__":
    main()
