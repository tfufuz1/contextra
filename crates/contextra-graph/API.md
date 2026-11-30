# API.md — `contextra-graph` (externe Crate-Grenze)

> Stand: HEAD `a462065`, 2026-11-30. `IST` = im Code verifiziert (statisch; **kein cargo in der Audit-Umgebung → keine Build-/Testläufe**). `SOLL` = Zielzustand laut `DEC-xx` (→ `SPEC.md` §1). Arbeitspakete `WP-xx` → `PLAN.md`. Cross-Crate-Übergaben `X-xx` → `STATUS.md` §3.
> Ersetzt die frühere `API.md` (38 Zeilen; enthielt falsche/fehlende Einträge, siehe §6).

## 1. Verantwortung / Non-Goals
- Ring 0 / Klasse A. In-Memory-CSR-Graph (Entity/Edge, bitemporal), Hyperkanten, PPR/Path-RAG/Community, Supersession-Cascade, Session-DAG.
- Persistiert **nur über** übergebenen `contextra_ports::StorageEngine` (Schlüsselpräfix `__graph:`); besitzt kein WAL/fsync/Manifest.
- Non-Goals: Transaktions-Commit/Durability (Engine/Store), MVCC-Snapshots (mvcc), Erasure-Treiber (engine/ports), Vektor-/Textsignale, HTTP/Netz.

## 2. Exporte (Public Surface)
Konsumenten-Legende: `E`=`contextra-engine` (prod), `Et`=Engine-Tests, `Dt`=`contextra-db` nur Tests (dev-dep; kein prod-Aufrufer). Pfade relativ `crates/contextra-graph/src/`.

