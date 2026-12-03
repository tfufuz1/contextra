@AGENTS.md

# CLAUDE.md — Claude-Code-Brücke (Contextra)

Kanonische Projektregeln stehen ausschließlich in `AGENTS.md` (oben importiert; keine Duplikation).

- **Leseweg:** `crates/<crate>/AGENTS.md` → `TASKS.md` → `PLAN.md` → `docs/SPEC.md` §0 (nur betroffene Abschnitte per `rg`/`sed -n` lesen).
- **Hooks:** `.claude/settings.json` ruft `.agents/hooks/*.py --claude`.
- **Maker-Checker (ohne Subagenten):** Subagenten sind in diesem Repo per `permissions.deny` (`Agent`) abgeschaltet. Kritische Änderungen (Ring 0/1, WAL/LSM/MVCC, `unsafe`, Ports) vor Abschluss in einer **zweiten, frischen Claude-Sitzung** prüfen lassen: Diff via `git diff` übergeben (Prüfpunkte: Zero-Panic, Snapshot-Sichtbarkeit, Crash-/Durability-Tests, `unsafe` nur auf Inseln, Formatmigration), Befunde zurücktragen. Große Ausgaben (Tests, Logs, Suchen) mit `rg`/`head`/`tail` filtern statt vollständig zu laden.
- **Lokales RAG (`DirLock`):** `.mcp.json` registriert `contextra-local-dev`; hält Antigravity den Lock, startet er hier nicht — dann kein paralleles `ctx-llm`, sondern `rg`.
- **Kontext-Hygiene:** Ab ~60 % Kontextauslastung Zwischenstand in `PROGRESS.log`, `KNOWLEDGE.md` oder Crate-`TASKS.md` sichern und mit frischem Kontext fortsetzen.
- **Verifikation:** Jede Änderung vor Abschluss über `./scripts/verify.sh -p <crate>` (bzw. `--workspace` bei `types`/`ports`) prüfen; Fertig-Signal `<promise>COMPLETE</promise>` gilt nur bei Exit-Code `0`.
- **Toolchain:** `rust-toolchain.toml` pinnt `1.89.0` (Standard); `RUSTUP_TOOLCHAIN=stable` nur als Sandbox-Fallback verwenden und im Bericht ausweisen.
