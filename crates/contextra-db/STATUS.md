# STATUS.md — `contextra-db`

> Kompaktes Live-Board. Lesen nach `AGENTS.md`. Details: `PLAN.md` (WP), `SPEC.md` (DEC), `API.md` (extern).

## 1. Gesamtstand
| Feld | Wert |
|---|---|
| Phase | **DEPRECATED / FROZEN** — Auflösung in Phase `R2.4` (`docs/SPEC.md` §3.2, `D-28`) |
| Basis-HEAD | `a4dfa1e79` (MSA v3.1) |
| Letzter verifizierter Build/Test | Keiner in dieser Doku-Aktualisierung (`docs/SPEC.md` §0) |
| Aktive Blocker | Wartet auf Abschluss von `R2.1`–`R2.3` vor Ausführung von `R2.4` (`D-28`) |

## 2. Work-Package-Board
| WP | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| WP-01 | Test-Triage & Migration nach `crates/contextra/tests/` | TODO | – | `tests/*`, `ext:crates/contextra/tests/*` | – | Erhaltenswerte Tests in `R2.4` sichten und konsolidiert verschieben |
| WP-02 | Konsumenten auf `contextra-engine` umhängen | TODO | – | `ext:crates/contextra/*`, `ext:crates/contextra-bench/*` | WP-01 | `contextra-db`-Imports durch `contextra-engine` ersetzen |
| WP-03 | `crates/contextra-db/` entfernen (`git rm -r`) | TODO | – | `crates/contextra-db/*` (del), `ext:Cargo.toml`, `ext:capabilities.toml` | WP-01, WP-02 | Crate löschen & Workspace-CI grün fahren |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [Principal Rust Engineer] [MSA v3.1 / D-28]:` `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` und `AGENTS.md` auf MSA v3.1 (`D-28`: Crate-Auflösung in `R2.4`) ausgerichtet. **Keine neuen Features mehr in `contextra-db` implementieren.**