### 2.1 Kern: `CsrGraph` (`csr/graph_write/mod.rs`, Re-Export `csr::CsrGraph`, Root `CsrGraph`)
| Symbol | Signatur (IST) | Vor-/Nachbedingung, Fehler | Konsument |
|---|---|---|---|
| `CsrGraph::{new, with_config, with_storage, with_config_and_storage, with_consistency_enforcer(u32)}` | `fn new() -> Self` u.a. | Konstruktoren; kein I/O | E, Et, Dt |
| `CsrGraph::load_from_storage` | `async fn<S: StorageEngine+?Sized>(&S) -> contextra_types::Result<Self>` (`csr/graph_persist.rs:76`) | lädt Entities, Edges, Entity-Tombstones, Communities; **lädt NICHT** Hyperedges, Cascade-Queue (`DEC-07`); scannt **gesamten** Keyspace `b""` (`DEC-07`); liefert Graph **ohne** `storage` → Aufrufer muss `set_storage` rufen | E `contextra_impl/collections.rs:72,182` |
| `set_storage(&mut self, Arc<dyn StorageEngine>)`, `storage(&self) -> Option<Arc<dyn StorageEngine>>` | | `&mut` ⇒ nur vor Teilen per `Arc` | E (ebd.) |
| `inner_read(&self) -> arc_swap::Guard<Arc<GraphInner>>` | lock-frei, Snapshot | Snapshot enthält (IST) auch **ungecommittete** Staging-Daten (`DEC-03`) | intern/Et |
| `estimate_memory(bool) -> MemoryEstimate`, `estimate_memory_bytes()`, `estimate_compaction_peak_bytes()` | | read-only | E [UNVERIFIED Aufrufer] |
| `get_source_doc_id(usize)`, `source_doc_id_at(EntityId, EntityId)`, `edges_for_doc(DocId) -> Vec<(EntityId,EntityId)>` | | `edges_for_doc`: Reihenfolge **nicht deterministisch** (IST HashSet→Vec; `DEC-08`) | E (Cascade-intern), Et |
| `compact(&self)`, `async compact_async(&self) -> Result<()>` (`csr/graph_read/mod.rs`) | | kompaktiert Pending+Tombstones in CSR-Arrays; Speicher-Peak begrenzt durch `CsrGraphConfig::max_compaction_peak_memory_mb` | E [UNVERIFIED] |
| `async neighbors`, `entity_count`, `entity_exists`, `async is_entity_deleted`, `edge_count` | | read-only | Et |
| `async remove_entity(&self, TxId, EntityId) -> Result<()>` **und** `GraphIndexExt::remove_entity` | doppelt implementiert (`graph_read/mod.rs:163`, `graph_index/mutations.rs`) | IST: committet **implizit die gesamte `tx`** (`DEC-05`) | E `transaction/db_transaction_commit.rs:123`, `compensating_actions.rs:229`, `collection/maintenance.rs:359` (alle rufen danach `commit`) |
| `async add_edge`, `insert_edge_direct`, `insert_edge_direct_with_validity`, `insert_edge_direct_with_bitemporal_validity`, `load_edge_direct`, `insert_entity_direct`, `load_entity_direct` | `csr/graph_write/{edge_mutation,entity}.rs` | `*_direct`/`load_*` umgehen Staging/Tx; nur Recovery/Tests | Et |
| `persist_entity/persist_edge/delete_edge_persistence` | `async fn<S: StorageEngine+?Sized>(&self,&S,TxId,…)` | `storage.put/delete(tx,..)`; Fehler `ContextraError`; Atomizität = Storage-Tx der Engine | intern |
| `tombstone_edge(EdgeId,TxId)` | async | stage `remove_edge` **+ commit** (impliziter Commit) | Et |
| `tombstone_hyperedge(HyperEdgeId, TxId) -> bool` | sync | **nur Memory**, nicht persistiert (`DEC-07/10`); idempotent (`false` wenn schon tombstoned/unbekannt) | E `background_workers/hyperedge_worker.rs:88` |
| `relate_n_ary(HyperEdgeId, EdgeType, Vec<RoleBinding>, f32, Option<DocId>) -> Result<HyperEdge, GraphMutationError>` | sync | `validate()`; `ConsolidationNodesGuard` ist **kein Lock** (`DEC-11`) | Et |
| `persist_hyperedge(TxId,&HyperEdge)`, `insert_hyperedge(HyperEdge)`, `insert_hyperedge_direct`, `commit_super_edge_batch`, `get_hyperedge`, `hyperedges_for_doc`, `hyperedges_for_entity`, `parent_hyperedges_of`, `max_hyperedge_id()` | `csr/graph_write/hyperedge.rs` | `insert_hyperedge` rein in-memory | E `db_transaction_commit.rs:94` |
| `enqueue_cascade_deferred(DocId,&[HyperEdgeId])`, `pending_cascade_queue_len()`, `async process_cascade_queue(batch: usize, TxId) -> Result<usize>` | | IST: Pop vor Verarbeitung, Storage-Delete-Fehler verschluckt (`DEC-10`) | Et |
| Öffentliche Felder `config, inner, write_state, storage, last_tx_id, consistency_enforcer, doc_edge_index, cascade_queue` | alle `pub` (IST) | SOLL `pub(crate)` (`DEC-13`, WP-01/04) | Et [UNVERIFIED externer Feldzugriff] |
| `impl Default`, `impl contextra_ports::GraphIndex`, `impl contextra_ports::GraphCollectionMutation`, `impl provider::GraphProvider`, `impl path_rag::PathGraph for CsrGraph / &CsrGraph / Arc<CsrGraph>` | | siehe §2.2 | E, Et |

