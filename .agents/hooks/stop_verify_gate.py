#!/usr/bin/env python3
"""Stop hook checking whether Rust edits were verified via verify.sh.

Dual-protocol (Single Source of Truth für Antigravity und Claude Code):
- Antigravity: ``terminationReason``/``continuationActive`` -> ``{"decision": "continue"}``.
- Claude Code: ``hook_event_name == "Stop"``/``stop_hook_active`` -> ``{"decision": "block"}``.
"""

from __future__ import annotations

import datetime
import json
import os
import subprocess
import sys
from pathlib import Path

REASON = (
    "Unverifizierte Änderungen in crates/ oder Cargo.toml erkannt. "
    "Bitte vor Abschluss `./scripts/verify.sh -p <crate>` (bzw. `--workspace`) "
    "ausführen, bis `<promise>COMPLETE</promise>` erscheint — oder offen berichten, "
    "warum die Verifikation nicht lief (AGENTS.md Regel 9)."
)


def latest_dirty_mtime(repo: Path) -> float | None:
    try:
        res = subprocess.run(
            ["git", "-C", str(repo), "status", "--porcelain", "--", "crates/", "Cargo.toml"],
            capture_output=True,
            text=True,
            timeout=3,
            check=False,
        )
    except Exception:
        return None

    if res.returncode != 0 or not res.stdout.strip():
        return None

    newest = 0.0
    for line in res.stdout.splitlines():
        rel = line[3:].strip().split(" -> ")[-1].strip('"')
        p = repo / rel
        if p.is_file():
            newest = max(newest, p.stat().st_mtime)
        elif p.is_dir():
            for sub in p.rglob("*"):
                if sub.is_file():
                    newest = max(newest, sub.stat().st_mtime)
    return newest or None


def last_pass_timestamp(metrics_file: Path) -> float | None:
    if not metrics_file.is_file():
        return None
    last_ts = None
    try:
        for line in metrics_file.read_text(encoding="utf-8").splitlines():
            line = line.strip()
            if not line:
                continue
            row = json.loads(line)
            if row.get("status") == "PASS" and row.get("scope") != "context-only":
                ts_str = row.get("timestamp", "").replace("Z", "+00:00")
                last_ts = datetime.datetime.fromisoformat(ts_str).timestamp()
    except Exception:
        return None
    return last_ts


def needs_verification(cwd: Path) -> bool:
    dirty_mtime = latest_dirty_mtime(cwd)
    if dirty_mtime is None:
        return False
    pass_ts = last_pass_timestamp(cwd / "target" / "agent-metrics.jsonl")
    return not (pass_ts is not None and pass_ts >= dirty_mtime)


def handle_claude(payload: dict) -> None:
    # Endlosschleifen-Schutz: nach einer erzwungenen Fortsetzung nicht erneut blockieren.
    if payload.get("stop_hook_active") is True:
        return
    cwd = Path(os.environ.get("CLAUDE_PROJECT_DIR") or payload.get("cwd") or os.getcwd())
    if needs_verification(cwd):
        print(json.dumps({"decision": "block", "reason": REASON}, ensure_ascii=False))


def handle_antigravity(payload: dict) -> None:
    if payload.get("continuationActive") is True:
        print(json.dumps({}))
        return
    if payload.get("terminationReason") != "NO_TOOL_CALL":
        print(json.dumps({}))
        return
    cwd = Path(payload.get("cwd") or os.getcwd())
    if needs_verification(cwd):
        print(json.dumps({"decision": "continue", "reason": REASON}, ensure_ascii=False))
        return
    print(json.dumps({}))


def main() -> None:
    try:
        payload = json.load(sys.stdin)
    except Exception:
        payload = None

    if not isinstance(payload, dict):
        if "--claude" not in sys.argv:
            print(json.dumps({}))
        return

    if "--claude" in sys.argv or "hook_event_name" in payload:
        handle_claude(payload)
    else:
        handle_antigravity(payload)


if __name__ == "__main__":
    main()
