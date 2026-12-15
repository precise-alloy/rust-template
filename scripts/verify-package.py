"""Compare an isolated consumer of the actual .crate archive with the source tree."""

import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = "rust-template"
REQUIRED = {"Cargo.toml", "README.md", "LICENSE-APACHE", "LICENSE-MIT", "src/lib.rs"}
OPTIONAL = {".cargo_vcs_info.json", "Cargo.lock", "Cargo.toml.orig"}
CONSUMER = """\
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
"""


def unpack(archive, destination):
    """Check the shipped inventory, not a separate invocation of cargo package --list."""
    prefix = archive.stem + "/"
    seen = set()
    (destination / "src").mkdir(parents=True)
    with tarfile.open(archive, "r:gz") as package:
        for member in package:
            name = member.name.removeprefix(prefix)
            source = re.fullmatch(r"src/[^/\\:]+\.rs", name)
            if (
                not member.name.startswith(prefix)
                or not member.isfile()
                or name in seen
                or name == "src/tests.rs"
                or name.endswith("_tests.rs")
                or not (source or name in REQUIRED or name in OPTIONAL)
            ):
                raise SystemExit(f"unexpected package entry: {member.name}")
            seen.add(name)
            with package.extractfile(member) as contents:
                (destination / name).write_bytes(contents.read())
    if missing := REQUIRED - seen:
        raise SystemExit(f"package omits: {', '.join(sorted(missing))}")


def run_consumer(work, variant, dependency):
    directory = work / variant
    (directory / "src").mkdir(parents=True)
    shutil.copyfile(ROOT / "Cargo.lock", directory / "Cargo.lock")
    (directory / "src/main.rs").write_text(CONSUMER, encoding="utf-8")
    path = json.dumps(dependency.as_posix(), ensure_ascii=False)
    (directory / "Cargo.toml").write_text(f"""\
[package]
name = "package-consumer"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
{PACKAGE} = {{ path = {path} }}
""", encoding="utf-8")
    return subprocess.check_output(
        ["cargo", "run", "--quiet", "--release", "--offline", "--target-dir", work / "target"],
        cwd=directory,
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", nargs="?", type=Path, help="parent for temporary consumer builds")
    args = parser.parse_args()
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"], cwd=ROOT
    ))
    (crate,) = (p for p in metadata["packages"] if p["name"] == PACKAGE)
    target = Path(metadata["target_directory"])
    version = crate["version"]
    subprocess.run(
        ["cargo", "package", "--locked", "--allow-dirty", "-p", PACKAGE], cwd=ROOT, check=True
    )
    archive = target / "package" / f"{PACKAGE}-{version}.crate"
    size = archive.stat().st_size
    if size > 10 * 1024 * 1024:
        raise SystemExit(f"{archive} is {size} bytes, above the 10 MiB limit")

    parent = ROOT / args.output if args.output else target / "package-consumer"
    parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=parent) as temp:
        work = Path(temp)
        unpack(archive, work / "crate")
        packaged = run_consumer(work, "packaged", work / "crate")
        repository = run_consumer(work, "repository", Path(crate["manifest_path"]).parent)
        if not packaged.strip() or packaged != repository:
            raise SystemExit(f"consumer mismatch: packaged={packaged!r}, repository={repository!r}")
    print(f"{PACKAGE} {version} package verified: {size} bytes")


if __name__ == "__main__":
    main()
