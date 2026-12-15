# Crate `contextra-engine`

- Ring: Ring 3 · Reife: beta · Pfad: `crates/contextra-engine`
- Items: 287 (struct 41, enum 8, union 0, trait 0, type 2, impl 35, fn 201)

## `crates/contextra-engine/src/apply/cutover_tests.rs`

- L19 · privat · `fn tenant() -> TenantId`
- L23 · privat · `async fn open(path: &std::path::Path) -> (LsmStorage, Arc<EngineApplier>)`
- L35 · privat · `async fn committed(s: &LsmStorage, req: CommitRequest)`
- L41 · privat · `async fn seed(s: &LsmStorage)`
- L84 · privat · `fn assert_rekeyed(a: &EngineApplier)`
- L98 · privat · `async fn compact_collection_rekeys_engine_view_live_and_after_replay()`

## `crates/contextra-engine/src/apply/metadata.rs`

### L16 · enum · `MetaKey` · privat
```rust
enum MetaKey {
    Null,
    Bool(bool),
    Int(i64),
    Float(u64),
    Str(String),
}
```

### L24 · impl · `MetaKey`
```rust
impl MetaKey {
    fn from_scalar(scalar: &MetadataScalar) -> Self
    fn from_json(value: &Value) -> Option<Self>
    fn as_f64(&self) -> Option<f64>
}
```

### L64 · impl · `Ord for MetaKey`
```rust
impl Ord for MetaKey {
    fn cmp(&self, other: &Self) -> Ordering
}
```

### L84 · impl · `PartialOrd for MetaKey`
```rust
impl PartialOrd for MetaKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering>
}
```

### L91 · enum · `CmpOp` · privat
```rust
enum CmpOp {
    Gt,
    Gte,
    Lt,
    Lte,
}
```

### L98 · impl · `CmpOp`
```rust
impl CmpOp {
    fn matches(self, ord: Ordering) -> bool
}
```

### L115 · struct · `MetadataIndex` · pub(crate)
```rust
pub(crate) struct MetadataIndex {
    by_field: BTreeMap<String, BTreeMap<MetaKey, RoaringBitmap>>,
    present_by_field: BTreeMap<String, RoaringBitmap>,
}
```

### L120 · impl · `MetadataIndex`
```rust
impl MetadataIndex {
    pub(crate) fn insert(&mut self, slot: ChunkSlot, metadata: &BTreeMap<String, MetadataScalar>)
    pub(crate) fn remap(&self, moved: &BTreeMap<u32, u32>) -> Self
    pub(crate) fn eval(&self, expr: &FilterExpr, universe: &RoaringBitmap) -> RoaringBitmap
    fn eval_eq(&self, field: &str, value: &Value, universe: &RoaringBitmap) -> RoaringBitmap
    fn eval_in(&self, field: &str, values: &[Value], universe: &RoaringBitmap) -> RoaringBitmap
    fn eval_cmp( &self, field: &str, value: &Value, op: CmpOp, universe: &RoaringBitmap, ) -> RoaringBitmap
}
```

- L267 · privat · `fn remap_bitmap(bm: &RoaringBitmap, moved: &BTreeMap<u32, u32>) -> RoaringBitmap`

## `crates/contextra-engine/src/apply/mod.rs`

### L27 · struct · `EngineApplier` · pub
```rust
pub struct EngineApplier {
    views: RwLock<BTreeMap<(TenantId, CatalogColId), Arc<CollectionView>>>,
    applied_seq: AtomicU64,
}
```

### L32 · impl · `EngineApplier`
```rust
impl EngineApplier {
    fn ensure_applied(&self, seq: CommitSeq) -> Result<()>
    pub fn new() -> Self
    pub fn applied_seq(&self) -> CommitSeq
    pub(crate) fn view(&self, tenant: TenantId, col: CatalogColId) -> Option<Arc<CollectionView>>
    pub(crate) fn reload_manifests( &self, tenant: TenantId, col: CatalogColId, manifests: Vec<(DocKey, DocumentManifest)>, tainted: RoaringBitmap, text: TextView, metadata: MetadataIndex, )
    pub(crate) fn view_ids(&self) -> Vec<(TenantId, CatalogColId)>
    pub(crate) fn get_or_create_view( &self, tenant: TenantId, col: CatalogColId, gen: GenerationId, ) -> Arc<CollectionView>
    fn rekey_cutover_views( &self, batch: &DurableBatch, ) -> std::result::Result<(), ApplyInvariantViolation>
}
```

### L126 · impl · `EngineApplier`
```rust
impl EngineApplier {
    fn rekey_cutover_views( &self, batch: &DurableBatch, ) -> std::result::Result<(), ApplyInvariantViolation>
}
```

### L179 · type · `CutoverTarget` · privat
```rust
type CutoverTarget = (GenerationId, Vec<(DocKey, DocumentManifest)>);
```

