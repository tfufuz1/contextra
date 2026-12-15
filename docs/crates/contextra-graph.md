# Crate `contextra-graph`

- Ring: Ring 0 · Reife: deferred · Pfad: `crates/contextra-graph`
- Items: 315 (struct 31, enum 5, union 0, trait 0, type 6, impl 48, fn 225)

## `crates/contextra-graph/src/codec.rs`

### L27 · enum · `CodecError` · pub
```rust
pub enum CodecError {
    #[error("Graph-Format inkompatibel: {0}")]
    Incompatible(Box<str>),
    #[error("Graph-Datensatz defekt: {0}")]
    Corrupt(Box<str>),
}
```

### L36 · impl · `From<CodecError> for ContextraError`
```rust
impl From<CodecError> for ContextraError {
    fn from(e: CodecError) -> Self
}
```

- L52 · pub · `pub fn encode_entity(entity: &Entity) -> Result<Vec<u8>, CodecError>`
- L63 · pub · `pub fn decode_entity(bytes: &[u8]) -> Result<Entity, CodecError>`
- L73 · pub · `pub fn encode_edge_payload(p: &PersistedEdgePayload) -> Vec<u8>`
- L91 · pub · `pub fn decode_edge_payload(bytes: &[u8]) -> Result<PersistedEdgePayload, CodecError>`
- L114 · privat · `fn doc_raw(doc: DocId) -> u128`
- L118 · privat · `fn doc_id(raw: u128) -> Result<DocId, CodecError>`
- L124 · privat · `fn put_str(out: &mut Vec<u8>, s: &str) -> Result<(), CodecError>`
- L132 · privat · `fn put_opt_i64(out: &mut Vec<u8>, v: Option<i64>)`
### L143 · struct · `Reader` · privat
```rust
struct Reader<'a> {
    rest: &'a [u8],
}
```

### L147 · impl · `<'a> Reader<'a>`
```rust
impl<'a> Reader<'a> {
    fn open(bytes: &'a [u8], magic: [u8; 4]) -> Result<Self, CodecError>
    fn take(&mut self, n: usize) -> Result<&'a [u8], CodecError>
    fn array<const N: usize>(&mut self) -> Result<[u8; N], CodecError>
    fn tag(&mut self) -> Result<bool, CodecError>
    fn opt_i64(&mut self) -> Result<Option<i64>, CodecError>
    fn string(&mut self) -> Result<String, CodecError>
    fn finish(self) -> Result<(), CodecError>
}
```


## `crates/contextra-graph/src/csr/graph_index/mod.rs`

- L15 · pub(crate) · `pub(crate) fn validate_traversal_params(max_hops: usize) -> Result<()>`
### L31 · impl · `Default for CsrGraph`
```rust
impl Default for CsrGraph {
    fn default() -> Self
}
```

### L37 · impl · `GraphIndex for CsrGraph`
```rust
impl GraphIndex for CsrGraph {
    fn traverse_at( &self, start_node: EntityId, max_hops: usize, scope: &dyn SourceScope, ) -> Result<Vec<(EntityId, f32)>>
    fn personalized_page_rank_at( &self, seed_nodes: &[EntityId], config: &PprConfig, scope: &dyn SourceScope, ) -> Result<Vec<(EntityId, f32)>>
    fn stats(&self) -> Result<GraphIndexStats>
}
```


## `crates/contextra-graph/src/csr/graph_index/mutations.rs`

### L20 · enum · `GraphOp` · pub(crate)
```rust
pub(crate) enum GraphOp {
    UpsertEntity(Entity),
    AddEdge(Edge),
    RemoveEdge(EntityId, EntityId),
    RemoveEntity(EntityId),
}
```

### L29 · struct · `GraphBatch` · pub
```rust
pub struct GraphBatch {
    pub(crate) ops: Vec<GraphOp>,
}
```

### L33 · impl · `GraphBatch`
```rust
impl GraphBatch {
    pub fn new() -> Self
    pub fn upsert_entity(&mut self, entity: Entity) -> &mut Self
    pub fn add_edge(&mut self, edge: Edge) -> &mut Self
    pub fn remove_edge(&mut self, from: EntityId, to: EntityId) -> &mut Self
    pub fn remove_entity(&mut self, entity: EntityId) -> &mut Self
    pub(crate) fn validate(&self) -> Result<()>
}
```

- L96 · privat · `fn reject_reserved_id(id: EntityId) -> Result<()>`
### L107 · struct · `Removals` · privat
```rust
struct Removals {
    edges: HashSet<(InternalIndex, InternalIndex)>,
    nodes: HashSet<InternalIndex>,
    replaced: bool,
}
```

### L115 · impl · `Removals`
```rust
impl Removals {
    fn is_empty(&self) -> bool
    fn touches(&self, from: InternalIndex, to: InternalIndex) -> bool
    fn flush(&mut self, inner: &mut GraphInner)
}
```

