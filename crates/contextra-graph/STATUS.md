# STATUS.md — `contextra-graph` (Live-Board)

> Pflege-Regeln → `AGENTS.md` §5. Erledigte Detailnotizen werden zu **einer Zeile** verdichtet; max. ~10 offene Handoffs.

## 1. Gesamtstand
| Feld | Wert |
|---|---|
| Phase | Spezifikation abgeschlossen (Audit + `DEC-01..15`); Implementierung **0/10 WPs** |
| Basis-HEAD | `a462065` (2026-11-30) |
| Letzter verifizierter Build/Test | **keiner** — Audit rein statisch (kein `cargo` in der Erstellungs-Umgebung). Alte Angabe „133/133 Tests grün" (`lib.rs`) ist veraltet (IST ≈404 Testfunktionen) |
| Aktive Blocker | (B1) Toolchain-Pin 1.89 nicht installierbar → `RUSTUP_TOOLCHAIN=stable` (Root-`CLAUDE.md` §3); (B2) `GraphErasure` wartet auf Ports-Erasure-Arbeit (`X-05`) |
| Kritischer Pfad | WP-01 → WP-04 → WP-06 ∥ WP-07 → WP-08 |
| P0-Befunde | V-01 Hyperedge-Verlust nach Neustart · V-02 Purger/Erasure · V-03 Cascade-Queue · V-04 Vollklon pro Mutation |

## 2. Work-Package-Board
| WP | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| WP-01 | Manifest, Features, Orphans, Basis | TODO | – | `Cargo.toml`, `lib.rs`, `README.md`, `capabilities.fragment.toml`, `test_doubles.rs`, −`contract.rs`, −`storage.rs` | – | Cargo-Features umbauen, Baseline `cargo check` je Matrix-Zelle erfassen |
| WP-02 | Fehlermodell | TODO | – | `error.rs` | WP-01 | `ContextraError`-Varianten lesen, `From` schreiben |
| WP-03 | Determinismus & Traversal-Alloc | TODO | – | `ppr/**`, `path_rag/**`, `tl_hfd/**`, `apprh/**`, `community.rs`, `provider.rs`, `csr/graph_index/traversal.rs` | WP-01 | Permutationstest als Rot-Test anlegen |
| WP-04 | Snapshot/Staging, Keys, Config | TODO | – | `csr/inner/**`, `csr/types.rs`, `csr/graph_write/{mod,entity,edge_mutation,collection_mutation}.rs`, `csr/keys.rs`, `csr.rs` | WP-01 | Mutations-Bench (Baseline) anlegen, dann Staging-Trennung |
| WP-05 | Commit/Rollback/`remove_entity` | TODO | – | `csr/graph_index/{mod,mutations}.rs`, `csr/graph_read/mod.rs`, `provenance.rs` | WP-04 | – (wartet) |
| WP-06 | Loader/Keyspace/Recovery | TODO | – | `csr/graph_persist.rs`, `fuzz/**` | WP-04 | – (wartet) |
| WP-07 | Hyperedge/Cascade-Durability, IDs | TODO | – | `hyperedge.rs`, `cascade.rs`, `csr/graph_write/{hyperedge,tombstone}.rs`, `entity_extraction.rs` | WP-04 | – (wartet) |
| WP-08 | Erasure-Primitive | TODO | – | `purger.rs`, `erasure.rs` | WP-01, 05, 06, 07 | – (wartet) |
| WP-09 | Loom/Stress | TODO | – | `tests/loom_*`, `tests/lock_order_stress.rs` | WP-05, 07 | – (wartet) |
| WP-10 | Hardening-Sweep, Abschluss-Sync | TODO | – | Restdateien, 5 Markdown-Dateien | alle | – (wartet) |
Status-Werte: `TODO | IN_PROGRESS | BLOCKED | REVIEW | DONE`. Owner-Lock = `<Name/Agent>@<YYYY-MM-DD>`; ohne Lock darf kein WP-Besitz-File geändert werden.

