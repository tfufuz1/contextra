# API.md — `contextra-engine` (extern)

> Stand: 2026-11-30 · HEAD `a462065` · Ring 3 / Klasse C / Reife beta · `#![forbid(unsafe_code)]`.
> Zweck: Nutzung ohne Lektüre der Implementierung. Intern: `SPEC.md` · Pläne: `PLAN.md` · Live: `STATUS.md`.
> Legende: **[V-Q]** im Quelltext gelesen (nicht kompiliert/ausgeführt) · **[H]** Hypothese/ungeprüft · `IST` / `SOLL` wie in `SPEC.md`.
> Signaturen in §2 sind **maschinell aus dem Quelltext extrahiert** (Skript `pub (async )?fn|struct|enum|trait|type|const`, Test-Module abgeschnitten); maßgeblich bleibt der Code.

## 1. Verantwortung und Non-Goals
- Verantwortung: Orchestrierung von Dokument-KV (LSM), Vektor- (HNSW), Text- (BM25) und Graph-Index (CSR) zu `Collection`-Handles mit Transaktions-Commit, Recovery beim Open, Collection-Lifecycle, Erasure-Orchestrierung, Hintergrund-Maintenance.
- Non-Goals: eigene WAL/SSTable/fsync-Logik (`contextra-store`), Index-Algorithmen (`vector`/`text`/`graph`), Embedding-Inferenz (ONNX ist entfernt; `EmbeddingBackend::Onnx` ist No-Op, [V-Q] `lifecycle.rs::init_embedding_backend`), MCP/HTTP (`contextra-mcp`), Lizenzprüfung (nur `LicenseGate`-Port).
- Compute-Pool/„Async-Storage-Execution-Layer“ (so in `capabilities.toml`) **existiert nicht** (`DEC-13`).

## 2. Exporte (Public Surface)

### 2.1 Crate-Wurzel `src/lib.rs`
| Symbol | Kategorie | Cfg / Feature | Stufe (DEC-12) |
|---|---|---|---|
| `Contextra` | Facade-Struct | `not(loom)` | T1 |
| `ContextraConfig`, `ContextraConfig::{default, with_erasure, with_consolidation_launcher, with_tenant_policy, with_metrics_sink}` | Config (alle Felder `pub`) | `not(loom)` | T1 |
| `ContextraStats`, `DbStats` (Alias) | Stats | – | T1 |
| `Document { id: String, metadata: Option<Value> }` | Ergebnistyp | `not(loom)` | T1 |
| `TenantPolicy {Optional(default), Required}`, `EmbeddingBackend {Onnx{..}, None}`, `CommunityDetectionConfig` | Config-Typen | – | T1 |
| `Collection`, `CollectionConfig` | Handle/Config | – | T1 |
| `HybridQueryBuilder`, `SearchStrategy`, `SignalWeights` | Query | `not(loom)` | T1 |
| `SearchResult`, `ProvenanceRecord`, `SignalContribution` (Re-Export `fusion`) | Ergebnis | `not(loom)` | T1 |
| `Language`, `DistanceMetric`, `TextEmbeddingEngine`, `VectorDeleteMode`, `DriftStatusProvider`, `DurabilityMode`, `json!`, `contextra_checkpoint` (Re-Exporte) | Re-Exports | `DurabilityMode` nur `not(loom)` | T1 (Typen gehören Upstream-Crates) |
| `Backends` (Trait), `DefaultBackends` | Baukasten | `not(loom)` | T2 |
| `ConsolidationLauncher` (Typalias), `register_consolidation_launcher` | Launcher | `#[deprecated]`, **No-Op** (loggt `warn`) | T2, Entfernung nächster Minor |
| `TenantCollectionMap` (Typalias) | intern geleakt | `not(loom)` | T3 |
| `MAX_SCAN_RESULTS`, `SCHEMA_VERSION_V1`, `ExportCollectionV1/DocumentV1/MemoryV1/RelationV1`, `ImportSummary` | Konstanten/Typen | `not(loom)` | T1/T2 |
| `AdaptiveDecayController`, `DecayControllerConfig`, `DecaySignalInputs` | Decay | `not(loom)` | T2 |
| `PercolationConfig`, `PercolationResult` | Percolation | `graph-connectivity-health` | T2 |
| `start_expiry_cleanup_worker`, `start_orphan_cleanup_worker`, `start_decay_cleanup_worker` | Worker | letzterer `background-maintenance` | T2 |
| Module `pub mod`: `adapters`, `backends`, `background_workers`, `chunker`, `collection`, `decay_controller`, `erasure`, `export`, `extraction`(`entity-extraction`), `filter`, `fusion`, `import`, `metrics_names`, `orchestration`, `temporal_filter`, `transaction`, `contextra_impl` | Modul-Exporte | je `not(loom)` außer `adapters`,`backends`(Trait),`collection`,`orchestration` | T2 (Pfade nicht stabil) |
| `Contextra::inner_storage()` | `#[doc(hidden)]` | – | T3 |

**Feature-Flags (`Cargo.toml`):** `default=[]`; `reranking`, `background-maintenance`, `entity-extraction`, `auto-extraction-opt-out`; `experimental-diskann` ⇒ `contextra-vector/experimental-diskann`; `graph-connectivity-health` ⇒ `contextra-graph/graph-connectivity-health`; `edge-reinforcement-learning` **tot** (kein `cfg` im Code, `DEC-13` ⇒ Entfernung). Geplant: `commit-v2` (`DEC-01`). `contextra-db` reicht `background-maintenance` und `graph-connectivity-health` durch.

### 2.2 Signaturen (generiert)

