#!/usr/bin/env python3
"""Erzeugt die Claude-Code-Brücke aus der tool-neutralen `.agents/`-Quelle.

Single Source of Truth bleibt `.agents/`:
- `.agents/agents/<name>/agent.md` -> `.claude/agents/<name>.md` (Tool-Namen gemappt, Body 1:1)
- `.agents/skills/`                -> `.claude/skills` (Symlink)

Nutzung:
    python3 .agents/skills/contextra-skill-engineering/scripts/sync_claude_bridge.py          # schreiben
    python3 .agents/skills/contextra-skill-engineering/scripts/sync_claude_bridge.py --check  # Drift prüfen (Exit 1)
"""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[4]
SRC_AGENTS = REPO_ROOT / ".agents" / "agents"
DST_AGENTS = REPO_ROOT / ".claude" / "agents"
SKILLS_LINK = REPO_ROOT / ".claude" / "skills"
SKILLS_TARGET = Path("..") / ".agents" / "skills"

# Antigravity-Toolnamen -> Claude-Code-Toolnamen (Reihenfolge stabil halten).
TOOL_MAP: dict[str, list[str]] = {
    "read_file": ["Read", "Grep", "Glob"],
    "run_command": ["Bash"],
    "edit_file": ["Edit"],
    "write_file": ["Write"],
    "update_steps": [],  # Claude Code verwaltet Todos eigenständig
}

HEADER = "<!-- GENERIERT aus .agents/agents/{name}/agent.md via sync_claude_bridge.py — nicht direkt editieren. -->\n"


def parse_agent(text: str) -> tuple[dict[str, object], str]:
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        raise ValueError("fehlende YAML-Frontmatter")
    end = next((i for i in range(1, len(lines)) if lines[i].strip() == "---"), None)
    if end is None:
        raise ValueError("nicht geschlossene YAML-Frontmatter")

    fm: dict[str, object] = {}
    key: str | None = None
    folded: list[str] = []
    tools: list[str] = []
    for raw in lines[1:end]:
        if not raw.strip():
            continue
        if not raw.startswith((" ", "\t")):
            key, _, val = raw.partition(":")
            key = key.strip()
            val = val.strip()
            if val in (">-", ">", "|", "|-"):
                folded = []
                fm[key] = folded
            elif val:
                fm[key] = val
            continue
        item = raw.strip()
        if key == "tools" and item.startswith("- "):
            tools.append(item[2:].strip())
        elif isinstance(fm.get(key or ""), list):
            folded.append(item)
    for k, v in list(fm.items()):
        if isinstance(v, list):
            fm[k] = " ".join(v)
    fm["tools"] = tools
    body = "\n".join(lines[end + 1 :]).lstrip("\n")
    return fm, body


def render(name: str, fm: dict[str, object], body: str) -> str:
    claude_tools: list[str] = []
    for t in fm.get("tools", []):  # type: ignore[union-attr]
        if t not in TOOL_MAP:
            raise ValueError(f"unbekanntes Tool '{t}' — TOOL_MAP ergänzen")
        for ct in TOOL_MAP[t]:
            if ct not in claude_tools:
                claude_tools.append(ct)
    desc = str(fm.get("description", "")).strip()
    out = [
        "---",
        f"name: {name}",
        f"description: {json.dumps(desc, ensure_ascii=False)}",
    ]
    if claude_tools:
        out.append(f"tools: {', '.join(claude_tools)}")
    out.append("model: inherit")
    out.append("---")
    return "\n".join(out) + "\n" + HEADER.format(name=name) + "\n" + body.rstrip("\n") + "\n"


def main() -> int:
    check = "--check" in sys.argv
    problems: list[str] = []
    expected: dict[Path, str] = {}

    for agent_dir in sorted(p for p in SRC_AGENTS.iterdir() if p.is_dir()):
        src = agent_dir / "agent.md"
        try:
            fm, body = parse_agent(src.read_text(encoding="utf-8"))
        except ValueError as exc:
            problems.append(f"{src.relative_to(REPO_ROOT)}: {exc}")
            continue
        name = str(fm.get("name", ""))
        if name != agent_dir.name:
            problems.append(f"{src.relative_to(REPO_ROOT)}: name '{name}' != dir '{agent_dir.name}'")
            continue
        try:
            expected[DST_AGENTS / f"{name}.md"] = render(name, fm, body)
        except ValueError as exc:
            problems.append(f"{src.relative_to(REPO_ROOT)}: {exc}")

    stale = sorted(set(DST_AGENTS.glob("*.md")) - set(expected)) if DST_AGENTS.is_dir() else []

    if check:
        for path, content in expected.items():
            if not path.is_file() or path.read_text(encoding="utf-8") != content:
                problems.append(f"Drift: {path.relative_to(REPO_ROOT)} ist nicht synchron")
        for path in stale:
            problems.append(f"Verwaist: {path.relative_to(REPO_ROOT)} hat keine Quelle in .agents/agents/")
        if not (SKILLS_LINK.is_symlink() and Path(os.readlink(SKILLS_LINK)) == SKILLS_TARGET):
            problems.append(f".claude/skills muss Symlink auf {SKILLS_TARGET} sein")
    else:
        if problems:
            pass
        else:
            DST_AGENTS.mkdir(parents=True, exist_ok=True)
            for path, content in expected.items():
                path.write_text(content, encoding="utf-8")
            for path in stale:
                path.unlink()
            if SKILLS_LINK.is_symlink() or not SKILLS_LINK.exists():
                if SKILLS_LINK.is_symlink():
                    SKILLS_LINK.unlink()
                SKILLS_LINK.symlink_to(SKILLS_TARGET, target_is_directory=True)
            else:
                problems.append(".claude/skills existiert als echtes Verzeichnis — bitte manuell prüfen")

    if problems:
        for p in problems:
            print(f"[FAIL] {p}", file=sys.stderr)
        return 1
    mode = "geprüft" if check else "synchronisiert"
    print(f"ok: {len(expected)} Agenten + Skills-Symlink {mode} (.claude/)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
