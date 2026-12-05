# PLAN.md — `contextra-graph` (Implementierungsspezifikation)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

- **Stand:** 2026-12-02
- **Basis-HEAD:** `b792f7f32` (Detail-Analyse `7c4f50b80`)
- **Normative Rangfolge (`docs/SPEC.md` §2):**
  1. `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`)
  2. `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`…`D-37`)
  3. `capabilities.toml` (Ring `0`, Klasse `A`, `unsafe_island = false`, `may_depend_on = ['contextra-ports', 'contextra-types']`)
  4. Code am `HEAD b792f7f32`
  5. **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** `evidence/bench-20261201T030735Z-868a64362/logs/049_stress__graph.log`, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`P-03`, `P-04`, `G-03`, `G-04`, `M-07`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`B-03`, `P-01`, `WP-P0-4`, `WP-13`)
- **Begleitdokumente:** `API.md` (externe Grenze), `SPEC.md` (interne Architektur), `STATUS.md` (Live-Board), `AGENTS.md` (Pflegeregeln)
- **Standard-Gate:** `./scripts/verify.sh -p contextra-graph` (inkl. `cargo fmt --all --check`, `cargo clippy -p contextra-graph --all-targets -- -D warnings`, `cargo test -p contextra-graph --locked`)

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-graph` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| `SPEC` §4 `R-9` | `autotests = false` (`Cargo.toml:8`, `[[test]] = 1` `integration.rs` ab `faa991a9d` umgesetzt); Orphans `contract.rs`/`storage.rs`, optionale Core-Deps & `docid-128`-Forwarding bereinigen | `GR-01` | `F0.5` |
| Fehlerinventar `G-03` · `SPEC` §4 `R-7`, `D-33` | `scc` (`RUSTSEC-2026-0205`) in `hyperedge.rs` durch `BTreeMap` ersetzen | `GR-02` | `F1.1` |
| Fehlerinventar `M-07` · `SPEC` §3.2 #2, §5, `D-34` Rev. 6 (`E-34`) | `purger.rs` (`GraphPurger`) entfernen; schlankes `GraphErasure` (`tombstone` + `compact` + `GraphScanner`) für `LayerRegistry` | `GR-03` | `F1.2` |
| Fehlerinventar `M-07` · `SPEC` §3.2 `D-33` | ~4,9k LOC tote Module (`apprh/`, `session_dag.rs`, `tl_hfd/`, `consistency_enforcement.rs`, `edge_reinforcement*`, `entity_extraction.rs`, `provider.rs`, `provenance.rs`, `hyperedge_suggest.rs`, `ppr_stream.rs`) löschen | `GR-04` | `F1.7` |
| Fehlerinventar `G-03` · `SPEC` §4 `R-7` | `bincode` (`RUSTSEC-2025-0141`) entfernen → handgeschriebene LE-Codecs `CGE3`/`CGP3`/`CGH3` + 0.1.0-Format-Cut-Rebuild | `GR-05` | `F3.7` |
| Fehlerinventar `P-03`, `P-04`, `G-04` · Audit `B-03`, `P-01`, `WP-P0-4`, `WP-13` · `SPEC` §4 `R-1`, §7.5, §8.3 | `CsrBase` + `GraphDelta` + `GraphWriterState` (`O(E·(N+E))` → amortisiert `O(1)`); Zero-Copy-`SnapshotGraphView` für PPR; 0 `.expect()` in `cow.rs:176,183,283`; 3 Release-Tests in `049_stress__graph.log` beheben | `GR-06`–`GR-09` | `F3.7` |

---

## 1. Baseline & Evidenz (am HEAD `b792f7f32`, Detail-Analyse `7c4f50b80`)

*(Hinweis zum Fortschritt seit `7c4f50b80`: Commit `faa991a9d` hat `Cargo.toml:8` auf `autotests = false` gesetzt und `tests/integration.rs` gebündelt sowie Anpassungen in `cow.rs`/`inner/mod.rs`/`purger.rs` eingebracht; die offenen Befunde `GR-01`–`GR-09` bleiben anhand des Zielzustands abzuarbeiten.)*

| Bereich | Verifizierter IST-Zustand & Beleg (`Datei:Zeile` / Log) | Auswirkung auf Produktziele (`P2`, `P4`, `P5`) |
|---|---|---|
| **Test-Binaries & Orphans** | **54** separate Integrations-Testdateien unter `crates/contextra-graph/tests/` (ohne `autotests = false` in `Cargo.toml`) erzeugen `9m 40s` Release-Test-Kompilierzeit (`049_stress__graph.log:1-58`). Zwei verwaiste, unkompilierte Dateien im `src/`-Baum: `src/contract.rs` (21 LOC), `src/storage.rs` (81 LOC). | **P5 / R-9:** Massive Link-/Compile-Latenz in CI und Stress-Läufen; nicht geprüfter Totcode. |
| **3 rote Release-Tests (`R-03c`)** | `049_stress__graph.log` (`--lib`: `217 passed; 3 failed`, Zeilen `122, 124, 283-305`):<br>1. `csr::tests::basic_tests::test_wallclock_txid_debug_assert_panics` (`src/csr/tests/basic_tests.rs:584-600`, `#[should_panic(expected = "AGT-GRAPH-001")]` auf `debug_assert!` aus `mutations.rs:24-28`).<br>2. `csr::tests::basic_tests::test_sentinel_txid_zero_debug_assert_panics` (`src/csr/tests/basic_tests.rs:603-617`, ebenfalls `debug_assert!`).<br>3. `ppr::tests::context_tests::test_forward_push_performance_benchmark_vs_dense` (`src/ppr/tests/context_tests.rs:779-783`: fordert im Release-Profil `speedup >= 50.0`, erreicht `3.18x` [`1,14 ms` vs. `3,61 ms`] auf 50k Knoten). | **P5:** `cargo test --release -p contextra-graph` ist rot. |
| **Quadratischer Deep-Clone (`R-03b`)** | `CsrGraph` (`src/csr/graph_write/mod.rs:28-29`) hält `inner: Arc<ArcSwap<GraphInner>>` und `write_state: Arc<Mutex<GraphInner>>`. `InnerWriteGuard::drop` (`src/csr/inner/mod.rs:176-181`) publiziert bei `self.changed == true` via `self.arc_swap.store(Arc::new((*self.guard).clone()))`. `GraphInner` (`src/csr/inner/mod.rs:26-62`) enthält neben 5 `cow.rs`-Feldern **15+ `Arc`-Collections** und legt `staged_entities`/`staged_edges`/`staged_removals` direkt in den Reader-Snapshot.<br>Evidenz (`docs/contextra-fehlerinventar-und-implementierungsspezifikation.md:97`): `369,5 ms` (1k/3k) → `17,82 s` (5k/15k) = **48×**, `harness_scale__100000` stirbt mit **`SIGKILL` (`rc=-9`)**, `csr_benchmark` `5,1269 ms > 1,0 ms`. | **P2:** $O(E \cdot (N + E))$ statt amortisiert $O(1)$ je Mutation; Snapshot zeigt ungecommitteten Zustand. |
| **Snapshot-PPR Rebuild (`R-03a`)** | `compute_ppr_at` (`src/ppr/snapshot.rs:95-133`) erzeugt pro Query `GraphInner::new()`, klont Maps, sammelt `Vec<EdgePayload>` für `0..num_nodes`, befüllt `pending_edges` & Hyperedges und ruft `snapshot.compact()` (`:129`) auf ($O(N + E \log E)$). Zudem rufen `personalized_page_rank` (`src/csr/graph_index/mod.rs:111`) und `personalized_page_rank_at` (`:143`) vorab `compact_async()` auf. Referenzgegenstück: `SnapshotPathGraph<'a>` (`src/path_rag/snapshot.rs:21-108`). | **P2:** Hohe Latenz und Speicherallokation pro historischer PPR-Abfrage. |
| **Letzte 3 Produktions-`.expect()` (`R-1`)** | `src/csr/inner/cow.rs:176` (`CowVec::index`), `:183` (`CowVec::index_mut`), `:283` (`CowIdMap::index`) — die letzten 3 produktiven `.expect()`-Stellen im gesamten Workspace (`docs/SPEC.md` §1 P5, §4 R-1). Zusätzlich aktive `[]`-Zugriffe u. a. in `mutations.rs:64,246`, `entity.rs:18,29`, `compaction.rs:33,47`, `graph_index/mod.rs:28,29,55`, `tombstone.rs:47,48`, `graph_write/mod.rs:190`, `path_rag/snapshot.rs:49,50,52,70`. | **P5:** Verstößt gegen `expect_used = "deny"` und `indexing_slicing = "deny"`. |
| **Supply Chain (`R-7`)** | `Cargo.toml:44`: `scc = "2"` (`RUSTSEC-2026-0205`, in `src/hyperedge.rs:10,271-275` für `RoleInterner`).<br>`Cargo.toml:41`: `bincode` (`RUSTSEC-2025-0141`, in `src/csr/graph_persist.rs:31,52,94,114,135,155,167`, `src/hyperedge.rs:193,201,204` sowie in toten Modulen/Tests). | **P5:** Blockiert `cargo deny check` mit `advisories.ignore = []`. |
| **Legacy-Purger vs. `GraphErasure` (`E-34`)** | `src/purger.rs` (117 LOC): `GraphPurger` (`impl Purger`) nutzt `TxId::new(u64::MAX)` (`:50`), erfindet `bytes_freed` (`:53`) und hängt an `doc_edge_index` (`:54`). In `contextra-engine/src/contextra_impl/lifecycle.rs:131` ist `LayerRegistry::default()` leer; es fehlt ein schlankes `GraphErasure` (`impl ErasureLayer`). | **P4 / D-34 Rev. 6:** Graph-Schicht fehlt in der einheitlichen `ErasureLayer`-Kette. |
| **Tote Module (`D-33`)** | 11 Module/Verzeichnisse ohne Produktionsaufrufer in `src/` (**4.999 LOC** gemessen mit `wc -l`): `apprh/` (1.107), `session_dag.rs` (1.008), `tl_hfd/` (862), `consistency_enforcement.rs` (481), `entity_extraction.rs` (318), `provider.rs` (298), `edge_reinforcement_buffer.rs` (218), `provenance.rs` (194), `hyperedge_suggest.rs` (184), `edge_reinforcement.rs` (170), `ppr_stream.rs` (159), plus `src/csr/inner/reinforcement.rs`, `src/ppr/shadow_hook.rs` und ~15 zugehörige Tests unter `tests/`. | **P2 / P5:** Unnötige Wartungs-, Feature- und `bincode`-Altlasten. |
| **Manifest, Fehler, Commit/Rollback & Persistenz** | • `Cargo.toml:16-34`: `contextra-types`/`contextra-ports` als `optional = true`; `docid-128 = []` ohne Weiterleitung.<br>• `error.rs`: kein `impl From<GraphError> for ContextraError`.<br>• `mutations.rs:41-84`: `remove_entity` mutiert direkt und committet implizit (`:81`).<br>• `graph_index/mod.rs:260-262`: `rollback_to_tx` ist ein No-op.<br>• `graph_persist.rs:76-268`: kein `key_prefix`, kein Hyperedge-/Queue-Reload, Full-Scan `b""` (`:212`).<br>• `graph_write/mod.rs:224`: `max_hyperedge_id() + 1` (TOCTOU); `hyperedge.rs:64,98`: `process_cascade_queue` poppt vor Persist und verwirft `storage.delete`-Fehler; `CsrGraph`-Felder `pub` (`graph_write/mod.rs:26-35`). | **P3 / P5:** Fehlende Snapshot-/Tx-Sauberkeit, unvollständige Recovery, schwache Kapselung. |