#### A. Facade `Contextra`, Config, Erasure-API, `DbTransaction`, Intent
```text
src/contextra_impl/collections.rs:18: pub async fn collection_for_tenant( &self, name: &str, tenant_id: TenantId, ) -> Result<Arc<Collection<contextra_store::tenant_codec::TenantScopedStorage<Arc<LsmStorage>>>>>
src/contextra_impl/collections.rs:31: pub async fn collection_with_language_and_tenant( &self, name: &str, language: Language, tenant_id: TenantId, ) -> Result<Arc<Collection<contextra_store::tenant_codec::TenantScopedStorage<Arc<LsmStorage>>>>>
src/contextra_impl/collections.rs:130: pub async fn collection(&self, name: &str) -> Result<Arc<Collection<LsmStorage>>>
src/contextra_impl/collections.rs:140: pub async fn collection_with_language( &self, name: &str, language: Language, ) -> Result<Arc<Collection<LsmStorage>>>
src/contextra_impl/collections.rs:232: pub fn allocate_tx(&self) -> Result<TxId>
src/contextra_impl/collections.rs:245: pub async fn list_collections(&self) -> Result<Vec<String>>
src/contextra_impl/collections.rs:274: pub async fn list_collections_for_tenant(&self, tenant_id: TenantId) -> Result<Vec<String>>
src/contextra_impl/collections.rs:303: pub async fn drop_collection(&self, name: &str, tenant_id: TenantId) -> Result<()>
src/contextra_impl/collections.rs:310: pub async fn drop_collection_with_erasure( &self, name: &str, tenant_id: TenantId, ) -> Result<crate::erasure::EraseHandle>
src/contextra_impl/crud.rs:24: pub async fn put_kv(&self, id: &str, value: &Value) -> Result<()>
src/contextra_impl/crud.rs:31: pub async fn get_kv(&self, id: &str) -> Result<Option<Value>>
src/contextra_impl/crud.rs:38: pub async fn insert(&self, id: &str, embedding: &[f32], metadata: Option<Value>) -> Result<()>
src/contextra_impl/crud.rs:48: pub async fn insert_typed( &self, collection_name: &str, id: &str, embedding: &[f32], memory_type: contextra_types::MemoryType, metadata: Option<Value>, ) -> Result<()>
src/contextra_impl/crud.rs:65: pub async fn upsert(&self, id: &str, embedding: &[f32], metadata: Option<Value>) -> Result<()>
src/contextra_impl/crud.rs:75: pub async fn insert_many(&self, docs: &[(String, Vec<f32>, Option<Value>)]) -> Result<()>
src/contextra_impl/crud.rs:82: pub async fn upsert_many(&self, docs: &[(String, Vec<f32>, Option<Value>)]) -> Result<()>
src/contextra_impl/crud.rs:89: pub async fn get(&self, id: &str) -> Result<Option<Document>>
src/contextra_impl/crud.rs:96: pub async fn get_at_snapshot(&self, id: &str, seq_no: u64) -> Result<Option<Document>>
src/contextra_impl/crud.rs:103: pub async fn last_committed_seq(&self) -> Result<u64>
src/contextra_impl/crud.rs:110: pub async fn create_snapshot(&self) -> Result<u64>
src/contextra_impl/crud.rs:117: pub async fn update(&self, id: &str, embedding: &[f32], metadata: Option<Value>) -> Result<()>
src/contextra_impl/crud.rs:128: pub async fn search(&self, query: &[f32], k: usize) -> Result<Vec<SearchResult>>
src/contextra_impl/crud.rs:146: pub async fn search_with_filter( &self, query: &[f32], k: usize, filter: Option<MetadataFilter>, ) -> Result<Vec<SearchResult>>
src/contextra_impl/crud.rs:164: pub async fn search_with_filter_expr( &self, query: &[f32], k: usize, filter: Option<FilterExpr>, ) -> Result<Vec<SearchResult>>
src/contextra_impl/crud.rs:181: pub async fn insert_text_only( &self, id: &str, text: &str, metadata: Option<Value>, ) -> Result<()>
src/contextra_impl/crud.rs:196: pub async fn upsert_text_only( &self, id: &str, text: &str, metadata: Option<Value>, ) -> Result<()>
src/contextra_impl/crud.rs:212: pub async fn search_text(&self, text: &str, k: usize) -> Result<Vec<SearchResult>>
src/contextra_impl/crud.rs:226: pub async fn search_filtered( &self, query: &[f32], k: usize, filter: Option<&(dyn Fn(DocId) -> bool + Send + Sync)>, ) -> Result<Vec<SearchResult>>
src/contextra_impl/crud.rs:243: pub async fn hybrid_search( &self, text: &str, vector: &[f32], k: usize, anchor_entities: Option<&[contextra_types::EntityId]>, ) -> Result<Vec<SearchResult>>
src/contextra_impl/crud.rs:262: pub async fn hybrid_search_reranked( &self, text: &str, vector: &[f32], k: usize, reranker: Option<&dyn contextra_ports::Reranker>, anchor_entities: Option<&[contextra_types::EntityId]>, ) -> Result<Vec<SearchResult>>
src/contextra_impl/crud.rs:285: pub async fn hybrid_search_with_weights( &self, text: &str, vector: &[f32], k: usize, anchor_entities: Option<&[contextra_types::EntityId]>, weights: Option<&contextra_types::FusionWeights>, ) -> Result<Vec<SearchResult>>
src/contextra_impl/crud.rs:308: pub async fn hybrid_search_with_strategy( &self, text: &str, vector: &[f32], k: usize, anchor_entities: Option<&[contextra_types::EntityId]>, weights: Option<&contextra_types::FusionWeights>, strategy: Option<&contextra_types::GraphTraversalStrategy>, ) -> Result<Vec<SearchResult>>
src/contextra_impl/crud.rs:335: pub async fn hybrid_search_with_query( &self, query: &contextra_types::HybridQuery, ) -> Result<Vec<SearchResult>>
src/contextra_impl/crud.rs:349: pub async fn delete(&self, id: &str) -> Result<()>
src/contextra_impl/crud.rs:356: pub async fn relate(&self, from: &str, to: &str, label: &str) -> Result<()>
src/contextra_impl/crud.rs:364: pub async fn relate_bidirectional(&self, from: &str, to: &str, label: &str) -> Result<()>
src/contextra_impl/crud.rs:372: pub async fn scan_prefix( &self, prefix: &str, limit: Option<usize>, ) -> Result<Vec<(String, Value)>>
src/contextra_impl/crud.rs:383: pub async fn len(&self) -> Result<usize>
src/contextra_impl/crud.rs:390: pub async fn is_empty(&self) -> Result<bool>
src/contextra_impl/crud.rs:397: pub async fn scan( &self, start: std::ops::Bound<&[u8]>, end: std::ops::Bound<&[u8]>, limit: Option<usize>, ) -> Result<Vec<(String, Value)>>
src/contextra_impl/diagnostics.rs:16: pub async fn stats(&self) -> Result<ContextraStats>
src/contextra_impl/diagnostics.rs:57: pub async fn flush(&self) -> Result<()>
src/contextra_impl/diagnostics.rs:64: pub fn orphan_registry(&self) -> &Arc<contextra_checkpoint::InstanceOrphanRegistry>
src/contextra_impl/lifecycle.rs:19: pub async fn open(path: impl AsRef<Path>) -> Result<Self>
src/contextra_impl/lifecycle.rs:34: pub async fn open_with_config( path: impl AsRef<Path>, mut config: ContextraConfig, ) -> Result<Self>
src/contextra_impl/lifecycle.rs:49: pub async fn open_authorized( path: impl AsRef<Path>, mut config: ContextraConfig, authorized_ring: &AuthorizedRing, gate: Arc<dyn LicenseGate>, ) -> Result<Self>
src/contextra_impl/lifecycle.rs:235: pub async fn repair_on_open(&self) -> Result<()>
src/contextra_impl/lifecycle.rs:460: pub fn shutdown(&self)
src/contextra_impl/lifecycle.rs:466: pub async fn wait_shutdown(&self)
src/contextra_impl/lifecycle.rs:487: pub async fn close(self) -> Result<()>
src/contextra_impl/lifecycle.rs:497: pub async fn with_embedder(self, embedder: Arc<dyn TextEmbeddingEngine>) -> Self
src/contextra_impl/lifecycle.rs:514: pub async fn set_embedder(&self, embedder: Arc<dyn TextEmbeddingEngine>) -> Result<()>
src/contextra_impl/wiring.rs:13: pub fn set_metrics_sink(&self, sink: Arc<dyn contextra_ports::MetricsSink>)
src/contextra_impl/wiring.rs:18: pub fn metrics_sink(&self) -> Arc<dyn contextra_ports::MetricsSink>
src/contextra_impl/wiring.rs:24: pub fn set_router(&self, router: std::sync::Weak<dyn DriftStatusProvider>)
src/contextra_impl/wiring.rs:30: pub fn set_calibrator( &self, calibrator: std::sync::Weak<parking_lot::Mutex<contextra_rank::IsotonicCalibrator>>, )
src/erasure/api.rs:137: pub async fn erase( &self, target: EraseTarget, opts: EraseOptions, ) -> Result<EraseHandle, ContextraError>
src/erasure/api.rs:196: pub async fn erase_status(&self, id: ErasureId) -> Result<ErasureStatus, ContextraError>
src/erasure/api.rs:205: pub async fn erase_dry_run( &self, target: EraseTarget, ) -> Result<ErasePlanSummary, ContextraError>
src/erasure/api.rs:241: pub fn register_erasure_layer( &self, order: super::registry::LayerOrder, tenant: contextra_types::TenantId, collection: &str, layer: Arc<dyn contextra_ports::ErasureLayer>, )
src/erasure/api.rs:257: pub fn register_erasure_observer(&self, observer: Arc<dyn contextra_ports::ErasureObserver>)
src/erasure/types.rs:7: pub struct EraseHandle
src/erasure/types.rs:18: pub struct ErasePlanSummary
src/erasure/config.rs:8: pub struct ErasureConfig
src/erasure/config.rs:42: pub struct EraseOptions
src/transaction/db_transaction.rs:18: pub struct DbTransaction<S: StorageEngine, V: VectorIndex = contextra_vector::HnswIndex>
src/transaction/db_transaction.rs:37: pub fn new(collection: Collection<S, V>, tx_id: TxId) -> Self
src/transaction/db_transaction.rs:56: pub fn record_keys(&self, forward: Vec<u8>, reverse: Vec<u8>, doc_id: DocId)
src/transaction/db_transaction.rs:61: pub fn record_keys_with_old_values( &self, forward: Vec<u8>, old_forward: Option<Bytes>, reverse: Vec<u8>, old_reverse: Option<Bytes>, doc_id: DocId, )
src/transaction/db_transaction.rs:90: pub fn stage_text_insert(&self, doc_id: DocId, text: String)
src/transaction/db_transaction.rs:100: pub fn stage_text_delete(&self, doc_id: DocId)
src/transaction/db_transaction.rs:110: pub fn stage_graph_entity(&self, entity: Entity)
src/transaction/db_transaction.rs:120: pub fn stage_graph_edge(&self, edge: Edge)
src/transaction/db_transaction.rs:130: pub fn stage_graph_entity_delete(&self, entity_id: EntityId)
src/transaction/db_transaction.rs:140: pub fn stage_graph_edge_delete(&self, from: EntityId, to: EntityId)
src/transaction/db_transaction.rs:150: pub fn stage_hyperedge(&self, hyperedge: contextra_graph::hyperedge::HyperEdge)
src/transaction/intent.rs:18: pub enum CommitIntent
src/lib.rs:111: pub type ConsolidationLauncher = Arc< dyn Fn( Arc<Collection<LsmStorage>>, std::time::Duration, usize, tokio_util::sync::CancellationToken, ) -> tokio::task::JoinHandle<()> + Send + Sync, >;
src/lib.rs:128: pub fn register_consolidation_launcher<F>(_f: F) where F: Fn( Arc<Collection<LsmStorage>>, std::time::Duration, usize, tokio_util::sync::CancellationToken, ) -> tokio::task::JoinHandle<()> + Send + Sync + 'static,
src/lib.rs:152: pub struct Document
src/lib.rs:160: pub struct ContextraStats
src/lib.rs:176: pub type DbStats = ContextraStats;
src/lib.rs:181: pub struct CommunityDetectionConfig
src/lib.rs:196: pub enum EmbeddingBackend
src/lib.rs:215: pub enum TenantPolicy
src/lib.rs:227: pub struct ContextraConfig
src/lib.rs:278: pub fn with_erasure(mut self, cfg: crate::erasure::ErasureConfig) -> Self
src/lib.rs:285: pub fn with_consolidation_launcher(mut self, launcher: ConsolidationLauncher) -> Self
src/lib.rs:292: pub fn with_tenant_policy(mut self, policy: TenantPolicy) -> Self
src/lib.rs:299: pub fn with_metrics_sink(mut self, sink: Arc<dyn contextra_ports::MetricsSink>) -> Self
src/lib.rs:378: pub type TenantCollectionMap = ahash::AHashMap< (TenantId, String), Arc<Collection<contextra_store::tenant_codec::TenantScopedStorage<Arc<LsmStorage>>>>, >;
src/lib.rs:386: pub struct Contextra
src/lib.rs:420: pub fn inner_storage(&self) -> Arc<LsmStorage>
src/lib.rs:425: pub fn config(&self) -> &ContextraConfig
src/lib.rs:430: pub fn license_gate(&self) -> Arc<dyn LicenseGate>
src/backends.rs:12: pub trait Backends: Send + Sync + 'static
src/backends.rs:27: pub struct DefaultBackends;
```

