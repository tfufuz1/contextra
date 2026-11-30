# PLAN.md — `contextra-graph` (disjunkte Arbeitspakete)

> HEAD `a462065`, 2026-11-30. Entscheidungen `DEC-xx` → `SPEC.md` §1. Cross-Crate `X-xx` → `STATUS.md` §3. Alle Befehle mit `RUSTUP_TOOLCHAIN=stable` (Toolchain-Pin 1.89 nicht installierbar, Root-`CLAUDE.md` §3). `cargo nextest` ist im Repo nicht dokumentiert [UNVERIFIED verfügbar] → Standard: `cargo test`.
> **Standard-Gate G0 (jedes WP):** `cargo fmt --check` · `cargo clippy -p contextra-graph --all-targets -- -D warnings` · `cargo test -p contextra-graph --locked` · `cargo test -p contextra-graph --all-features --locked` · `cargo check --workspace --locked` (sobald `pub`-API/Port betroffen).
> **Erweitertes Gate G1 (Schreib-/Persistenzpfad):** G0 + `cargo test -p contextra-engine --locked` + Crash-/Fault-Injection-Test (Root-AGENTS Regel 4).

## 1. Schwachstellen- & Optimierungsmatrix
| ID | Komponente | IST-Schwachstelle (Beleg) | Maßnahme / Trade-off | Prio | DEC | WP |
|---|---|---|---|---|---|---|
| V-01 | Hyperedge-Persistenz | `load_from_storage` lädt Hyperedges/Queue nicht (`csr/graph_persist.rs`); Engine-Key `__rel:…{dezimal}` ≠ Graph-Key `{:016x}`; kein Engine-`HyperEdge::deserialize` ⇒ Hyperkanten nach Neustart verloren (Datenverlust, Crash-Safety) | Lader + kanonische Keys; Trade-off: Startzeit +Scan Hyperedge-Prefix | **P0** | DEC-07 | WP-04, WP-06, WP-07, X-01 |
| V-02 | Löschung | `GraphPurger`: Memory-only-Tombstone, `TxId(u64::MAX)`, erfundenes `bytes_freed`, keine Storage-/Hyperedge-/Entity-Löschung, unverdrahtet; Graph-Erasure-Layer fehlt (SPEC §5.7 S1) | `purge_doc` + Compaction; `GraphErasure` blockiert (Ports) | **P0** | DEC-09 | WP-01, WP-08, X-05 |
| V-03 | Cascade-Queue | Pop-vor-Verarbeitung, `let _ = storage.delete`, Tombstone nur Memory ⇒ stiller Verlust bei Fehler/Crash | Peek→Persist→Ack, Fehler propagieren; Trade-off: Doppelverarbeitung (idempotent) | **P0** | DEC-10 | WP-07 |
| V-04 | Snapshot-Publikation | Vollklon `GraphInner` pro Mutation (`csr/inner/mod.rs` Drop); Staging im Snapshot sichtbar | Staging-Trennung + Base/Delta; Trade-off: 2-stufiger Lesepfad | **P0** (Latenz/Korrektheit) | DEC-03 | WP-04 |
| V-05 | `rollback_to_tx` | No-op trotz Port-Vertrag; `rollback` lässt `doc_edge_index` zurück | echte Semantik + Provenienz-Rollback; Trade-off: Entity-Rollback nur prozess-lokal | P1 | DEC-06 | WP-05 |
| V-06 | `remove_entity` | impliziter Commit der ganzen Tx; Memory vor Storage; doppelt implementiert | stage-only; Trade-off: Tests mit Sofort-Sicht anpassen | P1 | DEC-05 | WP-05 |
| V-07 | Add-Pfad-Konsistenz | Stage+Provenienz vor `storage.put`; Fehler hinterlässt Staging | Storage zuerst / Cleanup | P1 | DEC-04 | WP-05 |
| V-08 | Manifest/Features | `--no-default-features` unbaubar; Fragment widerspricht Manifest; `docid-128` nicht weitergeleitet | harte Deps, Alias-Features, Forwarding | P1 | DEC-01, DEC-14 | WP-01 |
| V-09 | Determinismus | Hash-Iteration in Ausgaben; Traversal ohne Tie-Break (`traversal.rs:80`); `edges_for_doc` unsortiert | totale Ordnung; Trade-off: Sortierkosten O(k log k) | P1 | DEC-08 | WP-03, WP-04 |
| V-10 | Hyperedge-IDs | `max_hyperedge_id()+1` TOCTOU (`graph_write/mod.rs`, `entity_extraction.rs:275`); `ConsolidationNodesGuard` ist kein Lock | atomare Vergabe, Doku | P1 | DEC-11 | WP-07 |
| V-11 | Recovery-Scan | `scan_prefix(b"")` über gesamten Store + JSON-Parse, Fehler `let _` verworfen (`graph_persist.rs`) | `load_core` ohne Replay; Replay explizit/Engine (`X-03`); Fehler propagieren | P1 | DEC-07, DEC-04 | WP-06 |
| V-12 | Persistenz-Atomizität | Tombstone-Persistenz von Hyperedges fehlt; `last_tx_id` kann Snapshot vorauseilen | Persist `tx_valid_to`; erst nach Publikation erhöhen | P1 | DEC-04, DEC-10 | WP-05, WP-07 |
| V-13 | Lint-Norm | ≥36 Indexzugriffe in Prod-Pfad (`indexing_slicing` deny) | `.get()`/Iteratoren | P2 | DEC-15 | WP-10 (+jedes WP in eigenen Dateien) |
| V-14 | Oberfläche | `pub`-Felder `CsrGraph`; `test_doubles` im Prod-Build; Doppel-`remove_entity` | `pub(crate)`, `test-utils` | P2 | DEC-13 | WP-01, WP-04 |
| V-15 | Fehlermodell | keine `From<GraphError> for ContextraError`; tote Varianten | `From` + Mapping | P2 | DEC-12 | WP-02 |
| V-16 | Orphans/Doku | `contract.rs`, `storage.rs` unkompiliert; README/AGENTS falsche Aussagen; veralteter Testzähler; Verweis auf nicht existierende Detailspec | löschen/korrigieren | P2 | DEC-02 | WP-01 |
| V-17 | Concurrency-Tests | keine Loom-/Stress-Tests der Lock-Hierarchie/Snapshot-Publikation | Loom + Stress | P2 | DEC-11 | WP-09 |
| V-18 | Traversal-Allokation | BFS `HashMap<InternalIndex,f32>` pro Aufruf | dichter `Vec<f32>`/Bitset mit Generation-Counter; Trade-off: O(N) Speicher pro Kontext → `PprContext`-ähnlicher Wiederverwendungspuffer | P2 | DEC-08 | WP-03 |
| V-19 | Collections-Isolation | Graph-Keys tenantweit (K-38) | `key_prefix` (Graph-Seite) | P1 | DEC-07 | WP-04, X-02 |

