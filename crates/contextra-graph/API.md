# API.md — `contextra-graph` (externe Crate-Grenze)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.0, HEAD `a4dfa1e79`).
> Legende: **IST** = im Code am HEAD beobachtet · **SOLL** = Zielzustand laut `docs/SPEC.md` (§3.2 `D-33`, §5 `D-34`, §7.4 `R-03a..c`) und `SPEC.md` (`DEC-xx`).
> Fakten zur externen Schnittstelle leben hier; interne Architektur in `SPEC.md`; Arbeitspakete in `PLAN.md`; Live-Status in `STATUS.md`.

## 1. Verantwortung & Non-Goals
- **Verantwortung:** Ring 0 / Klasse A. In-Memory-CSR-Graph (Entity/Edge, bitemporal), Hyperedges, PPR (Forward-Push / Dense / Auto) und PathRAG/Community-Traversal über `contextra_ports::GraphIndex` & `GraphCollectionMutation`.
- **Persistenz:** Ausschließlich über übergebenen `contextra_ports::StorageEngine` (Schlüsselpräfix `__graph:`); besitzt kein eigenes WAL/`fsync`/Manifest.
- **Non-Goals:** Transaktions-Commit/Durability (Store/Engine), MVCC-Snapshots (`contextra-mvcc`), Behörden-Erasure-Apparat (`D-34`), Vektor-/Textsignale, HTTP/Netzwerk, `unsafe` (`#![forbid(unsafe_code)]`).

## 2. Exporte (Public Surface)
Konsumenten-Legende: `E` = `contextra-engine` (prod), `Et` = Engine-Tests. (`contextra-db` entfällt gemäß `D-28` / `F0.2/F0.4`.)

### 2.1 Kern: `CsrGraph` (`csr/graph_write/mod.rs`, Re-Export `csr::CsrGraph`, Root `CsrGraph`)
Concurrency: `CsrGraph: Send + Sync`; Reads lock-frei (`ArcSwap`); Writes serialisiert über `parking_lot::Mutex`; keine Guards über `.await` (`clippy::await_holding_lock = deny`).

| Symbol | Signatur / Verhalten (IST → SOLL) | Vor-/Nachbedingung & Fehler | Konsument |
|---|---|---|---|
| `CsrGraph::{new, with_config, with_storage, with_config_and_storage}` | Konstruktoren; kein I/O | `with_consistency_enforcer` entfällt mit `D-33` | E, Et |
| `CsrGraph::load_from_storage` | `async fn<S: StorageEngine + ?Sized>(&S) -> contextra_types::Result<Self>` | **IST:** lädt Entities, Edges, Tombstones, Communities (nicht Hyperedges/Cascade-Queue); scannt `b""`. **SOLL (`DEC-07`):** `load_core` + `load_from_storage_with_config` mit `key_prefix` & Hyperedge-Reload | E |
| `set_storage(&mut self, Arc<dyn StorageEngine>)` · `storage(&self)` | `&mut` vor `Arc`-Teilung | Keine I/O | E |
| `inner_read(&self) -> arc_swap::Guard<Arc<GraphInner>>` | Lock-freier Snapshot | **SOLL (`DEC-03`, `R-03b`):** enthält ausschließlich committeten Zustand (Staging getrennt) | intern, Et |
| `compact(&self)` · `async compact_async(&self) -> Result<()>` | Kompaktiert Delta + Tombstones in `CsrBase` | Peak-Limit über `CsrGraphConfig::max_compaction_peak_memory_mb` | E |
| `remove_entity(&self, TxId, EntityId) -> Result<()>` · `GraphIndexExt::remove_entity` | **IST:** committet implizit `tx`. **SOLL (`DEC-05`):** stage-only (Aufrufer committet danach) | `ContextraError` | E |
| `tombstone_hyperedge(HyperEdgeId, TxId) -> bool` | Idempotent in-memory; **SOLL (`DEC-10`):** `persist_hyperedge_tombstone` | `bool` | E (`hyperedge_worker.rs`) |
| `persist_hyperedge(TxId, &HyperEdge)` · `insert_hyperedge` · `get_hyperedge` · `hyperedges_for_*` | Hyperedge-CRUD | **SOLL (`DEC-07`):** kanonischer Key `{prefix}__graph:hyperedge:{id:016x}` | E (`db_transaction_commit.rs`) |
| `enqueue_cascade_deferred` · `process_cascade_queue(batch, TxId)` | **SOLL (`DEC-10`):** Peek → Tombstone+Persist → Queue-Delete → Ack | Fehler propagieren | Et |
| `pub`-Felder (`config, inner, write_state, storage, last_tx_id, cascade_queue, …`) | **IST:** `pub`. **SOLL (`DEC-13`):** `pub(crate)` + Accessors | – | Et |
| `impl GraphIndex`, `impl GraphCollectionMutation`, `impl path_rag::PathGraph` | Trait-Implementierungen (§2.2) | `rollback_to_tx` **SOLL (`DEC-06`):** echte Semantik statt No-op | E, Et |

