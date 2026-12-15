# Crate `contextra-ports`

- Ring: Ring 0 · Reife: beta · Pfad: `crates/contextra-ports`
- Items: 438 (struct 41, enum 21, union 0, trait 38, type 5, impl 50, fn 283)

## `crates/contextra-ports/src/backup.rs`

### L16 · struct · `BackupLease` · pub
```rust
pub struct BackupLease {
    _guard: Box<dyn Send + Sync>,
}
```

### L21 · impl · `BackupLease`
```rust
impl BackupLease {
    pub fn new<G: Send + Sync + 'static>(guard: G) -> Self
}
```

### L30 · impl · `std::fmt::Debug for BackupLease`
```rust
impl std::fmt::Debug for BackupLease {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L38 · struct · `BackupFile` · pub
```rust
pub struct BackupFile {
    pub path: PathBuf,
    pub len: u64,
}
```

### L47 · struct · `BackupSet` · pub
```rust
pub struct BackupSet {
    pub seq: CommitSeq,
    pub store_format: u32,
    pub files: Vec<BackupFile>,
    pub lease: BackupLease,
}
```

### L59 · trait · `BackupSource`
```rust
pub trait BackupSource: Send + Sync {
    fn begin_backup(&self) -> Result<BackupSet>;
}
```

### L64 · impl · `<T: BackupSource + ?Sized> BackupSource for std::sync::Arc<T>`
```rust
impl<T: BackupSource + ?Sized> BackupSource for std::sync::Arc<T> {
    fn begin_backup(&self) -> Result<BackupSet>
}
```


## `crates/contextra-ports/src/checkpoint.rs`

### L9 · trait · `Checkpoint`
```rust
pub trait Checkpoint: Send + Sync + 'static {
    fn take_snapshot<'a>(&'a self, tx: TxId) -> BoxFuture<'a, Result<WorkflowState>>;
    fn restore<'a>(&'a self, state: &'a WorkflowState) -> BoxFuture<'a, Result<()>>;
}
```

### L26 · trait · `CheckpointCoordinator`
```rust
pub trait CheckpointCoordinator: Send + Sync + 'static {
    type Meta: Send + Sync;
    fn create_named_checkpoint( &self, name: &str, collection_id: &str, seq_no: u64, tx_id: TxId, metadata: serde_json::Value, ) -> impl Future<Output = Result<Self::Meta>> + Send;
    fn restore_named_checkpoint( &self, name: &str, ) -> impl Future<Output = Result<Self::Meta>> + Send;
    fn drop_named_checkpoint(&self, name: &str) -> impl Future<Output = Result<()>> + Send;
    fn list_named_checkpoints(&self) -> impl Future<Output = Result<Vec<Self::Meta>>> + Send;
}
```


## `crates/contextra-ports/src/clock.rs`

### L8 · trait · `Clock`
```rust
pub trait Clock: Send + Sync + 'static {
    fn now_unix_nanos(&self) -> u64;
    fn monotonic_nanos(&self) -> u64;
}
```

### L30 · struct · `SystemClock` · pub
```rust
pub struct SystemClock {
    start_instant: Instant,
}
```

### L34 · impl · `SystemClock`
```rust
impl SystemClock {
    pub fn new() -> Self
}
```

### L45 · impl · `Default for SystemClock`
```rust
impl Default for SystemClock {
    fn default() -> Self
}
```

### L51 · impl · `Clock for SystemClock`
```rust
impl Clock for SystemClock {
    fn now_unix_nanos(&self) -> u64
    fn monotonic_nanos(&self) -> u64
}
```

### L71 · impl · `<T: Clock + ?Sized> Clock for Arc<T>`
```rust
impl<T: Clock + ?Sized> Clock for Arc<T> {
    fn now_unix_nanos(&self) -> u64
    fn monotonic_nanos(&self) -> u64
}
```


## `crates/contextra-ports/src/commit_applier.rs`

### L17 · enum · `WalOp` · pub
```rust
pub enum WalOp {
    PutRecord {
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
        slot: ChunkSlot,
        record_bytes: Bytes,
    },
    PutVector {
        tenant: TenantId,
        col: CatalogColId,
        slot: ChunkSlot,
        dim: u32,
        values: Vec<f32>,
    },
    Retire {
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
        slot: ChunkSlot,
    },
    PutManifest {
        tenant: TenantId,
        col: CatalogColId,
        expected_version: Option<u64>,
        doc_key: DocKey,
        manifest_bytes: Bytes,
    },
    KvPut {
        key: Bytes,
        value: Bytes,
    },
    KvDelete {
        key: Bytes,
    },
}
```

### L84 · enum · `StagedOp` · pub
```rust
pub enum StagedOp {
    PutChunk {
        tenant: TenantId,
        col: CatalogColId,
        record_bytes: Bytes,
        vector: Option<(u32, Vec<f32>)>,
    },
    Retire {
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
        slot: ChunkSlot,
    },
    PutManifest {
        tenant: TenantId,
        col: CatalogColId,
        expected_version: Option<u64>,
        doc_key: DocKey,
        manifest_bytes: Bytes,
    },
    KvPut {
        key: Bytes,
        value: Bytes,
    },
    KvDelete {
        key: Bytes,
    },
    DeleteManifest {
        tenant: TenantId,
        col: CatalogColId,
        expected_version: u64,
        doc_key: DocKey,
    },
}
```

### L149 · enum · `CommitRequest` · pub
```rust
pub enum CommitRequest {
    SubmitBatch {
        ops: Vec<StagedOp>,
    },
    CreateCollection {
        tenant: TenantId,
        name: CollectionName,
    },
    BindFingerprint {
        tenant: TenantId,
        col: CatalogColId,
        dim: u32,
        fingerprint_bytes: Bytes,
    },
    CompactCutover {
        tenant: TenantId,
        col: CatalogColId,
        new_gen: GenerationId,
        new_next_slot: u32,
        rewritten_manifests: Vec<(DocKey, Option<u64>, Bytes)>,
        expected_mutation: CommitSeq,
    },
}
```

### L193 · struct · `CommitReceipt` · pub
```rust
pub struct CommitReceipt {
    pub seq: CommitSeq,
    pub slots: Vec<ChunkSlot>,
}
```

### L202 · enum · `CommitOutcome` · pub
```rust
pub enum CommitOutcome {
    Committed(CommitReceipt),
    Rejected(ContextraError),
    DurabilityOutcomeUnknown {
        reason: Box<str>,
    },
}
```

### L214 · impl · `CommitOutcome`
```rust
impl CommitOutcome {
    pub fn into_result(self) -> Result<CommitSeq>
}
```

### L229 · struct · `DurableBatch` · pub
```rust
pub struct DurableBatch {
    pub commit_seq: CommitSeq,
    pub commit_unix_ms: u64,
    pub ops: Vec<WalOp>,
    pub applied_bytes: u64,
}
```

### L242 · struct · `ApplyInvariantViolation` · pub
```rust
pub struct ApplyInvariantViolation {
    pub seq: CommitSeq,
    pub op_index: usize,
    pub reason: Box<str>,
}
```

### L253 · struct · `FrozenCollectionView` · pub
```rust
pub struct FrozenCollectionView {
    pub tenant: TenantId,
    pub col: CatalogColId,
    pub gen: GenerationId,
    pub next_slot: u32,
    pub vectors: Vec<(ChunkSlot, u32, Vec<f32>)>,
    pub text_postings: Vec<(String, Vec<(ChunkSlot, u32)>)>,
    pub doc_lengths: Vec<(ChunkSlot, u32)>,
    pub vis_entries: Vec<(ChunkSlot, CommitSeq, Option<CommitSeq>)>,
    pub hnsw_snapshot: Option<(u32, Bytes)>,
    pub text_analyzer_fp: Option<u64>,
}
```

### L278 · struct · `FrozenViews` · pub
```rust
pub struct FrozenViews {
    pub seq: CommitSeq,
    pub collections: Vec<FrozenCollectionView>,
}
```

### L367 · trait · `CommitApplier`
```rust
pub trait CommitApplier: Send + Sync {
    fn apply_batch(&self, batch: &DurableBatch) -> std::result::Result<(), ApplyInvariantViolation>;
    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews>;
    fn freeze_delta(&self, _since: CommitSeq, seq: CommitSeq) -> Result<FrozenViews>
    fn restore(&self, views: &FrozenViews) -> Result<()>;
}
```

### L413 · struct · `NoopCommitApplier` · pub
```rust
pub struct NoopCommitApplier {
    applied_seq: AtomicU64,
}
```

### L425 · impl · `CommitApplier for NoopCommitApplier`
```rust
impl CommitApplier for NoopCommitApplier {
    fn apply_batch( &self, batch: &DurableBatch, ) -> std::result::Result<(), ApplyInvariantViolation>
    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews>
    fn restore(&self, views: &FrozenViews) -> Result<()>
}
```


## `crates/contextra-ports/src/embedding.rs`

### L7 · struct · `ContextSegment` · pub
```rust
pub struct ContextSegment<'a> {
    pub chunk_id: u64,
    pub text: &'a str,
    pub model_fingerprint: Option<&'a ModelFingerprint>,
    pub rope_offset: Option<usize>,
}
```

### L18 · impl · `<'a> ContextSegment<'a>`
```rust
impl<'a> ContextSegment<'a> {
    pub fn new(chunk_id: u64, text: &'a str) -> Self
    pub fn with_fingerprint(mut self, fingerprint: &'a ModelFingerprint) -> Self
    pub fn with_rope_offset(mut self, offset: usize) -> Self
}
```

### L43 · trait · `TextEmbeddingEngine`
```rust
pub trait TextEmbeddingEngine: Send + Sync + 'static {
    fn embed<'a>(&'a self, text: &'a str) -> BoxFuture<'a, crate::Result<Vec<f32>>>;
    fn embed_batch<'a>( &'a self, texts: &'a [&'a str], ) -> BoxFuture<'a, crate::Result<Vec<Vec<f32>>>>
}
```

### L65 · enum · `EmbeddingError` · pub
```rust
pub enum EmbeddingError {
    #[error("Provider unavailable: {0}")]
    Unavailable(String),
    #[error("Embedding failed: {0}")]
    ComputationFailed(String),
    #[error("Input too long: {len} tokens, max {max}")]
    InputTooLong {
        len: usize,
        max: usize,
    },
}
```

### L83 · trait · `EmbeddingProvider`
```rust
pub trait EmbeddingProvider: Send + Sync + 'static {
    fn provider_name(&self) -> &str;
    fn embed<'a>(&'a self, text: &'a str) -> BoxFuture<'a, Result<Vec<f32>, EmbeddingError>>;
    fn embedding_dim(&self) -> usize;
    fn embed_batch<'a>( &'a self, texts: &'a [&'a str], ) -> BoxFuture<'a, Result<Vec<Vec<f32>>, EmbeddingError>>
}
```

### L122 · trait · `TextGenerator`
```rust
pub trait TextGenerator: Send + Sync + 'static {
    fn generate_text<'a>(&'a self, prompt: &'a str) -> BoxFuture<'a, crate::Result<String>>;
}
```

### L128 · trait · `LlmTextGenerator`
```rust
pub trait LlmTextGenerator: Send + Sync + 'static {
    fn generate<'a>(&'a self, prompt: &'a str) -> BoxFuture<'a, crate::Result<String>>;
    fn generate_with_context<'a>( &'a self, tenant: TenantId, segments: &'a [ContextSegment<'a>], ) -> BoxFuture<'a, crate::Result<String>>
}
```

### L153 · trait · `LlmTextGeneratorStreaming`
```rust
pub trait LlmTextGeneratorStreaming: LlmTextGenerator {
    fn generate_stream<'a>( &'a self, prompt: &'a str, ) -> super::BoxStream<'a, crate::Result<String>>;
}
```

### L162 · impl · `<T: EmbeddingProvider> TextEmbeddingEngine for T`
```rust
impl<T: EmbeddingProvider> TextEmbeddingEngine for T {
    fn embed<'a>(&'a self, text: &'a str) -> BoxFuture<'a, crate::Result<Vec<f32>>>
    fn embed_batch<'a>( &'a self, texts: &'a [&'a str], ) -> BoxFuture<'a, crate::Result<Vec<Vec<f32>>>>
}
```


## `crates/contextra-ports/src/erasure.rs`

### L23 · enum · `KeyPattern` · pub
```rust
pub enum KeyPattern {
    Prefix(Vec<u8>),
    Exact(Vec<u8>),
}
```

### L30 · impl · `KeyPattern`
```rust
impl KeyPattern {
    pub fn bytes(&self) -> &[u8]
    pub fn matches(&self, raw_key: &[u8]) -> bool
    fn kind_tag(&self) -> u8
}
```

### L54 · impl · `fmt::Debug for KeyPattern`
```rust
impl fmt::Debug for KeyPattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L66 · enum · `Verdict` · pub
```rust
pub enum Verdict {
    In,
    Out,
}
```

