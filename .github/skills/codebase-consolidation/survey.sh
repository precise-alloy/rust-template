#!/usr/bin/env bash
# Survey the workspace for consolidation and Google Rust Style Guide hygiene.
#
# Read-only: measures and reports, never edits files.
#
#   bash .github/skills/codebase-consolidation/survey.sh          # full survey
#   bash .github/skills/codebase-consolidation/survey.sh files    # one section
#
# Sections: gate functions files complexity duplication navigation churn suppressions debt
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

SECTION="${1:-all}"
want() { [[ "$SECTION" == "all" || "$SECTION" == "$1" ]]; }
hdr() { printf '\n\033[1m== %s ==\033[0m\n' "$1"; }

export SURVEY_DIR PYTHONDONTWRITEBYTECODE=1
SURVEY_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

rs_files() {
  find crates -type f -name '*.rs' | sed 's#^\./##' | sort
}

if want gate; then
  hdr "Gate"
  gate_failed=0
  cargo fmt --all --check >/dev/null 2>&1 \
    && echo "fmt      OK" || { echo "fmt      DIRTY"; gate_failed=1; }
  cargo clippy --workspace --all-targets --all-features --locked -- -D warnings >/dev/null 2>&1 \
    && echo "clippy   OK" || { echo "clippy   FAILING"; gate_failed=1; }
  if out=$(cargo test --workspace --locked 2>&1); then
    passed=$(grep -oE '[0-9]+ passed' <<<"$out" | awk '{s+=$1} END {print s+0}')
    echo "test     OK (${passed} passed)"
  else
    echo "test     FAILING"
    gate_failed=1
  fi
  if command -v rumdl >/dev/null 2>&1; then
    rumdl check . .github .ai >/dev/null 2>&1 \
      && echo "rumdl    OK" || { echo "rumdl    FAILING"; gate_failed=1; }
  fi
  if (( gate_failed )); then
    exit 1
  fi
fi

if want functions; then
  hdr "Largest functions (<=200 line budget enforced by clippy.toml)"
  python3 - <<'PY'
import os, pathlib, re, sys

sys.path.insert(0, os.environ['SURVEY_DIR'])
from survey_lib import is_extracted_test_file

files = sorted(
    p.as_posix()
    for p in pathlib.Path('crates').rglob('*.rs')
    if not is_extracted_test_file(p.as_posix())
)
FN = re.compile(r'^[ \t]*(?:pub(?:\([^)]*\))?[ \t]+)?(?:const[ \t]+)?fn[ \t]+([a-zA-Z0-9_]+)', re.M)

rows = []
for path in files:
    src = open(path, encoding='utf-8').read()
    for m in FN.finditer(src):
        brace = src.find('{', m.end())
        if brace == -1:
            continue
        depth, i = 0, brace
        while i < len(src):
            if src[i] == '{':
                depth += 1
            elif src[i] == '}':
                depth -= 1
                if depth == 0:
                    lines = src[m.start():i + 1].count('\n') + 1
                    line_no = src[:m.start()].count('\n') + 1
                    rows.append((lines, m.group(1), f'{path}:{line_no}'))
                    break
            i += 1

for lines, name, loc in sorted(rows, reverse=True)[:15]:
    print(f'    {lines:5} lines  {name:<30} {loc}')
print('-- clippy.toml enforces too-many-lines-threshold = 200 across all targets.')
PY
fi

if want files; then
  hdr "Largest source files (20 KB .rs cap / 2,000-line test cap)"
  python3 - <<'PY' || exit "$?"
import os, pathlib, sys

sys.path.insert(0, os.environ['SURVEY_DIR'])
from survey_lib import ranked_file_rows, split_lines

files = sorted(p.as_posix() for p in pathlib.Path('crates').rglob('*.rs'))
rows = []
byte_rows = []
for path in files:
    text = open(path, encoding='utf-8').read()
    total, prod, tests = split_lines(path, text)
    rows.append((total, prod, tests, path))
    byte_rows.append((os.path.getsize(path), total, path))

print('- workspace .rs file byte sizes (cap: 20,480 bytes):')
for size, total, path in sorted(byte_rows, reverse=True)[:15]:
    pct = size * 100 // 20480
    print(f'    {size:6} B ({pct:2}%)  {total:4} lines  {path}')

largest, inline, _ = ranked_file_rows(rows, None)
print('- largest files by line count (test cap: 2,000 lines):')
for total, prod, tests, path in largest[:12]:
    print(f'    {total:5} total ({prod:4} prod / {tests:4} test)  {path}')
PY
fi

if want complexity; then
  hdr "Complexity & interface surface"
  python3 - <<'PY'
import os, pathlib, re, sys

sys.path.insert(0, os.environ['SURVEY_DIR'])
from survey_lib import count_pub_crate, production_text

files = sorted(p.as_posix() for p in pathlib.Path('crates').rglob('*.rs'))
rows = []
for path in files:
    text = open(path, encoding='utf-8').read()
    prod = production_text(path, text)
    if not prod.strip():
        continue
    imports = len(re.findall(r'^use\s+', prod, re.M))
    pub_crate = count_pub_crate(prod)
    pub_items = len(re.findall(r'^\s*pub\s+(?:const\s+)?(?:fn|struct|enum|const|type)\b', prod, re.M))
    types = len(re.findall(r'\b(?:struct|enum)\s+\w+', prod))
    score = imports + pub_crate * 2 + pub_items * 2 + types
    rows.append((score, imports, pub_crate, pub_items, types, path))