### 2.2 Trait-Vertrag (`contextra-ports::GraphIndex` & `GraphCollectionMutation`)
- `add_entity`, `add_edge`, `remove_edge`: Validierung (`finite && >= 0` → `InvalidInput`) → Storage-Put/Delete → Staging.
- `commit(tx)`: Post-durable, idempotent; veröffentlicht Delta im Snapshot (`DEC-03`, `DEC-04`), aktualisiert `last_tx_id` erst nach Publikation.
- `rollback(tx)` / `rollback_to_tx(tx)`: Verwirft Staging (und bereinigt ab `t` gemäß `DEC-06`).
- `traverse*`: `MAX_TRAVERSAL_HOPS = 3`, `MAX_VISITED_NODES = 10_000`, `SCORE_DECAY = 0.7`; **SOLL (`DEC-08`):** totale Ordnung `(score desc, EntityId asc)`.
- `personalized_page_rank(_at)`: **SOLL (`R-03a`, `F3.1/F3.3`):** Zero-Copy-Snapshot-View ohne `GraphInner::new()` + `compact()` je Query.
- `GraphCollectionMutation::relate_n_ary`: Atomare ID-Vergabe (`AtomicU64 next_hyperedge_id`, `DEC-11`).

### 2.3 Produktive Module vs. Rückbau-Kandidaten (`D-33` / `D-34`)
**Produktive Module (bleiben):**
- `csr`: `CsrGraph`, `GraphInner`, `CsrGraphConfig`, `CsrEdge`, `EdgeType`, `PersistedEdgePayload`, `MemoryEstimate`, `MAX_*`, `SCORE_DECAY`, Sichtbarkeits-Helfer.
- `hyperedge`: `HyperEdge`, `HyperEdgeId`, `HyperEdgeView`, `RoleBinding`, `RoleId`, `RoleInterner`, `ConsolidationNodesGuard` (Ordnungs-Token, kein Lock), `HYPEREDGE_PREFIX`, `HYPEREDGE_BY_ENTITY_PREFIX`.
- `cascade`: `cascade_invalidate_edges_for_superseded_doc`, `cascade_invalidate_hyperedges_for_superseded_doc`, `topological_sort_hyperedge_closure`, `Cascade*Report`, `MAX_HYPEREDGE_CASCADE_FANOUT = 1_000`.
- `community`: `detect_communities`, `CommunityDetectionConfig`, `CommunityAssignment`, `StarExpansionIterator`, `VirtualHyperedgeNode`.
- `ppr`: `PprContext`, `DeletedView` (Zero-Copy-Snapshot-PPR in `F3.1/F3.3`).
- `path_rag`: `GraphPath`, `PathGraph`, `PathRAGConfig`, `PathRAGEngine`, `KPathConfig`, `KPathDiffusion`, `KPathResult` (`k-path-diffusion`).
- `percolation`: `compute_percolation_health`, `should_trigger_rebonding`, `find_rebonding_candidates`, `PercolationConfig` (`graph-connectivity-health`).
- `arc_slice`, `error` (`GraphError`, `GraphMutationError`, `Result`, `impl From<GraphError> for ContextraError`), `GraphIndexExt`.