#### B1. `Collection` (`src/collection/mod.rs`)
```text
src/collection/mod.rs:62: pub struct CollectionConfig
src/collection/mod.rs:79: pub struct StoredDocument
src/collection/mod.rs:88: pub struct StoredDocumentMeta
src/collection/mod.rs:104: pub fn parse_importance_score(response: &str) -> f32
src/collection/mod.rs:124: pub fn compute_default_importance(text_opt: Option<&str>) -> contextra_types::ImportanceScore
src/collection/mod.rs:144: pub fn ensure_importance_metadata( metadata: &mut Option<serde_json::Value>, tx: TxId, text_opt: Option<&str>, )
src/collection/mod.rs:214: pub fn extract_effective_importance(metadata: &Option<serde_json::Value>, now_tx: TxId) -> f32
src/collection/mod.rs:276: pub struct Collection<S: StorageEngine = LsmStorage, V: VectorIndex = HnswIndex>
src/collection/mod.rs:336: pub fn with_hnsw( name: String, storage: Arc<S>, index: Arc<HnswIndex>, graph_index: Arc<CsrGraph>, next_tx: Arc<AtomicU64>, dimension: usize, language: Language, ) -> Self
src/collection/mod.rs:360: pub const DECAY_DELETION_THRESHOLD: f32 = 0.05;
src/collection/mod.rs:367: pub fn new( name: String, storage: Arc<S>, index: Arc<V>, graph_index: Arc<CsrGraph>, next_tx: Arc<AtomicU64>, dimension: usize, language: Language, ) -> Self
src/collection/mod.rs:411: pub fn with_metrics_sink(self, metrics: Arc<dyn MetricsSink>) -> Self
src/collection/mod.rs:417: pub fn set_metrics_sink(&self, metrics: Arc<dyn MetricsSink>)
src/collection/mod.rs:422: pub fn metrics_sink(&self) -> Arc<dyn MetricsSink>
src/collection/mod.rs:427: pub fn with_clock(self, clock: Arc<dyn Clock>) -> Self
src/collection/mod.rs:433: pub fn set_clock(&self, clock: Arc<dyn Clock>)
src/collection/mod.rs:438: pub fn clock(&self) -> Arc<dyn Clock>
src/collection/mod.rs:443: pub fn with_config(self, config: CollectionConfig) -> Self
src/collection/mod.rs:449: pub fn set_config(&self, config: CollectionConfig)
src/collection/mod.rs:454: pub fn config(&self) -> CollectionConfig
src/collection/mod.rs:459: pub fn with_pressure_receiver( self, pressure_rx: tokio::sync::watch::Receiver<contextra_store::SystemPressure>, ) -> Self
src/collection/mod.rs:468: pub fn set_pressure_receiver( &self, pressure_rx: tokio::sync::watch::Receiver<contextra_store::SystemPressure>, )
src/collection/mod.rs:476: pub fn consolidation_in_progress(&self) -> Arc<AtomicBool>
src/collection/mod.rs:481: pub fn graph_index(&self) -> Arc<CsrGraph>
src/collection/mod.rs:486: pub fn graph_port(&self) -> Arc<dyn contextra_ports::GraphIndex>
src/collection/mod.rs:491: pub fn embedder(&self) -> Option<Arc<dyn TextEmbeddingEngine>>
src/collection/mod.rs:497: pub fn with_embedder(self, embedder: Arc<dyn TextEmbeddingEngine>) -> Self
src/collection/mod.rs:507: pub async fn set_embedder(&self, embedder: Arc<dyn TextEmbeddingEngine>) -> Result<()>
src/collection/mod.rs:514: pub fn vector_index(&self) -> &Arc<V>
src/collection/mod.rs:520: pub fn namespaced_key(&self, key: &[u8], key_type: u8) -> Vec<u8>
src/collection/mod.rs:553: pub fn storage(&self) -> &Arc<S>
src/collection/mod.rs:558: pub fn user_key_prefix(&self) -> Vec<u8>
src/collection/mod.rs:564: pub fn name(&self) -> &str
src/collection/mod.rs:570: pub async fn len(&self) -> usize
src/collection/mod.rs:576: pub fn dimension(&self) -> usize
src/collection/mod.rs:582: pub async fn is_empty(&self) -> bool
src/collection/mod.rs:588: pub async fn load_index(&self) -> Result<()>
src/collection/mod.rs:622: pub async fn migrate_doc_keys_v1(&self) -> Result<u64>
src/collection/mod.rs:659: pub async fn load_text_stats(&self) -> Result<()>
src/collection/mod.rs:664: pub fn set_community_detection_trigger_threshold(&self, threshold: u64)
src/collection/mod.rs:670: pub fn with_community_detection_trigger_threshold(self, threshold: u64) -> Self
src/collection/mod.rs:676: pub fn community_detection_trigger_threshold(&self) -> u64
src/collection/mod.rs:682: pub fn mutations_since_community_detection(&self) -> u64
```