### 2.2 Trait-Implementierungen (Vertrag nach `contextra-ports`)
| Methode (`GraphIndex`) | Semantik IST | Abweichung/Vertrag SOLL |
|---|---|---|
| `add_entity(tx,Entity)`, `add_edge(tx,Edge)`, `remove_edge(tx,f,t)` | staged im Snapshot + sofort `storage.put/delete(tx,..)`; `add_edge` validiert Gewicht (`finite && >=0` ⇒ `InvalidInput`), Consistency-Enforcer ⇒ `PolicyViolation` | unverändert; Staging aus Snapshot (`DEC-03`) |
| `commit(tx)` | wendet Staging an, ggf. `compact()` bei `pending_edge_count >= rebuild_threshold`; `last_tx_id.fetch_max`; liefert immer `Ok` | `DEC-04`: nur Memory-Publikation, **nach** Storage-Commit aufzurufen, idempotent |
| `rollback(tx)` | löscht Staging der `tx`; **lässt `doc_edge_index`-Einträge stehen** (Phantom-Provenienz) | `DEC-06`: auch Provenienz bereinigen |
| `rollback_to_tx(tx)` | **No-op** (`Ok(())`); Port-Doc verlangt Rückrollen des Graph-Zustands | `DEC-06`: echte Semantik |
| `traverse(start,hops)`, `traverse_at*`, `neighbors`, `add_bidirectional`, `last_tx_id`, `len`, `stats` | `hops` begrenzt auf `MAX_TRAVERSAL_HOPS=3`, `MAX_VISITED_NODES=10_000`, Decay `SCORE_DECAY=0.7`; Sortierung nur nach Score (Gleichstand nicht deterministisch, `DEC-08`) | totale Ordnung `(score desc, EntityId asc)` |
| `personalized_page_rank(_at)`, `path_rag_at` | Snapshot-Read; `*_at` warnt bei verdächtiger TxId (`is_suspicious_tx_id`) | unverändert |
| `GraphCollectionMutation::relate_n_ary(predicate_tag, &[RoleBinding], DocId)` | `predicate_tag` **ignoriert**; ID = `max_hyperedge_id()+1` (TOCTOU) | `DEC-11`: atomare ID-Vergabe; Tag dokumentiert ignoriert |
Concurrency (alle): `CsrGraph: Send+Sync`; Reads lock-frei (ArcSwap); Writes serialisiert über einen `parking_lot::Mutex`; **keine Locks über `.await`** (Lint `await_holding_lock` deny, `lib.rs`). Jede mutierende Operation klont IST den vollständigen `GraphInner` (O(|G|), `DEC-03`).