**Rückbau-Kandidaten in `F3.1/F3.3` (`docs/SPEC.md` §3.2 Nr. 7 `D-33` & §5 `D-34` — 0 Produktionsaufrufer):**
- `apprh/` (`apprh-diffusion`), `session_dag.rs` (`experimental-graph`), `tl_hfd/`, `consistency_enforcement.rs`, `edge_reinforcement*.rs` (`edge-reinforcement-learning`), `entity_extraction.rs`, `provider.rs`, `provenance.rs`, `hyperedge_suggest.rs`, `ppr_stream.rs`, `purger.rs` (`GraphPurger` ersetzt durch schlankes `GraphErasure` auf Basis `tombstone` + `compact`, `D-34` Rev. 6).

### 2.4 Feature-Flags (`Cargo.toml`)
- `default = ["types-compat", "ports-compat", "experimental-graph"]` (**SOLL (`D-33`):** `experimental-graph` nach Rückbau von `session_dag` bereinigen).
- `types-compat`, `ports-compat`: **SOLL (`DEC-01`):** harte Deps auf `contextra-types`/`contextra-ports`, leere Kompatibilitäts-Aliase.
- `docid-128`: **SOLL (`DEC-14`):** `["contextra-types/docid-128"]`.
- `graph-connectivity-health` (Alias `physio-percolation`), `k-path-diffusion`, `ppr-forward-push` (no-op).
- `edge-reinforcement-learning`, `apprh-diffusion`: entfallen nach `D-33`-Rückbau (`F3.1/F3.3`).
- `test-utils` (SOLL `DEC-13`): gated `test_doubles`.

## 3. Importe (Externe Abhängigkeiten & Annahmen)
| Quelle | Importierte Symbole & Nutzung | Annahmen des Crates |
|---|---|---|
| `contextra-ports` | `GraphIndex`, `GraphCollectionMutation`, `GraphIndexStats`, `BoxFuture`, `StorageEngine`, `StorageStats`, `graph::{HyperEdgeId, RoleBinding, RoleId, GraphMutationError}` (`scanner::Purger`, `LlmTextGenerator` entfallen mit `D-33`/`D-34`) | `StorageEngine::put/delete(tx, ..)` sind tx-gestaged; Atomizität/Durability liegt beim Store |
| `contextra-types` | `EntityId`, `DocId`, `TxId`, `Entity`, `Edge`, `PprConfig`, `PprAlgorithm`, `TenantId`, `ResourceTracker`, `ContextraError`, `Result` | `EntityId::as_bytes()` liefert Dezimal-String-Bytes (`:`-Split sicher); `ContextraError` ≤ 24 B (`R-6`) |
| Dritt-Crates | `parking_lot`, `arc-swap`, `scc`, `ahash`, `serde`, `serde_json`, `blake3`, `bytes`, `tracing`, `thiserror`; `bincode` (**SOLL `R-7` / `F1.1`:** durch expliziten Binär-Codec ersetzen, `RUSTSEC-2025-0141`) | `--locked` über `Cargo.lock` |

## 4. Persistenz-Schlüsselformat (extern bindend)
- `__graph:entity:{dec(EntityId)}` → `Entity` (Binär-Codec)
- `__graph:edge:{dec(from)}:{dec(to)}` → `PersistedEdgePayload`
- `graph:entity:deleted:{dec(id)}` → `u64 LE` (TxId)
- `__graph:community:{dec(id)}` → `json(u64)`
- `__graph:hyperedge:{id:016x}` → `HyperEdge::serialize()` (`DEC-07` kanonisch; Legacy-Dezimal-Key lesbar)
- `__graph:hyperedge_by_entity:…`, `__graph:cascade_queue:{doc:016x}:{he:016x}`
- **SOLL (`DEC-07`):** `CsrGraphConfig.key_prefix: Vec<u8>` (Default leer = byte-identisch, keine Migration).

## 5. Stabilitäts- & Breaking-Change-Regeln
- **Breaking für `contextra-engine`:** Tier-A-Signaturen (§2.1–§2.2), `GraphIndex`/`GraphCollectionMutation`-Semantik, Schlüsselformat (§4), Feature-Namen. Pflicht: `cargo check --workspace --locked`.
- **Frei refaktorierbar:** `pub(crate)`-Interna, `csr/inner/**`, `ppr/**`, Delta-Struktur (`R-03b`), Entfernung ungenutzter Module gemäß `D-33` nach `rg`-Nachweis (0 Aufrufer).