#### B2. `Collection` CRUD/Suche/Wartung/Tx
```text
src/collection/crud/insert.rs:20: pub async fn insert_text_only( &self, id: &str, text: &str, mut metadata: Option<serde_json::Value>, ) -> Result<()>
src/collection/crud/insert.rs:62: pub async fn upsert_text_only( &self, id: &str, text: &str, mut metadata: Option<serde_json::Value>, ) -> Result<()>
src/collection/crud/insert.rs:104: pub async fn insert_with_ttl( &self, id: &str, embedding: &[f32], metadata: Option<serde_json::Value>, ttl_committed_ops: u64, ) -> Result<()>
src/collection/crud/insert.rs:135: pub async fn insert_typed( &self, id: &str, embedding: &[f32], memory_type: contextra_types::MemoryType, metadata: Option<serde_json::Value>, ) -> Result<()>
src/collection/crud/insert.rs:172: pub async fn insert( &self, id: &str, embedding: &[f32], metadata: Option<serde_json::Value>, ) -> Result<()>
src/collection/crud/insert.rs:305: pub async fn insert_op( &self, db_tx: &crate::transaction::DbTransaction<S, V>, id: &str, embedding: &[f32], metadata: Option<serde_json::Value>, ) -> Result<()>
src/collection/crud/insert.rs:372: pub async fn insert_many( &self, docs: &[(String, Vec<f32>, Option<serde_json::Value>)], ) -> Result<()>
src/collection/crud/insert.rs:448: pub async fn upsert( &self, id: &str, embedding: &[f32], metadata: Option<serde_json::Value>, ) -> Result<()>
src/collection/crud/insert.rs:494: pub async fn upsert_many( &self, docs: &[(String, Vec<f32>, Option<serde_json::Value>)], ) -> Result<()>
src/collection/crud/update.rs:18: pub async fn update( &self, id: &str, embedding: &[f32], metadata: Option<serde_json::Value>, ) -> Result<()>
src/collection/crud/update.rs:54: pub async fn update_op( &self, db_tx: &crate::transaction::DbTransaction<S, V>, id: &str, embedding: &[f32], metadata: Option<serde_json::Value>, ) -> Result<()>
src/collection/crud/delete.rs:15: pub async fn delete(&self, id: &str) -> Result<()>
src/collection/crud/delete.rs:38: pub async fn delete_op( &self, db_tx: &mut crate::transaction::DbTransaction<S, V>, id: &str, ) -> Result<()>
src/collection/crud/read.rs:15: pub const DEFAULT_SCAN_LIMIT: usize = 10_000;
src/collection/crud/read.rs:19: pub const HARD_SCAN_CEILING: usize = 100_000;
src/collection/crud/read.rs:22: pub const MAX_SCAN_RESULTS: usize = DEFAULT_SCAN_LIMIT;
src/collection/crud/read.rs:30: pub async fn snapshot_seq(&self) -> Result<u64>
src/collection/crud/read.rs:36: pub async fn get(&self, id: &str) -> Result<Option<crate::Document>>
src/collection/crud/read.rs:42: pub async fn get_at_snapshot(&self, id: &str, seq_no: u64) -> Result<Option<crate::Document>>
src/collection/crud/read.rs:62: pub async fn get_doc_tx(&self, doc_id: DocId) -> Result<Option<TxId>>
src/collection/crud/read.rs:88: pub async fn scan_prefix( &self, prefix: &str, limit: Option<usize>, ) -> Result<Vec<(String, serde_json::Value)>>
src/collection/crud/read.rs:174: pub async fn scan( &self, start: std::ops::Bound<&[u8]>, end: std::ops::Bound<&[u8]>, limit: Option<usize>, ) -> Result<Vec<(String, serde_json::Value)>>
src/collection/crud/read.rs:291: pub async fn get_tracked(&self, tx: TxId, id: &str) -> Result<Option<StoredDocument>>
src/collection/crud/read.rs:302: pub async fn get_at_seq_tracked( &self, tx: TxId, id: &str, max_seq: u64, ) -> Result<Option<StoredDocument>>
src/collection/crud/kv.rs:16: pub async fn put_kv(&self, id: &str, value: &serde_json::Value) -> Result<()>
src/collection/crud/kv.rs:31: pub async fn put_kv_if_absent(&self, id: &str, value: &serde_json::Value) -> Result<()>
src/collection/crud/kv.rs:59: pub async fn get_kv(&self, id: &str) -> Result<Option<serde_json::Value>>
src/collection/crud/links.rs:15: pub async fn link_memories( &self, from: DocId, to: DocId, relation: contextra_types::domain::LinkRelation, ) -> Result<()>
src/collection/crud/links.rs:216: pub async fn get_links( &self, doc_id: DocId, ) -> Result<Vec<contextra_types::domain::MemoryLink>>
src/collection/relate.rs:16: pub async fn relate_with_provenance( &self, from: &str, to: &str, label: &str, source_doc_id: Option<&str>, ) -> Result<()>
src/collection/relate.rs:87: pub async fn relate(&self, from: &str, to: &str, label: &str) -> Result<()>
src/collection/relate.rs:93: pub async fn relate_bidirectional(&self, from: &str, to: &str, label: &str) -> Result<()>
src/collection/relate.rs:107: pub async fn relate_n_ary( &self, predicate: &str, participants: &[(&str, &str)], source_doc_id: Option<&str>, ) -> Result<contextra_graph::hyperedge::HyperEdgeId>
src/collection/maintenance.rs:30: pub async fn evict_decayed_chunks( &self, decay_controller: &AdaptiveDecayController, max_per_tick: usize, ) -> Result<usize>
src/collection/maintenance.rs:151: pub async fn repair(&self) -> Result<()>
src/collection/maintenance.rs:445: pub async fn stats(&self) -> Result<contextra_ports::VectorIndexStats>
src/collection/maintenance.rs:452: pub async fn reap_expired_documents(&self, max_expired: usize) -> Result<usize>
src/collection/maintenance.rs:555: pub async fn trigger_expiry_cleanup(&self) -> Result<usize>
src/collection/maintenance.rs:685: pub async fn update_document_importance( &self, doc_id: &str, importance_score: f32, model_id: &str, ) -> Result<()>
src/collection/maintenance.rs:760: pub async fn run_community_detection(&self) -> Result<Vec<CommunityAssignment>>
src/collection/maintenance.rs:768: pub async fn run_community_detection_with_config( &self, config: &CommunityDetectionConfig, ) -> Result<Vec<CommunityAssignment>>
src/collection/maintenance.rs:795: pub async fn get_community(&self, entity_id: EntityId) -> Result<Option<u64>>
src/collection/maintenance.rs:815: pub async fn get_communities_batch( &self, entity_ids: &[EntityId], ) -> Result<std::collections::HashMap<EntityId, u64>>
src/collection/maintenance.rs:858: pub async fn drop_collection(&self) -> Result<()>
src/collection/maintenance.rs:896: pub struct PercolationResult
src/collection/maintenance.rs:907: pub async fn run_percolation_check( &self, config: &contextra_graph::percolation::PercolationConfig, ) -> Result<PercolationResult>
src/collection/search/basic.rs:23: pub async fn search( &self, query_embedding: &[f32], k: usize, ) -> Result<Vec<crate::SearchResult>>
src/collection/search/basic.rs:41: pub async fn search_with_filter( &self, query: &[f32], k: usize, filter: Option<MetadataFilter>, ) -> Result<Vec<crate::SearchResult>>
src/collection/search/basic.rs:58: pub async fn search_with_filter_expr( &self, query: &[f32], k: usize, filter: Option<FilterExpr>, ) -> Result<Vec<crate::SearchResult>>
src/collection/search/basic.rs:104: pub async fn search_text( &self, query_text: &str, k: usize, ) -> Result<Vec<crate::SearchResult>>
src/collection/search/filtered.rs:17: pub const OVERFETCH_STAGE_MULTIPLIERS: [usize; 3] = [3, 6, 12];
src/collection/search/filtered.rs:20: pub const MAX_OVERFETCH_SCAN: usize = contextra_types::MAX_SEARCH_K;
src/collection/search/filtered.rs:181: pub async fn search_filtered( &self, query: &[f32], k: usize, filter: Option<&(dyn Fn(DocId) -> bool + Send + Sync)>, ) -> Result<Vec<crate::SearchResult>>
src/collection/search/filtered.rs:198: pub async fn search_filtered_at( &self, query: &[f32], k: usize, filter: Option<&(dyn Fn(DocId) -> bool + Send + Sync)>, seq: u64, ) -> Result<Vec<crate::SearchResult>>
src/collection/search/checkpoint.rs:22: pub struct CheckpointPinGuard<'a, S: StorageEngine + ?Sized>
src/collection/search/checkpoint.rs:30: pub async fn new(storage: &'a S, seq: u64) -> Result<Self>
src/collection/search/checkpoint.rs:41: pub async fn new_at_latest(storage: &'a S) -> Result<(Self, u64)>
src/collection/search/checkpoint.rs:55: pub async fn release(mut self) -> Result<()>
src/collection/search/checkpoint.rs:76: pub async fn with_pinned_checkpoint<S, F, Fut, T>(storage: &S, seq: u64, f: F) -> Result<T> where S: StorageEngine + ?Sized, F: FnOnce() -> Fut, Fut: std::future::Future<Output = Result<T>>,
src/collection/search/checkpoint.rs:94: pub async fn with_pinned_checkpoint_at_latest<S, F, Fut, T>(storage: &S, f: F) -> Result<T> where S: StorageEngine + ?Sized, F: FnOnce(u64) -> Fut, Fut: std::future::Future<Output = Result<T>>,
src/collection/search/hybrid/mod.rs:23: pub async fn hybrid_search( &self, text: &str, vector: &[f32], k: usize, anchor_entities: Option<&[contextra_types::EntityId]>, ) -> Result<Vec<crate::SearchResult>>
src/collection/search/hybrid/mod.rs:38: pub const DEFAULT_MIN_RERANK_CANDIDATES: usize = 100;
src/collection/search/hybrid/mod.rs:45: pub async fn hybrid_search_reranked( &self, text: &str, vector: &[f32], k: usize, reranker: Option<&dyn Reranker>, anchor_entities: Option<&[contextra_types::EntityId]>, ) -> Result<Vec<crate::SearchResult>>
src/collection/search/hybrid/mod.rs:68: pub async fn hybrid_search_with_weights( &self, text: &str, vector: &[f32], k: usize, anchor_entities: Option<&[contextra_types::EntityId]>, weights: Option<&contextra_types::FusionWeights>, ) -> Result<Vec<crate::SearchResult>>
src/collection/search/hybrid/mod.rs:94: pub async fn hybrid_search_with_strategy( &self, text: &str, vector: &[f32], k: usize, anchor_entities: Option<&[contextra_types::EntityId]>, weights: Option<&contextra_types::FusionWeights>, strategy: Option<&contextra_types::GraphTraversalStrategy>, same_community_as: Option<EntityId>, fusion_strategy: Option<contextra_types::SignalFusionStrategies>, ) -> Result<Vec<crate::SearchResult>>
src/collection/search/hybrid/mod.rs:284: pub const OVERFETCH_FACTOR: usize = 3;
src/collection/search/hybrid/mod.rs:287: pub const DEFAULT_COMMUNITY_BOOST: f32 = 1.2;
src/collection/search/hybrid/mod.rs:346: pub async fn traverse_links( &self, start: DocId, max_depth: usize, ) -> Result<Vec<(DocId, usize)>>
src/collection/search/hybrid/mod.rs:385: pub fn filter_by_importance( results: Vec<crate::SearchResult>, min_threshold: f32, now_tx: TxId, ) -> Vec<crate::SearchResult>
src/collection/search/hybrid/query.rs:45: pub async fn hybrid_search_with_query( &self, query: &contextra_types::HybridQuery, ) -> Result<Vec<crate::SearchResult>>
src/collection/search/hybrid/query.rs:59: pub async fn hybrid_search_with_query_at( &self, query: &contextra_types::HybridQuery, seq: u64, ) -> Result<Vec<crate::SearchResult>>
src/collection/search/hybrid/query.rs:72: pub async fn hybrid_search_with_query_and_report_at( &self, query: &contextra_types::HybridQuery, seq: u64, _on_signal_failure: SignalFailurePolicy, metrics: Option<&dyn MetricsSink>, ) -> Result<(Vec<crate::SearchResult>, SearchReport)>
src/collection/tx.rs:19: pub fn next_tx(&self) -> Result<TxId>
src/collection/tx.rs:26: pub fn allocate_tx(&self) -> Result<TxId>
src/collection/tx.rs:38: pub fn begin_transaction(&self) -> Result<crate::transaction::DbTransaction<S, V>>
```