### 2.3 Module (Pfad → Exporte, IST)
| Pfad | Exporte (`pub`) | Feature | Konsument |
|---|---|---|---|
| `csr` | `CsrGraph, GraphInner, MemoryEstimate, CsrEdge, CsrGraphConfig{rebuild_threshold:usize, max_compaction_peak_memory_mb:Option<usize>, resource_tracker:Option<Arc<ResourceTracker>>}, EdgeType{Default}(non_exhaustive), PersistedEdgePayload, MAX_TRAVERSAL_HOPS:u8, MAX_VISITED_NODES:usize, SCORE_DECAY:f32, is_edge_visible, is_edge_visible_bitemporal, is_edge_visible_business, is_suspicious_tx_id` | – | E (`EdgeType::Default`, `CsrGraphConfig` in Et) |
| `hyperedge` (Root-Re-Export) | `HyperEdge, HyperEdgeId, HyperEdgeView, RoleBinding, RoleId, RoleInterner, ConsolidationNodesGuard, sort_dedup_entities, star_weight, HYPEREDGE_PREFIX="__graph:hyperedge:", HYPEREDGE_BY_ENTITY_PREFIX="__graph:hyperedge_by_entity:"` ; `HyperEdge::{new, validate()->Result<(),GraphMutationError>, serialize()->Result<Vec<u8>>, deserialize(&[u8])}` | – | E `collection/relate.rs`, `transaction/db_transaction.rs:30,150`, `background_workers/hyperedge_worker.rs` |
| `cascade` | `cascade_invalidate_edges_for_superseded_doc(&CsrGraph, DocId, wal_seq:u64) -> Result<CascadeInvalidationReport>`, `cascade_invalidate_hyperedges_for_superseded_doc(..) -> Result<HyperedgeCascadeReport>`, `topological_sort_hyperedge_closure`, `verify_doc_hyperedge_deletion_completeness`, `CascadeReport, CascadeStatus, CascadeTicket, CascadeDeletionRecord, CascadeInvalidationReport, HyperedgeCascadeReport, GraphGarbageCollection(trait), MAX_HYPEREDGE_CASCADE_FANOUT=1_000, CASCADE_QUEUE_PREFIX` | – | E `collection/crud/links.rs:90` (Edges-Variante) |
| `community` | `detect_communities(&CsrGraph,&CommunityDetectionConfig) -> Result<Vec<CommunityAssignment>>` (async), `CommunityDetectionConfig, CommunityAssignment, StarExpansionIterator, VirtualHyperedgeNode` | – | E `collection/maintenance.rs:19` |
| `percolation` | `compute_percolation_health(usize,usize)->Option<f32>`, `should_trigger_rebonding(f32,&PercolationConfig)->bool`, `async find_rebonding_candidates<G:GraphIndex>(..)`, `PercolationConfig` | `graph-connectivity-health` (Alias `physio-percolation`) | E `maintenance.rs:892–959` (Engine-Feature gleichen Namens) |
| `path_rag` | `GraphPath, PathGraph(trait: Send+Sync), PathRAGConfig, PathRAGEngine<G: PathGraph>, forward_push_ppr, DEFAULT_SUFFICIENCY_THRESHOLD, EntityId`(Re-Export von `contextra_types::EntityId`); `KPathConfig, KPathDiffusion, KPathResult` | `k-path-diffusion` | Dt (`PathRAGEngine`) |
| `ppr`, `ppr_stream` | `PprContext, DeletedView, compute_ppr_with_apprh_selector`(apprh), `PprCandidateStream<'a,G: GraphIndex+?Sized>::{new,with_batch_size,with_exclude_seeds,next_batch,next_entity,next_batch_docs,yielded,is_exhausted,max_depth}`, `DEFAULT_PPR_STREAM_BATCH_SIZE=16` | – | – (kein Workspace-Aufrufer verifiziert) |
| `tl_hfd` | `tl_hfd_local<G:PathGraph>(&G,&[EntityId],&TlHfdParams)->Result<AHashMap<EntityId,f32>,TlHfdError>`, `shadow_compare_forward_push_vs_tl_hfd`, `TlHfdParams, TlHfdError, TlHfdFlipGate, DefaultFlipGate, ShadowComparison, ShadowDiscrepancyReport, MIN_AGREEMENT_THRESHOLD, MIN_SHADOW_SAMPLES` | – (**ungated**) | – |
| `apprh` | `apprh_local, forward_push_apprh, shadow_compare_forward_push_vs_apprh, ApprhError, ApprhFlipGate, ApprhMode, ApprhParams, ApprhSelector, ApprhSelectorConfig, ApprhShadowComparison, DefaultApprhFlipGate` | `apprh-diffusion` | – |
| `provider` | `GraphProvider(trait), InMemoryGraphProvider, compute_pagerank, detect_communities_on_provider` | – | – |
| `entity_extraction` | `EntityExtractor(trait), RuleBasedEntityExtractor::new(f32), ExtractedRelation, ingest_extracted_relations(&CsrGraph,&[ExtractedRelation],f32,Option<DocId>)->Result<Vec<HyperEdge>>` | – | – |
| `hyperedge_suggest` | `compute_co_occurrence_candidates, async validate_candidates_with_llm(.., &dyn LlmTextGenerator, usize), HyperEdgeCandidate, ValidatedHyperEdgeCandidate, HyperedgeSuggestError, MAX_RELATE_PARTICIPANTS=64` | – | – |
| `consistency_enforcement` | `ConsistencyEnforcer, ContradictionDetector, ExactPredicateConflictDetector, ConflictPattern, EdgeAssertion, EdgeId=(EntityId,EntityId)` | – | intern via `with_consistency_enforcer` |
| `provenance` | `EdgeProvenance, DocEdgeIndex::{new,record,record_provenance,edges_for_doc,remove_doc}` | – | – |
| `purger` | `GraphPurger::new(Arc<CsrGraph>)`, `graph_purger(Arc<CsrGraph>) -> Arc<dyn Purger>` | – | **kein Aufrufer** (`purger.rs` Doc: nicht verdrahtet) |
| `arc_slice` | `ArcSlice<T>` | – | – |
| `session_dag` | `SessionBranchTree, AgentStateNode, DagEdge, NodeIdx, NodesGuard, NodesWriteGuard` (Typ-State-Lock `nodes`→`edges`→`active_head`) | `experimental-graph` (**default on**) | – |
| `edge_reinforcement`(+`_buffer`) | `compute_edge_weight, apply_*, EdgeReinforcementConfig, EdgeReinforcementBuffer, CooccurrenceSignal, TraversalSignal` | `edge-reinforcement-learning` | – |
| `test_doubles` | `FaultVfs, FaultConfig, InMemoryStorageEngine` (**`pub` im Prod-Build**, `DEC-13`) | `types-compat` (teilweise) | Crate-Tests |
| `error` | siehe §2.4 | – | – |
| Root | `trait GraphIndexExt: GraphIndex { fn remove_entity<'a>(&'a self, TxId, EntityId) -> BoxFuture<'a, contextra_types::Result<()>> }` (`lib.rs:132`), `pub use error::GraphError as Error` | – | E (s.o.) |

