# STATUS.md — `contextra-engine`

> Kompaktes Live-Board. Lesen nach `AGENTS.md`. Details: `PLAN.md` (WP), `SPEC.md` (DEC), `API.md` (extern).

## 1. Gesamtstand
| Feld | Wert |
|---|---|
| Phase | Spezifikation auf MSA v3.1 (`docs/SPEC.md`, 2026-12-01) aktualisiert; Umsetzung entlang `R0`–`R2.4` offen |
| Basis-HEAD | `a4dfa1e79` (MSA v3.1) |
| Letzter verifizierter Build/Test | Keiner in dieser Doku-Aktualisierung (`docs/SPEC.md` §0: statische Prüfung Stand `2026-12-01`) |
| Aktive Blocker | `B-01` Index-Port-Idempotenz in `vector`/`text`/`graph` (`DEC-15`) · `B-02` `DurabilityOutcomeUnknown` in `contextra-types`/`store` (`R-6`) · `B-03` `capabilities.toml`-Sync bei Dep-Bereinigung |
| Offene Folgeaufgaben | `F-01` `commit-v2`-Flag nach Default-Flip entfernen · `F-02` `chunker` bei Konsolidierung nach `contextra` verschieben (`D-32`) |

## 2. Work-Package-Board
| WP | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| WP-00a | Dep-/Feature-Hygiene & Test-Konsolidierung (`R0.1`/`R0.2`) | TODO | – | `Cargo.toml`, `tests/` | – | `bincode`, ungenutzte Deps, `experimental-diskann`, `edge-reinforcement-learning` entfernen; `autotests = false` |
| WP-00b | Rückbau Erasure & `D-34` Lebenszyklus (`R0.3`) | TODO | – | `lib.rs`, `lifecycle.rs`, `collections.rs`, `maintenance.rs`, `erasure/*` (del) | WP-00a | `erasure/*` & `LicenseGate` entfernen; `delete`/`drop_collection`/`compact` nach `§5` |
| WP-01 | Charakterisierungstests (rot) | TODO | – | `tests/wp01_recovery_and_commit.rs` | WP-00a | Rote Repro-Tests für Recovery/Compensation schreiben |
| WP-02 | `TxAllocator`, Intent v2, Flag `commit-v2` | TODO | – | `tx_alloc.rs`, `recovery.rs`, `intent.rs`, `collection/*` | WP-00b | Allocator + Intent v2 + Shims implementieren |
| WP-03 | `reconcile_intents` & `restore_checkpoint` | TODO | – | `recovery.rs`, `cleanup.rs`, `lifecycle.rs`, `maintenance.rs` | WP-01, WP-02 | Fail-closed Recovery + deterministischen Index-Rebuild bauen |
| WP-04 | Staging-Härtung (`parking_lot`) | TODO | – | `transaction/db_transaction*.rs` | WP-02 | `std::sync::Mutex` → `parking_lot::Mutex` |
| WP-05 | Commit v2 & `finalize.rs` | TODO | – | `finalize.rs`, `db_transaction_commit.rs`, `crud/*`, `compensating_actions.rs` (del) | WP-01, WP-03, WP-04 | Port-Idempotenz prüfen (`B-01`), 1-Commit-Pfad bauen |
| WP-06 | Einheitlicher `TenantId(0)`-Keyspace (`D-37`) | TODO | – | `recovery.rs`, `lifecycle.rs`, `collections.rs`, `lib.rs`, `tests/wp06_*.rs` | WP-03 | `collections`-Registry vereinen, Legacy-`t:0:`-Migration |
| WP-08 | Worker-Lebenszyklus (`DEC-16`) | TODO | – | `collections.rs`, `background_workers/*`, `tests/wp08_*.rs` | WP-06 | Doppelten Expiry-Worker entfernen |
| WP-09 | Manifest- & Doku-Hygiene | TODO | – | `Cargo.toml`, `lib.rs`, `tx_alloc.rs`, `AGENTS.md`, `ext:capabilities.toml` | WP-05, WP-08 | Shims entfernen, `capabilities.toml` abgleichen |
| WP-10 | Store-Commit-Zähler & Bench | TODO | – | `tests/wp10_*.rs`, `ext:contextra-bench/...` | WP-05 | 1 Commit pro `insert` verifizieren |
| WP-11 | Panic-Ratchet (`R-1`) | TODO | – | `transaction/*`, `lifecycle.rs`, `collections.rs`, `maintenance.rs` | WP-09, WP-10 | Produktions-Panics auf 0 senken |
| WP-12 | Lock- & `Send+Sync`-Verifikation | TODO | – | `tests/wp12_concurrency.rs` | WP-01 | Timeout-, Loom- & `Send+Sync`-Tests |
| WP-13 | Hybrid-Hot-Path & `FilterIndex` (`§7.2`) | TODO | – | `filter_index.rs`, `collection/mod.rs`, `crud/*`, `search/hybrid/*`, `fusion.rs` | WP-05, WP-06 | `RoaringBitmap`-Filter, `PinGuard`, `Vector ∥ Text`, RRF, 1× Hydration |
| WP-14 | Engine-Hygiene (`§7.2.6`) | TODO | – | `auto_extraction.rs`, `relate.rs`, `collection/mod.rs` | WP-13 | `AutoExtractionState` auf `Collection`, 1-Tx-`relate_*` |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [Principal Rust Engineer] [MSA v3.1]:` Alle 5 Spec-Dateien (`API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md`, `AGENTS.md`) von Stand `2026-11-30` auf `docs/SPEC.md` (MSA v3.1) umgestellt: `D-34` (Erasure-Rückbau), `D-37` (`TenantId(0)`-Keyspace), `§7.2` (`FilterIndex`/`RoaringBitmap`, RRF `1.0/0.65/0.35`, 1× Hydration), `D-28` (`contextra-db`-Auflösung) integriert. Startpunkt für Code-Arbeit ist `WP-00a` → `WP-00b`.