---

## 2. Schwachstellen- & Optimierungsmatrix

| ID | Komponente / Stelle | IST-Problem (Beleg) | Maßnahme & Trade-off | Prio | MSA-Ref | Ziel-WP |
|---|---|---|---|---|---|---|
| **GR-01** | `tests/` (54 Binaries), Orphans, `Cargo.toml` | 54 Test-Executables (`9m 40s` Link-Zeit), unkompilierte `contract.rs`/`storage.rs`, optionale Core-Deps, `docid-128` nicht weitergeleitet | `autotests = false`, Konsolidierung auf **≤ 8** Test-Binaries; `contract.rs`/`storage.rs` löschen; harte Deps `types`/`ports`; `docid-128` forwarden | **P0** | §4 `R-9`, §9 `F0.5` | **`F0.5`** |
| **GR-02** | `Cargo.toml:44`, `hyperedge.rs:10,271-275` | `scc = "2"` (`RUSTSEC-2026-0205`) in `RoleInterner` | `RoleInterner` auf `parking_lot::RwLock<RoleInternerTable>` (`BTreeMap<String, RoleId>` + `Vec<String>`) umbauen; `scc` entfernen | **P0** | §4 `R-7`, §9 `F1.1` | **`F1.1`** |
| **GR-03** | `purger.rs`, neue `erasure.rs` | Legacy-`GraphPurger` (`TxId(u64::MAX)`, Fake-`bytes_freed`); `LayerRegistry` ohne Graph-Layer | `purger.rs` entfernen; schlankes `GraphErasure` (`impl ErasureLayer` mit `tombstone` + `compact` + `GraphScanner`) bereitstellen | **P0** | §3.2 Nr. 2, §5 `D-34` Rev. 6, `E-34`, `F1.2` | **`F1.2`** |
| **GR-04** | 11 tote Module + `reinforcement.rs`/`shadow_hook.rs` | 4.999 LOC toter Ring-0-Code (`D-33`), unnötige Feature-Gates (`apprh-diffusion`, `edge-reinforcement-learning`, `experimental-graph`) | Module, Re-Exports, tote Features, `edge_store`, `consistency_enforcer`, `doc_edge_index` (`doc_to_edges` im Delta reicht) + tote Tests löschen | **P1** | §3.2 Nr. 4 `D-33`, §9 `F1.7` | **`F1.7`** |
| **GR-05** | `Cargo.toml:41`, `graph_persist.rs`, `hyperedge.rs` | `bincode` (`RUSTSEC-2025-0141`) in `Entity`, `PersistedEdgePayload`, `HyperEdge` | Handgeschriebene versionierte LE-Codecs (`b"CGE3"`, `b"CGP3"`, `b"CGH3"`) + CRC-32 + goldene Fixtures + `FormatIncompatible` bei fehlendem Magic-Header (0.1.0-Format-Cut); `bincode` entfernen | **P0** | §4 `R-7`, §9 `F3.7` | **`F3.7`** |
| **GR-06** | `csr/inner/mod.rs:26-62,176-181`, `cow.rs:176,183,283` | Quadratischer Deep-Clone (`369,5 ms → 17,82 s`), `SIGKILL` bei `100k`, Staging im Snapshot, **3 `.expect()`** in `cow.rs` | Dreiteilung `CsrBase` (`Arc`) + `GraphDelta` (`Arc`, Compact ab `max(4_096, base_edges / 8)`) + `GraphWriterState` (`parking_lot::Mutex`); `Index`/`IndexMut` in `cow.rs` entfernen | **P0** | §1 P2/P5, §4 `R-1`, §7.5 `R-03b` | **`F3.7`** |
| **GR-07** | `ppr/snapshot.rs:95-133`, `traversal.rs`, `community.rs` | `compute_ppr_at` baut komplettes `GraphInner` + `compact()` pro Query; fehlende Tie-Breaks | Allokationsfreie `SnapshotGraphView<'_>(&CsrBase, &GraphDelta, seq)`; totale Ordnung `(score desc, EntityId asc)`; wiederverwendbarer Scratch-Buffer | **P0** | §7.5 `R-03a`, §9 `F3.7` | **`F3.7`** |
| **GR-08** | `csr/tests/basic_tests.rs:584-617`, `ppr/tests/context_tests.rs:780` | 3 rote Release-Tests in `049_stress__graph.log` | `#[cfg(debug_assertions)]` auf die 2 Debug-Assert-Tests; Wanduhr-Assertion `>= 50x` in Criterion-Bench (`benches/`) auslagern | **P0** | §7.5 `R-03c`, §9 `F3.7` | **`F3.7`** |
| **GR-09** | `error.rs`, `mutations.rs`, `graph_index/mod.rs`, `graph_persist.rs`, `hyperedge.rs` | Kein `From<GraphError>`; `remove_entity` committet implizit; `rollback_to_tx` No-op; kein `key_prefix`/Hyperedge-Reload; Pop-vor-Persist; TOCTOU-Hyperedge-ID; `pub`-Felder; `[]`-Slicing | `From<GraphError> for ContextraError`; stage-only `remove_entity`; echte `rollback_to_tx`; `csr/keys.rs` + `key_prefix`; Hyperedge-/Queue-Reload; Peek→Persist→Ack; `AtomicU64 next_hyperedge_id`; Loom-/Stress-Tests; `[]` → `.get()` | **P1** | §4 `R-1`/`R-3`, §7.5, §9 `F3.7` | **`F3.7`** |