### 2.4 Fehler
| Typ | Pfad | Varianten (IST) |
|---|---|---|
| `GraphError` (`#[non_exhaustive]`, Alias `Error`, `Result<T,E=GraphError>`) | `error.rs` | `InvalidInput, NotFound, PolicyViolation, Serialization, Storage, BudgetExhausted, Mutation(#[from] GraphMutationError), Internal` (alle `String`) |
| `GraphMutationError` (`non_exhaustive`, `Clone+PartialEq`) | `error.rs` | `LockAcquisitionTimeout, RoleBindingInvalid, EpochReclamationPending(u64), InsufficientParticipants{expected,found}, HyperedgeNotFound(u64), InvalidWeight{weight:f32,reason}, DuplicateHyperEdgeId(u64), Internal` — `LockAcquisitionTimeout`/`EpochReclamationPending` werden nirgends erzeugt (nur 1:1-gemappt) |
Grenze: Trait-Impl-Methoden liefern `contextra_types::ContextraError`; native APIs `GraphError`. **IST keine `From<GraphError> for ContextraError`** → `DEC-12`.

### 2.5 Features (`Cargo.toml`)
`default=[types-compat, ports-compat, experimental-graph]`; `experimental-graph` (gated `session_dag`); `types-compat`=`dep:contextra-types, dep:contextra-ports` (**optional, aber Quelltext nutzt beide unbedingt → `--no-default-features` baut nicht**, statisch; `DEC-01`); `ports-compat`; `docid-128` (**leitet nicht an `contextra-types/docid-128` weiter**, `DEC-14`); `graph-connectivity-health`; `physio-percolation` (Alias, deprecated); `edge-reinforcement-learning`; `ppr-forward-push` (no-op); `k-path-diffusion`; `apprh-diffusion`. Engine/Db leiten nur `graph-connectivity-health` weiter.

## 3. Importe (Workspace/Dritt)
| Crate | Symbole (IST) | Zweck / Annahme |
|---|---|---|
| `contextra-ports` | `GraphIndex, GraphCollectionMutation, GraphIndexStats, BoxFuture, StorageEngine{put,delete,scan_prefix,scan_prefix_bounded,last_tx_id,commit}, StorageStats, LlmTextGenerator, scanner::{Purger,ScanTarget,PurgeStats}, graph::{HyperEdgeId,RoleBinding,RoleId,GraphMutationError}` | Trait-Impl; Annahme: `StorageEngine::put/delete(tx,..)` sind tx-gestaged, Atomizität/Durability liegt beim Store; `scan_prefix` liefert vollständige Liste |
| `contextra-types` | `EntityId(u64)`(`as_bytes()`=Dezimal-String-Bytes), `DocId, TxId(INVALID, is_valid_origin), Entity, Edge, PprConfig, PprAlgorithm, TlHfdParams, TenantId, MemoryLink, LinkRelation, ResourceTracker, RequestContext, ContextraError, Result` | Domänentypen; Annahme: Schlüssel-Dezimalkodierung ⇒ `:`-Split sicher |
| Dritt | `parking_lot` (Mutex/RwLock), `arc-swap` 1.7 (Snapshot), `scc` 2 (`RoleInterner`), `ahash`, `bincode` (Persistenz: `PersistedEdgePayload`, `Entity`), `serde(_json)`, `blake3`, `bytes`, `tracing`, `thiserror` | Annahmen: `bincode`-Layout von `PersistedEdgePayload` ist **Persistenzformat** (Migration nötig bei Änderung; Legacy-Fallbacks V1/V2/f32 in `load_from_storage`) |
Manifest-Obergrenze (`capabilities.toml`): `may_depend_on=['contextra-ports','contextra-types']` ✔ deckungsgleich mit `Cargo.toml`. `capabilities.fragment.toml` widerspricht (`may_depend_on=[]`) → `DEC-01`.

