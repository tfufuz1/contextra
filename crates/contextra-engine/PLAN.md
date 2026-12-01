# PLAN.md — `contextra-engine` (Implementierung & Optimierung)

> Stand: 2026-12-01 · Normbasis: `docs/SPEC.md` (MSA v3.1, §7.2, §9 `R0`–`R3`) · Entscheidungen: `SPEC.md` §1 (`DEC-01`…`DEC-18`) · Live: `STATUS.md`.
> Regel: Ein `WP` = ein PR; zuerst roter Test, dann Fix; Disjunktheit über Dateibesitz-Tabelle (§2).

## 1. Schwachstellen- und Optimierungsmatrix

| ID | Komponente | IST-Schwachstelle | Maßnahme / Optimierung & Trade-off | Prio | DEC | WP |
|---|---|---|---|---|---|---|
| S-01 | `transaction/cleanup.rs`, `lifecycle.rs`, `maintenance.rs` | 3 divergierende Recovery-Pfade, fail-open (`unwrap_or(None)`, `Err(_)=>continue`), Delete-Fehlklassifikation | Eine Funktion `reconcile_intents` + Intent v2 `ops`, fail-closed (`INV-E5`) | **P0** | 02, 03 | WP-01, WP-02, WP-03 |
| S-02 | `transaction/compensating_actions.rs` | Blindes Pre-Image-`put` (Lost Update), Index-`delete` bei Update | Ersatzlos entfernen mit `commit-v2` (`DEC-01`) | **P0** | 01 | WP-01, WP-05 |
| S-03 | `contextra_impl/lifecycle.rs` | Open-Reihenfolge markiert Intents vor Index-Repair | Reihenfolge `SPEC.md` §4.3 / `DEC-11` | **P0** | 11 | WP-03 |
| S-04 | `erasure/*`, `erasure_worker.rs`, `LicenseGate` | ~3k+ LOC Erasure-Saga, `OpenFastGate`, `deletion_proof_active` widersprechen `D-31`/`D-34` | Vollständiger Rückbau in `R0.3`; synchrones `delete`, `drop_collection`, `compact()` (`§5`) | **P0** | 09 | WP-00b |
| S-05 | `contextra_impl/collections.rs` | Gespaltene Registry (`collections` vs `tenant_collections`), ungescopete Legacy-Keys | Einheitlicher `t:{tenant_id}:`-Keyspace (`TenantId(0)`), eine `BTreeMap`-Registry, Legacy-Migration (`D-37`) | **P0** | 10 | WP-06 |
| S-06 | `db_transaction_commit.rs` | 4 Store-Commits je User-Commit, fehlende Cancel-Sicherheit | 1 Store-Commit (`commit-v2`) + detached `finalize` (Semaphore 64) | **P1** | 01, 04 | WP-05, WP-10 |
| S-07 | `collection/tx.rs`, `cleanup.rs`, `lifecycle.rs` | 10× rohes `next_tx.fetch_add`, Doppelimplementierung `allocate_tx` | Zentraler `TxAllocator` (`INV-E8`) | **P1** | 05 | WP-02, WP-04 |
| S-08 | `transaction/db_transaction.rs` | `std::sync::Mutex` + `into_inner()` bei Poison (14 Stellen) | `parking_lot::Mutex` (`INV-E9`) | **P1** | 06 | WP-04 |
| S-09 | `collection/search/hybrid/*`, `filter.rs` | Full-Collection-LSM-Scan bei Filter, doppelte Post-RRF-Filterung, fehlender `PinGuard`, `u64::MAX` bei `supersedes`, RRF-Defaults veraltet, nur 1 Graph-Anchor (`builder_exec.rs:111`) | `PinGuard`, `FilterIndex` (`RoaringBitmap`), `Vector ∥ Text`, alle Anchors, RRF (`60.0 / 1.0 / 0.65 / 0.35`), 1× Hydration, `supersedes` unter `seq` (`§7.2`) | **P1** | 17 | WP-13 |
| S-10 | `collection/crud/auto_extraction.rs`, `collection/relate.rs` | Globale `AUTO_EXTRACTION_REGISTRY`, `relate_bidirectional` in 2 Tx, `relate_n_ary` ohne `predicate` / mit `as u32`-Truncation | `AutoExtractionState` auf `Collection`, 1-Tx-`relate_bidirectional`, `relate_n_ary`-Fix (`§7.2.6`) | **P1** | 17 | WP-14 |
| S-11 | `contextra_impl/collections.rs`, `background_workers/` | Doppelter `start_expiry_cleanup_worker` pro Tenant-Collection | Genau 1 Worker je `(TenantId, Name)` mit Kind-Token (`DEC-16`) | **P2** | 16 | WP-08 |
| S-12 | `Cargo.toml`, `capabilities.toml`, `tests/` | Ungenutzte Deps (`bincode`, `blake3`, `hmac`, `sha2`, `zeroize`, `thiserror`), `experimental-diskann`, `edge-reinforcement-learning`, 40 Test-Binaries | Bereinigung (`R0.2`/`R0.3`, `DEC-13`), Test-Konsolidierung auf max 4–8 Binaries (`R-9`) | **P1** | 13 | WP-00a, WP-09 |
| S-13 | `contextra_impl/lifecycle.rs` | `restore_checkpoint` ohne garantierten Index-Rebuild | Deterministischer HNSW-/Text-/Graph-Rebuild vor Lesefreigabe (`S-07`, `DEC-18`) | **P1** | 18 | WP-03 |
| S-14 | `transaction/*`, `lifecycle.rs`, `maintenance.rs` | ~59× `unwrap`/`expect`/`panic!` in Nicht-Test-Code; fehlende `Send+Sync`/Lock-Tests | Panic-Ratchet (`R-1`) + Lock-/`Send+Sync`-Verifikation | **P2** | 14 | WP-11, WP-12 |