---

## 3. Kapselung, Datenmodell & Invarianten

### 3.1 Ring-0-Grenze & Sichtbarkeit
- `#![forbid(unsafe_code)]`, `#![deny(clippy::await_holding_lock, clippy::await_holding_invalid_type)]`, `#[deny(dead_code)]`.
- Ring 0 ohne `tokio`-Runtime-Dependency (`tokio` nur in `[dev-dependencies]`); alle internen Imports strikt abwärts:
  - **L0:** `error`, `arc_slice`, `csr/keys`, `csr/types`, `csr/visibility`, `csr/codecs`
  - **L1:** `csr/inner` (`mod.rs`, `base.rs`, `delta.rs`, `cow.rs`, `compaction.rs`, `estimate.rs`)
  - **L2:** `csr/graph_{write,read,index,persist}`, `csr/path_graph`, `hyperedge`
  - **L3:** `cascade`, `erasure`, `community`, `ppr` (inkl. `snapshot.rs`), `path_rag`, `percolation`
  - **L4 (nur Test):** `test_doubles` (`#[cfg(any(test, feature = "test-utils"))]`)
- Modulzyklus `csr::graph_write::hyperedge → cascade → csr::CsrGraph` wird in `csr/keys.rs` über gemeinsam genutzte Key-Formatter gebrochen.
- `CsrGraph`-Felder werden `pub(crate)` mit expliziten Read-Accessoren (`config()`, `storage()`, `last_tx_id()`, `inner_read()`).

### 3.2 Dreiteilung des Graph-Zustands (`R-03b`, `docs/SPEC.md` §8.7)
```text
CsrGraph
 ├── inner: Arc<ArcSwap<GraphSnapshot>>          [Lock-freier Reader-Snapshot — NUR committeter Zustand]
 │     └── GraphSnapshot {
 │           base:  Arc<CsrBase>,                [Unveränderliche komprimierte CSR-Arrays]
 │           delta: Arc<GraphDelta>,             [Kompakte Delta-Adjazenz + Tombstones + Hyperedges]
 │           communities_loaded: bool,
 │         }
 └── write_state: Arc<Mutex<GraphWriterState>>   [Single-Writer — KOMPLETT außerhalb Reader-Snapshot]
       ├── working_base: Arc<CsrBase>
       ├── working_delta: GraphDelta
       ├── staged_entities: BTreeMap<(TxId, EntityId), Entity>
       ├── staged_edges: BTreeMap<(TxId, EntityId), Vec<StagedEdgePayload>>
       ├── staged_removals: BTreeMap<TxId, Vec<(EntityId, EntityId)>>
       ├── staged_entity_removals: BTreeMap<TxId, Vec<EntityId>>
       └── entity_created_tx: BTreeMap<EntityId, TxId>   [für rollback_to_tx]
```
- **`CsrBase`** (`Arc`): `id_map: CowIdMap`, `reverse_map: CowVec<EntityId>`, `entities: CowVec<Entity>`, `offsets: Arc<Vec<usize>>`, `targets: Arc<Vec<InternalIndex>>`, `weights: Arc<Vec<f32>>`, `tx_valid_froms: Arc<Vec<TxId>>`, `tx_valid_tos: Arc<Vec<TxId>>`, `business_valid_froms: Arc<Vec<i64>>`, `business_valid_tos: Arc<Vec<i64>>`, `source_doc_ids: Arc<Vec<DocId>>`, `out_weight_sums: CowVec<f32>`, `communities: Arc<BTreeMap<EntityId, u64>>`.
- **`GraphDelta`** (`Arc`):
  - `delta_edges: BTreeMap<InternalIndex, Arc<Vec<EdgePayload>>>` + `delta_edge_count: usize`
  - `tombstoned_edges: BTreeSet<(InternalIndex, InternalIndex)>`
  - `tombstoned_entities: BTreeSet<InternalIndex>` (bis zur nächsten Compaction in `CsrBase` markiert)
  - `tx_to_overrides: BTreeMap<usize, TxId>` (für Tombstones auf bereits kompaktierten `CsrBase`-Kanten ohne `Arc<Vec<TxId>>`-Vollklon!)
  - `doc_to_edges: BTreeMap<DocId, BTreeSet<(EntityId, EntityId)>>`
  - `hyperedges: BTreeMap<HyperEdgeId, Arc<HyperEdge>>`, `doc_to_hyperedges`, `hyperedge_index`, `child_to_parents`.
- **Kompaktierungsschwelle:** `compact_if_needed` kompaktiert `GraphDelta` in ein neues `CsrBase` erst ab `delta_edges >= max(4_096, base_edges / 8)` (wobei `base_edges = working_base.targets.len()` und `CsrGraphConfig::rebuild_threshold` als Mindest-/Test-Override respektiert wird, Default `4_096`).
- **Publikationsinvariante:** `add_entity`, `add_edge`, `remove_edge`, `remove_entity` mutieren ausschließlich `staged_*` unter `GraphWriterState` und veröffentlichen **keinen** Snapshot. Erst `commit(tx)` / `compact()` / `tombstone_*` wendet Änderungen auf `working_delta` (bzw. `working_base`) an, publiziert `Arc::new(GraphSnapshot { base: working_base.clone(), delta: Arc::new(working_delta.clone()), ... })` in `inner` und erhöht anschließend `last_tx_id` (`Ordering::Release`).

### 3.3 Zero-Copy-Snapshot-PPR (`R-03a`) & Determinismus (`R-3`)
- `SnapshotGraphView<'a>` bündelt `(&'a CsrBase, &'a GraphDelta, as_of_tx: TxId)` + `deleted_nodes: &'a DeletedView` und liefert Iteratoren für ausgehende Kanten und sichtbare Hyperedges on-the-fly über `is_edge_visible_bitemporal(...)` — **0** `GraphInner`-Klone, **0** `compact()`-Aufrufe im Query-Pfad.
- **Zero-Panic (`R-1`):** `CowVec<T>` und `CowIdMap` bieten ausschließlich fallible `get(&self, ...) -> Option<...>` / `get_mut(&mut self, ...) -> Option<...>`; kein `Index`/`IndexMut`, kein `.expect()`, kein `[]`.
- **Determinismus (`R-3`):** Alle ausgegebenen Ergebnisse (`traverse*`, `ppr*`, `edges_for_doc`, `hyperedges_for_*`, `community`) sind total geordnet (`score_b.total_cmp(&score_a).then_with(|| id_a.cmp(&id_b))` bzw. aufsteigend nach `EntityId` / `HyperEdgeId`).

### 3.4 Lock-Hierarchie & Atomics
| Rang | Lock / Primitive | Halter | Regel |
|---|---|---|---|
| **L1** | `CsrGraph.write_state` (`parking_lot::Mutex<GraphWriterState>`) | Mutationen, `commit`, `compact`, `tombstone_*`, `rollback*` | **Nie** über `.await` halten; nach `ArcSwap::store` sofort droppen |
| **L2** | `CsrGraph.cascade_queue` (`parking_lot::Mutex<VecDeque<(DocId, HyperEdgeId)>>`) | `enqueue_cascade_deferred`, `process_cascade_queue` | **Nie** gleichzeitig mit `L1` halten |
| **Blatt** | `RoleInterner.inner` (`parking_lot::RwLock`), `GraphErasure.erased_docs` (`parking_lot::RwLock`), `ArcSwap::load` | Read/Intern/Gate | Keine verschachtelten Locks |
| **Atomics** | `last_tx_id: AtomicU64`, `next_hyperedge_id: AtomicU64` | `commit` (`Release`/`Acquire`), `relate_n_ary` (`Relaxed` nach Recovery-`fetch_max`) | Kein `max_hyperedge_id() + 1` |

---

## 4. DAG & Cross-Crate-Schnittstellen

### 4.1 Abhängigkeits-DAG (`TASKS.md` / `docs/SPEC.md` §11)
```text
F0.5 (Test-Konsolidierung autotests=false, Orphans weg, Deps/docid-128)
  │
  ▼
F1.1 (scc → BTreeMap in hyperedge.rs, Cargo.toml-Bereinigung)
  │
  ├───────────────────────────────┐
  ▼                               ▼
F1.2 (purger.rs weg,             F1.7 (~4,9k LOC tote Module D-33 entfernen)
       GraphErasure + Scanner)    │
  │                               │
  └───────────────┬───────────────┘
                  ▼
F3.7 (LE-Binär-Codecs CGE3/CGP3/CGH3, Golden-Fixtures, bincode raus)
  │
  ▼
F3.7 (CsrBase + GraphDelta + GraphWriterState, SnapshotGraphView,
       0 .expect() in cow.rs, 3 Release-Tests, Commit/Rollback/Keys/Loom)
```