- L182 · privat · `fn rekey_view( old: &CollectionView, gen: GenerationId, manifests: &[(DocKey, DocumentManifest)], seq: CommitSeq, ) -> std::result::Result<CollectionView, ApplyInvariantViolation>`
### L238 · impl · `Default for EngineApplier`
```rust
impl Default for EngineApplier {
    fn default() -> Self
}
```

### L244 · impl · `CommitApplier for EngineApplier`
```rust
impl CommitApplier for EngineApplier {
    fn apply_batch( &self, batch: &DurableBatch, ) -> std::result::Result<(), ApplyInvariantViolation>
    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews>
    fn freeze_delta(&self, since: CommitSeq, seq: CommitSeq) -> Result<FrozenViews>
    fn restore(&self, frozen: &FrozenViews) -> Result<()>
}
```

- L475 · privat · `fn parse_manifest_key( key: &[u8], ) -> std::result::Result<Option<(TenantId, CatalogColId, DocKey)>, Box<str>>`
- L517 · privat · `fn parse_ascii_u64(raw: &[u8]) -> Option<u64>`

## `crates/contextra-engine/src/apply/views.rs`

### L30 · struct · `VectorState` · pub(crate)
```rust
pub(crate) struct VectorState {
    writer: VectorWriter,
    reader: VectorReader,
    dirty: bool,
    building: bool,
    min_vectors: usize,
    min_tail: usize,
}
```

### L43 · impl · `Default for VectorState`
```rust
impl Default for VectorState {
    fn default() -> Self
}
```

### L49 · impl · `VectorState`
```rust
impl VectorState {
    pub(crate) fn with_thresholds(min_vectors: usize, min_tail: usize) -> Self
    pub(crate) fn put(&mut self, slot: ChunkSlot, values: &[f32]) -> Result<(), String>
    pub(crate) fn retire(&mut self, slot: ChunkSlot) -> Result<(), String>
    pub(crate) fn raw(&self, slot: ChunkSlot) -> Option<&[f32]>
    pub(crate) fn slots(&self) -> impl Iterator<Item = u32> + '_
    pub(crate) fn is_dirty(&self) -> bool
    pub(crate) fn publish(&mut self)
    pub(crate) fn reader(&self) -> VectorReader
    pub(crate) fn is_idle(&self) -> bool
    fn due(&self) -> bool
}
```

- L139 · pub(crate) · `pub(crate) fn maybe_spawn_hnsw_build(view: &Arc<CollectionView>)`
- L172 · pub(crate) · `pub(crate) fn analyzer_config() -> AnalyzerConfig`
- L183 · pub(crate) · `pub(crate) fn current_analyzer_fp() -> u64`
- L194 · pub(crate) · `pub(crate) fn analyze_text(text: &str) -> contextra_text::LocalResult<Analysis>`
### L205 · struct · `TextView` · pub(crate)
```rust
pub(crate) struct TextView {
    pub(crate) segments: Option<SegmentPostings>,
    pub(crate) tail: TextTail,
    slots: RoaringBitmap,
    dead: VecDeque<(CommitSeq, u32)>,
    purge_floor: CommitSeq,
    restored_from_segments: bool,
}
```

### L219 · impl · `Default for TextView`
```rust
impl Default for TextView {
    fn default() -> Self
}
```

### L236 · impl · `TextView`
```rust
impl TextView {
    pub(crate) fn from_segment_postings( doc_lengths: &[(ChunkSlot, u32)], text_postings: &[(String, Vec<(ChunkSlot, u32)>)], ) -> contextra_text::LocalResult<Self>
    pub(crate) fn is_restored_from_segments(&self) -> bool
    pub(crate) fn insert( &mut self, slot: ChunkSlot, text: &str, ) -> contextra_text::LocalResult<()>
    pub(crate) fn insert_analysis( &mut self, slot: ChunkSlot, analysis: &Analysis, ) -> contextra_text::LocalResult<()>
    pub(crate) fn remap(&self, slots: &BTreeMap<u32, u32>) -> contextra_text::LocalResult<Self>
    fn total_stats(&self) -> CorpusStats
    pub(crate) fn stats_over(&self, allowed: &RoaringBitmap) -> CorpusStats
    pub(crate) fn retire(&mut self, slot: ChunkSlot, seq: CommitSeq)
    pub(crate) fn purge(&mut self, now: CommitSeq, oldest_reader: Option<CommitSeq>)
    pub(crate) fn purge_dead_now(&mut self, oldest_reader: Option<CommitSeq>)
    fn drop_dead_up_to(&mut self, horizon: CommitSeq)
    pub(crate) fn freeze( &self, keep: impl Fn(ChunkSlot) -> bool + Copy, ) -> contextra_text::tail::FrozenTextParts
}
```

