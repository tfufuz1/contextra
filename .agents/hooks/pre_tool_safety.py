#!/usr/bin/env python3
"""Antigravity PreToolUse hook enforcing Human-in-the-Loop on irreversible commands."""

from __future__ import annotations

import json
import re
import sys

HITL_PATTERNS = [
    (re.compile(r"\bgit\s+push\b.*(--force|-f\b)"), "Force-push erfordert explizite Nutzerfreigabe (AGENTS.md §4)."),
    (re.compile(r"\bgit\s+reset\s+--hard\b"), "git reset --hard verwirft ungesicherte Änderungen (AGENTS.md §4)."),
    (re.compile(r"\bgit\s+clean\b.*-[a-zA-Z]*f"), "git clean -f löscht untracked Dateien unwiderruflich."),
    (re.compile(r"(^|\s)sudo\s+"), "Systemeingriffe mit sudo erfordern explizite Nutzerfreigabe."),
    (re.compile(r"\brm\s+-rf\s+(/|~|\$HOME)\b"), "Destruktiver rm -rf Pfad erkannt."),
]


def main() -> None:
    try:
        payload = json.load(sys.stdin)
    except Exception:
        print(json.dumps({"decision": "allow"}))
        return

    tool_call = payload.get("toolCall") or {}
    if tool_call.get("name") != "run_command":
        print(json.dumps({"decision": "allow"}))
        return

    cmd = (tool_call.get("args") or {}).get("CommandLine", "")
    for pattern, reason in HITL_PATTERNS:
        if pattern.search(cmd):
            print(json.dumps({"decision": "force_ask", "reason": reason}))
            return

    print(json.dumps({"decision": "allow"}))


if __name__ == "__main__":
    main()