## 2. Dateibesitz und DAG (Disjunktheit)

Zwei im DAG unvergleichbare `WP` teilen keine Datei. Pfade relativ zu `crates/contextra-engine/`, außer `ext:`.

| WP | Global-Phase (`docs/SPEC.md` §9) | Create | Modify | Delete | Depends on |
|---|---|---|---|---|---|
| **WP-00a** | R0.1 / R0.2 | – | `Cargo.toml` (Deps/Features/`autotests = false`), `tests/` (Konsolidierung) | – | – |
| **WP-00b** | R0.3 | – | `src/lib.rs`, `src/contextra_impl/{lifecycle,collections}.rs`, `src/collection/maintenance.rs` | `src/erasure/*`, `src/background_workers/erasure_worker.rs` | WP-00a |
| **WP-01** | R1.2 | `tests/wp01_recovery_and_commit.rs` (konsolidiert a–e) | – | – | WP-00a |
| **WP-02** | R1.2 | `src/tx_alloc.rs`, `src/transaction/recovery.rs`, `tests/fixtures/intent_v1_pending.json` | `src/lib.rs`, `src/collection/{mod,tx,maintenance}.rs`, `src/transaction/{intent,mod}.rs`, `Cargo.toml` | – | WP-00b |
| **WP-03** | R1.2 / R1.3 | – | `src/transaction/{recovery,cleanup,mod}.rs`, `src/contextra_impl/lifecycle.rs`, `src/collection/maintenance.rs` | – | WP-01, WP-02 |
| **WP-04** | R1.2 | – | `src/transaction/{db_transaction,db_transaction_rollback,db_transaction_commit}.rs` | – | WP-02 |
| **WP-05** | R1.2 | `src/transaction/finalize.rs` | `src/transaction/{db_transaction_commit,mod}.rs`, `src/collection/crud/{insert,update,delete}.rs` | `src/transaction/compensating_actions.rs` | WP-01, WP-03, WP-04 |
| **WP-06** | R2.4 (`D-37`) | `tests/wp06_tenant_keyspace.rs` | `src/transaction/recovery.rs`, `src/contextra_impl/{lifecycle,collections}.rs`, `src/lib.rs` | – | WP-03 |
| **WP-08** | R2.4 | `tests/wp08_worker_lifecycle.rs` | `src/contextra_impl/collections.rs`, `src/background_workers/{expiry_workers,mod}.rs` | – | WP-06 |
| **WP-09** | R2.4 | – | `Cargo.toml`, `src/lib.rs`, `src/tx_alloc.rs`, `src/collection/mod.rs`, `src/transaction/mod.rs`, `AGENTS.md`, `ext:capabilities.toml` | – | WP-05, WP-08 |
| **WP-10** | R2.4 | `tests/wp10_store_commit_count.rs`, `ext:crates/contextra-bench/benches/engine_commit.rs` | – | – | WP-05 |
| **WP-11** | R2.4 | – | `src/transaction/{db_transaction,db_transaction_commit,recovery}.rs`, `src/contextra_impl/{lifecycle,collections}.rs`, `src/collection/maintenance.rs` | – | WP-09, WP-10 |
| **WP-12** | R2.4 | `tests/wp12_concurrency.rs` | – | – | WP-01 |
| **WP-13** | R2.4 (`§7.2`) | `src/filter_index.rs` | `src/collection/mod.rs`, `src/collection/crud/{insert,update,delete}.rs`, `src/collection/search/hybrid/{mod,query,builder_exec}.rs`, `src/fusion.rs`, `src/collection/query_builder/weights.rs` | – | WP-05, WP-06 |
| **WP-14** | R2.4 (`§7.2.6`) | – | `src/collection/crud/auto_extraction.rs`, `src/collection/relate.rs`, `src/collection/mod.rs` | – | WP-13 |

