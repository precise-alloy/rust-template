"""Shared, fixture-tested measurements for survey.sh in rust-template.

Read-only helpers for periodic codebase health and consolidation sweeps.
Mirrors crates/rust-template/tests/hygiene.rs so the survey and the test gate
agree on what constitutes an extracted test file, a non-leaf root module, and a
module-map entry in AGENTS.md.
"""

import re

#: A `pub(crate)` declaration. Only the leading boundary is anchored because `)`
#: is a non-word character and a trailing `\b` would never match.
PUB_CRATE_RE = re.compile(r"\bpub\(crate\)")

#: A `#[cfg(test)]` attribute at the start of a line.
CFG_TEST_RE = re.compile(r"^[ \t]*#\[cfg\(test\)\]([ \t]*.*)$", re.M)

#: The item a trailing test block opens with: `mod tests {` or `mod tests;`.
TEST_MOD_RE = re.compile(r"^[ \t]*(?:pub(?:\([^)]*\))?[ \t]+)?mod[ \t]+\w+[ \t]*[;{]")


def is_extracted_test_file(path):
    """True for a file whose path indicates it holds only tests."""
    parts = path.replace("\\", "/").split("/")
    filename = parts[-1]
    return (
        "tests" in parts[:-1]
        or filename in ("tests.rs", "oracle_tests.rs")
        or filename.endswith("_tests.rs")
    )


def test_module_start(text):
    """Byte offset where a trailing `#[cfg(test)] mod ...` begins, or None."""
    for match in CFG_TEST_RE.finditer(text):
        same_line = match.group(1).strip()
        if same_line and not same_line.startswith("//"):
            if TEST_MOD_RE.match(same_line):
                return match.start()
            continue
        rest = text[match.end():]
        for line in rest.split("\n"):
            if not line.strip() or line.lstrip().startswith("//"):
                continue
            if TEST_MOD_RE.match(line):
                return match.start()
            break
    return None


def split_lines(path, text):
    """Return `(total, production, test)` physical line counts for a source file."""
    total = len(text.split("\n"))
    if is_extracted_test_file(path):
        return total, 0, total
    start = test_module_start(text)
    if start is None:
        return total, total, 0
    prod = len(text[:start].split("\n"))
    return total, prod, total - prod


def production_text(path, text):
    """Return the non-test portion of a source file (empty for extracted test files)."""
    if is_extracted_test_file(path):
        return ""
    start = test_module_start(text)
    return text if start is None else text[:start]


def count_pub_crate(text):
    """Count `pub(crate)` declarations in `text`."""
    return len(PUB_CRATE_RE.findall(text))


def expand_brace_pattern(pattern):
    """Expand `{a,b}` brace patterns used in AGENTS.md Section 2 module maps."""
    open_idx = pattern.find("{")
    if open_idx != -1:
        close_idx = pattern.find("}", open_idx)
        if close_idx != -1:
            prefix = pattern[:open_idx]
            suffix = pattern[close_idx + 1:]
            results = []
            for part in pattern[open_idx + 1:close_idx].split(","):
                results.extend(expand_brace_pattern(f"{prefix}{part}{suffix}"))
            return results
    return [pattern]


def ranked_file_rows(rows, limit=None):
    """Return size and inline-test rankings; 0 lists all, None keeps defaults."""
    if limit is not None and limit < 0:
        raise ValueError("file limit must be non-negative")
    largest = sorted(rows, reverse=True)
    inline = sorted(
        (row for row in rows if row[2] > 0 and row[1] > 0),
        key=lambda row: (-row[2], row[3]),
    )
    size_limit = 15 if limit is None else limit
    inline_limit = 12 if limit is None else limit
    return (
        largest[:size_limit] if size_limit else largest,
        inline[:inline_limit] if inline_limit else inline,
        len(inline),
    )


def ranked_churn(commits, line_counts, limit=12):
    """Rank existing paths by touches * lines / 100; 0 means all rows."""
    if limit < 0:
        raise ValueError("churn limit must be non-negative")
    rows = sorted(
        (
            (touches * line_counts[path] / 100, touches, line_counts[path], path)
            for path, touches in commits.items()
            if path in line_counts
        ),
        reverse=True,
    )
    return rows[:limit] if limit else rows