### L439 · struct · `CollectionViewState` · pub(crate)
```rust
pub(crate) struct CollectionViewState {
    pub(crate) has_vector: RoaringBitmap,
    pub(crate) tainted: RoaringBitmap,
    pub(crate) acl_by_label: BTreeMap<String, RoaringBitmap>,
    pub(crate) no_acl: RoaringBitmap,
    pub(crate) vectors: VectorState,
    pub(crate) text: TextView,
    pub(crate) metadata: MetadataIndex,
    pub(crate) manifests: BTreeMap<DocKey, DocumentManifest>,
}
```

### L458 · impl · `CollectionViewState`
```rust
impl CollectionViewState {
    pub(crate) fn index_manifest(&mut self, doc_key: DocKey, manifest: DocumentManifest)
}
```

### L483 · struct · `CollectionView` · pub(crate)
```rust
pub(crate) struct CollectionView {
    pub(crate) tenant: TenantId,
    pub(crate) col: CatalogColId,
    pub(crate) gen: GenerationId,
    pub(crate) vis: VisTable,
    pub(crate) next_slot: AtomicU32,
    pub(crate) total_slots: AtomicU64,
    pub(crate) retired_slots: AtomicU64,
    pub(crate) state: RwLock<CollectionViewState>,
    readers: Mutex<BTreeMap<CommitSeq, usize>>,
}
```

### L497 · struct · `ReaderGuard` · pub(crate)
```rust
pub(crate) struct ReaderGuard {
    view: Arc<CollectionView>,
    seq: CommitSeq,
}
```

### L502 · impl · `Drop for ReaderGuard`
```rust
impl Drop for ReaderGuard {
    fn drop(&mut self)
}
```

### L514 · impl · `CollectionView`
```rust
impl CollectionView {
    pub(crate) fn enter(self: &Arc<Self>, seq: CommitSeq) -> ReaderGuard
    pub(crate) fn purge_text_now(&self)
    pub(crate) fn oldest_reader(&self) -> Option<CommitSeq>
    pub(crate) fn new(tenant: TenantId, col: CatalogColId, gen: GenerationId) -> Self
    pub(crate) fn observe_slot(&self, slot: ChunkSlot)
    pub(crate) fn retired_ratio(&self) -> f64
    pub(crate) fn freeze(&self, seq: CommitSeq, since: Option<CommitSeq>) -> FrozenCollectionView
}
```


## `crates/contextra-engine/src/apply/vis_table.rs`

### L21 · struct · `VisPage` · privat
```rust
struct VisPage {
    ins_seq: Box<[AtomicU64]>,
    ret_seq: Box<[AtomicU64]>,
}
```

### L26 · impl · `VisPage`
```rust
impl VisPage {
    fn new() -> Self
}
```

### L42 · struct · `VisTable` · pub(crate)
```rust
pub(crate) struct VisTable {
    pages: Box<[OnceLock<Box<VisPage>>]>,
    overflow: RwLock<Vec<Arc<VisPage>>>,
}
```

### L47 · impl · `VisTable`
```rust
impl VisTable {
    pub(crate) fn new() -> Self
    fn split_slot(slot: ChunkSlot) -> (usize, usize)
    pub(crate) fn record_insert(&self, slot: ChunkSlot, seq: CommitSeq)
    pub(crate) fn record_retire(&self, slot: ChunkSlot, seq: CommitSeq)
    pub(crate) fn visible(&self, slot: ChunkSlot, s: CommitSeq) -> bool
    pub(crate) fn is_retired(&self, slot: ChunkSlot) -> bool
    pub(crate) fn ins(&self, slot: ChunkSlot) -> Option<CommitSeq>
    pub(crate) fn visible_bitmap(&self, s: CommitSeq, max_slot: u32) -> RoaringBitmap
    pub(crate) fn snapshot_entries( &self, s: CommitSeq, max_slot: u32, ) -> Vec<(ChunkSlot, CommitSeq, Option<CommitSeq>)>
}
```

### L219 · impl · `Default for VisTable`
```rust
impl Default for VisTable {
    fn default() -> Self
}
```


## `crates/contextra-engine/src/collection/mod.rs`

### L45 · struct · `SearchQuery` · pub
```rust
pub struct SearchQuery {
    pub vector: Option<Vec<f32>>,
    pub text: Option<String>,
    pub k: usize,
    pub principal: Principal,
    pub scope_opts: ScopeOpts,
    pub degrade_policy: DegradePolicy,
    pub vector_weight: f64,
    pub text_weight: f64,
    pub filter: Option<FilterExpr>,
}
```

### L57 · impl · `SearchQuery`
```rust
impl SearchQuery {
    pub fn new(tenant: TenantId, k: usize) -> Self
}
```

### L76 · struct · `SearchResponse` · pub
```rust
pub struct SearchResponse {
    pub seq: CommitSeq,
    pub hits: Vec<HydratedHit>,
    pub degraded: bool,
}
```

