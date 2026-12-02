#!/usr/bin/env python3
"""PreToolUse hook enforcing Human-in-the-Loop on irreversible commands.

Dual-protocol (Single Source of Truth für Antigravity und Claude Code):
- Antigravity: Payload mit ``toolCall`` (``run_command``/``CommandLine``) ->
  ``{"decision": "allow" | "force_ask"}``.
- Claude Code: Payload mit ``hook_event_name``/``tool_name`` (``Bash``/``command``) ->
  ``hookSpecificOutput.permissionDecision = "ask"`` bzw. leere Ausgabe (keine Meinung).
"""

from __future__ import annotations

import json
import re
import sys

HITL_PATTERNS = [
    (re.compile(r"\bgit\s+push\b.*(--force|-f\b)"), "Force-push erfordert explizite Nutzerfreigabe (AGENTS.md §4)."),
    (re.compile(r"\bgit\s+reset\s+--hard\b"), "git reset --hard verwirft ungesicherte Änderungen (AGENTS.md §4)."),
    (re.compile(r"\bgit\s+clean\b.*-[a-zA-Z]*f"), "git clean -f löscht untracked Dateien unwiderruflich."),
    (re.compile(r"\bgit\s+(checkout|restore)\s+(--\s+)?\.(\s|$)"), "Verwerfen des Working Trees erfordert explizite Nutzerfreigabe (AGENTS.md §4)."),
    (re.compile(r"(^|[\s;&|])sudo\s+"), "Systemeingriffe mit sudo erfordern explizite Nutzerfreigabe."),
    (re.compile(r"\brm\s+(-[a-zA-Z]+\s+)*-[a-zA-Z]*[rR][a-zA-Z]*\s+(-[a-zA-Z]+\s+)*[\"']?(/|~|\$HOME|\$\{HOME\})"), "Destruktiver rm -r auf absoluten/Home-Pfad erkannt."),
]


def match_reason(cmd: str) -> str | None:
    for pattern, reason in HITL_PATTERNS:
        if pattern.search(cmd):
            return reason
    return None


def handle_claude(payload: dict) -> None:
    if payload.get("tool_name") != "Bash":
        return
    cmd = (payload.get("tool_input") or {}).get("command", "") or ""
    reason = match_reason(cmd)
    if reason is None:
        return
    print(
        json.dumps(
            {
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "ask",
                    "permissionDecisionReason": reason,
                }
            },
            ensure_ascii=False,
        )
    )


def handle_antigravity(payload: dict) -> None:
    tool_call = payload.get("toolCall") or {}
    if tool_call.get("name") != "run_command":
        print(json.dumps({"decision": "allow"}))
        return
    cmd = (tool_call.get("args") or {}).get("CommandLine", "") or ""
    reason = match_reason(cmd)
    if reason is not None:
        print(json.dumps({"decision": "force_ask", "reason": reason}, ensure_ascii=False))
        return
    print(json.dumps({"decision": "allow"}))


def main() -> None:
    try:
        payload = json.load(sys.stdin)
    except Exception:
        payload = None

    if not isinstance(payload, dict):
        # Unlesbare Eingabe: keine Meinung äußern (Claude Code) bzw. allow (Antigravity).
        if "--claude" not in sys.argv:
            print(json.dumps({"decision": "allow"}))
        return

    if "--claude" in sys.argv or "hook_event_name" in payload:
        handle_claude(payload)
    else:
        handle_antigravity(payload)


if __name__ == "__main__":
    main()