### L73 · impl · `Verdict`
```rust
impl Verdict {
    const fn tag(self) -> u8
}
```

### L89 · struct · `KeyScope` · pub
```rust
pub struct KeyScope {
    rules: Vec<(KeyPattern, Verdict)>,
}
```

### L95 · struct · `UngepruefterKeyScope` · privat
```rust
struct UngepruefterKeyScope {
    rules: Vec<(KeyPattern, Verdict)>,
}
```

### L99 · impl · `TryFrom<UngepruefterKeyScope> for KeyScope`
```rust
impl TryFrom<UngepruefterKeyScope> for KeyScope {
    type Error = ErasureError;
    fn try_from(roh: UngepruefterKeyScope) -> Result<Self, Self::Error>
}
```

### L107 · impl · `KeyScope`
```rust
impl KeyScope {
    pub fn new(mut rules: Vec<(KeyPattern, Verdict)>) -> Result<Self, ErasureError>
    pub fn contains(&self, raw_key: &[u8]) -> bool
    pub fn rules(&self) -> &[(KeyPattern, Verdict)]
    pub fn could_overlap_range(&self, min: &[u8], max: &[u8]) -> bool
}
```

### L214 · impl · `fmt::Debug for KeyScope`
```rust
impl fmt::Debug for KeyScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L223 · enum · `DocScope` · pub
```rust
pub enum DocScope {
    Set {
        tenant: TenantId,
        collection: String,
        docs: BTreeSet<DocId>,
    },
    Collection {
        tenant: TenantId,
        collection: String,
    },
    Tenant {
        tenant: TenantId,
    },
}
```

### L247 · impl · `DocScope`
```rust
impl DocScope {
    fn tag(&self) -> u8
}
```

### L257 · impl · `fmt::Debug for DocScope`
```rust
impl fmt::Debug for DocScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

