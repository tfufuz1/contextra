---
name: contextra-skill-engineering
description: >-
  Use this skill when creating, auditing, refactoring, or pruning Contextra
  skills (.agents/skills/), lifecycle hooks (.agents/hooks.json), or .gemini
  configurations, or when running progression testing after model upgrades.
---

# Contextra Skill-Engineering & Progression Testing

Basiert auf Three-Tier Progressive Disclosure (Anthropic), Minimal-Context-Prinzip (ETH Zurich arXiv:2602.11988) und evidenzbasierter Skill-Revision (`SkillRevise`/`CODESKILL`).

## 1. Drei-Stufen-Architektur (Pflicht)

1. **Tier 1 (Discovery, YAML Frontmatter):** Nur `name` (`kebab-case`) und `description` (3. Person, klare Trigger-Keywords, keine Überschneidung mit anderen Skills).
2. **Tier 2 (`SKILL.md` Body):** Strikt **< 500 Zeilen** (Ziel ≤ 80 Zeilen). Nur projekt-spezifische SOPs, Invarianten und Validierungsschritte — kein allgemeines Rust-Wissen wiederholen.
3. **Tier 3 (`scripts/`, `references/`):** Deterministische Skripte statt Prosa-Anleitungen; Referenzen maximal **eine Ebene tief** verlinken.

## 2. Anti-Bloat & Single Source of Truth

- `AGENTS.md` bleibt die einzige kanonische Normquelle (`<= 150` Zeilen in `verify.sh`).
- `.gemini/GEMINI.md` referenziert `@../AGENTS.md` ohne Textduplikation.
- `CLAUDE.md` importiert `@AGENTS.md`; `.claude/skills` ist ein Symlink auf `.agents/skills`, `.claude/agents/*.md` sind aus `.agents/agents/` generiert. Hooks unter `.agents/hooks/` sprechen beide Protokolle (Antigravity + Claude Code via `--claude`).
- Jede neue `KNOWLEDGE.md`-Erkenntnis wird nur dann zum Skill/Hook, wenn sie wiederkehrend ist und nicht bereits durch `Cargo.toml`/`clippy.toml`/`verify.sh` erzwungen wird.

## 3. Deterministisches Audit (Tier-3 Helper)

Nach jeder Änderung an `.agents/`, `.gemini/` oder `.claude/` ausführen:

```bash
python3 .agents/skills/contextra-skill-engineering/scripts/audit_skills.py
python3 .agents/skills/contextra-skill-engineering/scripts/sync_claude_bridge.py          # .claude/ regenerieren
python3 .agents/skills/contextra-skill-engineering/scripts/sync_claude_bridge.py --check  # Drift-Gate
```

Und anschließend `./scripts/verify.sh --context-only` mit `<promise>COMPLETE</promise>` bestätigen.