#### C. Orchestration, Worker, Export/Import, Decay, Query-Builder, Auto-Extraction
```text
src/orchestration/mod.rs:14: pub struct EngineServiceContainer<S, V, T> where S: ?Sized, V: ?Sized, T: ?Sized,
src/orchestration/mod.rs:32: pub fn new(storage: Arc<S>, vector_index: Arc<V>, text_index: Arc<T>) -> Self
src/orchestration/mod.rs:41: pub fn storage(&self) -> &Arc<S>
src/orchestration/mod.rs:46: pub fn vector_index(&self) -> &Arc<V>
src/orchestration/mod.rs:51: pub fn text_index(&self) -> &Arc<T>
src/orchestration/mod.rs:58: pub struct WorkflowContext
src/orchestration/mod.rs:64: pub fn new() -> Self
src/orchestration/mod.rs:71: pub fn set(&mut self, key: impl Into<String>, val: impl Into<String>)
src/orchestration/mod.rs:76: pub fn get(&self, key: &str) -> Option<&str>
src/orchestration/mod.rs:82: pub trait WorkflowStep: Send + Sync
src/orchestration/mod.rs:94: pub struct Draft;
src/orchestration/mod.rs:95: pub struct Prepared;
src/orchestration/mod.rs:96: pub struct Executing;
src/orchestration/mod.rs:97: pub struct Completed;
src/orchestration/mod.rs:98: pub struct Failed;
src/orchestration/mod.rs:101: pub struct WorkflowState<State>
src/orchestration/mod.rs:112: pub fn new(workflow_id: impl Into<String>) -> Self
src/orchestration/mod.rs:124: pub fn add_step(mut self, step: Box<dyn WorkflowStep>) -> Self
src/orchestration/mod.rs:130: pub fn prepare(self) -> Result<WorkflowState<Prepared>>
src/orchestration/mod.rs:149: pub fn start_execution(self) -> WorkflowState<Executing>
src/orchestration/mod.rs:163: pub async fn execute_all( mut self, ) -> std::result::Result<WorkflowState<Completed>, WorkflowState<Failed>>
src/orchestration/mod.rs:193: pub fn workflow_id(&self) -> &str
src/orchestration/mod.rs:198: pub fn completed_steps(&self) -> usize
src/orchestration/mod.rs:203: pub fn context(&self) -> &WorkflowContext
src/orchestration/mod.rs:210: pub fn workflow_id(&self) -> &str
src/orchestration/mod.rs:215: pub fn completed_steps(&self) -> usize
src/orchestration/mod.rs:220: pub fn error(&self) -> Option<&ContextraError>
src/background_workers/expiry_workers.rs:22: pub const MAX_EXPIRED_PER_TICK: usize = 100;
src/background_workers/expiry_workers.rs:25: pub fn start_expiry_cleanup_worker<S: StorageEngine>( collection: Arc<Collection<S>>, interval: Duration, cancel_token: tokio_util::sync::CancellationToken, ) -> tokio::task::JoinHandle<()>
src/background_workers/expiry_workers.rs:75: pub fn start_expiry_reaper<S: StorageEngine>( collection: Arc<Collection<S>>, interval: Duration, cancel_token: tokio_util::sync::CancellationToken, ) -> tokio::task::JoinHandle<()>
src/background_workers/expiry_workers.rs:86: pub fn start_decay_cleanup_worker<S: StorageEngine, V: VectorIndex>( collection: Arc<Collection<S, V>>, decay_config: DecayControllerConfig, interval: Duration, cancel_token: tokio_util::sync::CancellationToken, ) -> tokio::task::JoinHandle<()>
src/background_workers/expiry_workers.rs:114: pub fn start_thermostat_reaper<S: StorageEngine, V: VectorIndex>( collection: Arc<Collection<S, V>>, decay_config: DecayControllerConfig, interval: Duration, cancel_token: tokio_util::sync::CancellationToken, ) -> tokio::task::JoinHandle<()>
src/background_workers/orphan_workers.rs:21: pub const MAX_ORPHANS_PER_TICK: usize = 100;
src/background_workers/orphan_workers.rs:24: pub fn reap_orphans_step<T: Clone + Send + Sync + 'static>( buffer: &TxBuffer<T>, limit: usize, ) -> Vec<contextra_types::TxId>
src/background_workers/orphan_workers.rs:32: pub fn start_orphan_cleanup_worker_with_config< T: Clone + Send + Sync + 'static, I: OrphanCleanupIndex + 'static, >( buffer: Arc<TxBuffer<T>>, hnsw_index: Arc<I>, interval: Duration, backoff_config: OrphanCleanupBackoffConfig, cancel_token: tokio_util::sync::CancellationToken, ) -> (tokio::task::JoinHandle<()>, Arc<AtomicU32>)
src/background_workers/orphan_workers.rs:171: pub fn start_orphan_cleanup_worker<T: Clone + Send + Sync + 'static>( buffer: Arc<TxBuffer<T>>, hnsw_index: Arc<contextra_vector::hnsw::HnswIndex>, interval: Duration, cancel_token: tokio_util::sync::CancellationToken, ) -> tokio::task::JoinHandle<()>
src/background_workers/orphan_workers.rs:189: pub fn start_orphan_reaper<T: Clone + Send + Sync + 'static>( buffer: Arc<TxBuffer<T>>, hnsw_index: Arc<contextra_vector::hnsw::HnswIndex>, interval: Duration, cancel_token: tokio_util::sync::CancellationToken, ) -> tokio::task::JoinHandle<()>
src/export.rs:21: pub const SCHEMA_VERSION_V1: &str = "1.0";
src/export.rs:25: pub struct ExportDocumentV1
src/export.rs:37: pub struct ExportCollectionV1
src/export.rs:48: pub struct ExportMemoryV1
src/export.rs:78: pub struct ExportRelationV1
src/export.rs:89: pub async fn export_memories(&self) -> Result<ExportCollectionV1>
src/import.rs:22: pub struct ImportSummary
src/import.rs:35: pub async fn import_memories(&self, col_export: ExportCollectionV1) -> Result<ImportSummary>
src/import.rs:111: pub const MAX_IMPORT_COLLECTIONS: usize = 10_000;
src/import.rs:115: pub async fn import_memories(&self, doc: ExportDocumentV1) -> Result<ImportSummary>
src/decay_controller.rs:23: pub struct DecaySignalInputs
src/decay_controller.rs:47: pub struct DecayControllerConfig
src/decay_controller.rs:71: pub struct AdaptiveDecayController
src/decay_controller.rs:88: pub fn new(config: DecayControllerConfig) -> Self
src/decay_controller.rs:96: pub fn with_clock(config: DecayControllerConfig, clock: Arc<dyn Clock>) -> Self
src/decay_controller.rs:105: pub fn with_defaults() -> Self
src/decay_controller.rs:110: pub fn set_clock(&mut self, clock: Arc<dyn Clock>)
src/decay_controller.rs:117: pub fn system_temperature(&self, inputs: &DecaySignalInputs) -> f32
src/decay_controller.rs:125: pub fn effective_half_life(&self, temperature: f32) -> f32
src/decay_controller.rs:131: pub fn effective_half_life_ms(&self, temperature: f32) -> f32
src/decay_controller.rs:138: pub fn effective_score( &self, base_score: f32, elapsed_tx: u64, inputs: &DecaySignalInputs, ) -> f32
src/decay_controller.rs:151: pub fn effective_score_wall_clock( &self, base_score: f32, created_at_ms: u64, inputs: &DecaySignalInputs, ) -> f32
src/decay_controller.rs:172: pub fn should_evict( &self, base_score: f32, elapsed_tx: u64, inputs: &DecaySignalInputs, ) -> bool
src/decay_controller.rs:183: pub fn should_evict_wall_clock( &self, base_score: f32, created_at_ms: u64, inputs: &DecaySignalInputs, ) -> bool
src/fusion.rs:16: pub fn weights_to_signal_factors( weights: Option<&contextra_types::FusionWeights>, ) -> (f32, f32, f32)
src/fusion.rs:26: pub fn fuse_search_results_with_strategy( result_sets: Vec<(String, Vec<SearchResult>, f32)>, max_results: usize, priority: MetadataMergePriority, include_provenance: bool, resonance_config: Option<&ResonanceConfig>, strategy: contextra_types::FusionStrategy, ) -> Vec<SearchResult>
src/fusion.rs:45: pub fn fuse_search_results_with_signal_strategies( result_sets: Vec<(String, Vec<SearchResult>, f32)>, max_results: usize, priority: MetadataMergePriority, include_provenance: bool, resonance_config: Option<&ResonanceConfig>, strategies: contextra_types::SignalFusionStrategies, ) -> Vec<SearchResult>
src/fusion.rs:64: pub fn fuse_signals( result_sets: Vec<(String, Vec<SearchResult>, f32)>, max_results: usize, ) -> Vec<SearchResult>
src/collection/query_builder/builder.rs:23: pub const DEFAULT_RERANK_POOL_MULTIPLIER: usize = 10;
src/collection/query_builder/builder.rs:28: pub const DEFAULT_RERANK_POOL_MAX: usize = 200;
src/collection/query_builder/builder.rs:31: pub struct HybridQueryBuilder<'a, S: StorageEngine, V: VectorIndex>
src/collection/query_builder/builder.rs:60: pub fn new(collection: &'a Collection<S, V>) -> Self
src/collection/query_builder/builder.rs:90: pub fn text(mut self, text: impl Into<String>) -> Self
src/collection/query_builder/builder.rs:96: pub fn embedding(mut self, embedding: impl AsRef<[f32]>) -> Self
src/collection/query_builder/builder.rs:102: pub fn vector(self, vector: impl AsRef<[f32]>) -> Self
src/collection/query_builder/builder.rs:107: pub fn k(mut self, k: usize) -> Self
src/collection/query_builder/builder.rs:113: pub fn weights<W>(mut self, weights: W) -> Self where W: TryInto<FusionWeights, Error = contextra_types::ContextraError>,
src/collection/query_builder/builder.rs:124: pub fn fusion_weights(mut self, weights: FusionWeights) -> Self
src/collection/query_builder/builder.rs:130: pub fn fusion_strategy(mut self, strategy: impl Into<SignalFusionStrategies>) -> Self
src/collection/query_builder/builder.rs:136: pub fn filter(mut self, filter: FilterExpr) -> Self
src/collection/query_builder/builder.rs:143: pub fn metadata_filter(mut self, filter: MetadataFilter) -> Self
src/collection/query_builder/builder.rs:151: pub fn strategy(mut self, strategy: impl Into<SearchStrategy>) -> Self
src/collection/query_builder/builder.rs:157: pub fn anchor_entities(mut self, anchors: impl IntoIterator<Item = EntityId>) -> Self
src/collection/query_builder/builder.rs:163: pub fn anchors(self, anchors: impl IntoIterator<Item = EntityId>) -> Self
src/collection/query_builder/builder.rs:168: pub fn same_community_as(mut self, entity_id: EntityId) -> Self
src/collection/query_builder/builder.rs:174: pub fn memory_type_filter(mut self, types: impl IntoIterator<Item = MemoryType>) -> Self
src/collection/query_builder/builder.rs:180: pub fn include_provenance(mut self, include: bool) -> Self
src/collection/query_builder/builder.rs:186: pub fn include_superseded(mut self, include: bool) -> Self
src/collection/query_builder/builder.rs:192: pub fn memory_types(self, types: impl IntoIterator<Item = MemoryType>) -> Self
src/collection/query_builder/builder.rs:197: pub fn filter_fn(mut self, f: impl Fn(DocId) -> bool + Send + Sync + 'static) -> Self
src/collection/query_builder/builder.rs:203: pub fn reranker(mut self, reranker: &'a (dyn Reranker + 'a)) -> Self
src/collection/query_builder/builder.rs:212: pub fn rerank_pool_multiplier(mut self, multiplier: usize) -> Self
src/collection/query_builder/builder.rs:220: pub fn rerank_pool_max(mut self, max: usize) -> Self
src/collection/query_builder/builder.rs:226: pub fn seq(mut self, seq_no: u64) -> Self
src/collection/query_builder/builder.rs:232: pub fn as_of(mut self, timestamp: u64) -> Self
src/collection/query_builder/builder.rs:238: pub fn query_timestamp(mut self, timestamp: u64) -> Self
src/collection/query_builder/builder.rs:244: pub fn current_tx(mut self, tx: contextra_types::TxId) -> Self
src/collection/query_builder/builder.rs:253: pub fn on_signal_failure(mut self, policy: SignalFailurePolicy) -> Self
src/collection/query_builder/builder.rs:259: pub fn with_metrics_sink(mut self, sink: Arc<dyn MetricsSink>) -> Self
src/collection/query_builder/builder.rs:265: pub fn query_config(mut self, query: &contextra_types::HybridQuery) -> Self
src/collection/query_builder/builder.rs:295: pub fn query(&self) -> HybridQueryBuilder<'_, S, V>
src/collection/query_builder/strategy.rs:12: pub enum SearchStrategy
src/collection/query_builder/strategy.rs:35: pub fn to_graph_strategy(&self) -> GraphTraversalStrategy
src/collection/query_builder/strategy.rs:57: pub fn to_fusion_strategy(&self) -> FusionStrategy
src/collection/query_builder/strategy.rs:66: pub fn to_signal_fusion_strategies(&self) -> SignalFusionStrategies
src/collection/query_builder/weights.rs:12: pub struct SignalWeights
src/collection/query_builder/weights.rs:23: pub fn new(vector: f32, text: f32, graph: f32) -> Result<Self>
src/collection/query_builder/scope.rs:20: pub struct ScopeConstraint
src/collection/query_builder/scope.rs:30: pub fn new(allowed_doc_ids: BTreeSet<DocId>, gamma: u32) -> Self
src/collection/query_builder/scope.rs:38: pub fn from_allowed_ids(allowed_doc_ids: BTreeSet<DocId>) -> Self
src/collection/query_builder/scope.rs:61: pub fn scope(mut self, constraint: ScopeConstraint) -> Self
src/collection/crud/auto_extraction.rs:27: pub enum ExtractorMode
src/collection/crud/auto_extraction.rs:43: pub struct EntityExtractionConfig
src/collection/crud/auto_extraction.rs:86: pub fn recommended_mode_for_regulated(is_regulated: bool) -> AutoExtractionMode
src/collection/crud/auto_extraction.rs:96: pub struct AutoExtractionConfig
src/collection/crud/auto_extraction.rs:108: pub fn new(mode: AutoExtractionMode) -> Self
src/collection/crud/auto_extraction.rs:117: pub fn with_mode(mut self, mode: AutoExtractionMode) -> Self
src/collection/crud/auto_extraction.rs:130: pub fn is_enabled(&self) -> bool
src/collection/crud/auto_extraction.rs:170: pub fn with_auto_extraction( self, generator: Arc<dyn LlmTextGenerator>, config: AutoExtractionConfig, ) -> Self
src/collection/crud/auto_extraction.rs:180: pub fn set_auto_extraction( &self, generator: Arc<dyn LlmTextGenerator>, config: AutoExtractionConfig, )
src/collection/crud/auto_extraction.rs:189: pub fn set_auto_extraction_with_mode( &self, generator: Arc<dyn LlmTextGenerator>, config: AutoExtractionConfig, extractor_mode: ExtractorMode, )
src/collection/crud/auto_extraction.rs:202: pub fn set_auto_extraction_config(&self, config: AutoExtractionConfig)
src/collection/crud/auto_extraction.rs:208: pub fn auto_extraction_config( &self, ) -> Option<(Arc<dyn LlmTextGenerator>, AutoExtractionConfig)>
src/collection/crud/auto_extraction.rs:219: pub fn auto_extraction_config_with_extractor( &self, ) -> Option<( Arc<dyn LlmTextGenerator>, AutoExtractionConfig, ExtractorMode, )>
```