## 2. Datei-Ownership (strikt disjunkt; Besitz = einziges Schreibrecht, andere WPs nur lesend)
| WP | Besitzt (Create **C** / Modify **M** / Delete **D**) |
|---|---|
| WP-01 | M `Cargo.toml`, M `capabilities.fragment.toml`, M `README.md`, M `src/lib.rs`, D `src/contract.rs`, D `src/storage.rs`, M `src/test_doubles.rs`, C `src/erasure.rs` (Stub), C `benches/graph_mutation_bench.rs` (Stub), C `tests/module_reachability.rs` |
| WP-02 | M `src/error.rs`, C `tests/error_mapping.rs` |
| WP-03 | M `src/csr/graph_index/traversal.rs`, `src/csr/graph_read/{pagerank,communities,path_rag}.rs`, `src/csr/path_graph.rs`, `src/ppr/**`, `src/path_rag/**`, `src/community.rs`, `src/community/tests.rs`, `src/provider.rs`, `src/ppr_stream.rs`, `src/percolation.rs`, `src/apprh/**`, `src/tl_hfd/**`; bestehende `tests/{apprh_*,ppr_*,tlhfd_*,tl_hfd_*,proptest_tl_hfd_*,leiden_*,star_expansion_*,diffusion_*,algorithm_test_doubles,budgeted_k_path_*,path_rag_at_snapshot,docid_128_path_rag,hub_node_benchmark,csr_*bench*,golden_*}.rs`; C `tests/determinism_permutation.rs` |
| WP-04 | M `src/csr/inner/**`, M `src/csr/types.rs`, M `src/csr/graph_write/mod.rs`, M `src/csr/graph_write/entity.rs`, M `src/csr/graph_write/edge_mutation.rs`, C `src/csr/graph_write/collection_mutation.rs`, C `src/csr/keys.rs`, M `src/csr.rs`, M `benches/graph_mutation_bench.rs` (füllen), C `tests/snapshot_publication.rs` |
| WP-05 | M `src/csr/graph_index/{mod,mutations}.rs`, M `src/csr/graph_read/mod.rs`, M `src/provenance.rs`, M `src/csr/tests.rs`, M `src/csr/tests/{basic,bitemporal,mutation_sequence,graph_index}_tests.rs`, C `tests/rollback_semantics.rs`, M `tests/{ip08_resource_tracker_test,integration_graph,graph_collection_mutation_trait_test}.rs` |
| WP-06 | M `src/csr/graph_persist.rs`, M `src/csr/tests/persistence_tests.rs`, M `tests/{persistence_test,graph_persist_robustness}.rs`, M `fuzz/**`, C `tests/load_roundtrip_property.rs` |
| WP-07 | M `src/hyperedge.rs`, M `src/cascade.rs`, M `src/csr/graph_write/hyperedge.rs`, M `src/csr/graph_write/tombstone.rs`, M `src/csr/graph_write/collection_mutation.rs`, M `src/entity_extraction.rs`, M `tests/{hyperedge_*,supersession_characterization_tests,leanrag_*,dangling_nodes_audit_test,source_doc_ids_populated,entity_extraction_*,community_hyperedges_included_flag}.rs`, C `tests/cascade_queue_ack.rs` |
| WP-08 | M `src/purger.rs`, M `src/erasure.rs`, C `tests/erasure_purge_doc.rs`, M `tests/provider_tests.rs` (falls Purger betroffen) |
| WP-09 | C `tests/loom_snapshot_commit.rs`, C `tests/lock_order_stress.rs` (nur Create); keine Prod-Dateien |
| WP-10 | M `src/csr/visibility.rs`, `src/consistency_enforcement.rs`, `src/arc_slice.rs`, `src/session_dag.rs`, `src/edge_reinforcement.rs`, `src/edge_reinforcement_buffer.rs`, `src/hyperedge_suggest.rs`, `AGENTS.md`/`API.md`/`SPEC.md`/`PLAN.md`/`STATUS.md` (Abschluss-Sync) |
Regeln: Ein WP, das eine fremde Datei ändern muss, trägt einen **Handoff** in `STATUS.md` §4 ein und wartet auf den Besitzer. Neue Tests liegen in neuen `tests/*.rs` des Besitzers. Jedes WP entfernt Indexzugriffe (`DEC-15`) in **seinen** Dateien.