### 4.2 Disjunkte Datei-Ownership über WPs
- `F0.5` berührt `Cargo.toml` (`[[test]]` + Deps/Features), löscht `src/contract.rs` & `src/storage.rs`, konsolidiert `tests/*.rs` (≤ 8 Binaries).
- `F1.1` berührt `Cargo.toml` (`scc` raus) & `src/hyperedge.rs` (`RoleInterner`).
- `F1.2` löscht `src/purger.rs`, erstellt `src/erasure.rs`, passt `src/lib.rs` (nur `purger` → `erasure`) und `capabilities.fragment.toml` an.
- `F1.7` löscht die 11 toten Module (`D-33`) + `src/csr/inner/reinforcement.rs` + `src/ppr/shadow_hook.rs` + zugehörige Integrationstests und entfernt `edge_store` / `consistency_enforcer` / `doc_edge_index` aus `lib.rs`, `Cargo.toml`, `ppr/mod.rs`, `csr/types.rs`, `csr/graph_write/*`, `csr/graph_index/mutations.rs`.
- `F3.7` erstellt `src/csr/codecs.rs` und `tests/fixtures/*.bin`, ersetzt `bincode` in `Cargo.toml`, `src/csr/graph_persist.rs`, `src/hyperedge.rs`, `src/community/tests.rs`, `src/csr/tests/graph_index_tests.rs`.
- `F3.7` baut `src/csr/inner/**`, `src/ppr/**`, `src/csr/keys.rs`, `src/csr/graph_{write,read,index,persist}`, `src/error.rs`, `src/cascade.rs`, `src/community.rs`, `src/percolation.rs`, `src/path_rag/**`, `src/csr/tests/basic_tests.rs`, `src/ppr/tests/context_tests.rs`, `benches/` und `tests/` um.

### 4.3 Cross-Crate-Schnittstellen (Handoff-Verträge)
| Gegenüber | Vertrag / Auswirkung (außerhalb des `contextra-graph`-Scopes separat zu koordinieren) |
|---|---|
| **`contextra-ports`** | `GraphIndex` (`add_*`, `remove_edge`, `commit`, `rollback*`, `traverse*`, `personalized_page_rank*`), `GraphCollectionMutation` (`relate_n_ary`), `ErasureLayer` + `LayerScanner` (`WitnessLayer::CsrGraph`). |
| **`contextra-types`** | `Entity`, `EntityId`, `DocId` (`u64` / `u128` unter `docid-128`), `TxId`, `Edge`, `PprConfig`, `ContextraError` (`Serialization` bzw. `FormatIncompatible` bei `F3.7`). |
| **`contextra-engine`** | • **`F1.2`:** `contextra_impl/lifecycle.rs` / `collections.rs` registriert `GraphErasure` in `LayerRegistry` (`LayerOrder`: `TextErasure → GraphErasure → HnswErasure → StoreErasureKernel`).<br>• **`F3.7`:** `Collection::open` löst bei `FormatIncompatible` / fehlendem Magic-Header (`CGE3`/`CGP3`/`CGH3`) deterministischen Rebuild aus dem LSM-Primärspeicher aus (`docs/SPEC.md` §4 `R-7`).<br>• **`F3.7`:** `collections.rs:72,182` nutzt `load_from_storage_with_config` (`key_prefix`), `relate.rs:148,178` delegiert Hyperedge-ID & Keys an `CsrGraph`/`csr::keys`, Aufrufer von `remove_entity` committen explizit (`DEC-05`), `maintenance.rs` ruft `compact()` nach `erase()`. |

---

## 5. Detail-Work-Packages (`F0.5`, `F1.1`, `F1.2`, `F1.7`, `F3.7`, `F3.7`)

### `F0.5` — Test-Binary-Konsolidierung (`autotests = false`), Orphans & Manifest-Basis
1. **Ziel & Norm-Ref:** `docs/SPEC.md` §4 `R-9`, §9 `F0.5`; `DEC-01`, `DEC-02`, `DEC-14`. Reduziert die **54** Integrations-Test-Binaries auf **≤ 8** konsolidierte Binaries, löscht unkompilierte Orphans und härtet `Cargo.toml`-Features.
2. **Scope:**
   - **Modify:** `crates/contextra-graph/Cargo.toml`, `crates/contextra-graph/src/lib.rs`, `crates/contextra-graph/src/test_doubles.rs`.
   - **Delete:** `crates/contextra-graph/src/contract.rs` (21 LOC), `crates/contextra-graph/src/storage.rs` (81 LOC).
   - **Create / Consolidate:** `crates/contextra-graph/tests/{csr_suite.rs, hyperedge_suite.rs, ppr_path_suite.rs, community_persistence_suite.rs, module_reachability.rs}` (und Bündelung der bestehenden Tests als Submodule; `tests/`-Dateien der `D-33`-Module verbleiben bis `F1.7` in einem eigenen konsolidierten `legacy_d33_suite.rs` oder werden nach `F1.7` direkt mitabgebaut).
   - **Out-of-Scope:** Entfernen von `scc` (`F1.1`), `purger.rs` (`F1.2`), `D-33`-Modulen (`F1.7`), `bincode` (`F3.7`), Release-Test-Fixes (`F3.7`).
3. **Abhängigkeiten:** Depends on: `–` · Unblocks: `F1.1`.
4. **Exakte Implementierungsschritte:**
   - In `Cargo.toml`: `autotests = false` im `[package]`-Abschnitt setzen und maximal **6–8** explizite `[[test]]`-Einträge definieren.
   - `contextra-types` und `contextra-ports` in `Cargo.toml:33-34` von `optional = true` auf Pflicht-Dependencies umstellen (`types-compat = []`, `ports-compat = []` als leere Aliase für Downstream-Kompatibilität); `docid-128 = ["contextra-types/docid-128"]` (`Cargo.toml:21`); `test-utils = []` ergänzt und `src/test_doubles.rs` in `src/lib.rs:59` mit `#[cfg(any(test, feature = "test-utils"))]` gaten.
   - `src/contract.rs` und `src/storage.rs` löschen; in `tests/module_reachability.rs` sicherstellen, dass jede `.rs`-Datei unter `src/` per `mod` erreichbar ist.
5. **Tests & Verifikations-Gate:**
   - `cargo check -p contextra-graph --no-default-features --locked`
   - `cargo check -p contextra-graph --features docid-128 --locked`
   - `cargo test -p contextra-graph --locked` (Verifikation: ≤ 8 Test-Binaries unter `[[test]]`, keine verwaiste `src/**/*.rs`).

---

### `F1.1` — `scc` aus `Cargo.toml` / `hyperedge.rs` durch `BTreeMap` ersetzen (`R-7`)
1. **Ziel & Norm-Ref:** `docs/SPEC.md` §4 `R-3`, §4 `R-7` (`RUSTSEC-2026-0205`), §9 `F1.1`; `D-33`. Beseitigt die `scc = "2"`-Abhängigkeit vollständig aus `contextra-graph`.
2. **Scope:**
   - **Modify:** `crates/contextra-graph/Cargo.toml` (`scc = "2"` aus Zeile `44` entfernen), `crates/contextra-graph/src/hyperedge.rs` (`RoleInterner` in Zeilen `10, 271-275, 352-415`).
   - **Out-of-Scope:** `bincode`-Entfernung in `hyperedge.rs` (`F3.7`), Base+Delta (`F3.7`).
3. **Abhängigkeiten:** Depends on: `F0.5` · Unblocks: `F1.2`, `F1.7`.
4. **Exakte Typen & Implementierungsschritte (`src/hyperedge.rs`):**
   - `use scc::HashMap;` (`hyperedge.rs:10`) entfernen.
   - `RoleInterner` (`hyperedge.rs:271-275`) umbauen auf deterministisches, lock-geordnetes `BTreeMap` + Index-Vektor:
     ```rust
     pub struct RoleInterner {
         inner: parking_lot::RwLock<RoleInternerState>,
     }
     struct RoleInternerState {
         forward: BTreeMap<String, RoleId>,
         backward: Vec<String>, // Index = role_id.inner().saturating_sub(1)
     }
     ```
   - `get_or_intern(&self, name: &str) -> RoleId`: prüft erst unter `inner.read()` (`forward.get(name)`), nimmt bei Miss `inner.write()` mit Double-Check, vergibt `RoleId(u32::try_from(state.backward.len() + 1)...)` deterministisch und schiebt in `backward` + `forward` (kein `AtomicU32`-Drift zwischen `forward` und `backward`).
   - `resolve<F, R>(&self, id: RoleId, f: F) -> Option<R>`: liest unter `inner.read()` via `backward.get(id.inner().checked_sub(1)? as usize)` zero-allocation (kein `[]`-Slicing).
   - Alle bestehenden Tests in `hyperedge.rs:459+` (`test_role_interner_basic_operations`, `test_role_interner_concurrent_access`) erhalten und bei Bedarf um Determinismus-Check ergänzen.