- L140 · privat · `fn keep_newest_per_identity(edges: &mut Vec<EdgePayload>)`
- L151 · privat · `fn upsert_entity(inner: &mut GraphInner, entity: Entity)`
- L162 · privat · `fn add_edge(inner: &mut GraphInner, removals: &mut Removals, edge: Edge)`
- L190 · privat · `fn remove_entity(inner: &mut GraphInner, removals: &mut Removals, entity: EntityId)`
### L196 · impl · `CsrGraph`
```rust
impl CsrGraph {
    pub fn apply(&self, batch: GraphBatch) -> Result<()>
    pub fn add_entity(&self, entity: Entity) -> Result<()>
    pub fn add_edge(&self, edge: Edge) -> Result<()>
    pub fn remove_edge(&self, from: EntityId, to: EntityId) -> Result<()>
    pub fn remove_entity(&self, entity: EntityId) -> Result<()>
}
```


## `crates/contextra-graph/src/csr/graph_index/traversal.rs`

### L21 · impl · `CsrGraph`
```rust
impl CsrGraph {
    pub fn traverse_scoped( &self, start: EntityId, max_hops: usize, scope: &dyn SourceScope, as_of_business: Option<i64>, ) -> Result<Vec<(EntityId, f32)>>
    pub fn traverse(&self, start: EntityId, max_hops: usize) -> Result<Vec<(EntityId, f32)>>
}
```

- L64 · privat · `fn collect_and_sort_traversal_results( inner: &GraphInner, start_idx: InternalIndex, mut visited: HashMap<InternalIndex, f32>, ) -> Vec<(EntityId, f32)>`
### L79 · struct · `EdgeFilter` · privat
```rust
struct EdgeFilter<'a> {
    scope: &'a dyn SourceScope,
    as_of_business: Option<i64>,
}
```

- L84 · privat · `fn process_node_edges( inner: &GraphInner, filter: &EdgeFilter<'_>, node_idx: InternalIndex, current_score: f32, hop: u8, visited: &mut HashMap<InternalIndex, f32>, queue: &mut VecDeque<(InternalIndex, u8, f32)>, )`
- L116 · privat · `fn execute_bfs( inner: &GraphInner, start_idx: InternalIndex, effective_max: u8, filter: &EdgeFilter<'_>, ) -> HashMap<InternalIndex, f32>`

## `crates/contextra-graph/src/csr/graph_persist.rs`

### L21 · type · `EdgeIdentity` · pub(crate)
```rust
pub(crate) type EdgeIdentity = (EntityId, EntityId, Option<DocId>);
```

- L24 · pub(crate) · `pub(crate) fn edge_key((from, to, source): EdgeIdentity) -> Vec<u8>`
- L33 · privat · `fn parse_edge_key(raw_key: &[u8]) -> std::result::Result<EdgeIdentity, Box<str>>`
### L63 · enum · `GraphKvOp` · pub
```rust
pub enum GraphKvOp {
    Put {
        key: Vec<u8>,
        value: Vec<u8>,
    },
    Delete {
        key: Vec<u8>,
    },
}
```

- L78 · pub(crate) · `pub(crate) fn entity_key(id: EntityId) -> Vec<u8>`
- L83 · pub(crate) · `pub(crate) fn delete_edge_op(identity: EdgeIdentity) -> GraphKvOp`
### L89 · impl · `GraphBatch`
```rust
impl GraphBatch {
    pub fn encode(&self, view: &CsrGraph) -> Result<Vec<GraphKvOp>>
}
```

### L142 · impl · `CsrGraph`
```rust
impl CsrGraph {
    fn edge_identities( &self, hit: impl Fn(EntityId, EntityId) -> bool, earlier: &[GraphOp], ) -> BTreeSet<EdgeIdentity>
    pub async fn load_from_storage<S: StorageEngine + ?Sized>(storage: &S) -> Result<Self>
}
```

### L235 · struct · `DefektZaehler` · privat
```rust
struct DefektZaehler {
    anzahl: u64,
    erster: Option<Box<str>>,
}
```

### L240 · impl · `DefektZaehler`
```rust
impl DefektZaehler {
    fn pruefe<T>(&mut self, r: std::result::Result<T, CodecError>) -> Result<Option<T>>
    fn zaehle(&mut self, grund: Box<str>)
    fn ergebnis(self) -> Result<()>
}
```


## `crates/contextra-graph/src/csr/graph_read/mod.rs`