## 3. Abhängigkeitsgraph (DAG)
```
WP-01 ──┬─► WP-02
        ├─► WP-03
        └─► WP-04 ──┬─► WP-05 ──┬─► WP-08 ─► WP-10
                    ├─► WP-06 ──┤
                    └─► WP-07 ──┴─► WP-09 ─► WP-10
(WP-08 hängt zusätzlich von WP-06, WP-07; WP-09 von WP-05, WP-07; WP-10 von allen)
```
Empfohlene Start-Reihenfolge: **WP-01 → (WP-02 ∥ WP-03 ∥ WP-04) → (WP-05 ∥ WP-06 ∥ WP-07) → WP-08 → WP-09 → WP-10**. Kritischer Pfad (P0): WP-01 → WP-04 → WP-06/WP-07 → WP-08.

## 4. Arbeitspakete

### WP-01 — Manifest, Features, Orphans, Oberflächen-Basis
1. **Ziel/DEC:** `DEC-01, DEC-02, DEC-13 (test-utils), DEC-14`. Basis für alle Folge-WPs (Root-Exports, Features, Stubs).
2. **Scope:** s. §2. Out-of-Scope: Feld-Sichtbarkeit `CsrGraph` (WP-04), Logik.
3. **Depends on:** –. **Unblocks:** WP-02, 03, 04, (08).
4. **Schritte:** (a) `Cargo.toml`: `contextra-types/-ports` nicht mehr `optional`; `types-compat = []`, `ports-compat = []` (leer, Doc-Kommentar „deprecated Alias"); `docid-128 = ["contextra-types/docid-128"]`; neues Feature `test-utils = []`; `[dev-dependencies] contextra-graph = { path = ".", features = ["test-utils"] }` [Workspace-/`cargo deny`-Konformität prüfen; Fallback: `[[test]] required-features` je Datei]; `[target.'cfg(loom)'.dev-dependencies] loom = "0.7"` (Version wie `engine`/`crypto`); `[[bench]] graph_mutation_bench harness=false`. (b) `lib.rs`: `#[cfg(any(test, feature="test-utils"))] pub mod test_doubles;`, `pub mod erasure;`, Re-Export `erasure::PurgeReport`; veralteten REVIEW-PASS-Kommentar („133/133") entfernen; Doc-Block Lock-Hierarchie auf `SPEC.md` §4.1 verweisen. (c) `src/test_doubles.rs`: `#[cfg(feature="types-compat")]`-Attribute entfernen. (d) `contract.rs`, `storage.rs` löschen. (e) `capabilities.fragment.toml`: `may_depend_on = ['contextra-ports','contextra-types']`, `transitional` streichen, `await-holding-invalid-types` unverändert. (f) `README.md`: Verweis auf `contract.rs`, Behauptung „eigene `LICENSE-MIT`/`LICENSE-APACHE`" streichen (Dateien fehlen im Crate-Verzeichnis, verifiziert), Doctest (`tokio_test::block_on`) gegen dev-deps prüfen (`tokio_test` ist **nicht** in `[dev-dependencies]` — Doctest-Gültigkeit [UNVERIFIED]; README ist kein `doc`-Attribut ⇒ ggf. nur Text). (g) `erasure.rs`-Stub: `pub struct PurgeReport{pub edges:u64,pub hyperedges:u64,pub storage_keys_deleted:u64}` (`Debug,Clone,Default,PartialEq,Eq`) + Modul-Doc. (h) `tests/module_reachability.rs`: iteriert `src/**/*.rs` und prüft, dass jede Datei per `mod` erreichbar ist (parst `lib.rs`/`mod.rs`-Deklarationen) — Fail bei Orphan.
   Edge Cases: `check-cfg`-Warnung für `test-utils` (bereits workspace-erlaubt); Engine/Db leiten `graph-connectivity-health` weiter (unverändert lassen).
