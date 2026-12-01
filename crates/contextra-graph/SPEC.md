# SPEC.md — `contextra-graph` (interne Architektur & Entscheidungen)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.0, HEAD `a4dfa1e79`).
> Externe Grenze: `API.md` · Arbeitspakete: `PLAN.md` · Live-Status: `STATUS.md` · Regeln: `AGENTS.md`.
> Rangfolge bei Widerspruch: `docs/SPEC.md` → `capabilities.toml` → Code am HEAD → diese Datei.

## 1. Architekturentscheidungen (`DEC-xx`)
Format: **Problem → Entscheidung → Konsequenz/Invariante.**

- **DEC-01 Abhängigkeitsvertrag (`R0.1`).** `contextra-types` und `contextra-ports` sind harte Abhängigkeiten (keine `optional`-Flags, da `lib.rs` und `csr/**` beide unbedingt nutzen). `types-compat` / `ports-compat` bleiben als leere Kompatibilitäts-Aliase. `capabilities.toml` und `Cargo.toml` stimmen exakt überein (`['contextra-ports', 'contextra-types']`).
- **DEC-02 Verwaiste Dateien (`WP-01`).** Unkompilierte Dateien `src/contract.rs` und `src/storage.rs` werden gelöscht; jede `src/**/*.rs` muss per `mod` erreichbar sein (`tests/module_reachability.rs`).
- **DEC-03 Echte Base + Delta-Architektur (`R-03b`, `D-35`, `R2.4`).** *Problem:* Neben den 5 bereits auf `cow.rs` umgestellten Feldern liegen weiterhin **15 `Arc`-Collections** in `GraphInner` (`csr/inner/mod.rs:26-62, 176-182`), und `StagingArea` liegt im Snapshot — jede Mutation klont $O(N)$/$O(E)$ über `Arc::make_mut` und zeigt ungecommitteten Zustand. → *Entscheidung:* (a) `StagingArea` hinter `write_state`-Mutex vom Reader-Snapshot trennen; (b) Publikation nur in `commit`/`compact`/Tombstone-Pfaden; (c) alle 15 Collections in unveränderliche `CsrBase` (`ArcSlice`) + leichtgewichtiges `Delta`-Overlay aufteilen, sodass Mutationen amortisiert $O(1)$ und Commits $O(\Delta)$ kosten. → *Invariante:* Reader-Snapshot enthält ausschließlich committeten Zustand.
- **DEC-04 Commit-Vertrag.** `GraphIndex::commit(tx)` ist post-durable, infallibel (außer Invariantenbruch) und idempotent; `add_*` stagt erst nach erfolgreichem `storage.put` (kein verwaistes Staging bei Speicherfehler).
- **DEC-05 `remove_entity`.** Stage-only (`StagingArea::entity_removals`), Storage-Deletes beim Stage, Snapshot-Anwendung erst in `commit`; eine Implementierung (Inherent delegiert an Trait).
- **DEC-06 Rollback.** `rollback(tx)` bereinigt Staging der `tx`; `rollback_to_tx(t)` setzt Staging `> t` und committete Edges/Hyperedges mit `tx_valid_from > t` bzw. `tx_valid_to > t` zurück (Entities über prozess-lokales `entity_created_tx`).
- **DEC-07 Hyperedge-Persistenz, Reload, Keyspace.** Kanonische Keys in `src/csr/keys.rs` mit `CsrGraphConfig.key_prefix: Vec<u8>` (Default leer = byte-identisch, keine Migration). `load_from_storage_with_config` / `load_core` lädt zusätzlich Hyperedges (Sekundärindizes aus Primärdaten neu aufgebaut) und Cascade-Queue; Replay-Fehler werden propagiert.
- **DEC-08 Determinismus.** Hash-Container (`AHashMap`) nur für interne Lookups; **alle** nach außen sichtbaren Reihenfolgen, Persistenz-Iterationen und Tie-Breaks sind total geordnet (`f32::total_cmp` desc, dann `EntityId` asc). Kein globaler Zufall / keine Wall-Clock in Algorithmen.
- **DEC-09 Schlanker Löschkern (`D-34` Rev. 6, `R0.3a`).** *Problem:* Der frühere `GraphPurger` (`purger.rs`) schrieb nur Memory-Tombstones mit `TxId(u64::MAX)` und erfand `bytes_freed`. → *Entscheidung:* `purger.rs` wird entfernt (`D-33`/`D-34` Rev. 6). Für die Engine-Löschkette wird in `R0.3a` ein schlanker `GraphErasure`-Adapter (`impl ErasureLayer` auf Basis `tombstone` + `compact`) ergänzt und in `LayerRegistry` verdrahtet; reguläre Löschung läuft über `cascade_invalidate_*` + Tombstones + `compact()`. Zähler in Reports zählen ausschließlich reale Mutationen (`AGENTS.md` Regel 8).
- **DEC-10 Cascade-Queue.** `process_cascade_queue`: Peek → Tombstone + Persist (`tx_valid_to` + Queue-Key-Delete) → Ack/Pop; Fehler werden propagiert (at-least-once, idempotent).
- **DEC-11 Lock-Hierarchie & Hyperedge-IDs.** Globale Lock-Ordnung (§4.1); `ConsolidationNodesGuard` ist reines Ordnungs-Token (kein Lock); Hyperedge-IDs atomar über `AtomicU64 next_hyperedge_id` statt `max_hyperedge_id() + 1` (TOCTOU-Fix).
- **DEC-12 Fehlermodell.** `impl From<GraphError> for ContextraError` (`error.rs`); keine String-Reparsierung an der Crate-Grenze.
- **DEC-13 Öffentliche Oberfläche.** `CsrGraph`-Felder → `pub(crate)` + Accessors; `test_doubles` hinter `#[cfg(any(test, feature = "test-utils"))]`.
- **DEC-14 Feature-Matrix.** `docid-128 = ["contextra-types/docid-128"]`; tote Feature-Gates nach `D-33`-Rückbau bereinigen (`apprh-diffusion`, `edge-reinforcement-learning`, `experimental-graph`).
- **DEC-15 Zero-Panic & Lint-Konformität (`R-1`, `R-03c`).** Produktionscode hat **0** `.unwrap()`/`.expect()`/`panic!()` und keine `[]`-Indexierung (`indexing_slicing = deny`). Die **3** verbleibenden produktiven `.expect()`-Aufrufe in `src/csr/inner/cow.rs:176,183,283` (`Index`/`IndexMut`) werden in `WP-04` (`R2.4`) restlos entfernt (`get()`/`Result` statt `Index`-Panics).
- **DEC-16 Zero-Copy-Snapshot-PPR (`R-03a`, `D-35`, `R2.4`).** *Problem:* `ppr/snapshot.rs:95-133` (`compute_ppr_at`) baut bei **jeder** PPR-Query einen neuen `GraphInner` inkl. `compact()` ($O(N + E \log E)$) auf. → *Entscheidung:* Umstellung auf eine Zero-Copy-Snapshot-View analog `path_rag/snapshot.rs:21-108` über `Arc<GraphInner>` mit On-the-fly-Sichtbarkeitsfilterung.
- **DEC-17 Rückbau toter Ring-0-Module (`D-33`, §3.2 Nr. 7, `R2.4`).** Entfernung von ~4.900 LOC ungenutztem Code (0 Produktionsaufrufer im Workspace): `apprh/`, `session_dag.rs`, `tl_hfd/`, `consistency_enforcement.rs`, `edge_reinforcement*.rs`, `entity_extraction.rs`, `provider.rs`, `provenance.rs`, `hyperedge_suggest.rs`, `ppr_stream.rs` (sowie `purger.rs` per `D-34`).
- **DEC-18 Release-Tests & Supply-Chain (`R-03c`, `R-7`).** Die 3 roten Release-Tests (`049_stress__graph.log`: 2× `#[cfg(debug_assertions)]` in `csr/tests/basic_tests.rs`, Wanduhr-Speedup aus `ppr/tests/context_tests.rs:780` → Criterion-Bench) in `R0.1` beheben; `bincode 1.3.3` (`RUSTSEC-2025-0141`) durch expliziten Binär-Codec ersetzen (`R0.2`).