5. **Tests & Verifikations-Gate:**
   - `rg -n "scc" crates/contextra-graph` → **0 Treffer**.
   - `cargo test -p contextra-graph --locked` + `cargo clippy -p contextra-graph --all-targets -- -D warnings`.

---

### `F1.2` — `purger.rs` entfernen (`E-34`) & schlankes `GraphErasure` (`ErasureLayer`) bereitstellen
1. **Ziel & Norm-Ref:** `docs/SPEC.md` §3.2 Nr. 2, §5 `D-34` Rev. 6, §9 `F1.2`, Anhang A Erratum `E-34`. Entfernt den veralteten `GraphPurger` (`src/purger.rs`) und stellt ein schlankes, crash-sicheres `GraphErasure` + `GraphScanner` (`ErasureLayer` / `LayerScanner` mit `WitnessLayer::CsrGraph`) für `LayerRegistry` in `contextra-engine` bereit.
2. **Scope:**
   - **Delete:** `crates/contextra-graph/src/purger.rs` (117 LOC).
   - **Create:** `crates/contextra-graph/src/erasure.rs`.
   - **Modify:** `crates/contextra-graph/src/lib.rs` (`pub mod purger; pub use purger::...` → `pub mod erasure; pub use erasure::{GraphErasure, GraphScanner};`), `crates/contextra-graph/src/csr/graph_write/mod.rs` (leichtgewichtiges `erased_docs: parking_lot::RwLock<BTreeSet<DocId>>` / Gate-Check in `edges_for_doc` & Read-Pfaden), `crates/contextra-graph/tests/` (Conformance-Test gegen `contextra_ports::erasure::ErasureLayer`).
   - **Out-of-Scope:** Entfernen der `D-33`-Module (`F1.7`), `bincode`-Ablösung (`F3.7`), `LayerRegistry`-Registrierung in `contextra-engine` (separater `F1.2`-Engine-Schritt im selben Workspace-WP `F1.2`).
3. **Abhängigkeiten:** Depends on: `F1.1` · Unblocks: `F3.7`.
4. **Exakte Typen & Implementierungsschritte (`src/erasure.rs`):**
   - `GraphErasure`:
     ```rust
     pub struct GraphErasure {
         graph: Arc<CsrGraph>,
         scanner: GraphScanner,
         erased_docs: parking_lot::RwLock<Arc<BTreeSet<DocId>>>,
     }
     pub struct GraphScanner {
         graph: Arc<CsrGraph>,
         erased_docs: parking_lot::RwLock<BTreeSet<DocId>>,
         covers_all: std::sync::atomic::AtomicBool,
     }
     ```
   - `impl ErasureLayer for GraphErasure`:
     - `fn layer(&self) -> WitnessLayer { WitnessLayer::CsrGraph }`
     - `fn on_gate<'a>(&'a self, scope: &'a ResolvedScope) -> BoxFuture<'a, Result<(), LayerError>>`: Extrahiert alle `DocId`s aus `scope.docs` (`DocScope::Set` bzw. markiert `covers_all` bei `Collection`/`Tenant`), aktualisiert RAM-Maske auf `CsrGraph` + `GraphScanner` (< 10 ms, 0 Datei-I/O, idempotent).
     - `fn purge<'a>(&'a self, scope: &'a ResolvedScope, cx: &'a PurgeCx<'a>) -> BoxFuture<'a, Result<PurgeOutcome, LayerError>>`:
       1. Prüft `cx.cancel.is_cancelled()` → `LayerErrorKind::Cancelled`.
       2. Bestimmt Ziel-`DocId`s aus `ResolvedScope` (bei `Collection`/`Tenant`: alle im Graph und über `cx.reader.scan_prefix` auffindbaren Doc-IDs).
       3. Ruft für betroffene Kanten `CsrGraph::tombstone_edges_direct` und für Hyperedges `CsrGraph::tombstone_hyperedge` mit gültiger `TxId` (kein `TxId(u64::MAX)`!) auf und löscht zugehörige persistierte Graph-Keys (`__graph:edge:`, `__graph:hyperedge:`, `__graph:hyperedge_by_entity:`, `__graph:cascade_queue:`) über `StorageEngine`.
       4. Ruft `CsrGraph::compact()` auf, um tombstoned Kanten und verwaiste Entities physisch aus den In-Memory-Arrays zu entfernen (`PurgeOutcome { progress: LayerProgress { done, total, cursor: None }, units_committed, bytes_freed }` mit ausschließlich real gezählten Einheiten/Bytes, `AGENTS.md` Regel 8).
     - `fn scanner(&self) -> &dyn LayerScanner { &self.scanner }`
   - `impl LayerScanner for GraphScanner`: implementiert `WitnessLayer::CsrGraph`-Prüfung auf noch sichtbare Kanten/Hyperedges für gelöschte `DocId`s.
5. **Tests & Verifikations-Gate:**
   - `rg -n "GraphPurger|purger" crates/contextra-graph` → **0 Treffer**.
   - Neue Tests in `src/erasure.rs` / `tests/graph_erasure_conformance.rs`: `on_gate` maskiert sofort, `purge` entfernt Kanten + Hyperedges via `tombstone` + `compact()`, `scanner` findet 0 Reste, idempotent bei Re-Run, Cancel-Check greift vor Mutation.
   - `cargo test -p contextra-graph --locked` + `cargo clippy -p contextra-graph --all-targets -- -D warnings`.

---

### `F1.7` — Rückbau ~4,9k LOC tote Ring-0-Module (`D-33`)
1. **Ziel & Norm-Ref:** `docs/SPEC.md` §3.2 Nr. 4 (`D-33`), §9 `F1.7`; `DEC-14`, `DEC-17`. Entfernt alle 11 produktionslosen Ring-0-Module (4.999 LOC) samt toten Submodulen, Feature-Flags und Integrationstests.
2. **Scope:**
   - **Delete (`src/`):**
     - `src/apprh/` (`mod.rs`, `diffusion.rs`, `error.rs`, `gate_monitor.rs`, `params.rs`, `selector.rs`, `shadow.rs` — 1.107 LOC)
     - `src/session_dag.rs` (1.008 LOC)
     - `src/tl_hfd/` (`mod.rs`, `diffusion.rs`, `error.rs`, `lovasz.rs`, `params.rs`, `shadow.rs` — 862 LOC)
     - `src/consistency_enforcement.rs` (481 LOC)
     - `src/entity_extraction.rs` (318 LOC)
     - `src/provider.rs` (298 LOC)
     - `src/edge_reinforcement_buffer.rs` (218 LOC)
     - `src/provenance.rs` (194 LOC)
     - `src/hyperedge_suggest.rs` (184 LOC)
     - `src/edge_reinforcement.rs` (170 LOC)
     - `src/ppr_stream.rs` (159 LOC)
     - `src/csr/inner/reinforcement.rs`, `src/ppr/shadow_hook.rs`
   - **Delete (`tests/`):** alle Tests für die entfernten Module (`apprh_*.rs`, `tl_hfd_*.rs`, `tlhfd_*.rs`, `proptest_tl_hfd_*.rs`, `diffusion_shadow_gate_thresholds.rs`, `entity_extraction_*.rs`, `hyperedge_suggest*.rs`, `ppr_candidate_stream.rs`, `provider_tests.rs`, `stress_dag.rs`, `tests/data/entity_gold.json`).
   - **Modify:** `Cargo.toml` (Features `experimental-graph`, `edge-reinforcement-learning`, `apprh-diffusion` entfernen), `src/lib.rs`, `src/ppr/mod.rs` (`compute_ppr_with_apprh_selector`, `execute_tl_hfd`, `shadow_hook` raus), `src/ppr/tests/{algo_tests,context_tests}.rs` (`tl_hfd`-/Shadow-Tests raus), `src/csr/types.rs` (`cooccurrence_weight`/`traversal_weight` raus), `src/csr/inner/{mod,compaction}.rs` (`edge_store` raus), `src/csr/graph_write/{mod,edge_mutation,tombstone}.rs` (`with_consistency_enforcer`, `consistency_enforcer`, `doc_edge_index`, `EdgeId`-Import raus), `src/csr/graph_index/mutations.rs` (`consistency_enforcer`, `doc_edge_index` raus), `src/csr/tests/graph_index_tests.rs` (`with_consistency_enforcer`-/RL-Tests raus).
   - **Out-of-Scope:** `bincode`-Codecs (`F3.7`), `CsrBase`/`GraphDelta` (`F3.7`).