### L84 · struct · `LoadedDocument` · pub
```rust
pub struct LoadedDocument {
    pub doc_key: DocKey,
    pub version: u64,
    pub chunks: Vec<ChunkRecord>,
    pub manifest: DocumentManifest,
}
```

### L93 · struct · `ExplainResponse` · pub
```rust
pub struct ExplainResponse {
    pub seq: CommitSeq,
    pub doc_key: DocKey,
    pub version: u64,
    pub visible_slots: Vec<ChunkSlot>,
    pub total_slots: usize,
}
```

### L104 · struct · `BulkOutcome` · pub
```rust
pub struct BulkOutcome {
    pub committed: usize,
    pub unchanged: usize,
    pub failed: Vec<(DocKey, ContextraError)>,
}
```

### L112 · struct · `CollectionHandle` · pub
```rust
pub struct CollectionHandle {
    pub(crate) tenant: TenantId,
    pub(crate) col: CatalogColId,
    pub(crate) name: CollectionName,
    pub(crate) expected_dim: u32,
    pub(crate) storage: Arc<LsmStorage>,
    pub(crate) applier: Arc<EngineApplier>,
    pub(crate) erasure_gate: Arc<ErasureGate>,
    pub(crate) erasure_config: ErasureConfig,
    pub(crate) install_key: Arc<InstallKey>,
}
```

### L124 · impl · `CollectionHandle`
```rust
impl CollectionHandle {
    pub fn tenant(&self) -> TenantId
    pub fn col_id(&self) -> CatalogColId
    pub fn name(&self) -> &CollectionName
    fn ensure_open(&self) -> Result<()>
    async fn retry_any<T, F>( &self, expected: ExpectedVersion, mut op: impl FnMut() -> F, ) -> Result<T> where F: std::future::Future<Output = Result<T>>,
    pub async fn insert(&self, mut write: DocumentWrite) -> Result<WriteOutcome>
    pub async fn upsert(&self, write: DocumentWrite) -> Result<WriteOutcome>
    async fn upsert_once(&self, write: &DocumentWrite) -> Result<WriteOutcome>
    fn vectors_changed(&self, existing: Option<&DocumentManifest>, write: &DocumentWrite) -> bool
    pub async fn delete( &self, doc_key: &DocKey, expected_version: ExpectedVersion, ) -> Result<CommitSeq>
    async fn delete_once( &self, doc_key: &DocKey, expected_version: ExpectedVersion, ) -> Result<CommitSeq>
    pub async fn get( &self, doc_key: &DocKey, principal: &Principal, opts: ScopeOpts, ) -> Result<LoadedDocument>
    pub fn dimension(&self) -> u32
    pub fn sources(&self, principal: &Principal) -> Result<Vec<(DocKey, ManifestSource)>>
    pub fn documents_without_vector(&self, principal: &Principal) -> Result<Vec<DocKey>>
    pub fn explain( &self, doc_key: &DocKey, principal: &Principal, opts: ScopeOpts, ) -> Result<ExplainResponse>
    pub async fn search(&self, query: SearchQuery) -> Result<SearchResponse>
    pub async fn recall( &self, mut query: SearchQuery, opts: RecallOptions, ) -> Result<RecallContext>
    pub async fn erase(&self, target: EraseTarget, level: AwaitLevel) -> Result<EraseOutcome>
    async fn erase_document(&self, doc_key: DocKey, level: AwaitLevel) -> Result<EraseOutcome>
    async fn erase_slots(&self, slots: Vec<ChunkSlot>, level: AwaitLevel) -> Result<EraseOutcome>
    async fn manifest_ops_for_erase(&self, slots: &[ChunkSlot]) -> Result<Vec<StagedOp>>
    fn without_retired(&self, mut manifest: DocumentManifest) -> DocumentManifest
    async fn commit_erase_retire( &self, request: CommitRequest, slots: &[ChunkSlot], next_version: u64, level: AwaitLevel, ) -> Result<CommitSeq>
    fn current_gen(&self) -> GenerationId
    pub async fn bulk_upsert(&self, writes: Vec<DocumentWrite>) -> BulkOutcome
    pub async fn reembed_bind_fingerprint( &self, new_dim: u32, new_fingerprint_bytes: Vec<u8>, ) -> Result<CommitSeq>
    fn validate_query(&self, query: &SearchQuery) -> Result<()>
    pub(crate) fn build_scope( &self, principal: &Principal, filter: Option<&FilterExpr>, opts: ScopeOpts, ) -> Result<QueryScope>
    pub fn vector_index_idle(&self) -> bool
    pub fn retired_ratio(&self) -> f64
    pub fn compaction_due(&self) -> bool
    pub async fn compact_if_due(&self) -> Result<bool>
    async fn read_existing_manifest_under_pin( &self, doc_key: &DocKey, ) -> Result<Option<DocumentManifest>>
    async fn wait_visible(&self, target: CommitSeq) -> Result<()>
}
```