## 3. Cross-Crate-Übergaben (außerhalb des Crates, Besitz: jeweiliges Crate)
| ID | Ziel-Crate/Datei (IST) | Aktion | Voraussetzung | Bezug |
|---|---|---|---|---|
| X-01 | `contextra-engine` `collection/relate.rs:177` | Hyperedge-Persistenz über `CsrGraph::persist_hyperedge` (kanonischer Key) statt eigenem `__rel:…{dezimal}`-Key | WP-04, WP-07 | DEC-07, V-01 |
| X-02 | `contextra-engine` `contextra_impl/collections.rs:72,182` | pro Kollektion `CsrGraphConfig.key_prefix` setzen, `load_from_storage_with_config` nutzen (K-38) | WP-04, WP-06 | DEC-07, V-19 |
| X-03 | `contextra-engine` `collection/maintenance.rs` (Recovery) | `load_core` + explizites Supersedes-Replay | WP-06 | DEC-07 |
| X-04 | `contextra-engine` `transaction/db_transaction_commit.rs:94,123,338` | Reihenfolge Storage-Commit → `graph.commit` verifizieren/erzwingen; 3 `remove_entity`-Aufrufer committen danach (kompatibel mit stage-only) | WP-05 | DEC-04, DEC-05 |
| X-05 | `contextra-ports` / `contextra-engine` | `GraphErasure` (`ErasureLayer`, `LAYER_GRAPH`) + Registrierung; Signatur am HEAD verifizieren | WP-08 + Ports A-x | DEC-09, V-02 |
| X-06 | `contextra-engine` `collection/relate.rs:132` | Info: `role_doc_id.inner() as u32` schneidet ab (Kollisionsrisiko RoleId); nicht Graph-Besitz | – | – |

## 4. Offene Übergaben / Handoff-Notizen
Format: `[YYYY-MM-DD] [Autor/Agent] [WP-xx]: Fakten & Aktion`
- [2026-11-30] [claude/spec] [WP-01]: `contract.rs` und `storage.rs` sind nicht in `lib.rs` deklariert (dead). `tokio_test` fehlt in `[dev-dependencies]` (README-Doctest unbelegt). LICENSE-Dateien existieren nicht im Crate. Aktion: lt. PLAN WP-01.
- [2026-11-30] [claude/spec] [WP-04]: Stubs `benches/graph_mutation_bench.rs` + `[[bench]]`-Eintrag legt WP-01 an; WP-04 füllt. `impl GraphCollectionMutation` wandert unverändert nach `csr/graph_write/collection_mutation.rs` (danach Besitz WP-07).
- [2026-11-30] [claude/spec] [WP-05]: `DocEdgeIndex::record` hat kein Tx-Tag → Erweiterung `record_with_tx` + `forget_tx(tx)` in `provenance.rs` (Besitz WP-05; WP-08 nutzt nur lesend).
- [2026-11-30] [claude/spec] [WP-06]: Edge-Key-Split an `:` ist sicher, solange `EntityId::as_bytes()` Dezimalstring liefert (`contextra-types` `ids.rs:343`); Änderung dort bricht Format → Migration.
- [2026-11-30] [claude/spec] [WP-07]: `GraphMutationError::{LockAcquisitionTimeout, EpochReclamationPending}` werden nie erzeugt; nicht entfernen (`non_exhaustive`, Port-Mapping).
- [2026-11-30] [claude/spec] [WP-09]: `loom = "0.7"` wird crate-lokal geführt (engine/crypto/mvcc); kein Workspace-Dep. Verfügbarkeit offline ungeprüft.
- [2026-11-30] [claude/spec] [alle]: Erstellung ohne `cargo`; alle Aussagen „bricht/baut nicht" (`--no-default-features`, Indexing-Lint, `docid-128`) sind **statisch abgeleitet** → in WP-01/WP-10 als erste Aktion per Build bestätigen oder korrigieren.