3. **Abhängigkeiten:** Depends on: `F1.1` · Unblocks: `F3.7`.
4. **Implementierungsschritte:**
   - Vor Löschung per `rg` im gesamten Workspace bestätigen, dass 0 Produktionsaufrufer außerhalb `contextra-graph` existieren (nur `contextra-engine` prüft keine dieser Module).
   - Module, Re-Exports und Feature-Flags aus `Cargo.toml` & `src/lib.rs` entfernen.
   - In `CsrGraph`: `consistency_enforcer` und `doc_edge_index` entfernen; `edges_for_doc` liest direkt aus `doc_to_edges` im Graph-Zustand (`src/csr/graph_write/mod.rs:203-211`).
5. **Tests & Verifikations-Gate:**
   - `cargo check --workspace --locked`
   - `cargo test -p contextra-graph --locked`
   - `cargo clippy -p contextra-graph --all-targets -- -D warnings`

---

### `F3.7` — Versionierte Little-Endian-Binär-Codecs (`CGE3`, `CGP3`, `CGH3`) & `bincode`-Ablösung (`R-7`)
1. **Ziel & Norm-Ref:** `docs/SPEC.md` §4 `R-7` Nr. 2–3, §9 `F3.7`. Ersetzt die letzten produktiven `bincode`-Stellen (`Entity`, `PersistedEdgePayload`, `HyperEdge`) durch handgeschriebene, deterministische Little-Endian-Codecs mit Magic-Header und CRC-32-Prüfsumme und entfernt `bincode` vollständig aus `Cargo.toml` & Code.
2. **Scope:**
   - **Create:** `crates/contextra-graph/src/csr/codecs.rs`, `crates/contextra-graph/tests/fixtures/{entity_cge3.bin, edge_cgp3.bin, hyperedge_cgh3.bin}` (plus Korruptions-Testfälle).
   - **Modify:** `crates/contextra-graph/Cargo.toml` (`bincode` aus `[dependencies]` Zeile `41` entfernen; `crc32fast` via Workspace-Dep falls noch nicht vorhanden), `crates/contextra-graph/src/csr.rs`, `crates/contextra-graph/src/csr/graph_persist.rs` (`:31,52,94,114-173`), `crates/contextra-graph/src/hyperedge.rs` (`:4, 76-92, 190-219, 459-515`), `crates/contextra-graph/src/community/tests.rs` (`:457-475` auf `serde_json`), `crates/contextra-graph/src/csr/tests/graph_index_tests.rs` (`:115,128,251-252`).
   - **Out-of-Scope:** `CsrBase`/`GraphDelta` (`F3.7`), `key_prefix`/Hyperedge-Reload (`F3.7`).
3. **Abhängigkeiten:** Depends on: `F1.2`, `F1.7` · Unblocks: `F3.7`.
4. **Exakte Binär-Codecs (Little-Endian, 0.1.0-Format-Cut):**
   - **Gemeinsame Regeln (`src/csr/codecs.rs`):**
     - Alle Integer little-endian (`to_le_bytes` / `from_le_bytes`), `f32` als `f32::to_le_bytes`, Längenfelder `u32le`, alle String-Slices via `std::str::from_utf8` validiert.
     - Jeder Frame endet mit 4-Byte-CRC-32 IEEE (`u32le`, berechnet über alle Bytes vor dem Trailer).
     - **0.1.0-Format-Cut (`docs/SPEC.md` §4 `R-7` Nr. 3):** Stimmt der 4-Byte-Magic-Header (`b"CGE3"`, `b"CGP3"`, `b"CGH3"`) nicht überein (z. B. alte `bincode`-Bytes), liefert der Decoder **ohne Legacy-bincode-Fallback** `Err(ContextraError::FormatIncompatible { .. })` (sofern in `F1.3` vorhanden, sonst `ContextraError::Serialization("FormatIncompatible: ...".into())`), sodass `Collection::open` deterministisch aus dem LSM neu aufbaut. Bei CRC-Mismatch oder Truncation → `ContextraError::Serialization(...)`.
     - Größen-/Allokations-Caps beim Decodieren (z. B. `MAX_ATTRS = 10_000`, `MAX_PARTICIPANTS = 100_000`, `MAX_STR_BYTES = 16 MiB`) gegen OOM bei korrupten Bytes (Fuzz-sicher).
   - **`b"CGE3"` — `Entity` (`contextra_types::Entity`: `id`, `name`, `entity_type`, `attributes`):**
     ```text
     [0..4]   magic       = b"CGE3"
     [4]      version     = 1u8
     [5..13]  id          = u64le (entity.id.inner())
     [13..17] name_len    = u32le | [name_utf8]
     [...]    type_len    = u32le | [entity_type_utf8]
     [...]    attr_count  = u32le
     [...]    attr_count × (key_len: u32le | key_utf8 | json_len: u32le | json_utf8)
              // deterministisch sortiert nach key (BTreeMap-Reihenfolge)!
     [tail]   crc32_ieee  = u32le
     ```
   - **`b"CGP3"` — `PersistedEdgePayload` (`weight`, `tx_valid_from`, `tx_valid_to`, `business_valid_from`, `business_valid_to`, `source_doc_id`):**
     ```text
     [0..4]   magic       = b"CGP3"
     [4]      version     = 1u8
     [5]      flags       = u8 (bit0=tx_vf, bit1=tx_vt, bit2=biz_vf, bit3=biz_vt, bit4=source_doc_id; bits 5..7 == 0)
     [6..10]  weight      = f32le (must be finite && >= 0.0)
     [opt]    tx_vf       = u64le  (wenn bit0)
     [opt]    tx_vt       = u64le  (wenn bit1)
     [opt]    biz_vf      = i64le  (wenn bit2)
     [opt]    biz_vt      = i64le  (wenn bit3)
     [opt]    source_doc  = u128le (wenn bit4; verlustfrei für u64 und docid-128!)
     [tail]   crc32_ieee  = u32le
     ```
   - **`b"CGH3"` — `HyperEdge` (`id`, `predicate`, `participants`, `weight`, optionale Validitäten/`source_doc_id`, `child_edge_ids`):**
     ```text
     [0..4]   magic       = b"CGH3"
     [4]      version     = 1u8
     [5]      flags       = u8 (bit0=tx_vf, bit1=tx_vt, bit2=biz_vf, bit3=biz_vt, bit4=source_doc_id)
     [6..14]  id          = u64le
     [14]     predicate   = u8 (0 = EdgeType::Default)
     [15..19] weight      = f32le
     [19..23] part_count  = u32le
     [...]    part_count × (role_id: u32le | entity_id: u64le)
     [opt]    tx_vf: u64le, tx_vt: u64le, biz_vf: i64le, biz_vt: i64le, source_doc: u128le
     [...]    child_count = u32le
     [...]    child_count × (child_id: u64le)
     [tail]   crc32_ieee  = u32le
     ```
5. **Tests & Verifikations-Gate:**
   - Goldene Roundtrip-Fixtures (`entity_cge3.bin`, `edge_cgp3.bin`, `hyperedge_cgh3.bin`): bit-identischer Encode/Decode.
   - Korruptions-Tests: fehlender Magic-Header (inkl. alter `bincode`-Bytes → `FormatIncompatible`), ungültige Version, gekürzte Bytes, Bit-Flip → CRC-Fehler, unbekannte Flag-Bits, übermäßige Längenpräfixe (0 Panics).
   - `rg -n "bincode" crates/contextra-graph` → **0 Treffer**.
   - `cargo test -p contextra-graph --locked` + `cargo test -p contextra-graph --features docid-128 --locked` + `cargo clippy -p contextra-graph --all-targets -- -D warnings`.

---