### 2.3 Verträge

**Fehlertyp:** `contextra_types::ContextraError` / `Result<T>`; in diesem Crate genutzt: `Transaction(String)`, `Storage(String)`, `invalid_input(..)`, plus durchgereichte Store-/Port-Fehler und das Erasure-Gate-Ergebnis `Erased` bei gesperrten Collection-Namen [H: Variantenname aus Alt-Spezifikation, hier nicht geprüft]. Fehler sind **Strings** (`Transaction(String)`): kein typisiertes Matching auf Store-Fehler möglich (SOLL `DEC-01`: typisierte Weitergabe von `DurabilityOutcomeUnknown`).

| API | Vor-/Nachbedingung | Fehlersemantik | Concurrency | Durability/Determinismus |
|---|---|---|---|---|
| `Contextra::open/open_with_config/open_authorized` | Pfad beschreibbar; `config.dimension` ∈ 1..=65536 und gleich gespeicherter `__meta:dimension`; bei `encryption_passphrase` Schlüssel korrekt | `invalid_input` bei Dimension; `Storage` bei Recovery-Fehler/Timeout (30 s) | einmal pro Verzeichnis; Zweitinstanz ungeprüft [H] | Store-Recovery + Intent-Reconcile (IST: 3 Pfade, `DEC-02`); nach `Ok` sind alle abgeschlossenen Commits sichtbar |
| `Contextra::collection(name)` | Name ≤64, `[A-Za-z0-9_-]`; bei `TenantPolicy::Required` verboten (`InvalidInput`, [V-Q] `contextra_impl/collections.rs:145`) | `invalid_input` | gecacht (`RwLock<AHashMap>`), erstes Open ggf. doppelt aufgebaut, Check-and-Insert unter Write-Lock | `load_index`, `load_text_stats`, `migrate_doc_keys_v1` beim ersten Handle |
| `collection_for_tenant(name, tenant)` | wie oben; liefert `TenantScopedStorage`-Handle | wie oben | wie oben | Tenant-Intent-Recovery: **IST nicht verifiziert** (`DEC-10`) |
| `Collection::{insert,upsert,update,delete,insert_many,upsert_many,…}` | Embedding-Länge = `dimension`, `validate_embedding` | `invalid_input` bei Länge/NaN; `Transaction(String)` bei Commit-Fehler | pro `id` serialisiert über `kv_locks`; verschiedene ids parallel; `insert_many`-Lockumfang `OQ-05` | Nach `Ok`: KV nach `DurabilityMode` durabel; Indizes für **diesen Aufrufer** konsistent (`DEC-08`). **IST-Abweichung:** bei Fehler nach Daten-Commit kann Kompensation Daten/Indexeinträge löschen (E-5/E-6); nach `commit-v2` nie |
| `Collection::search*/hybrid_search*/search_text` | Snapshot-Lesen; `k>0` | Teilausfall einzelner Signale: siehe Test `hybrid_signal_failure_semantics.rs` | reine Leser, parallel | deterministisch bei gleichem Snapshot (Test `invariant_determinism.rs`); Fusion über Ports |
| `Collection::begin_transaction()` → `DbTransaction::commit(self)` | genau ein `commit` oder `rollback`; Staging-Methoden nur vor `commit` | siehe SPEC §3.4 | `DbTransaction` ist `!Clone`, wird verbraucht; Staging intern per Mutex | **IST:** 4 Store-Commits je Tx; **SOLL:** 1 (`DEC-01`) |
| `Collection::repair()` | hält `consolidation_guard` | Fehler propagiert | exklusiv gegenüber Konsolidierung | baut fehlende Index-Einträge aus KV |
| `Collection::drop_collection()` | – | **No-Op `Ok(())`** außer `default` ⇒ `invalid_input` | – | **entfernt keine Daten** (`DEC-09` ⇒ deprecated) |
| `Contextra::drop_collection(name, tenant)` | Collection existiert | Erase-Fehler propagiert | Cache-Eintrag nach Gate entfernt (Fenster, `DEC-09`) | Gate `Gated` synchron, G3-Löschung im Hintergrund; Name bis `Sealed` gesperrt |
| `Contextra::erase/erase_status/erase_dry_run` | `EraseTarget`, `EraseOptions{reason,await_level,policy}` | `Err` nach `shutting_down` | Worker-Saga, `Notify`-gesteuert | Journal durabel; Aussagen zur physischen Unauffindbarkeit nur soweit Gates sie tragen (Repo-Regel 8) |
| `shutdown/wait_shutdown/close` | `shutdown` nur Cancel-Signal; `wait_shutdown` stoppt Erasure-Worker, dann `task_tracker.wait()` | – | idempotent [H] | offene Finalisierungen (SOLL `DEC-04`) werden abgewartet |
| `set_metrics_sink/set_router/set_calibrator/set_embedder` | `Weak`-Referenzen für Router/Calibrator | – | `parking_lot::RwLock`, Wirkung auf **bereits geklonte** `Collection`s nicht garantiert (SPEC §3.1) | – |
| `flush()` | – | Store-Fehler | – | Store-Flush |