### L12 · impl · `CsrGraph`
```rust
impl CsrGraph {
    pub fn compact(&self)
    pub fn compact_within_budget(&self)
    pub fn neighbors_with_weights(&self, node: EntityId) -> Vec<(EntityId, f32)>
    pub fn neighbors(&self, start: EntityId) -> Vec<EntityId>
    pub fn entity_count(&self) -> usize
    pub fn entity_exists(&self, id: EntityId) -> bool
    pub fn is_entity_deleted(&self, entity: EntityId) -> bool
    pub fn edge_count(&self) -> usize
}
```


## `crates/contextra-graph/src/csr/graph_read/pagerank.rs`

### L11 · impl · `CsrGraph`
```rust
impl CsrGraph {
    pub fn pagerank( &self, damping_factor: f32, max_iterations: usize, tolerance: f32, ) -> HashMap<EntityId, f32>
    pub(crate) fn deleted_view(&self) -> crate::DeletedView
    pub fn personalized_page_rank_with_context( &self, seed_nodes: &[EntityId], config: &contextra_types::PprConfig, ctx: &mut crate::PprContext, ) -> Vec<(EntityId, f32)>
    pub fn personalized_page_rank( &self, seed_nodes: &[EntityId], config: &contextra_types::PprConfig, ) -> Vec<(EntityId, f32)>
}
```


## `crates/contextra-graph/src/csr/graph_write/edge_mutation.rs`

- L11 · privat · `fn edge( from: EntityId, to: EntityId, weight: f32, business_valid_from: Option<i64>, business_valid_to: Option<i64>, source_doc_id: Option<DocId>, ) -> Edge`
### L26 · impl · `CsrGraph`
```rust
impl CsrGraph {
    pub fn insert_edge_direct(&self, from: EntityId, to: EntityId, weight: f32) -> Result<()>
    pub fn insert_edge_direct_with_validity( &self, from: EntityId, to: EntityId, weight: f32, business_valid_from: Option<i64>, business_valid_to: Option<i64>, source_doc_id: Option<DocId>, ) -> Result<()>
    pub fn load_edge_direct( &self, from: EntityId, to: EntityId, weight: f32, business_valid_from: Option<i64>, business_valid_to: Option<i64>, source_doc_id: Option<DocId>, ) -> Result<()>
}
```


## `crates/contextra-graph/src/csr/graph_write/entity.rs`

### L10 · impl · `CsrGraph`
```rust
impl CsrGraph {
    pub fn insert_entity_direct(&self, entity: Entity) -> Result<()>
    pub fn load_entity_direct(&self, entity: Entity) -> Result<()>
}
```


## `crates/contextra-graph/src/csr/graph_write/mod.rs`

### L20 · struct · `CsrGraph` · pub
```rust
pub struct CsrGraph {
    pub(crate) config: CsrGraphConfig,
    pub(crate) writer: Mutex<Arc<GraphInner>>,
    published: RwLock<Arc<GraphInner>>,
}
```

### L28 · impl · `CsrGraph`
```rust
impl CsrGraph {
    pub fn new() -> Self
    pub fn with_config(config: CsrGraphConfig) -> Self
    pub fn inner_read(&self) -> Arc<GraphInner>
    pub(crate) fn inner_write(&self) -> InnerWriteGuard<'_>
    pub fn estimate_memory(&self, presized: bool) -> MemoryEstimate
    pub fn estimate_memory_bytes(&self) -> usize
    pub fn estimate_compaction_peak_bytes(&self) -> usize
    pub fn get_source_doc_id(&self, index: usize) -> Option<DocId>
    pub fn source_doc_id_at(&self, from: EntityId, to: EntityId) -> Option<DocId>
    pub fn edges_for_doc(&self, doc_id: DocId) -> Vec<(EntityId, EntityId)>
}
```


## `crates/contextra-graph/src/csr/inner/compaction.rs`

### L12 · impl · `GraphInner`
```rust
impl GraphInner {
    pub(crate) fn get_or_create_index(&mut self, id: EntityId) -> InternalIndex
    pub(crate) fn add_to_out_weight_sum(&mut self, node_idx: usize, weight: f32)
    pub(crate) fn node_edges(&self, i: usize) -> Vec<EdgePayload>
    pub(crate) fn retain_edges(&mut self, keep: impl Fn(usize, &EdgePayload) -> bool) -> usize
    pub(crate) fn rebuild_edges( &mut self, mut filter: impl FnMut(usize, &mut Vec<EdgePayload>), ) -> usize
    pub(crate) fn compact(&mut self)
    pub(crate) fn recompute_out_weight_sums(&mut self)
    fn rebuild_doc_to_edges(&mut self)
}
```


## `crates/contextra-graph/src/csr/inner/cow.rs`

### L36 · struct · `CowVec` · pub
```rust
pub struct CowVec<T: Clone> {
    root: Vec<Arc<Vec<Arc<Vec<T>>>>>,
    len: usize,
}
```