5. **Gate:** G0 + `cargo check -p contextra-graph --no-default-features`, `--features docid-128`, `--all-features`; `cargo check --workspace --locked`; `cargo tree -p contextra-graph -e normal --depth 1` zeigt nur `ports`,`types` intern.

### WP-02 — Fehlermodell
1. **DEC-12.** 2. **Scope:** `src/error.rs` (M), `tests/error_mapping.rs` (C). Out: Aufrufer-Umbau.
3. **Depends on:** WP-01. **Unblocks:** –.
4. **Schritte:** `ContextraError`-Varianten am HEAD lesen (`contextra-types`), Mapping-Tabelle in Doc; `impl From<GraphError> for ContextraError`; `GraphMutationError`↔Ports-Mapping bleibt in `graph_write` (WP-04); Doc-Hinweis ungenutzte Varianten; Tests je Variante (exhaustiv durch `#[non_exhaustive]`-Wildcard + Variantenliste).
5. **Gate:** G0; Test `error_mapping` grün.

### WP-03 — Determinismus & Traversal-Allokationen
1. **DEC-08.** 2. **Scope:** s. §2 (Algorithmen-Module + Tests). Out: `edges_for_doc` (WP-04), Persistenz.
3. **Depends on:** WP-01. **Unblocks:** WP-10.
4. **Schritte:** (a) `collect_and_sort_traversal_results`: `sort_unstable_by(|a,b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)))` (`EntityId: Ord`); NaN-Verhalten: Gewichte sind validiert (`add_edge`), `total_cmp` ordnet NaN deterministisch. (b) gleiche Regel in `ppr/{mod,forward_push,dense}.rs`, `percolation.rs:138`, `apprh/shadow.rs`, `tl_hfd/{diffusion,lovasz,shadow}.rs`, `provider.rs`, `community.rs` (Community-IDs/Zuordnung: Iterationsreihenfolge über sortierte Knoten; Seeds/Resolution unverändert). (c) BFS: `HashMap<InternalIndex,f32>` → `Vec<f32>` + Generationszähler oder Bitset (Wiederverwendung über Kontext), Ergebnis identisch. (d) Indexzugriffe in diesen Dateien → `.get()`. Edge Cases: Gleichstand-Scores, leere Seeds, Self-Loops, tombstonierte Kanten, `max_hops=0`.
5. **Gate:** G0 + `tests/determinism_permutation.rs` (Proptest: Einfüge-/Seed-Permutation ⇒ identische Ausgabe, byte-gleich), `ppr_reference_validation`, `leiden_reference_validation`, `ppr_alloc_test` grün; `cargo bench -p contextra-graph --bench csr_traversal_bench` ohne Regression (Baseline-Änderung nur dokumentiert, Root-AGENTS Regel 6).

