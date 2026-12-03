@../AGENTS.md

# GEMINI.md — Antigravity & Gemini-CLI Projekt-Brücke (Contextra)

Kanonische Normen stehen ausschließlich in `AGENTS.md` (keine Duplikation).

- **Hooks:** `.agents/hooks.json`.
- **Maker-Checker:** Kritische Änderungen (Ring 0/1, WAL/LSM/MVCC, `unsafe`, Ports) in einer zweiten, frischen Sitzung anhand von `git diff` prüfen lassen.
- **Lokales RAG (`DirLock`):** Bei aktivem `contextra-local-dev` MCP-Server ausschließlich `contextra_dev_*`-Tools nutzen; sonst `./tools/local-llm/ctx-llm`.
- **Abschluss-Gate:** `./scripts/verify.sh -p <crate>` (bzw. `--workspace` bei `contextra-types`/`contextra-ports`) bis `<promise>COMPLETE</promise>`.