### L41 · impl · `<T: Clone> Default for CowVec<T>`
```rust
impl<T: Clone> Default for CowVec<T> {
    fn default() -> Self
}
```

### L47 · impl · `<T: Clone> CowVec<T>`
```rust
impl<T: Clone> CowVec<T> {
    pub(crate) fn new() -> Self
    pub(crate) fn len(&self) -> usize
    pub(crate) fn is_empty(&self) -> bool
    pub(crate) fn get(&self, idx: usize) -> Option<&T>
    pub(crate) fn get_mut(&mut self, idx: usize) -> Option<&mut T>
    pub(crate) fn push(&mut self, val: T)
    pub(crate) fn resize(&mut self, new_len: usize, val: T)
    pub(crate) fn truncate(&mut self, new_len: usize)
    pub(crate) fn clear(&mut self)
    pub(crate) fn iter(&self) -> impl Iterator<Item = &T>
    pub(crate) fn capacity(&self) -> usize
}
```

### L173 · impl · `<T: Clone + PartialEq> PartialEq for CowVec<T>`
```rust
impl<T: Clone + PartialEq> PartialEq for CowVec<T> {
    fn eq(&self, other: &Self) -> bool
}
```

### L201 · type · `ShardTree` · privat
```rust
type ShardTree<M> = [Option<Arc<[Option<Arc<M>>; SHARD_SUB]>>; SHARD_TOP];
```

- L204 · privat · `fn shard_coords(raw_key: u64) -> (usize, usize)`
### L214 · struct · `CowIdMap` · pub
```rust
pub struct CowIdMap {
    root: ShardTree<ahash::AHashMap<EntityId, InternalIndex>>,
    len: usize,
}
```

### L219 · impl · `Default for CowIdMap`
```rust
impl Default for CowIdMap {
    fn default() -> Self
}
```

### L225 · impl · `CowIdMap`
```rust
impl CowIdMap {
    pub(crate) fn new() -> Self
    pub(crate) fn len(&self) -> usize
    pub(crate) fn get(&self, key: &EntityId) -> Option<&InternalIndex>
    pub(crate) fn insert(&mut self, key: EntityId, value: InternalIndex) -> Option<InternalIndex>
    pub(crate) fn remove(&mut self, key: &EntityId) -> Option<InternalIndex>
    pub(crate) fn capacity(&self) -> usize
}
```

### L296 · struct · `CowPendingEdges` · pub
```rust
pub struct CowPendingEdges {
    lists: CowVec<Option<Arc<Vec<EdgePayload>>>>,
    node_count: usize,
}
```

### L301 · impl · `CowPendingEdges`
```rust
impl CowPendingEdges {
    pub(crate) fn new() -> Self
    pub(crate) fn len(&self) -> usize
    pub(crate) fn is_empty(&self) -> bool
    pub(crate) fn get(&self, key: &InternalIndex) -> Option<&Vec<EdgePayload>>
    pub(crate) fn push_edge(&mut self, from: InternalIndex, edge: EdgePayload)
    pub(crate) fn capacity(&self) -> usize
    pub(crate) fn clear(&mut self)
    pub(crate) fn iter(&self) -> impl Iterator<Item = (InternalIndex, &Vec<EdgePayload>)>
    pub(crate) fn values(&self) -> impl Iterator<Item = &Vec<EdgePayload>>
}
```

- L360 · privat · `fn shard_mut<M: Clone + Default>(root: &mut ShardTree<M>, raw_key: u64) -> Option<&mut M>`
### L372 · type · `DocEdgeSet` · pub
```rust
pub type DocEdgeSet = ahash::AHashSet<(EntityId, EntityId)>;
```

### L379 · struct · `CowDocEdges` · pub
```rust
pub struct CowDocEdges {
    root: ShardTree<ahash::AHashMap<DocId, Arc<DocEdgeSet>>>,
    len: usize,
}
```

### L384 · impl · `Default for CowDocEdges`
```rust
impl Default for CowDocEdges {
    fn default() -> Self
}
```

### L390 · impl · `CowDocEdges`
```rust
impl CowDocEdges {
    pub(crate) fn new() -> Self
    pub(crate) fn len(&self) -> usize
    pub(crate) fn get(&self, doc: &DocId) -> Option<&DocEdgeSet>
    pub(crate) fn insert(&mut self, doc: DocId, edge: (EntityId, EntityId))
    pub(crate) fn remove(&mut self, doc: &DocId) -> bool
    pub(crate) fn iter(&self) -> impl Iterator<Item = (DocId, &DocEdgeSet)>
    pub(crate) fn capacity(&self) -> usize
}
```


## `crates/contextra-graph/src/csr/inner/estimate.rs`

### L15 · struct · `MemoryEstimate` · pub
```rust
pub struct MemoryEstimate {
    pub shared_payload_bytes: usize,
    pub private_bytes: usize,
}
```