### WP-04 — Snapshot-/Staging-Trennung, Keys, Config-Basis
1. **DEC-03, DEC-07 (Keys/Prefix), DEC-13 (Felder), DEC-08 (`edges_for_doc` sortiert).** Basis-WP für WP-05/06/07.
2. **Scope:** s. §2. Out: Commit/Rollback-Semantik (WP-05), Loader (WP-06), Hyperedge-Logik (WP-07).
3. **Depends on:** WP-01. **Unblocks:** WP-05, 06, 07.
4. **Schritte:** (a) `csr/keys.rs` (C): `pub(crate) fn entity_key/edge_key/deleted_key/community_key/hyperedge_key/hyperedge_by_entity_key/cascade_key(prefix:&[u8], …) -> Vec<u8>` + Präfix-Konstanten (aus `types.rs`/`cascade.rs`/`hyperedge.rs` hierher; öffentliche Konstanten `HYPEREDGE_PREFIX`, `CASCADE_QUEUE_PREFIX` bleiben als Re-Export an alter Stelle, Werte unverändert); Golden-Test: Bytes identisch zu IST bei leerem Prefix. (b) `CsrGraphConfig.key_prefix: Vec<u8>` (Default leer). (c) `StagingArea` (`staged_entities/edges/removals`, `entity_removals`, Provenienz-Journal `(tx → Vec<(DocId,EdgeId)>)`) aus `GraphInner` herauslösen, im `WriteState` hinter `write_state`-Mutex; Staging-Lesezugriffe (`source_doc_id_at`) über Write-Lock oder entfernen, sofern nur Tests (Verifikation per grep). (d) `GraphInner` → `CsrBase` (`Arc<[T]>`/`ArcSlice` für `offsets,targets,weights,tx_*,business_*,source_doc_ids,out_weight_sums`) + `Delta`; `InnerWriteGuard`: Publikation nur explizit (`publish()`), Drop ohne Klon; `compact` ersetzt `base`. (e) `CsrGraph`-Felder `pub(crate)`; Accessors `config()`; `CsrGraphConfig` bleibt `pub`. (f) `impl GraphCollectionMutation` → `collection_mutation.rs` (unverändert verschoben; Logik WP-07). (g) `edges_for_doc` sortiert (`Vec` aufsteigend). (h) `benches/graph_mutation_bench.rs`: Latenz `add_edge`+`commit` bei N∈{1e3,1e4,1e5} Kanten; Erwartung: flach in N. Edge Cases: Leser halten alten Snapshot während Compaction; `compact` unter Speicherlimit; leerer Graph (`offsets=[0]`); `rebuild_threshold=0`.
5. **Gate:** G1; `tests/snapshot_publication.rs`: (i) Snapshot enthält nie ungecommittete Daten (Thread A stagt, Thread B liest), (ii) alter Snapshot bleibt nach Commit unverändert (`Arc::ptr_eq`-Tests der bestehenden `inner/mod.rs` angepasst), (iii) Keys byte-identisch (Golden); Bench zeigt keine lineare N-Abhängigkeit pro Mutation; `cargo check --workspace --locked` (Engine-Tests nutzen `CsrGraph`-API).