*(Hinweis: Das frühere `WP-07` Drop/Erase-Journal entfällt, da synchrones `drop_collection` / `compact()` direkt in `WP-00b` und `WP-06` umgesetzt wird, `D-34`.)*

**DAG:** `WP-00a → {WP-00b, WP-01}`; `WP-00b → WP-02 → {WP-03, WP-04}`; `{WP-01, WP-03, WP-04} → WP-05`; `WP-03 → WP-06 → WP-08`; `{WP-05, WP-06} → WP-13 → WP-14`; `{WP-05, WP-08} → WP-09`; `WP-05 → WP-10`; `{WP-09, WP-10} → WP-11`; `WP-01 → WP-12`.

## 3. Arbeitspakete (Kompaktspezifikation)

- **WP-00a (Workspace/Test-Konsolidierung & Dep-Bereinigung, R0.1/R0.2):** Entfernt `bincode`, ungenutzte Deps (`blake3`, `hmac`, `sha2`, `zeroize`, `thiserror`), `experimental-diskann`, `edge-reinforcement-learning`, `LicenseGate`-Imports; konsolidiert 40 Test-Binaries per `autotests = false` auf ≤ 8 Binaries (`R-9`). Gate: `cargo clippy -p contextra-engine --all-targets -- -D warnings` & `cargo test -p contextra-engine --locked`.
- **WP-00b (Rückbau Erasure & `D-34` Lebenszyklus, R0.3):** Entfernt `src/erasure/*`, `erasure_worker.rs`, `ContextraConfig::erasure`/`deletion_proof_active`; implementiert atomares `delete` (`fw:{doc_id}`, Tombstones, HNSW `zeroize`), synchrones `drop_collection` (`dropping_collections` + Präfix-Delete + `hnsw_*.idx`-Löschung), `compact()` + Alt-`erasure/`-Cleanup (`§5`). Gate: `drop_collection` & `compact()`-Tests grün, 0 `erasure`-Symbole.
- **WP-01 (Charakterisierungstests rot):** Belegt `S-01`, `S-02`, `S-05` reproduzierbar rot. Gate: kompiliert, erwartete Fails dokumentiert.
- **WP-02 (`TxAllocator`, Intent v2, Flag `commit-v2`):** `src/tx_alloc.rs`, `CommitRuntime`, `CommitIntent` v2 (`ops`, `data_tx`, `format`). Gate: `TxAllocator`-Erschöpfungs- und Fixture-Tests grün.
- **WP-03 (Recovery `reconcile_intents` & `restore_checkpoint`):** Eine fail-closed Recovery-Funktion (`DEC-02`, `DEC-03`, `DEC-11`) + deterministischer Index-Rebuild in `restore_checkpoint` (`DEC-18`). Gate: Fault-VFS- und Proptest-Crash-Matrix grün; 0 `unwrap_or(None)` in Recovery.
- **WP-04 (Staging-Härtung):** `parking_lot::Mutex` in `DbTransaction` (`DEC-06`), `record_doc_op`, `take_staging`. Gate: 0 `into_inner()` in `src/transaction`, Panic-Test grün.
- **WP-05 (Commit v2 & `finalize.rs`):** 1 Store-Commit (`data + Pending{v2}`), detached `finalize` (Semaphore 64, 3 Retries), `compensating_actions.rs` gelöscht (`DEC-01`, `DEC-04`, `DEC-07`, `DEC-08`, `DEC-15`). Gate: Store-Commit-Zähler = 1, Cancel-Test (`tokio::select!`) grün, Loom kompiliert.
- **WP-06 (Einheitlicher `TenantId(0)`-Keyspace & Migration, `D-37`):** Eine `BTreeMap<(TenantId, String), Arc<Collection<...>>>`-Registry, `collection()` delegiert an `TenantId::DEFAULT`, Legacy-Migration `t:0:`, `reconcile_intents` über alle `t:`-Tenants. Gate: Tenant-Isolation- & Migrations-Crash-Tests grün.
- **WP-08 (Worker-Lebenszyklus, `DEC-16`):** Genau 1 Expiry-Worker je `(TenantId, Name)` mit Kind-Token. Gate: Worker-Start-Zähler = 1, Feature-Matrix grün.
- **WP-09 (Manifest- & Doku-Hygiene):** Shims aus `tx_alloc.rs` entfernen (`rg 'next_tx\.fetch_add' src` = 0), `commit-v2` Default-Flip prüfen, `capabilities.toml` + `AGENTS.md` synchronisieren. Gate: `--workspace` & `--all-features` grün.
- **WP-10 (Store-Commit-Benchmarks):** `wp10_store_commit_count.rs` + `engine_commit.rs`. Gate: 1 Store-Commit pro `insert`.
- **WP-11 (Panic-Ratchet):** Reduktion verbleibender Produktions-`unwrap`/`expect`/`panic!` auf 0 (`R-1`). Gate: `clippy` ohne Treffer.
- **WP-12 (Lock- & `Send+Sync`-Verifikation):** `consolidation_guard` ↔ `kv_locks` Timeout-Test, Loom-Modell, statische `Send+Sync`-Asserts. Gate: Tests grün.
- **WP-13 (Hybrid-Search-Hot-Path & `FilterIndex`, `§7.2`):** `PinGuard`, `FilterIndex` (`RoaringBitmap`, `u32`-Slots), `Vector ∥ Text`, alle Graph-Anchors, gewichtetes RRF (`60.0 / 1.0 / 0.65 / 0.35`), 1× Hydration via `get_at_seq`, `supersedes` unter `seq`. Gate: 0 Full-Scans, 1× Hydration-Counter-Test, p50 < 10 ms Bench.
- **WP-14 (Engine-Hygiene, `§7.2.6`):** `AutoExtractionState` als Feld auf `Collection`, `relate_bidirectional` in 1 Tx, `relate_n_ary` mit `predicate` + ohne `as u32` + Rollback-Guard. Gate: Unit-/Crash-Tests grün.

## 4. Definition of Done (Crate-Ebene)
1. Alle `WP-00a…WP-14` `DONE`; `STATUS.md` ohne `BLOCKED`.
2. 0 Erasure-Saga-/Lizenz-/DiskANN-/`bincode`-Reste; 1 Store-Commit pro User-Tx; einheitlicher `TenantId(0)`-Keyspace.
3. Hybrid-Suche mit `PinGuard`, `FilterIndex` (`RoaringBitmap`), `Vector ∥ Text`, gewichtetem RRF (`1.0 / 0.65 / 0.35`), 1× Hydration.
4. `cargo fmt --all --check`, `cargo clippy -p contextra-engine --all-targets -- -D warnings`, `cargo test -p contextra-engine --all-features --locked` grün; `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` synchron.