### L20 · impl · `MemoryEstimate`
```rust
impl MemoryEstimate {
    pub fn total_bytes(&self) -> usize
}
```

- L29 · privat · `fn table_bytes<K, V>(capacity: usize) -> usize`
- L34 · privat · `fn vec_bytes<T>(capacity: usize) -> usize`
### L38 · impl · `GraphInner`
```rust
impl GraphInner {
    fn estimate_primary_tables_memory(&self, presized: bool) -> usize
    fn estimate_csr_vectors_memory(&self, presized: bool) -> usize
    fn estimate_pending_memory(&self, presized: bool) -> usize
    pub(crate) fn estimate_memory(&self, presized: bool) -> MemoryEstimate
    pub(crate) fn estimate_memory_bytes(&self) -> usize
    pub(crate) fn estimate_compaction_peak_bytes(&self) -> usize
}
```


## `crates/contextra-graph/src/csr/inner/mod.rs`

### L23 · struct · `GraphInner` · pub
```rust
pub struct GraphInner {
    pub(crate) id_map: CowIdMap,
    pub(crate) reverse_map: CowVec<EntityId>,
    pub(crate) entities: CowVec<Entity>,
    pub(crate) offsets: Arc<Vec<usize>>,
    pub(crate) targets: Arc<Vec<InternalIndex>>,
    pub(crate) weights: Arc<Vec<f32>>,
    pub(crate) business_valid_froms: Arc<Vec<i64>>,
    pub(crate) business_valid_tos: Arc<Vec<i64>>,
    pub(crate) source_doc_ids: Arc<Vec<DocId>>,
    pub(crate) out_weight_sums: CowVec<f32>,
    pub(crate) doc_to_edges: CowDocEdges,
    pub(crate) pending_edges: CowPendingEdges,
    pub(crate) pending_edge_count: usize,
    pub(crate) is_dirty: bool,
}
```

- L44 · pub(crate) · `pub(crate) fn sentinel_entity() -> Entity`
### L48 · impl · `Default for GraphInner`
```rust
impl Default for GraphInner {
    fn default() -> Self
}
```

### L54 · impl · `GraphInner`
```rust
impl GraphInner {
    pub fn new() -> Self
    pub(crate) fn csr_edges( &self, node_idx: usize, ) -> impl Iterator<Item = (usize, InternalIndex, f32)> + '_
    pub(crate) fn forget_entity(&mut self, entity: EntityId) -> Option<InternalIndex>
    pub(crate) fn has_edge_identity( &self, from: InternalIndex, to: InternalIndex, source: Option<DocId>, ) -> bool
    pub(crate) fn entity_at(&self, idx: usize) -> Option<&Entity>
    pub(crate) fn business_valid_from_at(&self, idx: usize) -> Option<i64>
    pub(crate) fn business_valid_to_at(&self, idx: usize) -> Option<i64>
    pub(crate) fn source_doc_id_at(&self, idx: usize) -> Option<DocId>
}
```

### L152 · struct · `InnerWriteGuard` · pub(crate)
```rust
pub(crate) struct InnerWriteGuard<'a> {
    pub(crate) writer: parking_lot::MutexGuard<'a, Arc<GraphInner>>,
    pub(crate) work: GraphInner,
    pub(crate) published: &'a parking_lot::RwLock<Arc<GraphInner>>,
}
```

### L158 · impl · `InnerWriteGuard<'_>`
```rust
impl InnerWriteGuard<'_> {
    pub(crate) fn publish(mut self)
}
```

### L168 · impl · `std::ops::Deref for InnerWriteGuard<'_>`
```rust
impl std::ops::Deref for InnerWriteGuard<'_> {
    type Target = GraphInner;
    fn deref(&self) -> &Self::Target
}
```

### L175 · impl · `std::ops::DerefMut for InnerWriteGuard<'_>`
```rust
impl std::ops::DerefMut for InnerWriteGuard<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target
}
```


## `crates/contextra-graph/src/csr/types.rs`

### L17 · enum · `EdgeType` · pub
```rust
pub enum EdgeType {
    #[default]
    Default,
}
```

### L25 · struct · `CsrEdge` · pub
```rust
pub struct CsrEdge {
    pub target: EntityId,
    pub weight: f32,
    pub edge_type: EdgeType,
}
```

### L34 · struct · `PersistedEdgePayload` · pub
```rust
pub struct PersistedEdgePayload {
    pub weight: f32,
    pub business_valid_from: Option<i64>,
    pub business_valid_to: Option<i64>,
    pub source_doc_id: Option<DocId>,
}
```

### L55 · struct · `CsrGraphConfig` · pub
```rust
pub struct CsrGraphConfig {
    pub rebuild_threshold: usize,
    pub max_compaction_peak_memory_mb: Option<usize>,
    pub resource_tracker: Option<Arc<ResourceTracker>>,
}
```

