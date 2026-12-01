@../AGENTS.md

# GEMINI.md — Antigravity & Gemini-CLI Projekt-Brücke (Contextra)

Kanonische Normen stehen ausschließlich in `AGENTS.md` (keine Duplikation).

- **Skills & Hooks (Single Source of Truth):** `.agents/skills/*/SKILL.md` (via `.agents/skills.json`) und `.agents/hooks.json`.
- **Subagenten & Maker-Checker:** Kritische Änderungen (Ring 0/1, WAL/LSM/MVCC, `unsafe`, Ports) über `invoke_subagent` (`research`, Fresh Context) gemäß `contextra-adversarial-review` prüfen.
- **Lokales RAG (`DirLock`):** Bei aktivem `contextra-local-dev` MCP-Server ausschließlich `contextra_dev_*`-Tools nutzen; sonst `./tools/local-llm/ctx-llm`.
- **Abschluss-Gate:** `./scripts/verify.sh -p <crate>` (bzw. `--workspace` bei `contextra-types`/`contextra-ports`) bis `<promise>COMPLETE</promise>`.
