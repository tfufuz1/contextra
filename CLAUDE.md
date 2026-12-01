@AGENTS.md

# CLAUDE.md — Claude-Code-Hinweis (Contextra)

Kanonische Projektregeln stehen ausschließlich in `AGENTS.md` (ab Claude Code ≥ 2.1.281 mit Einstellung `claude-md-and-agents-md` geladen).

- **Leseweg:** `crates/<crate>/AGENTS.md` → `TASKS.md` → `PLAN.md` → `docs/SPEC.md` §0 (nur betroffene Abschnitte per `rg`/`sed -n` lesen).
- **Kontext-Hygiene:** Ab ~60 % Kontextauslastung Zwischenstand in `PROGRESS.log`, `KNOWLEDGE.md` oder Crate-`TASKS.md` sichern und mit frischem Kontext fortsetzen.
- **Verifikation:** Jede Änderung vor Abschluss über `./scripts/verify.sh -p <crate>` (bzw. `--workspace` bei `types`/`ports`) prüfen; Fertig-Signal `<promise>COMPLETE</promise>` gilt nur bei Exit-Code `0`.
- **Toolchain:** `rust-toolchain.toml` pinnt `1.89.0` (Standard); `RUSTUP_TOOLCHAIN=stable` nur als Sandbox-Fallback verwenden und im Bericht ausweisen.