### WP-05 — Commit-/Rollback-/`remove_entity`-Semantik
1. **DEC-04, DEC-05, DEC-06; V-12 (`last_tx_id`).**
2. **Scope:** s. §2. Out: Persistenz-Loader, Hyperedge-Tombstone-Persistenz.
3. **Depends on:** WP-04. **Unblocks:** WP-08, 09.
4. **Schritte:** (a) `add_entity_impl/add_edge_impl/remove_edge_impl`: Storage-Put/Delete vor Stagen; Fehler ⇒ nichts staged, `doc_edge_index` unverändert. (b) `remove_entity`: stage-only (`entity_removals`), Storage-Deletes (`entity`, `deleted`-Marker) bei Stage, Anwendung in `commit_impl`; Inherent-Duplikat (`graph_read/mod.rs:163`) delegiert; (c) `rollback(tx)`: Staging + Provenienz (`DocEdgeIndex::forget_tx(tx)`, neu in `provenance.rs`; `record` erhält `tx`-Tag, bestehende Signatur bleibt via `record_with_tx`) bereinigen; (d) `rollback_to_tx(t)` gem. `DEC-06` inkl. `entity_created_tx` (Vec, parallel `entities`); (e) `commit_impl`: `last_tx_id.fetch_max` erst nach `publish()`; Idempotenz (zweites `commit(tx)` = No-op); (f) `compact`-Trigger unverändert. Edge Cases: `commit` einer unbekannten `tx`; Rollback nach Teil-Commit (nicht möglich → Fehler); `remove_entity` + `add_edge` zur selben Entity in einer `tx`; Reihenfolge Entities→Edges→Removals bleibt (Removals zuletzt ⇒ Löschung gewinnt).
5. **Gate:** G1 + `tests/rollback_semantics.rs` (Phantom-Provenienz weg; `traverse_at(t)` vor/nach `rollback_to_tx`), Storage-Fehlerinjektion via `FaultVfs`/`InMemoryStorageEngine` (fail-after-N-puts ⇒ kein Staging-Rest), `cargo test -p contextra-engine --locked` (3 `remove_entity`-Aufrufer; Tx-Tests), `cargo test -p contextra-testkit --locked` (GraphIndex-Konformanz [UNVERIFIED Pfad]).

