#!/usr/bin/env python3
"""Antigravity Stop hook checking whether Rust edits were verified via verify.sh."""

from __future__ import annotations

import datetime
import json
import os
import subprocess
import sys
from pathlib import Path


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
        rel = line[3:].strip().split(" -> ")[-1]
        p = repo / rel
        if p.exists():
            newest = max(newest, p.stat().st_mtime)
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


def main() -> None:
    try:
        payload = json.load(sys.stdin)
    except Exception:
        print(json.dumps({}))
        return

    if payload.get("continuationActive") is True:
        print(json.dumps({}))
        return

    if payload.get("terminationReason") != "NO_TOOL_CALL":
        print(json.dumps({}))
        return

    cwd = Path(payload.get("cwd") or os.getcwd())
    dirty_mtime = latest_dirty_mtime(cwd)
    if dirty_mtime is None:
        print(json.dumps({}))
        return

    pass_ts = last_pass_timestamp(cwd / "target" / "agent-metrics.jsonl")
    if pass_ts is not None and pass_ts >= dirty_mtime:
        print(json.dumps({}))
        return

    print(
        json.dumps(
            {
                "decision": "continue",
                "reason": (
                    "Unverifizierte Änderungen in crates/ oder Cargo.toml erkannt. "
                    "Bitte vor Abschluss `./scripts/verify.sh -p <crate>` (bzw. `--workspace`) "
                    "ausführen, bis `<promise>COMPLETE</promise>` erscheint."
                ),
            }
        )
    )


if __name__ == "__main__":
    main()
