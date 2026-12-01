# STATUS.md — `contextra-sys`

> Kompaktes Live-Board. Lesen nach `AGENTS.md`. Details: `PLAN.md` (WP), `SPEC.md` (DEC), `API.md` (extern).

## 1. Gesamtstand
| Feld | Wert |
|---|---|
| Phase | **R0.2 / R1.1 Pending** — Abgleich auf MSA v3.0/v3.1 (`D-27`, `D-30`, `TASKS.md` `T-01`) |
| Basis-HEAD | `9c751bad8` |
| Letzter verifizierter Build/Test | Keiner in dieser Doku-Aktualisierung (`docs/SPEC.md` §0) |
| Aktive Blocker | `WP-01` wartet auf Entkopplung von `contextra-db/src/volatile_vault.rs`; `WP-02` sequentiell nach `WP-01` wegen `lib.rs`/`error.rs` |

## 2. Work-Package-Board
| WP | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| WP-01 | Entfernung `vault.rs` & `mlock.rs` (`D-30`) | TODO | – | `src/vault.rs` (del), `src/mlock.rs` (del), `src/lib.rs`, `src/error.rs`, `tests/*`, `benches/*` | `R0.2` (`volatile_vault`) | `vault.rs`/`mlock.rs` nach `R0.2`-Freigabe löschen |
| WP-02 | `DirLock`, `write_atomic`, `sync_dir` & `PlatformCaps` (`D-27`/`T-01`) | TODO | – | `src/durability.rs`, `src/error.rs`, `src/lib.rs`, `Cargo.toml`, `tests/integration_tests.rs` | WP-01 | `DirLock` (`File::try_lock`, ohne Unlink) & `write_atomic` implementieren |
| WP-03 | Doku-Bereinigung `E-DOC-05` & `// SAFETY:`-Audit | TODO | – | `src/posix.rs`, `src/mmap.rs`, `src/acl_win32.rs` | – | `§7.7`-Referenzen ersetzen & Miri-Gate prüfen |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [Principal Rust Engineer] [MSA v3.0 / D-27, D-30]:` `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` und `AGENTS.md` gemäß `docs/SPEC.md` neu strukturiert.
- `[2026-12-01] [Principal Rust Engineer] [WP-02 / T-01]:` `contextra-durable-fs` wird nach Umsetzung von `WP-02` aufgelöst; `DirLock` darf die `.dirlock`-Datei beim `Drop` **nicht** löschen (`docs/SPEC.md` §3.2 `R-4`).