### WP-06 — Persistenz-Loader, Keyspace, Recovery
1. **DEC-07 (Loader), V-11 (Replay), DEC-04 (kein stilles Verwerfen).**
2. **Scope:** s. §2. Out: Hyperedge-/Cascade-Schreiblogik (WP-07), Engine-Anpassung (`X-01..X-03`).
3. **Depends on:** WP-04. **Unblocks:** WP-08.
4. **Schritte:** (a) `load_from_storage` = `load_core` (Entities, Edges+Legacy-Payloads, Tombstones, Communities, **Hyperedges** inkl. Legacy-Dezimal-Keys, Sekundärindizes aus Primärdaten, **Cascade-Queue**) mit `key_prefix` aus Config (neue `load_from_storage_with_config(storage, CsrGraphConfig)`); (b) Supersedes-Replay bleibt in `load_from_storage` (Kompatibilität) **nur** über `scan_prefix` auf Dokument-Prefix, falls Engine-Prefix bekannt — sonst Vollscan wie IST, aber Fehler **propagieren** (`tombstone_edges_direct` `?`); `load_core` ohne Replay; Engine migriert auf `load_core`+`apply_supersedes` (`X-03`); (c) `next_hyperedge_id` initialisieren (`max+1`); (d) deterministische Ladereihenfolge (Keys sortiert); (e) korrupte Einzelrecords: Fehler statt `warn!`-Skip bei Entity/Hyperedge (Edge-Key ohne `:` bleibt Skip+`warn`, dokumentiert); (f) Fuzz-Target erweitern (Hyperedge-Payloads). Edge Cases: gemischte Legacy-/neue Payloads, Tombstone-Marker ohne Entity, leeres Storage, Prefix-Kollision (`key_prefix` ist Präfix eines anderen).
5. **Gate:** G1 + `tests/load_roundtrip_property.rs` (Proptest: `load(persist(G)) ≡ G` für Entities/Edges/Hyperedges/Tombstones, Legacy-Fixtures), Crash-Test: Storage-Abbruch mitten im Commit ⇒ Neustart konsistent, Fuzz `cargo fuzz run fuzz_graph_persist -- -max_total_time=60` (falls Toolchain verfügbar), bestehende `persistence_*`-Tests grün; **Persistenzformat unverändert** (Fixture-Vergleich).

### WP-07 — Hyperedge-/Cascade-Durability, ID-Vergabe
1. **DEC-10, DEC-11, DEC-07 (Hyperedge-Keys/Tombstone-Persistenz).**
2. **Scope:** s. §2. Out: Loader (WP-06), Purge (WP-08).
3. **Depends on:** WP-04. **Unblocks:** WP-08, 09.
4. **Schritte:** (a) `persist_hyperedge` nutzt `keys::hyperedge_key`/`hyperedge_by_entity_key`; (b) `tombstone_hyperedge` bleibt sync/Memory, neu `async persist_hyperedge_tombstone(tx,id)` (schreibt Payload mit `tx_valid_to`); Worker-/Cascade-Pfade rufen es; (c) `process_cascade_queue`: Peek (`front` clone) → Tombstone+Persist → `storage.delete(queue_key)` mit `?` → `pop_front`; Fehler ⇒ Item bleibt, Rückgabe `Err`; (d) `next_hyperedge_id: AtomicU64` (`fetch_add`), Nutzung in `collection_mutation.rs` und `entity_extraction.rs`; Doppel-ID ⇒ `DuplicateHyperEdgeId` (existiert); (e) `ConsolidationNodesGuard`-Doku (kein Lock); (f) Modulzyklus `graph_write::hyperedge → cascade` auflösen (Konstanten aus `keys.rs`); (g) `cascade_invalidate_*`: Persistenzfehler propagieren, Report enthält tatsächliche Zähler. Edge Cases: Zyklus in `child_to_parents`, Fan-out > 1000 (`BudgetExhausted`/Teilverarbeitung dokumentiert), bereits tombstonierte Hyperedge, Crash zwischen Tombstone-Persist und Queue-Delete.
5. **Gate:** G1 + `tests/cascade_queue_ack.rs` (Fehlerinjektion `storage.delete`/`put` schlägt fehl ⇒ Item bleibt, Retry konvergiert), `hyperedge_cascade_crash_recovery`, `hyperedge_compact_race`, parallele `relate_n_ary` ohne Doppel-ID (Stress), Engine-Tests (`background_workers`, `collection/relate`).