## 2. Modul- & Abhängigkeitsgraph
Schichten (Import nur abwärts):
- **L0:** `error`, `arc_slice`, `csr/keys` *(neu)*, `csr/types`, `csr/visibility`
- **L1:** `csr/inner` (`mod.rs`, `cow.rs`, `compaction.rs`, `memory.rs`)
- **L2:** `csr/graph_{write,read,index,persist}`, `csr/path_graph`, `hyperedge`
- **L3:** `cascade`, `community`, `ppr` (inkl. `snapshot.rs`), `path_rag`, `percolation`
- **L4 (Test):** `test_doubles` (nur `any(test, feature = "test-utils")`)
- *(Rückbau in `R2.4`: `apprh`, `session_dag`, `tl_hfd`, `consistency_enforcement`, `edge_reinforcement*`, `entity_extraction`, `provider`, `provenance`, `hyperedge_suggest`, `ppr_stream`, `purger`.)*

**Verbotene Abhängigkeiten:** Keine Aufwärtskanten `L(n) → L(n+k)`; `ppr`/`path_rag`/`community` dürfen nie `csr::graph_write` importieren; Modulzyklus `csr::graph_write::hyperedge → cascade → csr::CsrGraph` wird über `csr/keys.rs` aufgelöst; keine anderen Workspace-Crates außer `contextra-ports` und `contextra-types`; `#![forbid(unsafe_code)]`.