### `F3.7` — Skalierung (`CsrBase` + `GraphDelta` + `GraphWriterState`), Zero-Copy-PPR, Zero-Panic `cow.rs` & Release-Tests
Zur Wahrung disjunkter Datei-Ownership gliedert sich `F3.7` intern in vier aufeinander aufbauende Arbeitsschritte (`F3.7.1` → `F3.7.2` → `F3.7.3` → `F3.7.4`), die im selben PR oder als eng gekoppelte Teil-Commits umgesetzt werden.

#### `F3.7.1` — `CsrBase` + `GraphDelta` + `GraphWriterState` (`R-03b`) & `cow.rs` Zero-Panic (`R-1`)
- **Scope:**
  - **Modify:** `src/csr/inner/{mod.rs, cow.rs, compaction.rs, estimate.rs}`, `src/csr/types.rs`, `src/csr/graph_write/{mod.rs, entity.rs, edge_mutation.rs, hyperedge.rs, tombstone.rs}`, `src/csr.rs`, `src/error.rs` (`impl From<GraphError> for ContextraError`).
  - **Create:** `src/csr/inner/{base.rs, delta.rs}`, `src/csr/keys.rs`, `tests/snapshot_publication.rs`.
- **Exakte Maßnahmen:**
  1. **Zero-Panic `cow.rs` (`R-1` / P5):** Die 3 letzten Produktions-`.expect()` in `src/csr/inner/cow.rs:176,183,283` (`impl Index<usize> for CowVec<T>`, `impl IndexMut<usize> for CowVec<T>`, `impl Index<&EntityId> for CowIdMap`) restlos entfernen. Alle Aufrufer (`mutations.rs:64,246`, `entity.rs:18,29`, `compaction.rs:33,47`, `graph_index/mod.rs:28,29,55`, `tombstone.rs:47,48`, `graph_write/mod.rs:190`, `path_rag/snapshot.rs:49,50,52,70`, Tests) auf fallible `.get(...)` / `.get_mut(...)` umstellen.
  2. **Dreiteilung (`R-03b`, §3.2):**
     - `CsrBase` (`src/csr/inner/base.rs`) hinter `Arc` für die unveränderlichen CSR-Arrays + Entities/Maps.
     - `GraphDelta` (`src/csr/inner/delta.rs`) hinter `Arc` für inkrementelle Adjazenz (`BTreeMap<InternalIndex, Arc<Vec<EdgePayload>>>`), `tombstoned_edges`, `tx_to_overrides`, `tombstoned_entities`, `doc_to_edges`, Hyperedges (`BTreeMap`).
     - `GraphWriterState` (`src/csr/inner/mod.rs`) hinter `CsrGraph.write_state: Arc<Mutex<GraphWriterState>>` hält `staged_entities`, `staged_edges`, `staged_removals`, `staged_entity_removals`, `entity_created_tx` — komplett getrennt von `GraphSnapshot` in `CsrGraph.inner: Arc<ArcSwap<GraphSnapshot>>`.
     - `InnerWriteGuard::drop` klont **nicht** mehr das gesamte Graph-Objekt, sondern publiziert nur ein leichtgewichtiges `GraphSnapshot { base: working_base.clone(), delta: Arc::new(working_delta.clone()), ... }` (keine `O(N+E)`-Kopie pro Edge-Insertion!).
     - Kompaktierung von `GraphDelta` in neues `CsrBase` erst ab `delta_edges >= max(4_096, base_edges / 8)` (bzw. explizitem `compact()`).
  3. **Kanonische Keys & Kapselung:** `src/csr/keys.rs` mit `CsrGraphConfig.key_prefix: Vec<u8>` (Default leer); `CsrGraph`-Felder `pub(crate)`; `next_hyperedge_id: AtomicU64`; `impl From<GraphError> for ContextraError` in `src/error.rs`.

#### `F3.7.2` — Allokationsfreies `SnapshotGraphView<'_>` (`R-03a`) & Determinismus (`R-3`)
- **Scope:**
  - **Modify:** `src/ppr/{mod.rs, snapshot.rs, forward_push.rs, dense.rs, types.rs}`, `src/csr/graph_index/{mod.rs, traversal.rs}`, `src/csr/graph_read/**`, `src/csr/path_graph.rs`, `src/path_rag/**`, `src/community.rs`, `src/percolation.rs`.
  - **Create:** `tests/determinism_permutation.rs`, `tests/ppr_zero_copy_snapshot.rs`.
- **Exakte Maßnahmen:**
  1. **`SnapshotGraphView<'a>` (`src/ppr/snapshot.rs`):**
     ```rust
     pub(crate) struct SnapshotGraphView<'a> {
         pub(crate) base: &'a CsrBase,
         pub(crate) delta: &'a GraphDelta,
         pub(crate) as_of_tx: Option<TxId>, // None = aktueller Snapshot, Some(tx) = bitemporaler Snapshot
     }
     ```
     - `compute_ppr_at` (`ppr/snapshot.rs:95-133`) erstellt **kein** `GraphInner::new()`, allokiert **keine** `Vec<EdgePayload>`-Kopien für `0..num_nodes` und ruft **kein** `snapshot.compact()` auf.
     - `GraphIndex::personalized_page_rank` und `personalized_page_rank_at` (`csr/graph_index/mod.rs:111,143`) rufen **kein** `compact_async().await` im Read-Pfad mehr auf.
     - `forward_push_ppr` und `compute_ppr_dense` arbeiten über einen schlanken Trait / Methoden-Satz auf `SnapshotGraphView<'_>` (analog `SnapshotPathGraph<'a>` in `src/path_rag/snapshot.rs:21-108`) mit On-the-fly-Filterung über `is_edge_visible_bitemporal`.
  2. **Determinismus (`DEC-08`):** `traverse*`, `ppr*`, `community`, `percolation`, `edges_for_doc` liefern totale Ordnung `(score.total_cmp desc, EntityId asc)`; BFS in `traversal.rs` nutzt wiederverwendbare Scratch-Buffer (`Vec<f32>` + Generationszähler) statt `HashMap`.

#### `F3.7.3` — 3 Release-Testfehler (`R-03c`), Commit/Rollback/Persist-Recovery & Criterion-Bench
- **Scope:**
  - **Modify:** `src/csr/tests/basic_tests.rs:584-617`, `src/ppr/tests/context_tests.rs:735-784`, `src/csr/graph_index/{mod.rs, mutations.rs}`, `src/csr/graph_persist.rs`, `src/cascade.rs`, `Cargo.toml` (`[[bench]]`).
  - **Create:** `benches/graph_mutation_bench.rs` (inkl. PPR-Speedup-Benchmark & `1k/3k` vs `5k/15k` & `100k`-Skalierung), `tests/rollback_semantics.rs`, `tests/cascade_queue_ack.rs`.
- **Exakte Maßnahmen:**
  1. **3 Release-Tests fixen (`R-03c`):**
     - `#[cfg(debug_assertions)]` auf `test_wallclock_txid_debug_assert_panics` (`src/csr/tests/basic_tests.rs:584`) und `test_sentinel_txid_zero_debug_assert_panics` (`src/csr/tests/basic_tests.rs:603`).
     - Harte Wanduhr-Assertion `assert!(speedup >= expected_min_speedup)` (`src/ppr/tests/context_tests.rs:779-783`) aus dem Unit-Test in einen Criterion-Benchmark verschieben; im Unit-Test nur numerische Äquivalenz (`res_fp` vs `res_dense`) und nicht-leere Ergebnisse prüfen.
  2. **Commit / Rollback / `remove_entity` / Persistenz (`DEC-04..07`, `DEC-10`):**
     - `add_*` und `remove_edge`: `storage.put`/`delete` **vor** `staged_*`-Eintrag.
     - `remove_entity`: stage-only (`staged_entity_removals`), kein implizites `GraphIndex::commit` (`mutations.rs:81` entfernen).
     - `rollback_to_tx(t)` (`graph_index/mod.rs:260`): bereinigt Staging `> t` und setzt committete Edges/Hyperedges/Entities mit `tx > t` zurück.
     - `load_from_storage_with_config` / `load_core` (`graph_persist.rs`): nutzt `key_prefix`, lädt auch Hyperedges (`__graph:hyperedge:`) + baut Sekundärindizes neu auf + lädt Cascade-Queue (`__graph:cascade_queue:`), propagiert Decode-Fehler (keine `b""`-Full-Scan-Krücke).
     - `process_cascade_queue` (`graph_write/hyperedge.rs:58-100`): Peek → Tombstone + Persist → `storage.delete` (Fehler propagieren) → `pop_front` Ack.