### WP-08 — Erasure-Primitive
1. **DEC-09.** 2. **Scope:** `src/purger.rs`, `src/erasure.rs`, `tests/erasure_purge_doc.rs`. Out: `GraphErasure`-Adapter (`X-05`, blockiert), Engine-Verdrahtung.
3. **Depends on:** WP-01, 05, 06, 07. **Unblocks:** WP-10.
4. **Schritte:** `pub async fn purge_doc(graph:&CsrGraph, doc:DocId, tx:TxId)->Result<PurgeReport>`: (1) Kanten via `edges_for_doc` ∪ `hyperedges_for_doc`; (2) Storage-Keys löschen (Edge, Hyperedge, `by_entity`, Queue); (3) Tombstone setzen; (4) `compact` erzwingen; (5) `doc_edge_index.remove_doc`, `doc_to_*` bereinigen; (6) Zähler = tatsächliche Mutationen; verwaiste Entities **nicht** löschen (Entscheidung: Entity-Löschung ist Engine-Politik; dokumentiert). `GraphPurger::purge` (sync `Purger`-Trait): `#[deprecated]`, ruft keine erfundenen Werte; `bytes_freed=0`; `TxId(u64::MAX)`-Nutzung entfernen (Fehler `Unsupported`, falls Sync-Trait keinen Async-Pfad erlaubt — Ports-Trait prüfen). Edge Cases: Doc ohne Kanten, Doc mit Hyperedge-Kind-Hierarchie (Cascade), Wiederholung (idempotent), Storage-Fehler mitten drin (Teilerfolg dokumentiert + wiederholbar).
5. **Gate:** G1 + `tests/erasure_purge_doc.rs`: nach `purge_doc` + `load_from_storage` kein Slot/Key mit `source_doc_id==doc` (Scan aller `__graph:*`-Keys, Raw-Byte-Suche der DocId im Storage-Dump), Zähler-Äquivalenz, Idempotenz, Fault-Injection.

### WP-09 — Concurrency-Verifikation
1. **DEC-11, DEC-03.** 2. **Scope:** `tests/loom_snapshot_commit.rs` (`#![cfg(loom)]`), `tests/lock_order_stress.rs` (Create-only).
3. **Depends on:** WP-05, WP-07. **Unblocks:** WP-10.
4. **Schritte:** Loom-Modell: 1 Writer (stage→commit) vs. 2 Reader ⇒ Reader sehen nur committete Zustände, nie Teilzustand; Stress: 8 Threads `add_edge/commit/traverse/relate_n_ary/process_cascade_queue`, Timeout-Watchdog (Deadlock ⇒ Fail), Lock-Order-Assertion per Debug-Hook (falls WP-04 einen anbietet; sonst Test ohne Hook). `SessionBranchTree`: bestehender Stress (`tests/stress_dag.rs`) bleibt.
5. **Gate:** `RUSTFLAGS="--cfg loom" cargo test -p contextra-graph --test loom_snapshot_commit --release --locked` (loom-Verfügbarkeit offline [UNVERIFIED]); Stress-Test 10× wiederholt grün.

### WP-10 — Hardening-Sweep & Abschluss-Sync
1. **DEC-15; Abschluss `AGENTS.md`-Sync.** 2. **Scope:** Restdateien (s. §2), Doku-Sync.
3. **Depends on:** alle. **Unblocks:** –.
4. **Schritte:** verbleibende Indexzugriffe/`as`-Casts (`cast_possible_truncation` warn) beheben; `grep -rE "\.unwrap\(\)|\.expect\(" src` außerhalb `#[cfg(test)]` = 0 (bereits IST); `API.md`/`SPEC.md`-Abgleich gegen Code (Symbole, Pfade, `DEC`/`WP`-IDs); `STATUS.md` verdichten; Root-`capabilities.toml`/`docs/SPEC.md` Errata prüfen (`DEC-01` ändert keine Kante ⇒ kein Erratum; `DEC-08`-Regel ändert AGENTS-Aussage ⇒ in `AGENTS.md` markiert).
5. **Gate:** G0 + `cargo clippy -p contextra-graph --all-targets --all-features -- -D warnings`, Feature-Matrix (`--no-default-features`, default, `--all-features`, `docid-128`), `cargo check --workspace --locked`, `cargo test -p contextra-engine --locked`.