- L876 · privat · `fn hex_key(doc_key: &DocKey) -> String`

## `crates/contextra-engine/src/collection/purge.rs`

### L42 · struct · `ErasureMarks` · pub
```rust
pub struct ErasureMarks {
    long_needles: BTreeSet<Vec<u8>>,
    short_needles: BTreeSet<Vec<u8>>,
    empty_count: usize,
}
```

### L48 · impl · `fmt::Debug for ErasureMarks`
```rust
impl fmt::Debug for ErasureMarks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L60 · impl · `ErasureMarks`
```rust
impl ErasureMarks {
    fn push_text(&mut self, text: &str)
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn uncheckable_count(&self) -> usize
    pub fn extend(&mut self, other: Self)
    pub fn scan_dir(&self, root: &Path) -> Result<(usize, u64, usize)>
}
```

- L144 · privat · `fn scan_file( path: &Path, index: &BTreeMap<&[u8], Vec<&[u8]>>, short_needles: &BTreeSet<Vec<u8>>, ) -> Result<(usize, u64)>`
### L186 · struct · `StoredRecord` · pub(super)
```rust
pub(super) struct StoredRecord {
    pub(super) key: Bytes,
    live: bool,
    record: ChunkRecord,
}
```

### L193 · impl · `CollectionHandle`
```rust
impl CollectionHandle {
    pub async fn erasure_marks(&self, doc_key: Option<&DocKey>) -> Result<ErasureMarks>
    pub async fn erase_with_marks( &self, doc_key: DocKey, level: AwaitLevel, ) -> Result<(EraseOutcome, ErasureMarks)>
    pub(super) async fn erase_document_impl( &self, doc_key: DocKey, level: AwaitLevel, ) -> Result<(EraseOutcome, ErasureMarks)>
    pub async fn purge_retired(&self) -> Result<EraseOutcome>
    pub async fn purge_retired_with_marks(&self) -> Result<(EraseOutcome, ErasureMarks)>
    pub(super) async fn document_records(&self, doc_key: &DocKey) -> Result<Vec<StoredRecord>>
    pub(super) async fn purge_keys( &self, doc_key: &DocKey, keys: Vec<Bytes>, ) -> Result<EraseStage>
    async fn stored_records(&self) -> Result<Vec<StoredRecord>>
}
```


## `crates/contextra-engine/src/commit/mod.rs`

### L18 · struct · `IngestChunk` · pub
```rust
pub struct IngestChunk {
    pub chunk_index: u32,
    pub section_id: String,
    pub text: String,
    pub vector: Option<Vec<f32>>,
    pub metadata: BTreeMap<String, MetadataScalar>,
    pub flags: RecordFlags,
}
```

### L29 · enum · `ExpectedVersion` · pub
```rust
pub enum ExpectedVersion {
    Any,
    Absent,
    Exactly(u64),
}
```

### L40 · struct · `DocumentWrite` · pub
```rust
pub struct DocumentWrite {
    pub collection: CollectionName,
    pub doc_key: DocKey,
    pub chunks: Vec<IngestChunk>,
    pub source: ManifestSource,
    pub acl_labels: BTreeSet<Box<str>>,
    pub expected_version: ExpectedVersion,
    pub embedding_fingerprint: Vec<u8>,
    pub ingested_at_ms: u64,
}
```

### L53 · enum · `WriteOutcome` · pub
```rust
pub enum WriteOutcome {
    Committed { seq: CommitSeq, version: u64 },
    Unchanged { version: u64 },
}
```

### L62 · struct · `PreparedCommit` · pub(crate)
```rust
pub(crate) struct PreparedCommit {
    pub(crate) request: CommitRequest,
    #[allow(dead_code)]
    pub(crate) plan: UpsertPlan,
    pub(crate) next_version: u64,
}
```

- L73 · pub(crate) · `pub(crate) fn map_commit_outcome( outcome: CommitOutcome, next_version: u64, ) -> Result<WriteOutcome>`

## `crates/contextra-engine/src/commit/prepare.rs`

- L18 · pub(crate) · `pub(crate) fn validate_write( write: &DocumentWrite, expected_collection: &CollectionName, expected_dim: u32, ) -> Result<()>`
- L87 · pub(crate) · `pub(crate) fn compute_content_hash(encoded_chunks: &[Vec<u8>]) -> [u8; 32]`
- L98 · privat · `fn encode_chunks(doc_key: &DocKey, chunks: &[IngestChunk]) -> Result<Vec<Vec<u8>>>`
### L116 · struct · `WriteTarget` · pub(crate)
```rust
pub(crate) struct WriteTarget<'a> {
    pub tenant: TenantId,
    pub col: CatalogColId,
    pub gen: contextra_types::GenerationId,
    pub name: &'a CollectionName,
    pub dim: u32,
}
```

- L127 · pub(crate) · `pub(crate) fn prepare_write( target: WriteTarget<'_>, write: &DocumentWrite, existing: Option<&DocumentManifest>, vectors_changed: bool, ) -> Result<Option<PreparedCommit>>`
- L290 · pub(crate) · `pub(crate) fn prepare_delete( tenant: TenantId, col: CatalogColId, gen: contextra_types::GenerationId, doc_key: DocKey, existing: &DocumentManifest, ) -> CommitRequest`
- L323 · pub(crate) · `pub(crate) fn prepare_manifest_without( tenant: TenantId, col: CatalogColId, doc_key: DocKey, existing: &DocumentManifest, erased: &BTreeSet<ChunkSlot>, ) -> Result<Option<StagedOp>>`

## `crates/contextra-engine/src/engine.rs`

### L32 · struct · `EngineConfig` · pub
```rust
pub struct EngineConfig {
    pub lsm: LsmConfig,
    pub erasure: ErasureConfig,
}
```

### L37 · impl · `EngineConfig`
```rust
impl EngineConfig {
    pub fn new(lsm: LsmConfig) -> Self
    pub fn at_path(path: impl Into<std::path::PathBuf>) -> Self
    pub fn with_passphrase(mut self, passphrase: String) -> Self
    pub fn with_durability(mut self, mode: contextra_store::lsm::DurabilityMode) -> Self
}
```

### L71 · struct · `Engine` · pub
```rust
pub struct Engine {
    storage: Arc<LsmStorage>,
    applier: Arc<EngineApplier>,
    erasure_gate: Arc<ErasureGate>,
    erasure_config: ErasureConfig,
    install_key: Arc<InstallKey>,
}
```

### L79 · impl · `Engine`
```rust
impl Engine {
    pub async fn open(config: EngineConfig) -> Result<Self>
    pub async fn create_collection( &self, tenant: TenantId, name: CollectionName, expected_dim: u32, fingerprint: &[u8], ) -> Result<CollectionHandle>
    pub async fn collection( &self, tenant: TenantId, name: &CollectionName, ) -> Result<CollectionHandle>
    pub async fn collections(&self, tenant: TenantId) -> Result<Vec<CollectionName>>
    pub fn collection_by_id( &self, tenant: TenantId, col: CatalogColId, name: CollectionName, expected_dim: u32, ) -> CollectionHandle
    fn handle( &self, tenant: TenantId, col: CatalogColId, name: CollectionName, expected_dim: u32, ) -> CollectionHandle
    async fn read_col_id( &self, tenant: TenantId, name: &CollectionName, ) -> Result<Option<CatalogColId>>
    pub fn applier(&self) -> &Arc<EngineApplier>
    pub fn storage(&self) -> &Arc<LsmStorage>
    pub fn erasure_gate(&self) -> &Arc<ErasureGate>
    pub async fn close(self) -> Result<()>
}
```

- L301 · pub(crate) · `pub(crate) async fn read_binding( storage: &LsmStorage, tenant: TenantId, col: CatalogColId, ) -> Result<Option<(u32, Bytes)>>`
- L325 · privat · `async fn reload_manifests(storage: &LsmStorage, applier: &EngineApplier) -> Result<()>`
- L351 · privat · `async fn load_records( storage: &LsmStorage, applier: &EngineApplier, tenant: TenantId, col: CatalogColId, ) -> Result<(roaring::RoaringBitmap, TextView, MetadataIndex)>`

## `crates/contextra-engine/src/erasure/kernel.rs`

### L30 · struct · `NeverCancel` · privat
```rust
struct NeverCancel;
```

### L32 · impl · `Cancel for NeverCancel`
```rust
impl Cancel for NeverCancel {
    fn is_cancelled(&self) -> bool
    fn cancelled(&self) -> BoxFuture<'_, ()>
}
```

### L43 · struct · `Unthrottled` · privat
```rust
struct Unthrottled;
```

### L45 · impl · `IoBudget for Unthrottled`
```rust
impl IoBudget for Unthrottled {
    fn acquire(&self, _: IoClass, _: u64) -> BoxFuture<'_, std::result::Result<(), ErasureError>>
    fn pressure(&self) -> PressureHint
}
```

### L55 · struct · `JournalProgress` · privat
```rust
struct JournalProgress<'a> {
    kernel: &'a dyn ErasureKernel,
    id: ErasureId,
}
```

### L60 · impl · `ProgressSink for JournalProgress<'_>`
```rust
impl ProgressSink for JournalProgress<'_> {
    fn record<'a>( &'a self, layer: &'a WitnessLayer, p: &'a LayerProgress, ) -> BoxFuture<'a, std::result::Result<(), ErasureError>>
}
```

- L72 · pub(crate) · `pub(crate) fn erasure_id(tenant: TenantId, seq: u64, keys: &[Bytes]) -> ErasureId`
- L94 · pub(crate) · `pub(crate) async fn purge_document( storage: &LsmStorage, id: ErasureId, tenant: TenantId, target: PortTarget, keys: Vec<Bytes>, ) -> Result<()>`

## `crates/contextra-engine/src/erasure/mod.rs`

### L17 · struct · `ErasureConfig` · pub
```rust
pub struct ErasureConfig {
    pub compact_retired_ratio: f64,
}
```

### L22 · impl · `Default for ErasureConfig`
```rust
impl Default for ErasureConfig {
    fn default() -> Self
}
```

### L32 · enum · `EraseTarget` · pub
```rust
pub enum EraseTarget {
    Document { doc_key: DocKey },
    Slots { slots: Vec<ChunkSlot> },
}
```

### L45 · enum · `EraseStage` · pub
```rust
pub enum EraseStage {
    Retired,
    Gated,
    Purging,
    Purged,
}
```

### L59 · struct · `EraseOutcome` · pub
```rust
pub struct EraseOutcome {
    pub stage: EraseStage,
    pub affected_slots: usize,
}
```

### L74 · struct · `ErasureGate` · pub
```rust
pub struct ErasureGate {
    blocked: RwLock<BTreeMap<GateKey, RoaringBitmap>>,
}
```

### L78 · type · `GateKey` · privat
```rust
type GateKey = (TenantId, CatalogColId, GenerationId);
```

### L80 · impl · `ErasureGate`
```rust
impl ErasureGate {
    pub fn new() -> Self
    pub fn block_slots( &self, tenant: TenantId, col: CatalogColId, gen: GenerationId, slots: &[ChunkSlot], )
    pub fn unblock_slots( &self, tenant: TenantId, col: CatalogColId, gen: GenerationId, slots: &[ChunkSlot], )
    pub(crate) fn unblock_slots( &self, tenant: TenantId, col: CatalogColId, gen: GenerationId, slots: &[ChunkSlot], )
    fn unblock_slots_inner( &self, tenant: TenantId, col: CatalogColId, gen: GenerationId, slots: &[ChunkSlot], )
    pub fn blocked_bitmap( &self, tenant: TenantId, col: CatalogColId, gen: GenerationId, ) -> RoaringBitmap
    pub fn is_blocked( &self, tenant: TenantId, col: CatalogColId, gen: GenerationId, slot: ChunkSlot, ) -> bool
}
```


## `crates/contextra-engine/src/metrics_names.rs`

- L37 · pub · `pub fn record_histogram_safe( sink: &dyn contextra_ports::MetricsSink, name: &str, value: f64, labels: &[(&str, &str)], )`
- L53 · pub · `pub fn record_gauge_safe( sink: &dyn contextra_ports::MetricsSink, name: &str, value: f64, labels: &[(&str, &str)], )`
- L69 · pub · `pub fn record_counter_safe( sink: &dyn contextra_ports::MetricsSink, name: &str, value: u64, labels: &[(&str, &str)], )`

## `crates/contextra-engine/src/packer/mod.rs`

### L25 · struct · `PackCandidate` · pub
```rust
pub struct PackCandidate {
    pub doc_key: DocKey,
    pub chunk_index: u32,
    pub text: String,
    pub source: String,
    pub page: Option<u32>,
    pub heading_path: Vec<String>,
    pub score: f64,
    pub taint: bool,
}
```

### L38 · enum · `PackOrder` · pub
```rust
pub enum PackOrder {
    #[default]
    StableFirst,
    EdgesFirst,
}
```

### L48 · struct · `RecallOptions` · pub
```rust
pub struct RecallOptions {
    pub budget_tokens: usize,
    pub candidate_k: usize,
    pub max_chunks_per_doc: usize,
    pub chars_per_token: f64,
    pub order: PackOrder,
}
```

### L61 · impl · `Default for RecallOptions`
```rust
impl Default for RecallOptions {
    fn default() -> Self
}
```

### L75 · struct · `RecallEvidence` · pub
```rust
pub struct RecallEvidence {
    pub handle: String,
    pub doc_key: DocKey,
    pub chunk_index: u32,
    pub source: String,
    pub page: Option<u32>,
    pub heading_path: Vec<String>,
    pub score: f64,
    pub taint: bool,
    pub tokens: usize,
}
```

### L89 · struct · `RecallContext` · pub
```rust
pub struct RecallContext {
    pub context: String,
    pub evidence: Vec<RecallEvidence>,
    pub used_tokens: usize,
    pub omitted: usize,
    pub degraded: bool,
}
```

- L103 · pub · `pub fn estimate_tokens(text: &str, chars_per_token: f64) -> usize`
- L120 · privat · `fn sat_usize(x: f64) -> usize`
- L125 · pub · `pub fn strip_control_chars(input: &str) -> String`
- L133 · privat · `fn trim_to_sentence_window(text: &str, max_chars: usize) -> String`
- L156 · pub · `pub fn derive_non_colliding_marker(install_key: &InstallKey, block_text: &str) -> Result<String>`
- L173 · privat · `fn encode_hex8(bytes: &[u8; 8]) -> String`
- L188 · pub · `pub fn pack_recall( candidates: &[PackCandidate], opts: &RecallOptions, install_key: &InstallKey, degraded: bool, ) -> Result<RecallContext>`

## `crates/contextra-engine/src/search/fusion.rs`

### L25 · struct · `SignalHit` · pub
```rust
pub struct SignalHit {
    pub slot: ChunkSlot,
    pub score: f64,
}
```

### L32 · struct · `FusedHit` · pub
```rust
pub struct FusedHit {
    pub slot: ChunkSlot,
    pub score: f64,
}
```

### L39 · struct · `WeightedSignal` · pub
```rust
pub struct WeightedSignal<'a> {
    pub weight: f64,
    pub hits: &'a [SignalHit],
}
```

- L49 · pub · `pub fn fuse_weighted(signals: &[WeightedSignal<'_>], k: usize) -> Vec<FusedHit>`

## `crates/contextra-engine/src/search/hydrate.rs`

### L16 · struct · `HydratedHit` · pub
```rust
pub struct HydratedHit {
    pub slot: ChunkSlot,
    pub doc_key: DocKey,
    pub chunk_index: u32,
    pub text: String,
    pub score: f64,
    pub taint: bool,
    pub section_id: String,
    pub source: String,
    pub page: Option<u32>,
}
```

- L32 · pub · `pub async fn hydrate_once( storage: &LsmStorage, scope: &QueryScope, fused: &[FusedHit], ) -> Result<Vec<HydratedHit>>`

## `crates/contextra-engine/src/search/scope.rs`

### L23 · struct · `Principal` · pub
```rust
pub struct Principal {
    pub tenant: TenantId,
    pub labels: BTreeSet<Box<str>>,
}
```

### L30 · impl · `Principal`
```rust
impl Principal {
    pub fn for_tenant(tenant: TenantId) -> Self
    pub fn allows(&self, doc_labels: &BTreeSet<String>) -> bool
}
```

### L51 · struct · `ScopeOpts` · pub
```rust
pub struct ScopeOpts {
    pub exclude_tainted: bool,
}
```

### L56 · impl · `Default for ScopeOpts`
```rust
impl Default for ScopeOpts {
    fn default() -> Self
}
```

### L66 · struct · `QueryScope` · pub
```rust
pub struct QueryScope {
    pub(crate) seq: CommitSeq,
    pub(crate) tenant: TenantId,
    pub(crate) allowed: RoaringBitmap,
    pub(crate) exclude_tainted: bool,
    pub(crate) view: Arc<CollectionView>,
    pub(crate) gate: Arc<ErasureGate>,
    pub(crate) principal: Principal,
    pub(crate) _pin: SnapshotGuard,
    _reader: ReaderGuard,
}
```

### L79 · impl · `QueryScope`
```rust
impl QueryScope {
    pub(crate) fn build( pin: SnapshotGuard, view: Arc<CollectionView>, filter: Option<&FilterExpr>, principal: &Principal, gate: Arc<ErasureGate>, opts: ScopeOpts, ) -> Result<Self>
    pub fn check_not_expired(&self) -> Result<()>
    pub fn seq(&self) -> CommitSeq
    pub fn tenant(&self) -> TenantId
    pub fn allowed(&self) -> &RoaringBitmap
    pub fn contains_slot(&self, slot: contextra_types::ChunkSlot) -> bool
}
```


## `crates/contextra-engine/src/search/signals.rs`

### L16 · enum · `DegradePolicy` · pub
```rust
pub enum DegradePolicy {
    #[default]
    BestEffortDegrade,
    FailFast,
    RequirePrimarySignal,
}
```

### L28 · struct · `SignalOutput` · pub
```rust
pub struct SignalOutput {
    pub hits: Vec<SignalHit>,
    pub degraded: bool,
}
```

- L35 · pub · `pub fn run_signals_parallel( scope: &QueryScope, query_vector: Option<&[f32]>, query_text: Option<&str>, candidate_k: usize, ) -> (SignalOutput, SignalOutput)`
- L51 · pub · `pub fn run_vector_signal( scope: &QueryScope, query_vector: Option<&[f32]>, candidate_k: usize, ) -> SignalOutput`
- L116 · pub · `pub fn run_text_signal( scope: &QueryScope, query_text: Option<&str>, candidate_k: usize, ) -> SignalOutput`

