# STATUS.md — `contextra-engine`

> Kompaktes Live-Board. Lesen nach `AGENTS.md`. Details: `PLAN.md` (WP), `SPEC.md` (DEC/OQ), `API.md` (extern). Regeln zur Pflege: `AGENTS.md` §5.

## 1. Gesamtstand
| Feld | Wert |
|---|---|
| Phase | Spezifikation abgeschlossen (Audit + `API/SPEC/PLAN/STATUS/AGENTS`); **Implementierung nicht begonnen** |
| Basis-HEAD | `a462065` |
| Letzter verifizierter Build/Test | **keiner** — in der Audit-Umgebung stand kein `cargo` zur Verfügung; alle Befunde sind Quelltext-Lektüre (**[V-Q]**) bzw. **[H]** |
| Code-Änderungen am Crate | keine (nur 5 Markdown-Dateien) |
| Aktive Blocker | `B-01` Index-Port-Idempotenz ungeprüft (blockiert Default-Flip `commit-v2`) · `B-02` kein typisierter `DurabilityOutcomeUnknown` verifiziert · `B-03` Erratum-Pflicht für `ext:`-Änderungen · `B-04` Erase-Journal-Zustände evtl. nicht im Port |
| Ratchet Panic-Fläche | Vorwert ≈59 (grobe Suche, ungenau); sauberer Wert wird in `WP-11` gemessen |
| Offene Folgeaufgaben | `F-01` Feature `commit-v2` entfernen (ein Release nach Default-Flip); `F-02` Option D Collection-Generation (`DEC-09` Folgeoption); `F-03` Sichtbarkeitsmarke (`DEC-08` Folgeoption) |

## 2. Work-Package-Board
| WP | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| WP-01 | Charakterisierungstests (rot) | TODO | – | `tests/wp01_*.rs` (5, neu) | – | Tests (a)–(e) schreiben, rot belegen; (e) entscheidet Prio WP-06 |
| WP-02 | `TxAllocator`, Intent v2, Flag | TODO | – | `src/tx_alloc.rs`(neu), `lib.rs`, `collection/{mod,tx,maintenance}.rs`, `contextra_impl/{collections,lifecycle}.rs`, `transaction/{intent,mod,recovery}.rs`, `Cargo.toml` | – | `OQ-01` im Store lesen; Allocator + Shims |
| WP-03 | Eine Recovery, fail-closed, Open-Reihenfolge | TODO | – | `transaction/{recovery,cleanup,mod}.rs`, `contextra_impl/lifecycle.rs`, `collection/maintenance.rs` | WP-01, WP-02 | wartet auf WP-01/02 |
| WP-04 | Staging-Härtung (`parking_lot`) | TODO | – | `transaction/{db_transaction,db_transaction_rollback,db_transaction_commit}.rs` | WP-02 | wartet auf WP-02 |
| WP-05 | Commit v2 / detached Finalisierung | TODO | – | `transaction/{finalize(neu),db_transaction_commit,mod}.rs`, `transaction/compensating_actions.rs`(löschen), `collection/crud/{insert,update,delete}.rs` | WP-01, WP-03, WP-04 | wartet; Port-Idempotenz-Tests (`OQ-02`) zuerst |
| WP-06 | Tenant-Recovery | TODO | – | `transaction/recovery.rs`, `contextra_impl/{lifecycle,collections}.rs`, `tests/wp06_*.rs` | WP-03 | wartet auf WP-03 |
| WP-07 | Drop-/Erase-Semantik | TODO | – | `contextra_impl/collections.rs`, `erasure/{api,registry}.rs`, `collection/maintenance.rs` | WP-03, WP-06 | wartet |
| WP-08 | Worker-Lebenszyklus | TODO | – | `contextra_impl/collections.rs`, `background_workers/{expiry_workers,mod}.rs` | WP-07 | wartet |
| WP-09 | Manifest-/Doku-Hygiene | TODO | – | `Cargo.toml`, `lib.rs`, `tx_alloc.rs`, `collection/mod.rs`, `transaction/mod.rs`, `AGENTS.md`, `ext:capabilities.toml`, `ext:docs/SPEC.md` | WP-05, WP-08 | wartet |
| WP-10 | Store-Commit-Zähler, Bench | TODO | – | `tests/wp10_*.rs`, `ext:benchmarks/contextra-bench/benches/engine_commit.rs` | WP-05 | wartet |
| WP-11 | Panic-Ratchet | TODO | – | `transaction/*`, `lifecycle.rs`, `collections.rs`, `maintenance.rs` (Nicht-Test) | WP-09, WP-10 | wartet |
| WP-12 | Lock-/Send-Sync-Verifikation | TODO | – | `tests/wp12_*.rs` | WP-01 | kann nach WP-01 starten |

Start-Reihenfolge: WP-01 → WP-02 → WP-03 → WP-04 → WP-05 → WP-06 → WP-07 → WP-08 → WP-09 → WP-10 → WP-11; WP-12 nach WP-01.

## 3. Übergaben / Handoff-Notizen
Format: `[YYYY-MM-DD] [Autor/Agent] [WP-xx]: Fakten & Aktion`
- `[2026-11-30] [Principal-Rust-Engineer-Agent] [WP-01]: Hypothesen N-2 (Tenant-Intents ungescannt) und N-3 (Marker vor Repair) sind nur aus Quelltext abgeleitet; Test (e) entscheidet. Fehlschlag der Hypothese ⇒ DEC-10/DEC-11 in SPEC.md anpassen und WP-06 auf P1.`
- `[2026-11-30] [Principal-Rust-Engineer-Agent] [WP-02]: Konstruktoren Collection::new/with_hnsw nehmen pub Arc<AtomicU64>; Signatur nicht ändern (API.md §4). Shims für rohe fetch_add bis WP-09.`
- `[2026-11-30] [Principal-Rust-Engineer-Agent] [WP-05]: compensating_actions.rs wurde bei der Audit nicht zeilenweise neu gelesen (Befunde E-5/E-6 aus Vorgängerspezifikation, Phasenaufbau am HEAD bestätigt). WP-01 (c)/(d) müssen rot sein, bevor Code gelöscht wird.`
- `[2026-11-30] [Principal-Rust-Engineer-Agent] [alle]: Vorgänger docs/contextra-engine-implementierungsspezifikation.md (Stand 120e873be) ist für dieses Crate durch SPEC.md/PLAN.md abgelöst; Hinweis dort einfügen ist ext: und nicht Teil eines WP.`

## 4. Kompaktheitsregel
Erledigte Detailnotizen werden pro `WP` zu **einer** Zeile verdichtet (Ergebnis, PR, Datum). Handoff-Liste > 15 Einträge ⇒ ältere verdichten. Board hält nur offene und die letzten 5 erledigten `WP`.
