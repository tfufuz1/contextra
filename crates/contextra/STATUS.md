# STATUS.md — `contextra`

> Kompaktes Live-Board. Lesen nach `AGENTS.md`. Details: `PLAN.md` (WP), `SPEC.md` (DEC), `API.md` (extern).

## 1. Gesamtstand
| Feld | Wert |
|---|---|
| Phase | Spezifikation auf MSA v3.1 (`docs/SPEC.md`, 2026-12-01) aktualisiert; Rückbau `R0.2`/`R0.3` & `D-28`-Umstellung in `R2.4` offen |
| Basis-HEAD | `a4dfa1e79` (MSA v3.1) |
| Letzter verifizierter Build/Test | Keiner in dieser Doku-Aktualisierung (`docs/SPEC.md` §0) |
| Aktive Blocker | `WP-02`/`WP-04` warten auf `contextra-engine` `R2.4` (`D-28`) |

## 2. Work-Package-Board
| WP | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| WP-01 | Rückbau `LicenseGate`, Profile & Erasure-Re-Exports (`R0.2`/`R0.3`) | TODO | – | `src/{lib,builder,boot}.rs`, `src/{collection,performance}_profile.rs` (del) | – | Profile, `with_license_gate` & `Erasure*` entfernen |
| WP-02 | Direktanbindung an `contextra-engine` (`R2.4`, `D-28`) | TODO | – | `Cargo.toml`, `src/{lib,builder,agent_memory,query_rewriter}.rs` | WP-01 | `contextra-db` → `contextra-engine`, `uuid` & `HashSet` entfernen |
| WP-03 | Interner UTF-8/Markdown/Code-Chunker (`D-32`) | TODO | – | `src/chunker.rs`, `src/lib.rs` | WP-02 | Chunker ≤ 300 LOC implementieren & testen |
| WP-04 | Integrationstest-Migration & Konsolidierung (`R2.4`, `R-9`) | TODO | – | `tests/*`, `Cargo.toml` | WP-02 | Kern-Tests aus `contextra-db/tests/` konsolidiert übernehmen |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [Principal Rust Engineer] [MSA v3.1]:` `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` und `AGENTS.md` für `contextra` auf `docs/SPEC.md` (MSA v3.1) ausgerichtet (`D-28`, `D-31`, `D-32`, `D-34`, `D-37`). Startpunkt ist `WP-01` in `R0.2`/`R0.3`.