## 4. Persistenz-Schlüsselformat (extern bindend, Migrationsfall)
| Schlüssel | Wert | IST-Schreiber | IST-Loader |
|---|---|---|---|
| `__graph:entity:{dec(EntityId)}` | `bincode(Entity)` | `persist_entity` | ✔ |
| `__graph:edge:{dec(from)}:{dec(to)}` | `bincode(PersistedEdgePayload)` | `persist_edge` | ✔ (+Legacy) |
| `graph:entity:deleted:{dec(id)}` | `u64 LE` (tx) | `remove_entity` | ✔ (**Präfix ohne `__`**, inkonsistent) |
| `__graph:community:{dec(id)}` | `json(u64)` | Engine/`community` [UNVERIFIED Schreiber] | ✔ |
| `__graph:hyperedge:{id:016x}` (Graph) vs `__rel:__graph:hyperedge:{id dezimal}` (Engine, `collection/relate.rs:177`, `namespaced_key(..,2)`) | `HyperEdge::serialize` | beide, **uneinheitlich** | **✘ nicht geladen** (`DEC-07`, `X-01`) |
| `__graph:hyperedge_by_entity:…`, `__graph:cascade_queue:{doc:016x}:{he:016x}` | – | Graph | ✘ nicht geladen |
SOLL: `CsrGraphConfig.key_prefix` (Default leer = byte-identisch, **keine Migration**), kanonische Key-Funktionen in `csr/keys.rs` (`DEC-07`).

## 5. Stabilität & Breaking-Change-Regeln
- **Frei refaktorierbar (kein Upstream-Bruch):** alle `pub(crate)`-Items, `csr/inner/**`, `csr/graph_index/**`, `ppr/**`-Internals, Lock-Implementierung, Staging-Layout, Hash-Container-Wahl.
- **Bricht E/Dt/Tests (Pflicht: `cargo check --workspace --locked` + Eintrag `STATUS.md` §3):** Signaturen/Pfade aus §2.1–2.3; Root-Re-Exports (`CsrGraph`, `PathRAGEngine`, `EntityId`, `detect_communities`, …); Feature-Namen aus §2.5; Schlüsselformat §4; `GraphIndex`-Semantik §2.2.
- **Bewusste Änderungen (SOLL, jeweils Breaking-Klasse):** `remove_entity` stage-only (`DEC-05`; E-Aufrufer committen danach → kompatibel, Tests ggf. anpassen) · Felder `pub`→`pub(crate)` (`DEC-13`) · `test_doubles` hinter `test-utils` (`DEC-13`) · `load_from_storage` lädt zusätzlich Hyperedges (`DEC-07`, Verhaltensänderung) · `rollback_to_tx` echte Semantik (`DEC-06`) · Features `types-compat/ports-compat` → No-op-Aliase (`DEC-01`, kompatibel).
- `#[non_exhaustive]` auf `GraphError`, `GraphMutationError`, `EdgeType` bleibt; neue Varianten sind nicht-breaking.
- Persistenzformat-Änderung ⇒ Migrationstest + Fixture + Kompatibilitätsnachweis (Root-`AGENTS.md` Regel 3).

## 6. Korrekturen gegenüber der alten `API.md` (IST-Abweichungen)
`GraphPurger/graph_purger` ist **nicht** Teil des Löschpfads; `PprConfig`/`PprAlgorithm` liegen in `contextra-types` (nicht im Crate); `CsrGraph::{add_entity,remove_entity,add_edge,traverse,personalized_page_rank,commit,rollback_to_tx}` sind `GraphIndex`-Trait-Methoden; `HyperEdgeId/RoleId/RoleBinding` werden im Crate definiert (Ports-Pendants existieren separat und werden in `GraphCollectionMutation` 1:1 gemappt); `README.md` verweist auf nicht kompilierte `contract.rs` (`DEC-02`).
