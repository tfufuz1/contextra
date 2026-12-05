@AGENTS.md

# CLAUDE.md — Claude-Code-Brücke (Contextra)

Kanonische Projektregeln stehen ausschließlich in `AGENTS.md` (oben importiert; keine Duplikation).

- **Leseweg:** `crates/<crate>/AGENTS.md` → `crates/<crate>/PLAN.md` → Paket in `/TASKS.md` → `docs/SPEC.md` §0 (nur betroffene Abschnitte per `rg`/`sed -n` lesen).
- **Hooks:** `.claude/settings.json` ruft `.agents/hooks/*.py --claude`.
- **Ohne Subagenten:** Subagenten sind in diesem Repo per `permissions.deny` (`Agent`) abgeschaltet. Große Ausgaben (Tests, Logs, Suchen) mit `rg`/`head`/`tail` filtern statt vollständig zu laden.
- **Lokales RAG (`DirLock`):** `.mcp.json` registriert `contextra-local-dev`; hält Antigravity den Lock, startet er hier nicht — dann kein paralleles `ctx-llm`, sondern `rg`.
- **Kontext-Hygiene:** Ab ~60 % Kontextauslastung Zwischenstand in `PROGRESS.log`, `KNOWLEDGE.md` oder `TASKS.md` sichern und mit frischem Kontext fortsetzen.
- **Verifikation:** Jede Änderung vor Abschluss über `./scripts/verify.sh -p <crate>` (bzw. `--workspace` bei `types`/`ports`) prüfen; Fertig-Signal `<promise>COMPLETE</promise>` gilt nur bei Exit-Code `0`.
- **Toolchain:** `rust-toolchain.toml` pinnt `1.89.0` (Standard); `RUSTUP_TOOLCHAIN=stable` nur als Sandbox-Fallback verwenden und im Bericht ausweisen.

## Befehle

- Gate: `./scripts/verify.sh -p <crate>` (`--workspace` bei types/ports); nur Exit 0 zählt.
- Einzeltest: `cargo test -p <crate> --locked <name>`
- Lint: `cargo clippy -p <crate> --no-deps --all-targets -- -D warnings`

## Architektur

- Ringe und erlaubte Abhängigkeiten: `capabilities.toml`; neue Kanten nach AGENTS.md Regel 2.
- `unsafe` nur in `contextra-sys`/`contextra-simd`.
- Schreibpfade: Temp → `write_all` → `sync_all` → `rename` → `sync_dir`; Durability-Änderungen brauchen Fault-Injection-Test.
- Persistenzformate nur mit Migration, Fixture und Kompatibilitätstest.