- L280 · privat · `fn push_u32_len_bytes(hasher: &mut blake3::Hasher, bytes: &[u8])`
- L290 · pub · `pub fn compute_plan_hash( target: &EraseTarget, keys: &KeyScope, docs: &[DocScope], unprovenanced: u64, ) -> [u8; 32]`
### L344 · struct · `ResolvedScope` · pub
```rust
pub struct ResolvedScope {
    pub id: ErasureId,
    pub target_kind: TargetKind,
    pub keys: KeyScope,
    pub docs: Vec<DocScope>,
    pub plan_hash: [u8; 32],
    pub unprovenanced: u64,
    #[serde(default)]
    pub expected_layers: Vec<WitnessLayer>,
}
```

### L362 · impl · `ResolvedScope`
```rust
impl ResolvedScope {
    pub fn new( id: ErasureId, target_kind: TargetKind, target: &EraseTarget, keys: KeyScope, mut docs: Vec<DocScope>, unprovenanced: u64, ) -> Self
    pub fn with_expected_layers(mut self, expected_layers: Vec<WitnessLayer>) -> Self
}
```

### L393 · impl · `fmt::Debug for ResolvedScope`
```rust
impl fmt::Debug for ResolvedScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L408 · enum · `IoClass` · pub
```rust
pub enum IoClass {
    Interactive,
    Erase,
    Compaction,
}
```

### L419 · enum · `PressureHint` · pub
```rust
pub enum PressureHint {
    Normal,
    Elevated,
    Critical,
}
```

### L429 · trait · `IoBudget`
```rust
pub trait IoBudget: Send + Sync {
    fn acquire<'a>(&'a self, class: IoClass, bytes: u64) -> BoxFuture<'a, Result<(), ErasureError>>;
    fn pressure(&self) -> PressureHint;
}
```

### L449 · trait · `ProgressSink`
```rust
pub trait ProgressSink: Send + Sync {
    fn record<'a>( &'a self, layer: &'a WitnessLayer, p: &'a LayerProgress, ) -> BoxFuture<'a, Result<(), ErasureError>>;
}
```

### L464 · trait · `Cancel`
```rust
pub trait Cancel: Send + Sync {
    fn is_cancelled(&self) -> bool;
    fn cancelled(&self) -> BoxFuture<'_, ()>;
}
```

### L483 · struct · `PurgeCx` · pub
```rust
pub struct PurgeCx<'a> {
    pub erasure_id: ErasureId,
    pub clock: &'a dyn Clock,
    pub cancel: &'a dyn Cancel,
    pub budget: &'a dyn IoBudget,
    pub cursor: Option<Cursor>,
    pub reader: &'a dyn PrivilegedRead,
    pub progress: &'a dyn ProgressSink,
    pub max_units: usize,
}
```

### L507 · trait · `PrivilegedRead`
```rust
pub trait PrivilegedRead: Send + Sync {
    fn get<'a>(&'a self, raw_key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>, ErasureError>>;
    fn scan_prefix<'a>( &'a self, prefix: &'a [u8], after: Option<&'a [u8]>, limit: usize, ) -> BoxFuture<'a, Result<Vec<(Bytes, Bytes)>, ErasureError>>;
}
```

### L534 · struct · `PurgeOutcome` · pub
```rust
pub struct PurgeOutcome {
    pub progress: LayerProgress,
    pub units_committed: u64,
    pub bytes_freed: u64,
}
```

### L546 · struct · `LayerError` · pub
```rust
pub struct LayerError {
    pub kind: LayerErrorKind,
    pub layer: WitnessLayer,
    pub detail: &'static str,
}
```

### L555 · impl · `From<LayerError> for ErasureError`
```rust
impl From<LayerError> for ErasureError {
    fn from(err: LayerError) -> Self
}
```

### L565 · trait · `ErasureLayer`
```rust
pub trait ErasureLayer: Send + Sync {
    fn layer(&self) -> WitnessLayer;
    fn on_gate<'a>(&'a self, s: &'a ResolvedScope) -> BoxFuture<'a, Result<(), LayerError>>;
    fn purge<'a>( &'a self, s: &'a ResolvedScope, cx: &'a PurgeCx<'a>, ) -> BoxFuture<'a, Result<PurgeOutcome, LayerError>>;
    fn scanner(&self) -> &dyn LayerScanner;
}
```

### L606 · struct · `EraseRequest` · pub
```rust
pub struct EraseRequest {
    pub id: ErasureId,
    pub target: EraseTarget,
    pub reason: ErasureReason,
    pub policy: ErasurePolicy,
}
```

### L619 · struct · `AcceptReceipt` · pub
```rust
pub struct AcceptReceipt {
    pub id: ErasureId,
    pub existing: bool,
}
```

### L628 · struct · `GateReceipt` · pub
```rust
pub struct GateReceipt {
    pub id: ErasureId,
    pub gated_seq: Seq,
    pub epoch: u64,
}
```

### L639 · struct · `SealReceipt` · pub
```rust
pub struct SealReceipt {
    pub id: ErasureId,
    pub guarantee: Guarantee,
    pub exceptions: Vec<ErasureException>,
}
```

### L650 · struct · `JobView` · pub
```rust
pub struct JobView {
    pub id: ErasureId,
    pub state: ErasureState,
    pub scope: Arc<ResolvedScope>,
    pub layers_done: Vec<WitnessLayer>,
    pub attempt: u32,
}
```

### L664 · trait · `ErasureKernel`
```rust
pub trait ErasureKernel: Send + Sync {
    fn accept<'a>( &'a self, req: &'a EraseRequest, plan: &'a ResolvedScope, ) -> BoxFuture<'a, Result<AcceptReceipt, ErasureError>>;
    fn publish_gate<'a>( &'a self, id: ErasureId, ) -> BoxFuture<'a, Result<GateReceipt, ErasureError>>;
    fn purge_store<'a>( &'a self, id: ErasureId, cx: &'a PurgeCx<'a>, ) -> BoxFuture<'a, Result<PurgeOutcome, ErasureError>>;
    fn record_layer<'a>( &'a self, id: ErasureId, layer: &'a WitnessLayer, p: &'a LayerProgress, ) -> BoxFuture<'a, Result<(), ErasureError>>;
    fn seal<'a>( &'a self, id: ErasureId, w: &'a [LayerWitness], ) -> BoxFuture<'a, Result<SealReceipt, ErasureError>>;
    fn complete<'a>(&'a self, id: ErasureId) -> BoxFuture<'a, Result<(), ErasureError>>;
    fn fail<'a>( &'a self, id: ErasureId, layer: Option<&'a WitnessLayer>, kind: LayerErrorKind, ) -> BoxFuture<'a, Result<ErasureState, ErasureError>>;
    fn open_jobs(&self) -> Vec<JobView>;
    fn status(&self, id: ErasureId) -> Option<ErasureStatus>;
    fn privileged_reader(&self, id: ErasureId) -> Result<Arc<dyn PrivilegedRead>, ErasureError>;
    fn gate(&self) -> Arc<dyn ReadGate>;
    fn store_scanners(&self) -> Vec<Arc<dyn LayerScanner>>;
    fn begin_purge<'a>(&'a self, id: ErasureId) -> BoxFuture<'a, Result<(), ErasureError>>;
}
```


## `crates/contextra-ports/src/gate.rs`

### L14 · enum · `GateDecision` · pub
```rust
pub enum GateDecision {
    Open,
    Restricted,
    Erased,
}
```

### L23 · impl · `GateDecision`
```rust
impl GateDecision {
    pub const fn is_blocked(self) -> bool
}
```

### L32 · enum · `RangeGate` · pub
```rust
pub enum RangeGate {
    EntirelyOpen,
    Partial,
    EntirelyBlocked,
}
```

### L43 · enum · `DiscardRule` · pub
```rust
pub enum DiscardRule {
    Keep,
    MayDrop,
}
```

### L66 · trait · `ReadGate`
```rust
pub trait ReadGate: Send + Sync {
    fn is_active(&self) -> bool;
    fn epoch(&self) -> u64;
    fn check(&self, raw_key: &[u8]) -> GateDecision;
    fn check_version(&self, raw_key: &[u8], version_seq: Seq) -> GateDecision;
    fn check_prefix(&self, prefix: &[u8]) -> RangeGate;
    fn discard_rule(&self, raw_key: &[u8], version_seq: Seq) -> DiscardRule;
    fn check_doc(&self, tenant: TenantId, collection: &str, doc: DocId) -> GateDecision;
    fn gated_seq(&self, raw_key: &[u8]) -> Option<Seq>;
}
```

### L136 · impl · `<T: ReadGate + ?Sized> ReadGate for Arc<T>`
```rust
impl<T: ReadGate + ?Sized> ReadGate for Arc<T> {
    fn is_active(&self) -> bool
    fn epoch(&self) -> u64
    fn check(&self, raw_key: &[u8]) -> GateDecision
    fn check_version(&self, raw_key: &[u8], version_seq: Seq) -> GateDecision
    fn check_prefix(&self, prefix: &[u8]) -> RangeGate
    fn discard_rule(&self, raw_key: &[u8], version_seq: Seq) -> DiscardRule
    fn check_doc(&self, tenant: TenantId, collection: &str, doc: DocId) -> GateDecision
    fn gated_seq(&self, raw_key: &[u8]) -> Option<Seq>
}
```


## `crates/contextra-ports/src/graph_index.rs`

### L19 · trait · `SourceScope`
```rust
pub trait SourceScope: Send + Sync {
    fn allows(&self, source: Option<DocId>) -> bool;
}
```

### L27 · struct · `AllSources` · pub
```rust
pub struct AllSources;
```

### L29 · impl · `SourceScope for AllSources`
```rust
impl SourceScope for AllSources {
    fn allows(&self, _source: Option<DocId>) -> bool
}
```

### L37 · struct · `AllowedSources` · pub
```rust
pub struct AllowedSources(pub BTreeSet<DocId>);
```

### L39 · impl · `SourceScope for AllowedSources`
```rust
impl SourceScope for AllowedSources {
    fn allows(&self, source: Option<DocId>) -> bool
}
```

### L50 · trait · `GraphIndex`
```rust
pub trait GraphIndex: Send + Sync + 'static {
    fn traverse_at( &self, start_node: EntityId, max_hops: usize, scope: &dyn SourceScope, ) -> Result<Vec<(EntityId, f32)>>;
    fn multi_traverse_at( &self, start_nodes: &[EntityId], max_hops: usize, scope: &dyn SourceScope, ) -> Result<Vec<(EntityId, f32)>>
    fn personalized_page_rank_at( &self, seed_nodes: &[EntityId], config: &PprConfig, scope: &dyn SourceScope, ) -> Result<Vec<(EntityId, f32)>>;
    fn stats(&self) -> Result<GraphIndexStats>;
}
```

### L100 · struct · `GraphIndexStats` · pub
```rust
pub struct GraphIndexStats {
    pub num_entities: usize,
    pub num_edges: usize,
    pub memory_usage_bytes: usize,
}
```


## `crates/contextra-ports/src/id_gen.rs`

### L7 · trait · `IdGen`
```rust
pub trait IdGen: Send + Sync + 'static {
    fn next_id(&self) -> u64;
}
```

### L21 · struct · `SequentialIdGen` · pub
```rust
pub struct SequentialIdGen {
    next: AtomicU64,
}
```

### L25 · impl · `SequentialIdGen`
```rust
impl SequentialIdGen {
    pub fn new(start: u64) -> Self
}
```

### L34 · impl · `Default for SequentialIdGen`
```rust
impl Default for SequentialIdGen {
    fn default() -> Self
}
```

### L40 · impl · `IdGen for SequentialIdGen`
```rust
impl IdGen for SequentialIdGen {
    fn next_id(&self) -> u64
}
```

### L46 · impl · `<T: IdGen + ?Sized> IdGen for Arc<T>`
```rust
impl<T: IdGen + ?Sized> IdGen for Arc<T> {
    fn next_id(&self) -> u64
}
```


## `crates/contextra-ports/src/lib.rs`

### L34 · type · `BoxFuture` · pub
```rust
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
```

### L37 · type · `BoxStream` · pub
```rust
pub type BoxStream<'a, T> = Pin<Box<dyn futures_util::stream::Stream<Item = T> + Send + 'a>>;
```


## `crates/contextra-ports/src/lifecycle.rs`

### L14 · struct · `GroundingAssessment` · pub
```rust
pub struct GroundingAssessment {
    pub score: f32,
    pub is_grounded: bool,
    pub reason: Option<String>,
}
```

### L24 · trait · `GroundingValidator`
```rust
pub trait GroundingValidator: Send + Sync {
    fn validate_grounding<'a>( &'a self, response: &'a str, context_chunks: &'a [ContextChunk], ) -> BoxFuture<'a, Result<GroundingAssessment>>;
}
```

### L38 · trait · `ResponseGroundingValidator`
```rust
pub trait ResponseGroundingValidator: Send + Sync {
    fn score_grounding(&self, response: &str, sources: &[&str]) -> Result<f32>;
}
```

### L51 · trait · `ContextPreparer`
```rust
pub trait ContextPreparer: Send + Sync {
    fn prepare_context( &self, chunks: Vec<ContextChunk>, budget: &TokenBudget, relevance_threshold: f32, ) -> Result<ContextWindow>;
}
```


## `crates/contextra-ports/src/metrics.rs`

### L19 · trait · `MetricsSink`
```rust
pub trait MetricsSink: Send + Sync + 'static {
    fn record_counter(&self, name: &str, value: u64, labels: &[(&str, &str)]);
    fn record_gauge(&self, name: &str, value: f64, labels: &[(&str, &str)]);
    fn record_histogram(&self, name: &str, value: f64, labels: &[(&str, &str)]);
}
```

### L47 · struct · `NoopMetricsSink` · pub
```rust
pub struct NoopMetricsSink;
```

### L49 · impl · `MetricsSink for NoopMetricsSink`
```rust
impl MetricsSink for NoopMetricsSink {
    fn record_counter(&self, _name: &str, _value: u64, _labels: &[(&str, &str)])
    fn record_gauge(&self, _name: &str, _value: f64, _labels: &[(&str, &str)])
    fn record_histogram(&self, _name: &str, _value: f64, _labels: &[(&str, &str)])
}
```

### L59 · struct · `MetricKey` · pub
```rust
pub struct MetricKey {
    pub name: String,
    pub labels: Vec<(String, String)>,
}
```

### L66 · impl · `MetricKey`
```rust
impl MetricKey {
    pub fn new(name: impl Into<String>, labels: &[(&str, &str)]) -> Self
}
```

### L83 · struct · `HistogramSnapshot` · pub
```rust
pub struct HistogramSnapshot {
    pub sum: f64,
    pub count: u64,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub buckets: BTreeMap<String, u64>,
}
```

### L99 · struct · `MetricSnapshot` · pub
```rust
pub struct MetricSnapshot {
    pub counters: BTreeMap<MetricKey, u64>,
    pub gauges: BTreeMap<MetricKey, f64>,
    pub histograms: BTreeMap<MetricKey, HistogramSnapshot>,
}
```

### L109 · struct · `HistogramState` · privat
```rust
struct HistogramState {
    sum: f64,
    count: u64,
    min: Option<f64>,
    max: Option<f64>,
    b_1ms: u64,
    b_5ms: u64,
    b_10ms: u64,
    b_50ms: u64,
    b_100ms: u64,
    b_500ms: u64,
    b_1s: u64,
    b_5s: u64,
    b_10s: u64,
    b_inf: u64,
}
```

### L126 · impl · `HistogramState`
```rust
impl HistogramState {
    fn observe(&mut self, val: f64)
    fn snapshot(&self) -> HistogramSnapshot
}
```

### L183 · struct · `InMemoryMetricsSink` · pub
```rust
pub struct InMemoryMetricsSink {
    counters: RwLock<BTreeMap<MetricKey, Arc<AtomicU64>>>,
    gauges: RwLock<BTreeMap<MetricKey, f64>>,
    histograms: RwLock<BTreeMap<MetricKey, HistogramState>>,
}
```

### L189 · impl · `InMemoryMetricsSink`
```rust
impl InMemoryMetricsSink {
    pub fn new() -> Self
    pub fn snapshot(&self) -> MetricSnapshot
}
```

### L229 · impl · `MetricsSink for InMemoryMetricsSink`
```rust
impl MetricsSink for InMemoryMetricsSink {
    fn record_counter(&self, name: &str, value: u64, labels: &[(&str, &str)])
    fn record_gauge(&self, name: &str, value: f64, labels: &[(&str, &str)])
    fn record_histogram(&self, name: &str, value: f64, labels: &[(&str, &str)])
}
```

### L272 · impl · `<T: MetricsSink + ?Sized> MetricsSink for Arc<T>`
```rust
impl<T: MetricsSink + ?Sized> MetricsSink for Arc<T> {
    fn record_counter(&self, name: &str, value: u64, labels: &[(&str, &str)])
    fn record_gauge(&self, name: &str, value: f64, labels: &[(&str, &str)])
    fn record_histogram(&self, name: &str, value: f64, labels: &[(&str, &str)])
}
```


## `crates/contextra-ports/src/observability.rs`

### L10 · trait · `DriftStatusProvider`
```rust
pub trait DriftStatusProvider: Send + Sync {
    fn overall_drift_status(&self) -> String;
}
```


## `crates/contextra-ports/src/observer.rs`

### L17 · enum · `ObservedPhase` · pub
```rust
pub enum ObservedPhase {
    Gated,
    Completed,
    Restricted,
    Lifted,
}
```

### L30 · struct · `ErasureEvent` · pub
```rust
pub struct ErasureEvent {
    pub id: ErasureId,
    pub target_kind: TargetKind,
    pub phase: ObservedPhase,
    pub at: Timestamp,
}
```

### L43 · enum · `ObserverError` · pub
```rust
pub enum ObserverError {
    #[error("transient delivery failure: {0}")]
    Transient(String),
    #[error("permanent delivery failure: {0}")]
    Permanent(String),
    #[error("observer delivery timed out")]
    Timeout,
}
```

### L60 · trait · `ErasureObserver`
```rust
pub trait ErasureObserver: Send + Sync + 'static {
    fn on_erased( &self, ev: ErasureEvent, ) -> BoxFuture<'static, std::result::Result<(), ObserverError>>;
}
```

### L76 · impl · `<T: ErasureObserver + ?Sized> ErasureObserver for Arc<T>`
```rust
impl<T: ErasureObserver + ?Sized> ErasureObserver for Arc<T> {
    fn on_erased( &self, ev: ErasureEvent, ) -> BoxFuture<'static, std::result::Result<(), ObserverError>>
}
```

### L85 · impl · `fmt::Display for ObservedPhase`
```rust
impl fmt::Display for ObservedPhase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```


## `crates/contextra-ports/src/policy.rs`

### L5 · enum · `EgressDecision` · pub
```rust
pub enum EgressDecision {
    Allow,
    Redact(String),
    Deny(String),
}
```

### L15 · trait · `EgressPolicy`
```rust
pub trait EgressPolicy: Send + Sync {
    fn evaluate(&self, ctx: &contextra_types::RequestContext, payload: &str) -> EgressDecision;
}
```


## `crates/contextra-ports/src/reranker.rs`

### L7 · trait · `Reranker`
```rust
pub trait Reranker: Send + Sync {
    fn rerank<'a>( &'a self, query: &'a str, candidates: &'a [String], ) -> BoxFuture<'a, Result<Vec<RerankResult>>>;
    fn record_implicit_feedback(&self, _results: &[RerankResult], _implicit_relevant_k: usize)
    fn rerank_deadline_ms(&self) -> Option<u64>
}
```


## `crates/contextra-ports/src/rng.rs`

### L12 · trait · `Rng`
```rust
pub trait Rng: Send + Sync + 'static {
    fn next_u64(&self) -> u64;
    fn fill_bytes(&self, dest: &mut [u8]);
    fn next_unit_f64(&self) -> f64;
}
```

### L49 · struct · `SeededRng` · pub
```rust
pub struct SeededRng {
    state: AtomicU64,
}
```

### L55 · impl · `SeededRng`
```rust
impl SeededRng {
    pub fn new(seed: u64) -> Self
    pub fn from_entropy() -> Self
}
```

### L90 · impl · `Rng for SeededRng`
```rust
impl Rng for SeededRng {
    fn next_u64(&self) -> u64
    fn fill_bytes(&self, mut dest: &mut [u8])
    fn next_unit_f64(&self) -> f64
}
```

### L125 · impl · `<T: Rng + ?Sized> Rng for Arc<T>`
```rust
impl<T: Rng + ?Sized> Rng for Arc<T> {
    fn next_u64(&self) -> u64
    fn fill_bytes(&self, dest: &mut [u8])
    fn next_unit_f64(&self) -> f64
}
```


## `crates/contextra-ports/src/scanner/layer.rs`

### L12 · enum · `WitnessLayer` · pub
```rust
pub enum WitnessLayer {
    LsmMemtable,
    SsTableAllLevels,
    HnswIndex,
    WalAllSegments,
    CsrGraph,
    EmbeddingCache,
    TextSegments,
    VectorSegments,
    Checkpoints,
    Quarantine,
    Custom(String),
}
```

### L39 · enum · `MeasureKind` · pub
```rust
pub enum MeasureKind {
    Complete,
    Sample {
        n: u64,
        total: u64,
    },
    Declared,
    NotMeasured,
}
```

### L60 · impl · `WitnessLayer`
```rust
impl WitnessLayer {
    pub fn text() -> Self
    pub fn checkpoints() -> Self
    pub fn as_str(&self) -> &str
}
```

### L89 · impl · `From<&str> for WitnessLayer`
```rust
impl From<&str> for WitnessLayer {
    fn from(s: &str) -> Self
}
```

### L107 · impl · `From<String> for WitnessLayer`
```rust
impl From<String> for WitnessLayer {
    fn from(s: String) -> Self
}
```

### L115 · enum · `ScanTechnique` · pub
```rust
pub enum ScanTechnique {
    Structural,
    DecryptedView,
    IndexIntrospection,
    NeedleScan,
    NotMeasured(String),
    FeatureDisabled,
}
```


## `crates/contextra-ports/src/scanner/mod.rs`

### L52 · trait · `LayerScanner`
```rust
pub trait LayerScanner: Send + Sync {
    fn layer(&self) -> WitnessLayer;
    fn scan_units( &self, session: &mut ScanSession, ctx: &crate::RequestContext, scope: &crate::erasure::ResolvedScope, ) -> Result<()>;
    fn scan( &self, ctx: &contextra_types::RequestContext, scope: &crate::erasure::ResolvedScope, technique: ScanTechnique, clock: &dyn Clock, ) -> Result<LayerWitness>
}
```


## `crates/contextra-ports/src/scanner/session.rs`

### L15 · struct · `ScanSession` · pub
```rust
pub struct ScanSession {
    layer: WitnessLayer,
    plan_hash: [u8; 32],
    technique: ScanTechnique,
    scanned: u64,
    remaining: u64,
    control_matches: u64,
    unit_hashes: Vec<[u8; 32]>,
}
```

### L25 · impl · `ScanSession`
```rust
impl ScanSession {
    pub(crate) fn begin( layer: WitnessLayer, plan_hash: [u8; 32], technique: ScanTechnique, ) -> Self
    pub fn record_unit(&mut self, unit_hash: [u8; 32], is_live_residual: bool)
    pub fn record_control_match(&mut self)
    pub(crate) fn finish(mut self, clock: &dyn Clock) -> Result<LayerWitness>
}
```


## `crates/contextra-ports/src/scanner/witness.rs`

### L17 · struct · `LayerWitness` · pub
```rust
pub struct LayerWitness {
    layer: WitnessLayer,
    scanned: u64,
    remaining: u64,
    technique: ScanTechnique,
    measure_kind: MeasureKind,
    method: ScanMethod,
    digest: [u8; 32],
    measured_at: u64,
}
```

### L28 · impl · `LayerWitness`
```rust
impl LayerWitness {
    pub(crate) fn new( layer: WitnessLayer, scanned: u64, remaining: u64, technique: ScanTechnique, digest: [u8; 32], measured_at: u64, ) -> Self
    pub fn layer(&self) -> &str
    pub fn witness_layer(&self) -> &WitnessLayer
    pub fn scanned(&self) -> u64
    pub fn remaining(&self) -> u64
    pub fn technique(&self) -> &ScanTechnique
    pub fn measure_kind(&self) -> MeasureKind
    pub fn method(&self) -> &ScanMethod
    pub fn digest(&self) -> &[u8; 32]
    pub fn measured_at(&self) -> u64
}
```


## `crates/contextra-ports/src/storage.rs`

### L11 · struct · `StorageStats` · pub
```rust
pub struct StorageStats {
    pub num_segments: usize,
    pub total_size_bytes: u64,
    pub memtable_size_bytes: u64,
}
```

### L22 · type · `KvPair` · pub
```rust
pub type KvPair = (Bytes, Bytes);
```

### L39 · trait · `StorageEngine`
```rust
pub trait StorageEngine: Send + Sync + 'static {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>>>;
    fn get_at_seq<'a>(&'a self, key: &'a [u8], seq: u64) -> BoxFuture<'a, Result<Option<Bytes>>>;
    fn multi_get_at<'a>( &'a self, keys: &'a [&'a [u8]], seq: u64, ) -> BoxFuture<'a, Result<Vec<Option<Bytes>>>>
    fn get_tracked<'a>( &'a self, _tx_id: TxId, key: &'a [u8], ) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn get_at_seq_tracked<'a>( &'a self, _tx_id: TxId, key: &'a [u8], seq: u64, ) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn scan_prefix_tracked<'a>( &'a self, _tx_id: TxId, prefix: &'a [u8], ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn supports_ssi_tracking(&self) -> bool
    fn put<'a>(&'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>>;
    fn put_if_absent<'a>( &'a self, _tx_id: TxId, _key: &'a [u8], _value: &'a [u8], ) -> BoxFuture<'a, Result<bool>>
    fn put_batch<'a>(&'a self, tx_id: TxId, entries: &'a [KvPair]) -> BoxFuture<'a, Result<()>>
    fn delete<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>>;
    fn delete_many<'a>(&'a self, tx_id: TxId, keys: Vec<Vec<u8>>) -> BoxFuture<'a, Result<u64>>
    fn delete_prefix<'a>(&'a self, tx_id: TxId, prefix: &'a [u8]) -> BoxFuture<'a, Result<u64>>
    fn commit<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>;
    fn rollback<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>;
    fn rollback_to_tx<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>;
    fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>>;
    fn stats<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>>;
    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>>;
    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>>;
    fn pin_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>;
    fn unpin_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>;
    fn scan_prefix<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<KvPair>>>;
    fn scan_prefix_bounded<'a>( &'a self, prefix: &'a [u8], limit: usize, cursor: Option<&'a [u8]>, ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>
    fn scan_prefix_at<'a>( &'a self, _prefix: &'a [u8], _seq_no: u64, ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn scan<'a>( &'a self, start: std::ops::Bound<&'a [u8]>, end: std::ops::Bound<&'a [u8]>, limit: Option<usize>, ) -> BoxFuture<'a, Result<Vec<KvPair>>>;
    fn scan_bounded<'a>( &'a self, _start: std::ops::Bound<&'a [u8]>, _end: std::ops::Bound<&'a [u8]>, _limit: usize, _cursor: Option<&'a [u8]>, ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>
}
```


## `crates/contextra-ports/src/text_index.rs`

### L16 · trait · `SegmentSynthesizer`
```rust
pub trait SegmentSynthesizer: Send + Sync {
    fn synthesize_segment<'a>( &'a self, segment_texts: &'a [&'a str], ) -> BoxFuture<'a, Result<String>>;
    fn model_id(&self) -> &str;
}
```

### L34 · trait · `SyncTextIndex`
```rust
pub trait SyncTextIndex: Send + Sync + 'static {
    fn search_slots( &self, query: &str, k: usize, allowed: &dyn Fn(crate::ChunkSlot) -> bool, ) -> Result<Vec<(crate::ChunkSlot, f64)>>;
    fn stats(&self) -> TextIndexStats;
}
```

### L50 · impl · `<T: SyncTextIndex + ?Sized> SyncTextIndex for std::sync::Arc<T>`
```rust
impl<T: SyncTextIndex + ?Sized> SyncTextIndex for std::sync::Arc<T> {
    fn search_slots( &self, query: &str, k: usize, allowed: &dyn Fn(crate::ChunkSlot) -> bool, ) -> Result<Vec<(crate::ChunkSlot, f64)>>
    fn stats(&self) -> TextIndexStats
}
```

### L67 · struct · `TextIndexStats` · pub
```rust
pub struct TextIndexStats {
    pub num_documents: usize,
    pub num_tokens: usize,
    pub memory_usage_bytes: usize,
}
```

### L80 · trait · `TextIndex`
```rust
pub trait TextIndex: Send + Sync + 'static {
    fn search( &self, query: &str, k: usize, ) -> impl Future<Output = Result<Vec<ScoredDocument>>> + Send;
    fn search_at( &self, query: &str, k: usize, seq_no: u64, ) -> impl Future<Output = Result<Vec<ScoredDocument>>> + Send
    fn insert(&self, tx: TxId, id: DocId, text: &str) -> impl Future<Output = Result<()>> + Send;
    fn delete(&self, tx: TxId, id: DocId) -> impl Future<Output = Result<()>> + Send;
    fn commit(&self, tx: TxId) -> impl Future<Output = Result<()>> + Send;
    fn rollback(&self, tx: TxId) -> impl Future<Output = Result<()>> + Send;
    fn rollback_to_tx(&self, tx_id: TxId) -> impl Future<Output = Result<()>> + Send;
    fn last_tx_id(&self) -> impl Future<Output = Result<TxId>> + Send;
    fn len(&self) -> impl Future<Output = usize> + Send;
    fn is_empty(&self) -> impl Future<Output = bool> + Send
    fn stats(&self) -> impl Future<Output = Result<TextIndexStats>> + Send;
}
```


## `crates/contextra-ports/src/vector_index.rs`

### L16 · enum · `VectorDeleteMode` · pub
```rust
pub enum VectorDeleteMode {
    SynchronousRepair,
    BackgroundRepair,
}
```

### L23 · impl · `Default for VectorDeleteMode`
```rust
impl Default for VectorDeleteMode {
    fn default() -> Self
}
```

### L31 · struct · `VectorIndexStats` · pub
```rust
pub struct VectorIndexStats {
    pub num_vectors: usize,
    pub memory_usage_bytes: usize,
    pub num_layers: usize,
    #[serde(default)]
    pub deleted_ratio: f64,
    #[serde(default)]
    pub rebuild_count: u64,
}
```

### L53 · trait · `VectorIndex`
```rust
pub trait VectorIndex: Send + Sync + 'static {
    fn insert( &self, tx: TxId, id: DocId, embedding: &[f32], ) -> impl Future<Output = Result<()>> + Send;
    fn all_doc_ids(&self) -> impl Future<Output = Result<Vec<DocId>>> + Send
    fn insert_batch( &self, tx: TxId, vectors: &[(DocId, &[f32])], ) -> impl Future<Output = Result<()>> + Send
    fn search( &self, query: &[f32], k: usize, ) -> impl Future<Output = Result<Vec<ScoredDocument>>> + Send;
    fn search_at( &self, query: &[f32], k: usize, seq_no: u64, ) -> impl Future<Output = Result<Vec<ScoredDocument>>> + Send
    fn search_filtered( &self, query: &[f32], k: usize, filter: Option<&(dyn Fn(DocId) -> bool + Send + Sync)>, ) -> impl Future<Output = Result<Vec<ScoredDocument>>> + Send
    fn delete(&self, tx: TxId, id: DocId) -> impl Future<Output = Result<()>> + Send;
    fn commit(&self, tx: TxId) -> impl Future<Output = Result<()>> + Send;
    fn rollback(&self, tx: TxId) -> impl Future<Output = Result<()>> + Send;
    fn rollback_to_tx(&self, tx_id: TxId) -> impl Future<Output = Result<()>> + Send;
    fn last_tx_id(&self) -> impl Future<Output = Result<TxId>> + Send;
    fn len(&self) -> impl Future<Output = usize> + Send;
    fn is_empty(&self) -> impl Future<Output = bool> + Send
    fn stats(&self) -> impl Future<Output = Result<VectorIndexStats>> + Send;
    fn is_rebuild_required(&self) -> bool
    fn trigger_rebuild_async(&self)
}
```

### L231 · trait · `HybridSearchProvider`
```rust
pub trait HybridSearchProvider: Send + Sync {
    fn search_hybrid<'a>( &'a self, query_text: &'a str, query_embedding: &'a [f32], top_k: usize, ) -> BoxFuture<'a, Result<Vec<ContextChunk>>>;
}
```


## `crates/contextra-ports/src/vfs.rs`

### L30 · enum · `VerifiedVia` · pub
```rust
pub enum VerifiedVia {
    Direct,
    CacheDropped,
    Cached,
}
```

### L41 · struct · `VfsOpenOptions` · pub
```rust
pub struct VfsOpenOptions {
    pub read: bool,
    pub write: bool,
    pub create: bool,
    pub create_new: bool,
    pub truncate: bool,
    pub append: bool,
}
```

### L56 · impl · `VfsOpenOptions`
```rust
impl VfsOpenOptions {
    pub fn read_only() -> Self
    pub fn write_create() -> Self
}
```

### L76 · trait · `VfsFile`
```rust
pub trait VfsFile: Send + Sync {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize>;
    fn read_verified(&self, offset: u64, len: usize) -> std::io::Result<(Vec<u8>, VerifiedVia)>
    fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize>;
    fn append(&self, buf: &[u8]) -> std::io::Result<usize>
    fn set_len(&self, len: u64) -> std::io::Result<()>;
    fn len(&self) -> std::io::Result<u64>;
    fn is_empty(&self) -> std::io::Result<bool>
    fn sync_data(&self) -> std::io::Result<()>;
    fn sync_all(&self) -> std::io::Result<()>;
}
```

### L175 · trait · `Vfs`
```rust
pub trait Vfs: Send + Sync + 'static {
    fn open(&self, _path: &Path, _opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>>
    fn read_at(&self, path: &Path, offset: u64, buf: &mut [u8]) -> Result<usize>
    fn read_verified( &self, path: &Path, offset: u64, len: usize, ) -> Result<(Vec<u8>, VerifiedVia)>
    fn read(&self, path: &Path) -> Result<Vec<u8>>;
    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()>;
    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> Result<()>
    fn create_dir_all(&self, path: &Path) -> Result<()>;
    fn remove_file(&self, path: &Path) -> Result<()>;
    fn unlink(&self, path: &Path) -> Result<()>
    fn rename(&self, _from: &Path, _to: &Path) -> Result<()>
    fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>>
    fn exists(&self, path: &Path) -> Result<bool>;
    fn len(&self, path: &Path) -> Result<u64>;
    fn set_readonly(&self, _path: &Path) -> Result<()>
    fn list_dir(&self, path: &Path) -> Result<Vec<String>>;
    fn list(&self, path: &Path) -> Result<Vec<String>>
    fn sync_dir(&self, path: &Path) -> Result<()>;
    fn open_sealed_source(&self, _path: &Path) -> Result<Option<std::fs::File>>
}
```

### L397 · impl · `<T: Vfs + ?Sized> Vfs for Arc<T>`
```rust
impl<T: Vfs + ?Sized> Vfs for Arc<T> {
    fn open_sealed_source(&self, path: &Path) -> Result<Option<std::fs::File>>
    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>>
    fn read_at(&self, path: &Path, offset: u64, buf: &mut [u8]) -> Result<usize>
    fn read_verified( &self, path: &Path, offset: u64, len: usize, ) -> Result<(Vec<u8>, VerifiedVia)>
    fn read(&self, path: &Path) -> Result<Vec<u8>>
    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()>
    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> Result<()>
    fn create_dir_all(&self, path: &Path) -> Result<()>
    fn remove_file(&self, path: &Path) -> Result<()>
    fn unlink(&self, path: &Path) -> Result<()>
    fn rename(&self, from: &Path, to: &Path) -> Result<()>
    fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>>
    fn exists(&self, path: &Path) -> Result<bool>
    fn len(&self, path: &Path) -> Result<u64>
    fn set_readonly(&self, path: &Path) -> Result<()>
    fn list_dir(&self, path: &Path) -> Result<Vec<String>>
    fn list(&self, path: &Path) -> Result<Vec<String>>
    fn sync_dir(&self, path: &Path) -> Result<()>
}
```