### L64 · impl · `Default for CsrGraphConfig`
```rust
impl Default for CsrGraphConfig {
    fn default() -> Self
}
```

### L74 · type · `InternalIndex` · pub(crate)
```rust
pub(crate) type InternalIndex = usize;
```

### L77 · struct · `EdgePayload` · pub(crate)
```rust
pub(crate) struct EdgePayload {
    pub(crate) target: InternalIndex,
    pub(crate) weight: f32,
    pub(crate) business_valid_from: Option<i64>,
    pub(crate) business_valid_to: Option<i64>,
    pub(crate) source_doc_id: Option<DocId>,
}
```


## `crates/contextra-graph/src/csr/visibility.rs`

- L14 · pub(crate) · `pub(crate) fn is_edge_visible_business( business_valid_from: Option<i64>, business_valid_to: Option<i64>, business_as_of: i64, ) -> bool`
- L28 · pub(crate) · `pub(crate) fn is_edge_visible( edge: &EdgePayload, scope: &dyn SourceScope, as_of_business: Option<i64>, ) -> bool`

## `crates/contextra-graph/src/erasure.rs`

### L18 · struct · `GraphScanner` · pub
```rust
pub struct GraphScanner {
    graph: Arc<CsrGraph>,
    detect: fn(DocId, bool, &BTreeSet<DocId>) -> bool,
}
```

- L25 · privat · `fn default_detect(doc: DocId, broad: bool, targets: &BTreeSet<DocId>) -> bool`
### L29 · impl · `GraphScanner`
```rust
impl GraphScanner {
    pub fn new(graph: Arc<CsrGraph>) -> Self
    fn scan_positive_control(&self, session: &mut ScanSession) -> Result<()>
    fn scan_residuals(&self, session: &mut ScanSession, scope: &ResolvedScope) -> Result<()>
    fn scan_graph( graph: &CsrGraph, broad: bool, target_docs: &BTreeSet<DocId>, detect: fn(DocId, bool, &BTreeSet<DocId>) -> bool, sink: &mut dyn FnMut([u8; 32]), )
}
```

### L136 · impl · `LayerScanner for GraphScanner`
```rust
impl LayerScanner for GraphScanner {
    fn layer(&self) -> WitnessLayer
    fn scan_units( &self, session: &mut ScanSession, _ctx: &RequestContext, scope: &ResolvedScope, ) -> Result<()>
}
```

### L159 · struct · `GraphErasure` · pub
```rust
pub struct GraphErasure {
    graph: Arc<CsrGraph>,
    scanner: GraphScanner,
}
```

### L165 · struct · `ErasePlan` · privat
```rust
struct ErasePlan {
    edges: Vec<EdgeIdentity>,
    orphans: Vec<EntityId>,
}
```

### L172 · impl · `ErasePlan`
```rust
impl ErasePlan {
    fn of(inner: &GraphInner, matches: impl Fn(DocId) -> bool) -> Self
}
```

### L199 · impl · `GraphErasure`
```rust
impl GraphErasure {
    pub fn new(graph: Arc<CsrGraph>) -> Self
    pub fn erase_ops(&self, scope: &ResolvedScope) -> Vec<GraphKvOp>
    fn layer_error(kind: LayerErrorKind, detail: &'static str) -> LayerError
    fn purge_sync(&self, scope: &ResolvedScope) -> (u64, u64)
}
```

### L265 · impl · `ErasureLayer for GraphErasure`
```rust
impl ErasureLayer for GraphErasure {
    fn layer(&self) -> WitnessLayer
    fn on_gate<'a>( &'a self, _scope: &'a ResolvedScope, ) -> BoxFuture<'a, std::result::Result<(), LayerError>>
    fn purge<'a>( &'a self, scope: &'a ResolvedScope, cx: &'a PurgeCx<'a>, ) -> BoxFuture<'a, std::result::Result<PurgeOutcome, LayerError>>
    fn scanner(&self) -> &dyn LayerScanner
}
```

- L313 · privat · `fn extract_scope_docs(scope: &ResolvedScope) -> (bool, BTreeSet<DocId>)`

## `crates/contextra-graph/src/error.rs`

### L6 · type · `Result` · pub
```rust
pub type Result<T, E = GraphError> = std::result::Result<T, E>;
```

### L11 · enum · `GraphError` · pub
```rust
pub enum GraphError {
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    #[error("Not found: {0}")]
    NotFound(String),
    #[error("Policy violation: {0}")]
    PolicyViolation(String),
    #[error("Serialization error: {0}")]
    Serialization(String),
    #[error("Storage error: {0}")]
    Storage(String),
    #[error("Budget exhausted: {0}")]
    BudgetExhausted(String),
    #[error("Internal graph error: {0}")]
    Internal(String),
}
```


