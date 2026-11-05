#!/usr/bin/env bash
# Deterministic PreToolUse guardrail hook for AI agents.
#
# Parses the hook JSON payload from stdin, inspects only shell/terminal tool
# invocations (ignoring file edits/reads/searches so documentation mentioning
# git commands is never falsely blocked), and denies destructive git operations
# or gate bypasses.
set -euo pipefail

export HOOK_PAYLOAD
HOOK_PAYLOAD="$(cat || true)"

python3 - <<'INNER_PY'
import json, os, re, sys

raw = os.environ.get("HOOK_PAYLOAD", "").strip()

def allow():
    print(json.dumps({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "allow",
        }
    }))
    sys.exit(0)

def deny(reason):
    print(json.dumps({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": reason,
        }
    }))
    sys.exit(0)

if not raw:
    allow()

try:
    data = json.loads(raw)
except json.JSONDecodeError:
    allow()

if not isinstance(data, dict):
    allow()

tool_name = str(
    data.get("tool_name")
    or data.get("toolName")
    or data.get("tool")
    or data.get("name")
    or ""
).lower()

shell_tools = {"", "bash", "sh", "pwsh", "powershell", "execute", "run_in_terminal", "terminal", "shell"}
if tool_name and tool_name not in shell_tools:
    allow()

tool_input = data.get("tool_input") or data.get("toolInput") or data.get("input") or data.get("arguments") or data
if isinstance(tool_input, str):
    try:
        tool_input = json.loads(tool_input)
    except json.JSONDecodeError:
        tool_input = {"command": tool_input}

command = ""
if isinstance(tool_input, dict):
    command = str(tool_input.get("command") or tool_input.get("cmd") or tool_input.get("script") or "")

if not command:
    allow()

rules = [
    (r"\bgit\s+reset\s+--hard\b", "Blocked destructive command: hard git reset is prohibited by workspace guardrails."),
    (r"\bgit\s+push\s+(?:[^\n;]*\s+)?(--force|-f)\b", "Blocked destructive command: force-pushing is prohibited by workspace guardrails."),
    (r"\bgit\s+clean\s+-[a-zA-Z]*f", "Blocked destructive command: untracked git clean is prohibited by workspace guardrails."),
    (r"\bgit\s+(commit|push)\b[^\n;]*--no-verify\b", "Blocked gate bypass: skipping git hooks is prohibited by workspace guardrails."),
]

for pattern, message in rules:
    if re.search(pattern, command):
        deny(message)

allow()
INNER_PY