## 3. Daten-Ownership & Zustandsmaschinen
- **`CsrGraph`:** `write_state: Arc<Mutex<WriteState { working: GraphInner, staging: StagingArea }>>` (Single Writer) + `inner: Arc<ArcSwap<GraphInner>>` (lock-freie Reader-Sicht auf committete `CsrBase + Delta`). `last_tx_id: AtomicU64` (`Release`/`Acquire`, erst nach `inner.store` erhöht). `cascade_queue: Arc<Mutex<VecDeque<(DocId, HyperEdgeId)>>>`.
- **Edge-Lebenszyklus:** `Staged(tx)` (nur in `StagingArea`) → `commit(tx)` → `Pending` (im `Delta`) → `compact()` (bei `pending_edge_count >= rebuild_threshold` oder explizit) → `CsrBase` (`ArcSlice`). `Tombstoned`: `tx_valid_to = Some(tx)` in `tombstoned_edges`; physisch entfernt bei `compact()`.
- **Entity-Lebenszyklus:** `id_map` (`CowIdMap`) / `reverse_map` / `entities` (`CowVec`) indexgleich; Löschung setzt `sentinel_entity()` und entfernt aus `id_map`.
- **Hyperedge & Cascade:** `Arc<HyperEdge>` in `hyperedges`; `child_to_parents` treibt Upward-DFS (Zyklus-Schutz + `MAX_HYPEREDGE_CASCADE_FANOUT = 1_000`).

## 4. Concurrency-, Lock- & Durability-Modell
### 4.1 Lock-Hierarchie (aufsteigend, nie über `.await`)
| Ebene | Primitive | Halter |
|---|---|---|
| **L1** | `CsrGraph.write_state` (`parking_lot::Mutex`) | Jede Mutation, `commit`, `compact`, Tombstone |
| **L2** | `cascade_queue` (`parking_lot::Mutex`) | Enqueue/Dequeue (nie gleichzeitig mit L1 halten) |
| **Blätter** | `RoleInterner` (`scc::HashMap`, lock-frei), `ArcSwap::load` (lock-frei) | Keine Verschachtelung |

*(Mit `D-33`-Rückbau entfallen `DocEdgeIndex`, `consistency_enforcer` und `SessionBranchTree` aus dem Produktionspfad.)*

### 4.2 Atomics & Durability
- `last_tx_id`: `Release` beim Erhöhen nach `ArcSwap::store`, `Acquire` beim Lesen.
- `next_hyperedge_id`: `AtomicU64::fetch_add(1, Relaxed)` (oder unter `write_state`).
- **Durability:** Graph hat kein eigenes WAL/`fsync`; Durability kommt über `StorageEngine`-Tx der Engine + `load_from_storage` Recovery (`DEC-04`).

## 5. Interne Schnittstellen-Tabelle
| Komponente | Datei | Signatur (Auszug) | Invarianten | Aufrufer im Crate |
|---|---|---|---|---|
| CoW-Container | `csr/inner/cow.rs` | `CowVec<T>`, `CowIdMap`, `CowPendingEdges` | **0 `.expect()`** (`R-1`: `Index`/`IndexMut` entfernen) | `csr/inner/mod.rs` |
| Write-Guard | `csr/inner/mod.rs` | `InnerWriteGuard<'a>`, `GraphInner` | `Drop` klont nicht mehr (`DEC-03`); `Base + Delta` | `graph_write/*`, `graph_index/*` |
| Commit | `csr/graph_index/mutations.rs` | `pub(crate) fn commit_impl(&CsrGraph, TxId)` | Entities → Edges → Removals; idempotent | `GraphIndex::commit` |
| Tombstone | `csr/graph_write/tombstone.rs` | `tombstone_edges_direct`, `tombstone_hyperedge` | Idempotent; sortierte `affected` | `cascade`, `graph_persist` |
| Compaction | `csr/inner/compaction.rs` | `pub fn compact(&mut self)` | Filtert `tombstoned_edges`; `offsets.len() == entities.len() + 1` | `commit_impl`, `compact*` |
| Traversal | `csr/graph_index/traversal.rs` | `traverse_impl`, `traverse_at_bitemporal_impl` | `MAX_HOPS=3`, `MAX_VISITED=10_000`; Tie-Break `(score desc, EntityId asc)` | `GraphIndex::traverse*` |
| PPR-Snapshot | `ppr/snapshot.rs` | `pub(crate) fn compute_ppr_at(...)` | **SOLL (`R-03a`):** Zero-Copy-View über `&GraphInner` (kein `compact()`) | `ppr/mod.rs` |
| Persist/Load | `csr/graph_persist.rs` | `load_from_storage`, `load_core` | Kanonische Keys (`csr/keys.rs`), Hyperedge-Reload | `CsrGraph`, Engine |
| Cascade | `cascade.rs` | `cascade_invalidate_*`, `topological_sort_hyperedge_closure` | Idempotent; Fan-out ≤ 1000; Fehler propagieren | Engine, `process_cascade_queue` |
