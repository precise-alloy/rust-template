"""Fixture tests for survey_lib.py."""

import json
import pathlib
import shutil
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from survey_lib import (
    count_pub_crate,
    is_extracted_test_file,
    production_text,
    ranked_churn,
    ranked_file_rows,
    split_lines,
)


def check_pre_tool_use_hook():
    repo_root = pathlib.Path(__file__).resolve().parents[3]
    hooks = repo_root / "scripts" / "hooks"
    if sys.platform == "win32":
        command = ["pwsh", "-NoProfile", "-File", str(hooks / "pre-tool-use.ps1")]
    elif shutil.which("bash"):
        command = ["bash", str(hooks / "pre-tool-use.sh")]
    else:
        return
    cases = [
        (
            {"tool_name": "edit", "tool_input": {"old_str": "git reset --hard"}},
            "allow",
        ),
        (
            {"tool_name": "bash", "tool_input": {"command": "cargo test --locked"}},
            "allow",
        ),
        (
            {"tool_name": "bash", "tool_input": {"command": "git reset --hard HEAD~1"}},
            "deny",
        ),
        (
            {"tool_name": "bash", "tool_input": {"command": "git push origin main --force"}},
            "deny",
        ),
        (
            {"tool_name": "bash", "tool_input": {"command": "git clean -fd"}},
            "deny",
        ),
        (
            {"tool_name": "bash", "tool_input": {"command": "git commit -m wip --no-verify"}},
            "deny",
        ),
    ]
    for payload, expected in cases:
        res = subprocess.run(
            command,
            input=json.dumps(payload),
            capture_output=True,
            text=True,
            check=True,
        )
        decision = json.loads(res.stdout)["hookSpecificOutput"]["permissionDecision"]
        assert decision == expected, f"expected {expected} for {payload}, got {decision}"


def main():
    assert is_extracted_test_file("crates/rust-template/src/tests.rs")
    assert is_extracted_test_file("crates/rust-template/src/engine_tests.rs")
    assert is_extracted_test_file("crates/rust-template/tests/hygiene.rs")
    assert not is_extracted_test_file("crates/rust-template/src/engine.rs")

    with_accessor = """pub fn a() {}
#[cfg(test)]
/// Documented test-only helper.
pub(crate) fn helper() {}
pub fn b() {}
"""
    assert split_lines("crates/rust-template/src/lib.rs", with_accessor) == (5, 5, 0)
    assert count_pub_crate(production_text("crates/rust-template/src/lib.rs", with_accessor)) == 1

    with_trailing_mod = """pub fn a() {}
#[cfg(test)]
// Comment before test module
mod tests {
    #[test]
    fn t() {}
}
"""
    assert split_lines("crates/rust-template/src/foo.rs", with_trailing_mod) == (7, 1, 6)
    assert split_lines("src/tests.rs", "") == (0, 0, 0)
    assert split_lines("src/tests.rs", "a\nb") == (2, 0, 2)

    rows = [(100, 80, 20, "a.rs"), (200, 200, 0, "b.rs")]
    largest, inline, count = ranked_file_rows(rows)
    assert largest[0][3] == "b.rs"
    assert count == 1 and inline[0][3] == "a.rs"

    churn = ranked_churn({"a.rs": 5, "b.rs": 2}, {"a.rs": 100, "b.rs": 200})
    assert churn[0][3] == "a.rs"
    check_pre_tool_use_hook()
    print("survey_lib tests OK")


if __name__ == "__main__":
    main()