**Thread-Safety:** `Contextra`, `Collection` sind für `Arc`-Sharing gebaut (`Arc<Collection<…>>` wird von Workern gehalten) — `Send + Sync`: **kein statischer Assert im Crate gefunden [H]** ⇒ `WP-12`. Keine Reentrancy über `kv_locks`: ein Task darf denselben Shard nicht zweimal sperren (tokio `Mutex` ist nicht reentrant); Mehr-Key-Operationen nur über `lock_many_sorted`. Lock-Reihenfolge `SPEC.md` §5.1.

**Cancellation:** IST: Abbruch eines `commit()`-Futures nach dem Daten-Commit lässt KV/Indizes bis zum nächsten Open divergieren (E-10). SOLL (`DEC-04`): Finalisierung läuft detached weiter. Alle Hintergrund-Worker nehmen `CancellationToken`.

**Determinismus:** `kv_locks` nutzt feste Hasher-Seeds (`INV-HASHER-SEEDS`); Zeit nur über `Clock`-Port (`SystemClock` Default); Zufall über `Rng`-Port (`SeededRng`) in `erasure`.

### 2.4 Tatsächliche Workspace-Konsumenten
| Konsument | Beleg | Genutzt |
|---|---|---|
| `crates/contextra-db` | `Cargo.toml:16` (`contextra-engine = { workspace = true }`), `src/lib.rs:44-92` | `prelude`: `Collection`, `CollectionConfig`, `Contextra`, `ContextraConfig`, `ContextraStats`, `DbStats`, `Document`, `EmbeddingBackend`, `HybridQueryBuilder`, `Language`, `ProvenanceRecord`, `SearchResult`, `SearchStrategy`, `SignalContribution`, `SignalWeights`; `advanced`: Module `background_workers, chunker, export, filter, import, temporal_filter, transaction`, `DurabilityMode`, `CommunityDetectionConfig`, `Export*V1`, `ImportSummary`, `MAX_SCAN_RESULTS`, `SCHEMA_VERSION_V1`, `engine` (gesamtes Crate); Root: `erasure::{EraseHandle, EraseOptions, ErasePlanSummary, ErasureConfig}`, `decay_controller::*`, `fusion` |
| `crates/contextra-types` | `src/types/saos.rs:486` | nur Doc-Verweis auf `HybridQueryBuilder`, **kein** Code-Import |
| Transitiv (`contextra`, `contextra-mcp`, `benchmarks/*`) | über `contextra-db` | Nutzung einzelner Symbole **nicht kartiert** [H] — vor T2-Änderungen `cargo check --workspace --locked` |
| Crate-eigene Integrationstests | `tests/*.rs` (40 Dateien) | gesamte `pub`-Fläche inkl. `transaction`, `Collection::new` |