## `crates/contextra-graph/src/lib.rs`

### L56 · struct · `ReadmeDoctests` · privat
```rust
struct ReadmeDoctests;
```


## `crates/contextra-graph/src/ppr/cost.rs`

### L8 · struct · `GraphStats` · pub
```rust
pub struct GraphStats {
    pub node_count: usize,
    pub edge_count: usize,
    pub avg_degree: f64,
}
```

### L17 · impl · `GraphStats`
```rust
impl GraphStats {
    pub fn new(node_count: usize, edge_count: usize) -> Self
}
```

### L37 · struct · `PprCostEstimate` · pub
```rust
pub struct PprCostEstimate {
    pub forward_push: f64,
    pub power_iteration: f64,
}
```

### L44 · impl · `PprCostEstimate`
```rust
impl PprCostEstimate {
    pub fn cheapest_strategy(&self) -> PprAlgorithm
}
```

- L64 · pub · `pub fn estimate_ppr_cost( stats: Option<&GraphStats>, seed_count: usize, config: &PprConfig, ) -> (PprCostEstimate, PprAlgorithm)`

## `crates/contextra-graph/src/ppr/dense.rs`

- L12 · pub(crate) · `pub(crate) fn collect_valid_seeds( view: &ScopedView<'_>, seed_nodes: &[EntityId], ctx: &mut PprContext, ) -> bool`
- L34 · pub(crate) · `pub(crate) fn compute_out_weight_sums(view: &ScopedView<'_>, n: usize, ctx: &mut PprContext)`
- L50 · pub(crate) · `pub(crate) fn distribute_dense_ranks( view: &ScopedView<'_>, n: usize, damping: f32, ctx: &mut PprContext, )`
- L77 · privat · `fn run_dense_power_iteration( view: &ScopedView<'_>, n: usize, config: &PprConfig, ctx: &mut PprContext, )`
- L156 · privat · `fn extract_dense_results( view: &ScopedView<'_>, n: usize, ctx: &mut PprContext, ) -> Vec<(EntityId, f32)>`
- L201 · pub(crate) · `pub(crate) fn compute_ppr_dense( view: &ScopedView<'_>, seed_nodes: &[EntityId], config: &PprConfig, ctx: &mut PprContext, ) -> Vec<(EntityId, f32)>`

## `crates/contextra-graph/src/ppr/forward_push.rs`

- L13 · privat · `fn push_mass_to_neighbors( view: &ScopedView<'_>, u: usize, push_mass: f32, w_u: f32, r: &mut BTreeMap<usize, f32>, )`
- L25 · privat · `fn select_best_push_candidate( r: &BTreeMap<usize, f32>, out_weight_sums: &[f32], epsilon: f32, ) -> Option<(usize, f32, f32)>`
### L56 · struct · `ForwardPushLoopArgs` · privat
```rust
struct ForwardPushLoopArgs<'a> {
    view: &'a ScopedView<'a>,
    alpha: f32,
    epsilon: f32,
    max_push_steps: usize,
    ctx: &'a PprContext,
}
```

- L64 · privat · `fn run_forward_push_loop( args: ForwardPushLoopArgs<'_>, p: &mut BTreeMap<usize, f32>, r: &mut BTreeMap<usize, f32>, ) -> bool`
- L106 · privat · `fn extract_push_results( view: &ScopedView<'_>, mut p: BTreeMap<usize, f32>, ) -> Vec<(EntityId, f32)>`
- L132 · pub(crate) · `pub(crate) fn forward_push_ppr( view: &ScopedView<'_>, seed_nodes: &[EntityId], config: &PprConfig, ctx: &mut PprContext, ) -> Vec<(EntityId, f32)>`

## `crates/contextra-graph/src/ppr/mod.rs`

- L23 · pub(crate) · `pub(crate) fn compute_ppr( inner: &GraphInner, seed_nodes: &[EntityId], config: &PprConfig, deleted_nodes: &DeletedView, ) -> Vec<(EntityId, f32)>`
- L33 · pub(crate) · `pub(crate) fn select_auto_ppr_algorithm( inner: &GraphInner, seed_count: usize, config: &PprConfig, ) -> PprAlgorithm`
- L50 · privat · `fn execute_shadow_mode( view: &ScopedView<'_>, seed_nodes: &[EntityId], config: &PprConfig, ctx: &mut PprContext, ) -> Vec<(EntityId, f32)>`
- L80 · pub(crate) · `pub(crate) fn compute_ppr_with_context( view: &ScopedView<'_>, seed_nodes: &[EntityId], config: &PprConfig, ctx: &mut PprContext, ) -> Vec<(EntityId, f32)>`

## `crates/contextra-graph/src/ppr/types.rs`

