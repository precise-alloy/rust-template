#!/usr/bin/env bash
# Build the `--profile production` binary, split detached debug symbols, strip
# the delivered binary, verify loadable image parity, smoke-test identical CLI
# output before and after stripping, and emit `manifest.json` + notices.
set -euo pipefail

PACKAGE="rust-template-cli"
OUTPUT="target/artifacts"
FEATURES=""

while (( $# > 0 )); do
  case "$1" in
    -p|--package)
      PACKAGE="${2:?missing value for $1}"
      shift 2
      ;;
    -f|--features)
      FEATURES="${2:?missing value for $1}"
      shift 2
      ;;
    -o|--output)
      OUTPUT="${2:?missing value for $1}"
      shift 2
      ;;
    *)
      PACKAGE="$1"
      shift
      ;;
  esac
done

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

python3 - "$PACKAGE" "$OUTPUT" "$FEATURES" <<'PY'
import hashlib, json, os, pathlib, platform, re, shutil, subprocess, sys, tempfile

package = sys.argv[1]
output_root = sys.argv[2]
features = [f for f in sys.argv[3].split(",") if f]

def run(cmd):
    res = subprocess.run(cmd, capture_output=True, text=True)
    if res.returncode != 0:
        sys.stderr.write(res.stderr or res.stdout)
        raise SystemExit(f"command failed ({res.returncode}): {' '.join(cmd)}")
    return res.stdout

meta = json.loads(run(["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"]))
bin_targets = [
    target["name"]
    for pkg in meta.get("packages", [])
    if pkg.get("name") == package
    for target in pkg.get("targets", [])
    if "bin" in target.get("kind", [])
]
if len(bin_targets) != 1:
    raise SystemExit(f"Expected 1 bin target in package {package}, found {bin_targets}")
binary_name = bin_targets[0]

def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()

rustc_vv = run(["rustc", "-Vv"]).strip().splitlines()
host_target = next(line.split(": ", 1)[1] for line in rustc_vv if line.startswith("host: "))
sysroot = run(["rustc", "--print", "sysroot"]).strip()
exe_ext = ".exe" if os.name == "nt" else ""
llvm_bin = pathlib.Path(sysroot) / "lib" / "rustlib" / host_target / "bin"
objcopy = llvm_bin / f"llvm-objcopy{exe_ext}"
if not objcopy.is_file():
    raise SystemExit("Install `rustup component add llvm-tools-preview` before packaging")

build_cmd = [
    "cargo", "build", "--locked", "--profile", "production",
    "--package", package, "--bin", binary_name,
    "--message-format=json-render-diagnostics",
]
if features:
    build_cmd.extend(["--features", ",".join(features)])
build_out = run(build_cmd)
artifacts = [
    json.loads(line)
    for line in build_out.splitlines()
    if line.startswith("{")
]
executables = [
    msg for msg in artifacts
    if msg.get("reason") == "compiler-artifact"
    and msg.get("target", {}).get("name") == binary_name
    and msg.get("executable")
]
if len(executables) != 1:
    raise SystemExit(f"Expected 1 executable artifact for {binary_name}, got {len(executables)}")

original = pathlib.Path(executables[0]["executable"])
build_id = sha256_file(original)
artifact_dir = pathlib.Path(output_root).resolve() / host_target / package / build_id
delivery_dir = artifact_dir / "delivery"
diagnostics_dir = artifact_dir / "diagnostics"
delivery_dir.mkdir(parents=True, exist_ok=True)
diagnostics_dir.mkdir(parents=True, exist_ok=True)

delivered = delivery_dir / original.name
retained = diagnostics_dir / original.name
shutil.copy2(original, retained)
shutil.copy2(original, delivered)

notices_src = pathlib.Path("THIRD_PARTY_NOTICES.md")
notices_dst = delivery_dir / "THIRD_PARTY_NOTICES.txt"
shutil.copyfile(notices_src, notices_dst)