print('    score  use  pub(crate)  pub  types  path')
for score, imports, pub_crate, pub_items, types, path in sorted(rows, reverse=True)[:12]:
    print(f'    {score:5}  {imports:3}  {pub_crate:10}  {pub_items:3}  {types:5}  {path}')
PY
fi

if want duplication; then
  hdr "Duplicate candidates"
  python3 - <<'PY'
import collections, difflib, hashlib, os, pathlib, re, sys

sys.path.insert(0, os.environ['SURVEY_DIR'])
from survey_lib import production_text

files = sorted(p.as_posix() for p in pathlib.Path('crates').rglob('*.rs'))
FN = re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?fn\s+([a-z_0-9]+)', re.M)

def body_at(src, start):
    depth, i, seen = 0, start, False
    while i < len(src):
        if src[i] == '{':
            depth += 1
            seen = True
        elif src[i] == '}':
            depth -= 1
            if seen and depth == 0:
                return src[start:i + 1]
        i += 1
    return src[start:]

def normalize(text):
    return re.sub(r'\s+', ' ', re.sub(r'//[^\n]*', '', text)).strip()

by_name = collections.defaultdict(list)
by_hash = collections.defaultdict(list)
for path in files:
    src = open(path, encoding='utf-8').read()
    prod = production_text(path, src)
    for m in FN.finditer(prod):
        norm = normalize(body_at(prod, m.start()))
        if len(norm) < 200:
            continue
        loc = f'{path}:{prod[:m.start()].count(chr(10)) + 1}'
        by_name[m.group(1)].append((loc, norm))
        by_hash[hashlib.sha1(norm.encode()).hexdigest()].append((loc, m.group(1)))

print('- IDENTICAL bodies:')
hits = [s for s in by_hash.values() if len(s) > 1]
for sites in hits:
    print(f'    {sites[0][1]}: ' + ', '.join(loc for loc, _ in sites))
if not hits:
    print('    none')

print('- NEAR-identical same-name functions (>=85% similar):')
near = 0
for name, sites in sorted(by_name.items()):
    for i in range(len(sites)):
        for j in range(i + 1, len(sites)):
            (loc_a, a), (loc_b, b) = sites[i], sites[j]
            if a == b:
                continue
            ratio = difflib.SequenceMatcher(None, a, b).ratio()
            if ratio >= 0.85:
                print(f'    {name} ({ratio:.0%}): {loc_a} <-> {loc_b}')
                near += 1
if not near:
    print('    none')
PY
fi

if want navigation; then
  hdr "Navigation & AGENTS.md module-map coverage"
  if cargo test --test hygiene agents_md_module_map_matches_workspace_sources --locked >/dev/null 2>&1 \
    && cargo test --test workflow --locked >/dev/null 2>&1; then
    echo "    AGENTS.md module map & workflow links: OK"
  else
    echo "    AGENTS.md module map or workflow links: DRIFT DETECTED (run: cargo test --test hygiene --test workflow)"
  fi
fi

if want churn; then
  hdr "Churn x size (last 6 months)"
  python3 - <<'PY'
import collections, os, subprocess, sys

sys.path.insert(0, os.environ['SURVEY_DIR'])
from survey_lib import ranked_churn

log = subprocess.run(['git', 'log', '--since=6 months ago', '--format=',
                      '--name-only', '--', 'crates', 'scripts'],
                     capture_output=True, text=True).stdout.split()
commits = collections.Counter(f for f in log if f.endswith(('.rs', '.sh', '.ps1')))
line_counts = {p: open(p, encoding='utf-8').read().count('\n') + 1
               for p in commits if os.path.exists(p)}
rows = ranked_churn(commits, line_counts, 12)
if rows:
    for score, touches, lines, path in rows:
        print(f'    {score:6.0f}  {touches:5} commits  {lines:5} lines  {path}')
else:
    print('    none')
PY
fi

if want suppressions; then
  hdr "Lint suppressions (ratcheted in tests/hygiene.rs)"
  rs_files | grep -vE '/tests/(hygiene|workflow)\.rs$' \
    | xargs grep -nE '^[ \t]*#!?\[allow\(' 2>/dev/null | sed 's/^/    /' || echo "    none"
fi

if want debt; then
  hdr "Debt markers & ignored tests"
  echo "- TODO/FIXME/XXX/HACK comments:"
  rs_files | grep -vE '/tests/(hygiene|workflow)\.rs$' \
    | xargs grep -nE '(//|/\*)[!/]?[ \t]*(TODO|FIXME|XXX|HACK)\b' 2>/dev/null \
    | sed 's/^/    /' || echo "    none"
  echo "- #[ignore]d tests (opt-in audits/probes):"
  rs_files | grep -vE '/tests/(hygiene|workflow)\.rs$' \
    | xargs grep -nE '^[ \t]*#\[ignore' 2>/dev/null | sed 's/^/    /' || echo "    none"
fi

echo
echo "Survey complete."
