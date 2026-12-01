#!/usr/bin/env python3
"""Deterministic validator for Contextra .agents/ and .gemini/ configuration."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[4]
SKILLS_DIR = REPO_ROOT / ".agents" / "skills"
AGENTS_DIR = REPO_ROOT / ".agents" / "agents"
NAME_RE = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*$")
LINK_RE = re.compile(r"\[[^\]]+\]\((\./[^)]+)\)")
CODE_SCRIPT_RE = re.compile(r"\b(?:bash|sh|python3)\s+(\.agents/[^\s`\"']+)")


def parse_frontmatter(text: str) -> dict[str, str] | None:
    if not text.startswith("---\n"):
        return None
    end = text.find("\n---\n", 4)
    if end == -1:
        return None
    block = text[4:end]
    fields: dict[str, str] = {}
    current_key = None
    for line in block.splitlines():
        if not line.strip():
            continue
        if line[0].isspace() and current_key:
            fields[current_key] = (fields[current_key] + " " + line.strip()).strip()
        elif ":" in line:
            k, v = line.split(":", 1)
            current_key = k.strip()
            val = v.strip()
            fields[current_key] = "" if val in (">-", "|", ">", "|-") else val.strip("\"'")
    return fields


def validate_hooks(hooks_path: Path, errors: list[str]) -> None:
    try:
        data = json.loads(hooks_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        errors.append(f"Invalid JSON in {hooks_path.relative_to(REPO_ROOT)}: {exc}")
        return

    base_dir = hooks_path.parent
    for hook_name, spec in data.items():
        if not isinstance(spec, dict):
            continue
        for event, entries in spec.items():
            if event == "enabled" or not isinstance(entries, list):
                continue
            for entry in entries:
                handlers = entry.get("hooks", []) if isinstance(entry, dict) and "hooks" in entry else [entry]
                for handler in handlers:
                    if not isinstance(handler, dict):
                        continue
                    cmd = handler.get("command", "")
                    for match in re.finditer(r"(\./[^\s\"']+)", cmd):
                        rel = match.group(1)
                        if not (base_dir / rel).resolve().exists():
                            errors.append(
                                f"{hooks_path.relative_to(REPO_ROOT)} ({hook_name}.{event}): missing script '{rel}' (resolved from {base_dir.relative_to(REPO_ROOT)})"
                            )


def main() -> int:
    errors: list[str] = []

    for json_path in [
        REPO_ROOT / ".gemini" / "settings.json",
        REPO_ROOT / ".agents" / "skills.json",
    ]:
        if not json_path.is_file():
            errors.append(f"Missing required config: {json_path.relative_to(REPO_ROOT)}")
            continue
        try:
            json.loads(json_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            errors.append(f"Invalid JSON in {json_path.relative_to(REPO_ROOT)}: {exc}")

    hooks_path = REPO_ROOT / ".agents" / "hooks.json"
    if not hooks_path.is_file():
        errors.append("Missing required config: .agents/hooks.json")
    else:
        validate_hooks(hooks_path, errors)

    gemini_md = REPO_ROOT / ".gemini" / "GEMINI.md"
    if not gemini_md.is_file():
        errors.append("Missing .gemini/GEMINI.md")
    else:
        lines = gemini_md.read_text(encoding="utf-8").splitlines()
        if "@../AGENTS.md" not in lines:
            errors.append(".gemini/GEMINI.md must reference @../AGENTS.md")
        if len(lines) > 30:
            errors.append(f".gemini/GEMINI.md exceeds 30-line anti-bloat limit ({len(lines)} lines)")

    seen_names: set[str] = set()
    for skill_dir in sorted(SKILLS_DIR.iterdir()):
        if not skill_dir.is_dir():
            continue
        skill_md = skill_dir / "SKILL.md"
        if not skill_md.is_file():
            errors.append(f"Missing SKILL.md in {skill_dir.relative_to(REPO_ROOT)}")
            continue
        text = skill_md.read_text(encoding="utf-8")
        lines = text.splitlines()
        if len(lines) >= 500:
            errors.append(f"{skill_md.relative_to(REPO_ROOT)} has {len(lines)} lines (>= 500)")

        fm = parse_frontmatter(text)
        if not fm:
            errors.append(f"{skill_md.relative_to(REPO_ROOT)}: missing/invalid YAML frontmatter")
            continue

        name = fm.get("name", "")
        desc = fm.get("description", "")
        if not NAME_RE.match(name):
            errors.append(f"{skill_md.relative_to(REPO_ROOT)}: invalid kebab-case name '{name}'")
        if name != skill_dir.name:
            errors.append(f"{skill_md.relative_to(REPO_ROOT)}: name '{name}' != dir '{skill_dir.name}'")
        if name in seen_names:
            errors.append(f"Duplicate skill name: '{name}'")
        seen_names.add(name)
        if len(desc) < 20:
            errors.append(f"{skill_md.relative_to(REPO_ROOT)}: description too short")

        for match in LINK_RE.finditer(text):
            rel = match.group(1)
            target = (skill_dir / rel).resolve()
            if not target.exists():
                errors.append(f"{skill_md.relative_to(REPO_ROOT)}: broken relative link '{rel}'")

        for match in CODE_SCRIPT_RE.finditer(text):
            rel = match.group(1)
            if not (REPO_ROOT / rel).resolve().exists():
                errors.append(f"{skill_md.relative_to(REPO_ROOT)}: missing code-block script '{rel}'")

    seen_agents: set[str] = set()
    if AGENTS_DIR.is_dir():
        for agent_dir in sorted(AGENTS_DIR.iterdir()):
            if not agent_dir.is_dir():
                continue
            agent_md = agent_dir / "agent.md"
            if not agent_md.is_file():
                errors.append(f"Missing agent.md in {agent_dir.relative_to(REPO_ROOT)}")
                continue
            text = agent_md.read_text(encoding="utf-8")
            lines = text.splitlines()
            if len(lines) >= 500:
                errors.append(f"{agent_md.relative_to(REPO_ROOT)} has {len(lines)} lines (>= 500)")
            fm = parse_frontmatter(text)
            if not fm:
                errors.append(f"{agent_md.relative_to(REPO_ROOT)}: missing/invalid YAML frontmatter")
                continue
            name = fm.get("name", "")
            desc = fm.get("description", "")
            if not NAME_RE.match(name):
                errors.append(f"{agent_md.relative_to(REPO_ROOT)}: invalid kebab-case name '{name}'")
            if name != agent_dir.name:
                errors.append(f"{agent_md.relative_to(REPO_ROOT)}: name '{name}' != dir '{agent_dir.name}'")
            if name in seen_agents:
                errors.append(f"Duplicate agent name: '{name}'")
            seen_agents.add(name)
            if len(desc) < 20:
                errors.append(f"{agent_md.relative_to(REPO_ROOT)}: description too short")

    if errors:
        for err in errors:
            print(f"[FAIL] {err}", file=sys.stderr)
        return 1

    print(
        f"ok: {len(seen_names)} skills, {len(seen_agents)} agents, "
        ".gemini/settings.json, .agents/skills.json, .agents/hooks.json validated"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