checks = {
    "retainedBinaryMatchesBuild": sha256_file(retained) == build_id,
}
if not checks["retainedBinaryMatchesBuild"] or sha256_file(delivered) != build_id:
    raise SystemExit("Artifact copies do not match original build")

sys_name = platform.system()
if sys_name == "Linux":
    debug_file = diagnostics_dir / f"{binary_name}.debug"
    run([str(objcopy), "--only-keep-debug", str(original), str(debug_file)])
    run([str(objcopy), "--strip-all", str(delivered)])
    run([str(objcopy), f"--add-gnu-debuglink={debug_file}", str(delivered)])
    with tempfile.NamedTemporaryFile() as before, tempfile.NamedTemporaryFile() as after:
        run([str(objcopy), "-O", "binary", str(original), before.name])
        run([str(objcopy), "-O", "binary", str(delivered), after.name])
        checks["loadableImageSha256"] = sha256_file(before.name)
        checks["loadableImageUnchanged"] = sha256_file(after.name) == checks["loadableImageSha256"]
        if not checks["loadableImageUnchanged"]:
            raise SystemExit("Stripping changed the Linux loadable image")
elif sys_name == "Darwin":
    debug_bundle = diagnostics_dir / f"{binary_name}.dSYM"
    run(["xcrun", "dsymutil", str(original), "-o", str(debug_bundle)])
    run([str(objcopy), "--strip-all", str(delivered)])
    run(["codesign", "--force", "--sign", "-", str(delivered)])
    def mach_uuids(target):
        out = run(["xcrun", "dwarfdump", "--uuid", str(target)])
        return re.findall(r"UUID: ([A-Fa-f0-9-]+)", out)
    orig_ids = mach_uuids(original)
    debug_ids = mach_uuids(debug_bundle)
    deliv_ids = mach_uuids(delivered)
    if not orig_ids or orig_ids != debug_ids or orig_ids != deliv_ids:
        raise SystemExit("Mach-O/dSYM UUID mismatch")
    checks["matchingMachOUuids"] = orig_ids
else:
    pdbs = [f for f in executables[0].get("filenames", []) if f.endswith(".pdb")]
    if len(pdbs) != 1:
        raise SystemExit("Expected matching MSVC PDB in Cargo artifact metadata")
    shutil.copy2(pdbs[0], diagnostics_dir / pathlib.Path(pdbs[0]).name)
    run([str(objcopy), "--strip-all", str(delivered)])
    checks["pdbFromSameCargoArtifact"] = True

smoke_args = ["--mode", "detailed", "--limit", "4", "--prefix", "pkg", "alpha", "beta"]
before_out = run([str(retained), *smoke_args])
after_out = run([str(delivered), *smoke_args])
output_sha = hashlib.sha256(before_out.encode("utf-8")).hexdigest()
if hashlib.sha256(after_out.encode("utf-8")).hexdigest() != output_sha:
    raise SystemExit("Stripping changed CLI output")
checks["outputSha256"] = output_sha

def entry(path):
    return {
        "path": path.relative_to(artifact_dir).as_posix(),
        "bytes": path.stat().st_size,
        "sha256": sha256_file(path),
    }

git_head = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True)
git_status = subprocess.run(["git", "status", "--porcelain"], capture_output=True, text=True)
manifest = {
    "schema": 1,
    "buildId": build_id,
    "sourceRevision": git_head.stdout.strip() if git_head.returncode == 0 else "uncommitted",
    "sourceWorktreeChanges": [line for line in git_status.stdout.splitlines() if line],
    "rustc": rustc_vv,
    "hostTarget": host_target,
    "profile": "production",
    "package": package,
    "binary": binary_name,
    "features": features,
    "delivery": {
        "executable": entry(delivered),
        "thirdPartyNotices": entry(notices_dst),
    },
    "diagnostics": [
        entry(p) for p in sorted(diagnostics_dir.rglob("*")) if p.is_file()
    ],
    "verification": checks,
}

manifest_path = artifact_dir / "manifest.json"
manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
print(f"Packaged {package} ({host_target}) -> {artifact_dir}")
PY