### L10 · struct · `DeletedView` · pub
```rust
pub struct DeletedView {
    deleted_nodes: HashSet<usize>,
}
```

### L14 · impl · `DeletedView`
```rust
impl DeletedView {
    pub(crate) fn from_nodes(deleted_nodes: HashSet<usize>) -> Self
    pub fn contains(&self, idx: usize) -> bool
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
}
```

### L47 · struct · `PprContext` · pub
```rust
pub struct PprContext {
    pub(crate) valid_seeds: Vec<usize>,
    pub(crate) out_weight_sums: Vec<f32>,
    pub(crate) ranks: Vec<f32>,
    pub(crate) next_ranks: Vec<f32>,
}
```

### L54 · impl · `PprContext`
```rust
impl PprContext {
    pub fn new() -> Self
    pub(crate) fn prepare(&mut self, n: usize)
}
```


## `crates/contextra-graph/src/ppr/view.rs`

### L14 · struct · `ScopedView` · pub(crate)
```rust
pub(crate) struct ScopedView<'a> {
    pub(crate) inner: &'a GraphInner,
    scope: Option<&'a dyn SourceScope>,
    pub(crate) deleted: &'a DeletedView,
}
```

### L22 · impl · `<'a> ScopedView<'a>`
```rust
impl<'a> ScopedView<'a> {
    pub(crate) fn new( inner: &'a GraphInner, scope: Option<&'a dyn SourceScope>, deleted: &'a DeletedView, ) -> Self
    pub(crate) fn is_live(&self, node: usize) -> bool
    pub(crate) fn for_each_edge(&self, node: usize, mut f: impl FnMut(usize, f32))
    pub(crate) fn out_weight_sum(&self, node: usize) -> f32
    pub(crate) fn precomputed_sums(&self) -> Option<&'a CowVec<f32>>
}
```


## `crates/contextra-graph/src/test_doubles.rs`

### L16 · struct · `InMemoryStorageEngine` · pub
```rust
pub struct InMemoryStorageEngine {
    data: Arc<RwLock<BTreeMap<Vec<u8>, Vec<u8>>>>,
    last_tx: Arc<AtomicU64>,
}
```

### L21 · impl · `InMemoryStorageEngine`
```rust
impl InMemoryStorageEngine {
    pub fn new() -> Self
    pub async fn commit_batch(&self, graph: &CsrGraph, tx: TxId, batch: GraphBatch) -> Result<()>
}
```

### L44 · impl · `StorageEngine for InMemoryStorageEngine`
```rust
impl StorageEngine for InMemoryStorageEngine {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<bytes::Bytes>>>
    fn get_at_seq<'a>( &'a self, key: &'a [u8], _seq: u64, ) -> BoxFuture<'a, Result<Option<bytes::Bytes>>>
    fn put<'a>(&'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>>
    fn delete<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>>
    fn scan_prefix<'a>( &'a self, prefix: &'a [u8], ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>>
    fn scan<'a>( &'a self, _start: std::ops::Bound<&'a [u8]>, _end: std::ops::Bound<&'a [u8]>, _limit: Option<usize>, ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>>
    fn commit<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn rollback<'a>(&'a self, _tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn rollback_to_tx<'a>(&'a self, _tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>>
    fn stats<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>>
    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>>
    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>>
    fn pin_checkpoint<'a>(&'a self, _seq_no: u64) -> BoxFuture<'a, Result<()>>
    fn unpin_checkpoint<'a>(&'a self, _seq_no: u64) -> BoxFuture<'a, Result<()>>
}
```

### L157 · struct · `ThreadWaker` · privat
```rust
struct ThreadWaker(std::thread::Thread);
```

### L159 · impl · `std::task::Wake for ThreadWaker`
```rust
impl std::task::Wake for ThreadWaker {
    fn wake(self: Arc<Self>)
    fn wake_by_ref(self: &Arc<Self>)
}
```

- L174 · pub · `pub fn block_on<F: std::future::Future>(future: F) -> F::Output`

## `crates/contextra-graph/src/test_log.rs`

### L17 · struct · `ThreadPuffer` · privat
```rust
struct ThreadPuffer;
```

### L19 · impl · `<S: tracing::Subscriber> tracing_subscriber::Layer<S> for ThreadPuffer`
```rust
impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for ThreadPuffer {
    fn on_event( &self, event: &tracing::Event<'_>, _ctx: tracing_subscriber::layer::Context<'_, S>, )
}
```

### L35 · struct · `Felder` · privat
```rust
struct Felder(String);
```

### L37 · impl · `tracing::field::Visit for Felder`
```rust
impl tracing::field::Visit for Felder {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug)
}
```

- L44 · pub(crate) · `pub(crate) fn start()`
- L54 · pub(crate) · `pub(crate) fn take() -> Vec<String>`