#### `F3.7.4` — Concurrency-Härtung (Loom/Stress) & Indexing-Sweep
- **Scope:**
  - **Create:** `tests/loom_snapshot_commit.rs`, `tests/lock_order_stress.rs`.
  - **Modify:** `src/csr/visibility.rs`, `src/arc_slice.rs`, Rest-`[]`-Stellen, Doku-Sync (`API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md`).
- **Tests & Quantitative Abnahmeschwellen (`docs/SPEC.md` §10.2):**
  1. `cargo test -p contextra-graph --release --locked` → **0 FAIL** (alle Release-Tests inkl. `--lib` grün).
  2. `rg -n "\.(unwrap|expect)\(" crates/contextra-graph/src/ | rg -v "tests"` → **0 Treffer** (0 `.expect()` in `cow.rs`).
  3. **Skalierung (`§8.3`):** Mutation `5k/15k` vs `1k/3k` **≤ 6×** (statt vorher `48×`: `369,5 ms → 17,82 s`).
  4. **Memory (`§8.3`):** `scale_100k` **≤ 4 GiB RSS** (kein `SIGKILL`).
  5. **Zero-Copy Snapshot-PPR (`§8.3`):** **0 Graph-Kopien** in `personalized_page_rank_at` (Allokations-/Zähltest + Äquivalenztest zu `compute_ppr`).
  6. Loom-Snapshot-Publikation + 10× Lock-Order-Stress + `cargo clippy -p contextra-graph --all-targets -- -D warnings`.

---

### `F3.7-4` — Absolute Mutations-Budgets & `O(arity · log n)`-Hyperedge-Index (`D-45`, Erratum `E-43`)
- **Befund (R1):** `binary_edge_insert` 1k/3k = 6,6 ms, 5k/15k = 48,9 ms, 20k/60k = 236 ms (**3,9 µs/Kante**); `hyperedge_2ary_insert` 1k/3k = 234 ms, 5k/15k = **7,73 s** (**515 µs/Kante**, quadratisch); Ursache `InnerWriteGuard::drop` klont `GraphInner` vollständig (`src/csr/inner/mod.rs:170-175`).
- **Ergänzung zu `F3.7-2`:** Hyperedge-Mitgliedschaft im `GraphDelta` als `BTreeMap<EntityId, SmallVec<[HyperEdgeId; 4]>>` (Insert/Lookup `O(arity · log n)`); Veröffentlichung eines neuen Reader-Snapshots kopiert nur `Arc<GraphDelta>`-Wurzeln, nie `CsrBase`; Batch-API `insert_edges(&[EdgeSpec])` publiziert **einen** Snapshot je Batch.
- **Gate (R1, zusätzlich zu §8.3-Verhältnissen):** `binary_edge_insert` 20k/60k ≤ **1,5 µs/Kante** amortisiert; `hyperedge_2ary_insert` 5k/15k ≤ **5 µs/Kante**; `hyperedge_2ary_lookup` ≤ **100 ns** (heute 240 ns); `binary_edge_regression` läuft ohne `PARTIAL` (< 1800 s) mit ≥ 3 Läufen.

## 6. Definition of Done (DoD)

Ein WP gilt erst als abgeschlossen, wenn alle folgenden Punkte nachweislich mit Exit-Code `0` erfüllt sind:
1. Alle Änderungen liegen strikt im definierten Datei-Scope des jeweiligen WP (`TASKS.md` / §5).
2. `cargo fmt --all --check` grün.
3. `cargo clippy -p contextra-graph --all-targets -- -D warnings` grün (`0` `unwrap_used`/`expect_used`/`panic`/`indexing_slicing`/`await_holding_lock`-Verstöße im Produktionscode).
4. `./scripts/verify.sh -p contextra-graph` (inkl. `--release` ab `F3.7`, `--features docid-128` und `--no-default-features`) grün; ab `F3.7`: `rg -n "bincode" crates/contextra-graph` = 0 Treffer; ab `F1.1`: `rg -n "scc" crates/contextra-graph` = 0 Treffer.
5. Bei `pub`-API-/Port-/Format-Änderung: `cargo check --workspace --locked` und `cargo test -p contextra-engine --locked` grün; ab `F3.7`: alle quantitativen Abnahmeschwellen aus `docs/SPEC.md` §10.2 erfüllt und mit Messprotokoll belegt.
6. `PLAN.md`, `STATUS.md` (und bei Schnittstellen-/Architekturänderung `API.md`/`SPEC.md`) 1:1 synchron aktualisiert; `PROGRESS.log` auf Workspace-Ebene nachgetragen.

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- `san__tsan__graph` TIMEOUT (20 min); keine Loom-Modelle (SKIPPED); `stress__graph` ohne Testzählung.
- `binary_edge_regression` PARTIAL, Einzellauf: Hyperedge-Insert 5k/15k 7,73 s ≈ 515 µs/Kante (Gate ≤ 5 µs); binär 48,9 ms ≈ 3,3 µs/Kante (Gate ≤ 1,5 µs).
- Umfang: ≈8 695 Zeilen; 50× `HashMap`, 10× `bincode`.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): keine Fehler gemeldet.
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde und Pakete

#### `N9-GRAPH-1` (P1) Laden des Graphen scannt die gesamte Storage-Sicht

- **Ort:** `src/csr/graph_persist.rs:212`, Aufrufer `contextra-engine/src/contextra_impl/collections.rs:131,246`
- **Defekt:** `scan_prefix(b"")` materialisiert alle Schlüssel und Werte und parst jeden Wert als JSON, um `SUPERSEDES`-Links zu finden; an `:246` ist das `self.storage`. Verletzt P2, wächst mit der Datenbank, auch ohne Graph-Nutzung.
- **Korrektur:** Kein Dokument-Scan: Supersedes-Tombstones beim Schreiben persistieren (eigener Prefix) und beim Laden nur diesen lesen; ohne Feature `graph` gar nicht laden (`D-58`). Migration für Bestand ohne den Prefix (Regel 3).
- **Roter Test zuerst:** Zählende Storage-Attrappe: Laden mit 10 000 Dokumenten ohne Links ruft keinen leeren Prefix-Scan auf.
- **Gate:** `./scripts/verify.sh -p contextra-graph -p contextra-engine`

#### `N9-GRAPH-2` (P1) Fehler beim Tombstonen und Löschen verschluckt

- **Ort:** `src/csr/graph_persist.rs:229-230`, `src/csr/graph_write/hyperedge.rs:98`, `src/csr/graph_write/mod.rs:210`
- **Defekt:** `let _ =` auf `tombstone_edges_direct` (ersetzte Kanten bleiben sichtbar) und auf `storage.delete` der Kaskaden-Queue (Eintrag bleibt liegen). `mod.rs:210` vor Änderung einzeln bewerten.
- **Korrektur:** Fehler propagieren; `load_from_storage` scheitert fail-closed.
- **Roter Test zuerst:** Fault-Storage: `delete` schlägt fehl → Kaskade liefert `Err`.
- **Gate:** `./scripts/verify.sh -p contextra-graph`

### Testabdeckung

- Loom-Modell für die COW-Publikation ergänzen oder die Lücke im Harness als FAIL führen.

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: 3 Timeouts (180 s) bei `csr_benchmark` und `csr_complexity_bench` (Laufzeit-Benchmarks laufen als Tests mit; Ursache nicht geprüft). Abdeckung Zeilen 83,6 %.

## Nachtrag 2026-12-05 — Altlasten-Reduktion (Basis HEAD da0d3a48f)

Gilt für den Ist-Stand vor allen Abschnitten oben.

- Entfernt: `path_rag::k_path` (Feature `k-path-diffusion`), `GraphIndexExt`, `RoleInterner` (damit ist der in `F1.1` beschriebene Umbau gegenstandslos), ungenutzte Cascade-Report-/GC-Typen, `PprCostCalibrator`, `insert_edges_batch`, `tombstone_edge`, Orphans `contract.rs`/`storage.rs`/`types.rs`, Features `ppr-forward-push`/`physio-percolation`.
- `F0.5`: Features und Abhängigkeiten wie beschrieben; zwei Test-Binaries (`integration`, `ppr_alloc`) statt der genannten Suite-Dateien.
- Laufzeitmessungen liegen in `benches/csr_traversal_bench.rs`; Unit- und Integrationstests enthalten die früheren Wanduhr-Schwellen aus `csr_benchmark`, `csr_complexity_bench`, RCU-, Hub- und PPR-Tests nicht mehr.
- Offen (beobachtet): Direktes `add_edge` (ohne Transaktion) publiziert je Kante und kopiert dabei die Adjazenzliste der Quelle; ein Hub-Aufbau ist damit O(deg²).