## 3. Importe (Abhängigkeiten)
Cargo-Abhängigkeiten (workspace): `contextra-{types,ports,mvcc,store,vector,text,checkpoint,rank,graph}`; Dev: `contextra-testkit`, `contextra-vector[experimental-diskann]`, `proptest`, `loom`, `wat`, `tempfile`. Drittanbieter: `tokio`, `tokio-util` (`rt`), `parking_lot`, `serde`, `serde_json`, `ahash`, `bytes`, `tracing`. **Ungenutzt (kein Treffer in `src/`):** `blake3`, `bincode`, `hmac`, `sha2`, `zeroize`, `thiserror` (`DEC-13`).

| Import | Wozu | Annahme dieses Crates |
|---|---|---|
| `contextra_ports::StorageEngine` | KV-Zugriff (`put/get/delete/commit/scan_prefix/last_tx_id/supports_ssi_tracking`, `get_tracked`) | `commit(tx)` ist atomar und durabel pro Tx; `put` ohne `commit` ist unsichtbar; `scan_prefix` liefert Snapshot-konsistent; Fehler `DurabilityOutcomeUnknown` unterscheidbar (**SOLL**, heute Textfehler) |
| `VectorIndex`, `TextIndex`, `GraphIndex` | Index-Ports (`insert/delete/commit(tx)`, `upsert_document`, `add_entity/add_edge/remove_*`, `all_doc_ids`) | **Idempotenz bei Wiederholung mit gleicher `tx`** (`DEC-15`, ungeprüft); `commit(tx)` publiziert nur Änderungen dieser `tx` |
| `TextEmbeddingEngine`, `Reranker`, `LlmTextGenerator` | optionale Embedder/Reranker/LLM | `Send+Sync`, Fehler führen zu Teilfehler-Semantik bzw. Fallback (Tests) |
| `Clock`/`SystemClock`, `Rng`/`SeededRng`, `MetricsSink`/`NoopMetricsSink`, `LicenseGate`, `DriftStatusProvider` | Injektion | `monotonic_nanos` monoton; `MetricsSink` blockiert nicht |
| `ErasureKernel`, `ErasureLayer`, `ErasureObserver` | Erase-Saga | Kernel-Journal durabel; Observer nie blockierend, Fehler nur gezählt |
| `contextra_store::{LsmStorage, LsmConfig, DurabilityMode, SystemPressure, PressureLevel, io_budget::StoreIoBudget, tenant_codec::TenantScopedStorage}` | konkretes Backend (`DefaultBackends`) | `TenantScopedStorage` präfixiert **alle** Keys mit `t:<id>:`; `LsmConfig::default()` für nicht gesetzte Felder |
| `contextra_vector::{HnswIndex,HnswConfig}`, `contextra_text::{InvertedIndex,Language}`, `contextra_graph::{CsrGraph, hyperedge::HyperEdge, percolation}`, `contextra_checkpoint::InstanceOrphanRegistry`, `contextra_rank::IsotonicCalibrator`, `contextra_mvcc::{tx_buffer::TxBuffer, SnapshotRegistry, ReapPolicy}` | Indizes, Orphan-Registry, Kalibrierung, MVCC-Reaper | Konstruktoren `try_new`/`new` fehlerfrei bei validen Configs |
| `contextra_types::*` (32 verschiedene Symbole, u. a. `TxId`, `DocId`, `TenantId`, `EntityId`, `ContextraError`, `Result`, `DistanceMetric`, `FusionWeights`, `HybridQuery`, `MemoryType`, `EraseTarget`, `AwaitLevel`) | Domänentypen | `TxId::MAX_COLLECTION_SEQUENCE` begrenzt Sequenz; `TxId::new(u64)` |

## 4. Stabilitäts- und Breaking-Change-Regeln
| Änderung | Bricht Upstream? | Regel |
|---|---|---|
| Interna (`pub(crate)`, `pub(super)`, private Felder), Locks, Modulgrenzen, Commit-/Recovery-Ablauf | nein | frei, solange `SPEC.md` §5 und Invarianten halten |
| Signatur/Verhalten T1-Symbole (§2.1) | **ja** (`contextra-db` prelude → `contextra`, `contextra-mcp`) | Deprecation ≥1 Minor; `cargo check --workspace --locked` |
| T2 (`pub mod`-Pfade, `Backends`, Worker, `Decay*`, `transaction::*`) | `contextra-db::advanced` re-exportiert sie | Änderung erlaubt, aber PR nennt Auswirkung auf `advanced`; `CommitIntent`-Varianten/Felder additiv (`serde(default)`) |
| Entfernung `transaction::{Compensate*Action, CommitLedger, CompensatingAction, RollbackStagedAction}` (`WP-05`) | T2-Bruch | Re-Export `transaction` in `contextra-db` unverändert; Symbole werden nicht einzeln re-exportiert [V-Q] |
| Persistenzformate (`CommitIntent` JSON, Intent-Key `…\x03<tx>`, `__meta:dimension`, `__col_idx:\0<name>`, Export-Schema `1.0`) | Datenbruch | Migration + Fixture + Test (Repo-Regel 3); Export-Schema nur additiv |
| Feature-Flags entfernen (`edge-reinforcement-learning`) | nur falls ein Konsument es setzt (im Workspace: nein [V-Q]) | im PR vermerken |
| `ContextraConfig`-Felder | alle `pub` ⇒ Struct-Literal-Bruch bei neuen Feldern | neue Felder nur mit `Default` und Builder-Methode; `#[non_exhaustive]` ist **nicht** gesetzt (Bruch für Struct-Literale) |

## 5. Deprecations (SOLL)
`register_consolidation_launcher` (bereits), `Collection::next_tx` (bereits, → `allocate_tx`), `Collection::drop_collection` (neu, `DEC-09`), Feature `edge-reinforcement-learning` (Entfernung, `DEC-13`).
