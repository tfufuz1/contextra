# Crate `contextra-store`

- Ring: Ring 1 · Reife: beta · Pfad: `crates/contextra-store`
- Items: 1779 (struct 171, enum 36, union 0, trait 7, type 25, impl 204, fn 1336)

## `crates/contextra-store/src/budget.rs`

### L16 · struct · `BudgetLedger` · pub
```rust
pub struct BudgetLedger {
    max_memory_bytes: u64,
    write_share_bytes: u64,
    write_used: AtomicU64,
    in_flight_used: AtomicU64,
    block_cache_used: AtomicU64,
    posting_cache_used: AtomicU64,
    vector_used: AtomicU64,
}
```

### L29 · impl · `BudgetLedger`
```rust
impl BudgetLedger {
    pub fn new(max_memory_bytes: u64) -> Self
    pub fn with_write_limit(max_memory_bytes: u64, write_share_bytes: u64) -> Self
    pub fn max_memory_bytes(&self) -> u64
    pub fn write_share_bytes(&self) -> u64
    pub fn memtable_used(&self) -> u64
    pub fn in_flight_used(&self) -> u64
    pub fn write_used(&self) -> u64
    pub fn total_used(&self) -> u64
    pub fn try_reserve_write( self: &Arc<Self>, bytes: u64, retry_after_ms: u32, ) -> Result<BudgetReservation>
    pub fn add_memtable_bytes(&self, bytes: u64)
    pub fn release_memtable_bytes(&self, bytes: u64)
}
```

- L135 · privat · `fn sub_saturating(counter: &AtomicU64, bytes: u64)`
- L140 · privat · `fn replace_saturating(counter: &AtomicU64, old: u64, new: u64)`
### L152 · struct · `BudgetReservation` · pub
```rust
pub struct BudgetReservation {
    ledger: Arc<BudgetLedger>,
    bytes: u64,
    settled: bool,
}
```

### L158 · impl · `BudgetReservation`
```rust
impl BudgetReservation {
    pub fn settle_to_memtable(mut self, applied_bytes: u64)
}
```

### L168 · impl · `Drop for BudgetReservation`
```rust
impl Drop for BudgetReservation {
    fn drop(&mut self)
}
```


## `crates/contextra-store/src/compaction.rs`

### L20 · struct · `TtlMetadata` · pub
```rust
pub struct TtlMetadata;
```


## `crates/contextra-store/src/compaction/adaptive.rs`

### L22 · struct · `WorkloadMetrics` · pub
```rust
pub struct WorkloadMetrics {
    read_count: AtomicU64,
    write_count: AtomicU64,
    last_seq_no: AtomicU64,
}
```

### L28 · impl · `WorkloadMetrics`
```rust
impl WorkloadMetrics {
    pub fn new() -> Self
    pub fn record_read(&self)
    pub fn record_write(&self, seq_no: u64)
    pub fn snapshot(&self) -> WorkloadMetricsSnapshot
}
```

### L61 · impl · `Default for WorkloadMetrics`
```rust
impl Default for WorkloadMetrics {
    fn default() -> Self
}
```

### L69 · struct · `WorkloadMetricsSnapshot` · pub
```rust
pub struct WorkloadMetricsSnapshot {
    pub read_count: u64,
    pub write_count: u64,
    pub last_seq_no: u64,
}
```

### L77 · enum · `CompactionStrategy` · pub
```rust
pub enum CompactionStrategy {
    WriteOptimizedSTCS,
    ReadOptimizedAggressive,
    Balanced,
}
```

### L88 · struct · `AdaptiveCompactionPlan` · pub
```rust
pub struct AdaptiveCompactionPlan {
    pub strategy: CompactionStrategy,
    pub candidates: Vec<Arc<SstableReader>>,
    pub is_full_compaction: bool,
}
```

### L94 · impl · `PartialEq for AdaptiveCompactionPlan`
```rust
impl PartialEq for AdaptiveCompactionPlan {
    fn eq(&self, other: &Self) -> bool
}
```

### L107 · impl · `Eq for AdaptiveCompactionPlan`
```rust
impl Eq for AdaptiveCompactionPlan {
}
```

### L109 · impl · `std::fmt::Debug for AdaptiveCompactionPlan`
```rust
impl std::fmt::Debug for AdaptiveCompactionPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L120 · trait · `AdaptiveCompactionPlanner`
```rust
pub trait AdaptiveCompactionPlanner: Send + Sync {
    fn plan_compaction( &self, stats: &StorageStats, metrics: &WorkloadMetricsSnapshot, sstables: &[Arc<SstableReader>], min_active_seqno: u64, ) -> Result<Option<AdaptiveCompactionPlan>>;
}
```

### L135 · struct · `CostBasedAdaptivePlanner` · pub
```rust
pub struct CostBasedAdaptivePlanner {
    read_ratio_threshold: f64,
    min_sstables_per_tier: usize,
    size_ratio: f64,
}
```

### L141 · impl · `CostBasedAdaptivePlanner`
```rust
impl CostBasedAdaptivePlanner {
    pub fn new(read_ratio_threshold: f64, min_sstables_per_tier: usize, size_ratio: f64) -> Self
    pub fn validate_tombstone_safety( candidates: &[Arc<SstableReader>], min_active_seqno: u64, is_full_compaction: bool, ) -> bool
}
```

### L179 · impl · `Default for CostBasedAdaptivePlanner`
```rust
impl Default for CostBasedAdaptivePlanner {
    fn default() -> Self
}
```

### L185 · impl · `AdaptiveCompactionPlanner for CostBasedAdaptivePlanner`
```rust
impl AdaptiveCompactionPlanner for CostBasedAdaptivePlanner {
    fn plan_compaction( &self, _stats: &StorageStats, metrics: &WorkloadMetricsSnapshot, sstables: &[Arc<SstableReader>], min_active_seqno: u64, ) -> Result<Option<AdaptiveCompactionPlan>>
}
```

- L255 · pub(super) · `pub(super) fn compute_key_overlap_score(window: &[Arc<SstableReader>]) -> usize`
- L275 · pub(super) · `pub(super) fn select_stcs_candidates( ssts: &[Arc<SstableReader>], min_sstables_per_tier: usize, size_ratio: f64, ) -> Option<Vec<Arc<SstableReader>>>`

## `crates/contextra-store/src/compaction/config.rs`

### L46 · struct · `CompactionConfig` · pub
```rust
pub struct CompactionConfig {
    pub min_sstables_per_tier: usize,
    pub l0_compaction_trigger: usize,
    pub level_size_multiplier: f64,
    pub size_ratio: f64,
    pub check_interval: Duration,
    pub yield_threshold: usize,
    pub max_memory_bytes: Option<u64>,
    pub max_peak_memory_bytes: Option<u64>,
    pub max_backpressure_wait: Duration,
    pub max_io_bytes_per_second: Option<u64>,
    pub enable_adaptive_compaction: bool,
    pub adaptive_read_ratio_threshold: f64,
    pub merge_max_fuel: u64,
    pub merge_wall_clock_timeout: Duration,
}
```

### L82 · impl · `Default for CompactionConfig`
```rust
impl Default for CompactionConfig {
    fn default() -> Self
}
```


## `crates/contextra-store/src/compaction/engine.rs`

### L23 · type · `EraseFilter` · privat
```rust
type EraseFilter = (
    Arc<crate::erasure::gate::StoreGate>,
    Arc<parking_lot::RwLock<Arc<crate::erasure::filter::CollapseMap>>>,
);
```

- L29 · privat · `fn stream_at( streams: &mut [crate::sstable::SstableStream], idx: usize, ) -> Result<&mut crate::sstable::SstableStream>`
### L41 · struct · `OutputGuard` · pub(crate)
```rust
pub(crate) struct OutputGuard {
    vfs: Arc<dyn Vfs>,
    path: PathBuf,
    armed: bool,
}
```

### L47 · impl · `OutputGuard`
```rust
impl OutputGuard {
    pub(crate) fn new(vfs: Arc<dyn Vfs>, path: PathBuf) -> Self
    pub(crate) fn commit(&mut self)
    pub(crate) async fn commit_via( &mut self, manifest: &crate::manifest::Manifest, entries: &[crate::manifest::ManifestEntry], ) -> Result<()>
}
```

### L83 · impl · `Drop for OutputGuard`
```rust
impl Drop for OutputGuard {
    fn drop(&mut self)
}
```

### L94 · struct · `CompactionCommit` · privat
```rust
struct CompactionCommit {
    catalog_guard: crate::lsm::lock_order::Ranked<tokio::sync::OwnedMutexGuard<()>>,
    manifest: Option<Arc<crate::manifest::Manifest>>,
    output_guard: OutputGuard,
    sstables: Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
    new_reader: Arc<SstableReader>,
    input_ssts: Vec<Arc<SstableReader>>,
    old_paths: Vec<PathBuf>,
    insertion_point: usize,
    output_path: PathBuf,
    block_cache: Arc<BlockCache>,
    pending_delete: Option<Arc<crate::erasure::pending::PendingDelete>>,
    vfs: Arc<dyn Vfs>,
}
```

### L109 · impl · `CompactionCommit`
```rust
impl CompactionCommit {
    async fn run(mut self) -> Result<()>
}
```

### L186 · struct · `CompactionEngine` · pub
```rust
pub struct CompactionEngine {
    config: CompactionConfig,
    pub(super) snapshot_registry: Arc<SnapshotRegistry>,
    block_cache: Arc<BlockCache>,
    key_manager: Option<Arc<KeyManager>>,
    budget: Arc<contextra_ports::ResourceTracker>,
    manifest: Option<Arc<crate::manifest::Manifest>>,
    compaction_counter: AtomicU64,
    pressure_rx: Option<tokio::sync::watch::Receiver<crate::system_pressure::SystemPressure>>,
    workload_metrics: WorkloadMetrics,
    adaptive_planner: Option<Arc<dyn AdaptiveCompactionPlanner>>,
    merge_operator: Option<Arc<dyn MergeOperator>>,
    clock: Arc<dyn contextra_ports::Clock>,
    pub(crate) vfs: Arc<dyn Vfs>,
    erase_filter: Option<EraseFilter>,
    pending_delete: Option<Arc<crate::erasure::pending::PendingDelete>>,
    staged_ssts: Option<Arc<crate::lsm::ops::cutover::StagedSsts>>,
    catalog_mutex: Arc<crate::lsm::lock_order::OrderedMutex<()>>,
    spawner: Option<crate::lsm::lifetime::StoreSpawner>,
}
```

### L209 · impl · `CompactionEngine`
```rust
impl CompactionEngine {
    pub fn new( config: CompactionConfig, snapshot_registry: Arc<SnapshotRegistry>, block_cache: Arc<BlockCache>, key_manager: Option<Arc<KeyManager>>, budget: Arc<contextra_ports::ResourceTracker>, manifest: Option<Arc<crate::manifest::Manifest>>, ) -> Self
    pub(crate) fn with_catalog_mutex( mut self, mutex: Arc<crate::lsm::lock_order::OrderedMutex<()>>, ) -> Self
    pub(crate) fn with_spawner(mut self, spawner: crate::lsm::lifetime::StoreSpawner) -> Self
    pub fn with_vfs(mut self, vfs: Arc<dyn Vfs>) -> Self
    pub(crate) fn with_erase_filter( mut self, gate: Arc<crate::erasure::gate::StoreGate>, collapse: Arc<parking_lot::RwLock<Arc<crate::erasure::filter::CollapseMap>>>, ) -> Self
    pub(crate) fn with_pending_delete( mut self, pending: Arc<crate::erasure::pending::PendingDelete>, ) -> Self
    pub(crate) fn with_staged_ssts( mut self, staged: Arc<crate::lsm::ops::cutover::StagedSsts>, ) -> Self
    pub fn with_merge_operator(mut self, merge_operator: Arc<dyn MergeOperator>) -> Self
    pub fn with_clock(mut self, clock: Arc<dyn contextra_ports::Clock>) -> Self
    pub fn with_pressure_rx( mut self, rx: tokio::sync::watch::Receiver<crate::system_pressure::SystemPressure>, ) -> Self
    pub fn record_read_op(&self)
    pub fn record_write_op(&self, seq_no: u64)
    pub async fn maybe_compact( &self, sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>, data_path: &std::path::Path, ) -> Result<bool>
    pub async fn maybe_compact_with_cancel( &self, sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>, data_path: &std::path::Path, cancel_token: Option<&tokio_util::sync::CancellationToken>, ) -> Result<bool>
    pub async fn compact_all( &self, sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>, data_path: &std::path::Path, ) -> Result<bool>
    pub async fn compact_range( &self, range: std::ops::RangeInclusive<&[u8]>, sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>, data_path: &std::path::Path, ) -> Result<bool>
    async fn execute_compaction_for_candidates( &self, input_ssts: Vec<Arc<SstableReader>>, is_full_compaction: bool, sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>, data_path: &std::path::Path, cancel_token: Option<&tokio_util::sync::CancellationToken>, ) -> Result<bool>
    pub fn select_compaction_candidates( &self, ssts: &[Arc<SstableReader>], ) -> Option<Vec<Arc<SstableReader>>>
    pub(super) fn estimate_compaction_peak_bytes(&self, candidates: &[Arc<SstableReader>]) -> u64
    pub async fn merge_sstables( &self, inputs: &[Arc<SstableReader>], output_path: &std::path::Path, min_snapshot_seq: u64, is_full_compaction: bool, ) -> Result<u64>
    pub async fn merge_sstables_with_cancel( &self, inputs: &[Arc<SstableReader>], output_path: &std::path::Path, min_snapshot_seq: u64, is_full_compaction: bool, cancel_token: Option<&tokio_util::sync::CancellationToken>, ) -> Result<u64>
    async fn merge_sstables_inner( &self, inputs: &[Arc<SstableReader>], output_path: &std::path::Path, min_snapshot_seq: u64, is_full_compaction: bool, cancel_token: Option<&tokio_util::sync::CancellationToken>, ) -> Result<u64>
    struct HeapItem {
    key: bytes::Bytes,
    value: bytes::Bytes,
    seq: u64,
    tx: u64,
    source_idx: usize,
}
    impl PartialEq for HeapItem
    impl Eq for HeapItem
    impl PartialOrd for HeapItem
    impl Ord for HeapItem
    pub fn generate_sst_path(&self, data_path: &std::path::Path) -> Result<PathBuf>
    pub async fn run_loop( self: Arc<Self>, sstables: Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>, data_path: PathBuf, shutdown: tokio_util::sync::CancellationToken, )
}
```


## `crates/contextra-store/src/compaction/merge_operator.rs`

### L7 · trait · `MergeOperator`
```rust
pub trait MergeOperator: Send + Sync {
    fn merge(&self, existing_val: &[u8], new_val: &[u8]) -> Result<Vec<u8>>;
}
```


## `crates/contextra-store/src/compaction/retention.rs`

- L16 · pub · `pub fn retain_key_versions<T, F>(entries: Vec<T>, get_seq: F, floor_seq: u64) -> Vec<T> where F: Fn(&T) -> u64,`
- L26 · pub · `pub fn retain_key_versions_with_horizon<T, F>( entries: Vec<T>, get_seq: F, floor_seq: u64, ) -> (Vec<T>, u64) where F: Fn(&T) -> u64,`

## `crates/contextra-store/src/compaction/tests.rs`

- L15 · pub(super) · `pub(super) async fn create_test_sstable( dir: &std::path::Path, name: &str, entries: &[(&[u8], &[u8], u64)], bc: Arc<BlockCache>, ) -> Arc<SstableReader>`

## `crates/contextra-store/src/csg2.rs`

### L28 · type · `VectorEntry` · pub
```rust
pub type VectorEntry = (ChunkSlot, u32, Vec<f32>);
```

### L30 · type · `SlotCount` · pub
```rust
pub type SlotCount = (ChunkSlot, u32);
```

### L32 · type · `TermPostings` · pub
```rust
pub type TermPostings = (String, Vec<SlotCount>);
```

### L34 · type · `VisEntry` · pub
```rust
pub type VisEntry = (ChunkSlot, CommitSeq, Option<CommitSeq>);
```

### L53 · enum · `Csg2Kind` · pub
```rust
pub enum Csg2Kind {
    Vector = 1,
    Text = 2,
    Vis = 3,
}
```

### L62 · impl · `Csg2Kind`
```rust
impl Csg2Kind {
    pub fn from_u8(v: u8) -> Option<Self>
}
```

### L76 · struct · `Csg2Header` · pub
```rust
pub struct Csg2Header {
    pub kind: Csg2Kind,
    pub version: u8,
    pub flags: u8,
    pub tenant: TenantId,
    pub col: CatalogColId,
    pub gen: GenerationId,
    pub slot_lo: u32,
    pub slot_hi: u32,
    pub dim: u32,
    pub count: u32,
    pub blocks: u32,
    pub block_size: u32,
}
```

### L91 · impl · `Csg2Header`
```rust
impl Csg2Header {
    pub fn is_encrypted(&self) -> bool
    pub fn encode(&self) -> [u8; CSG2_HEADER_LEN]
    pub fn decode(data: &[u8], file: &str) -> Result<Self>
}
```

### L168 · struct · `Csg2BlockEntry` · pub
```rust
pub struct Csg2BlockEntry {
    pub offset: u64,
    pub len: u32,
    pub crc32: u32,
}
```

- L174 · privat · `fn corrupt(file: &str, block: u32, reason: &str) -> ContextraError`
- L182 · privat · `fn read_u32(data: &[u8], off: usize, file: &str, block: u32) -> Result<u32>`
- L192 · privat · `fn read_u64(data: &[u8], off: usize, file: &str, block: u32) -> Result<u64>`
- L206 · privat · `fn block_aad(hdr_bytes: &[u8; CSG2_HEADER_LEN], block_idx: u32) -> [u8; CSG2_HEADER_LEN + 4]`
- L217 · pub · `pub fn encode_csg2_container( header: Csg2Header, raw_payload: &[u8], key_manager: Option<&KeyManager>, ) -> Result<(Vec<u8>, [u8; 8])>`
- L225 · privat · `fn encode_csg2_container_with_pad( mut header: Csg2Header, pad: [u8; 8], raw_payload: &[u8], key_manager: Option<&KeyManager>, ) -> Result<(Vec<u8>, [u8; 8])>`
### L318 · struct · `Csg2Reader` · pub
```rust
pub struct Csg2Reader {
    file: Box<str>,
    bytes: Bytes,
    header: Csg2Header,
    blocks: Vec<Csg2BlockEntry>,
    blake3_digest: [u8; 32],
}
```

### L326 · impl · `Csg2Reader`
```rust
impl Csg2Reader {
    pub fn open(bytes: Bytes, file: impl Into<Box<str>>) -> Result<Self>
    pub fn header(&self) -> &Csg2Header
    pub fn blake3_prefix(&self) -> [u8; 8]
    pub fn block_count(&self) -> u32
    pub fn read_block(&self, idx: u32, key_manager: Option<&KeyManager>) -> Result<Bytes>
    pub fn read_all_payload(&self, key_manager: Option<&KeyManager>) -> Result<Vec<u8>>
}
```

- L473 · privat · `fn align_up(n: usize) -> Option<usize>`
### L494 · struct · `VectorLayout` · privat
```rust
struct VectorLayout {
    rows: usize,
    dim: usize,
    params_off: usize,
    codes_off: usize,
    f32_off: usize,
    total: usize,
}
```

### L503 · impl · `VectorLayout`
```rust
impl VectorLayout {
    fn new(rows: usize, dim: usize) -> Option<Self>
}
```

- L527 · privat · `fn sq8_quantize_row(vals: &[f32], codes: &mut [u8]) -> [f32; 4]`
- L551 · privat · `fn put_f32(buf: &mut [u8], off: usize, v: f32) -> Result<()>`
- L562 · pub · `pub fn encode_csg2_vector( tenant: TenantId, col: CatalogColId, gen: GenerationId, vectors: &[VectorEntry], gated_slots: &BTreeSet<ChunkSlot>, key_manager: Option<&KeyManager>, ) -> Result<(Vec<u8>, Csg2Header, [u8; 8])>`
- L649 · pub · `pub fn decode_csg2_vector( bytes: Bytes, file: &str, key_manager: Option<&KeyManager>, ) -> Result<(Csg2Header, Vec<VectorEntry>)>`
- L709 · pub · `pub fn encode_csg2_text( tenant: TenantId, col: CatalogColId, gen: GenerationId, doc_lengths: &[(ChunkSlot, u32)], postings: &[(String, Vec<(ChunkSlot, u32)>)], gated_slots: &BTreeSet<ChunkSlot>, key_manager: Option<&KeyManager>, ) -> Result<(Vec<u8>, Csg2Header, [u8; 8])>`
- L732 · pub · `pub fn encode_csg2_text_with_fp( tenant: TenantId, col: CatalogColId, gen: GenerationId, doc_lengths: &[(ChunkSlot, u32)], postings: &[(String, Vec<(ChunkSlot, u32)>)], gated_slots: &BTreeSet<ChunkSlot>, key_manager: Option<&KeyManager>, analyzer_fp: u64, ) -> Result<(Vec<u8>, Csg2Header, [u8; 8])>`
- L817 · pub · `pub fn decode_csg2_text_with_fp( bytes: Bytes, file: &str, key_manager: Option<&KeyManager>, ) -> Result<(Csg2Header, u64, Vec<SlotCount>, Vec<TermPostings>)>`
- L831 · pub · `pub fn decode_csg2_text( bytes: Bytes, file: &str, key_manager: Option<&KeyManager>, ) -> Result<(Csg2Header, Vec<SlotCount>, Vec<TermPostings>)>`
- L886 · pub · `pub fn encode_csg2_vis( tenant: TenantId, col: CatalogColId, gen: GenerationId, entries: &[(ChunkSlot, CommitSeq, Option<CommitSeq>)], key_manager: Option<&KeyManager>, ) -> Result<(Vec<u8>, Csg2Header, [u8; 8])>`
- L935 · pub · `pub fn decode_csg2_vis( bytes: Bytes, file: &str, key_manager: Option<&KeyManager>, ) -> Result<(Csg2Header, Vec<VisEntry>)>`
- L969 · pub(crate) · `pub(crate) fn check_segment_ref(seg: &crate::manifest::SegmentRef, bytes: &Bytes) -> Result<()>`
- L995 · pub(crate) · `pub(crate) async fn read_checked_segment( io: &crate::io_seam::StoreIo, data_dir: &std::path::Path, seg: &crate::manifest::SegmentRef, ) -> Result<Bytes>`
### L1011 · struct · `ViewAccumulator` · pub(crate)
```rust
pub(crate) struct ViewAccumulator {
    vectors: std::collections::BTreeMap<ChunkSlot, (u32, Vec<f32>)>,
    doc_lengths: std::collections::BTreeMap<ChunkSlot, u32>,
    postings: std::collections::BTreeMap<String, std::collections::BTreeMap<ChunkSlot, u32>>,
    vis: std::collections::BTreeMap<ChunkSlot, (CommitSeq, Option<CommitSeq>)>,
    text_analyzer_fp: Option<Option<u64>>,
}
```

### L1021 · impl · `ViewAccumulator`
```rust
impl ViewAccumulator {
    pub(crate) fn add_segment( &mut self, kind: Csg2Kind, bytes: Bytes, file: &str, key_manager: Option<&KeyManager>, ) -> Result<()>
    pub(crate) fn text_analyzer_fp(&self) -> Option<u64>
    pub(crate) fn vectors(&self) -> Vec<VectorEntry>
    pub(crate) fn doc_lengths(&self) -> Vec<SlotCount>
    pub(crate) fn postings(&self) -> Vec<TermPostings>
    pub(crate) fn vis(&self) -> Vec<VisEntry>
    fn next_slot(&self) -> u32
}
```

- L1106 · pub(crate) · `pub(crate) async fn load_frozen_views( io: &crate::io_seam::StoreIo, data_dir: &std::path::Path, segments: &[crate::manifest::SegmentRef], seq: CommitSeq, key_manager: Option<&KeyManager>, ) -> Result<contextra_ports::FrozenViews>`

## `crates/contextra-store/src/engine/memory_only.rs`

### L16 · enum · `StagedOp` · privat
```rust
enum StagedOp {
    Put(Vec<u8>),
    Delete,
}
```

### L22 · struct · `KeyVersion` · privat
```rust
struct KeyVersion {
    seq: u64,
    tx_id: TxId,
    val: Option<Vec<u8>>,
}
```

### L28 · type · `StoreDataMap` · privat
```rust
type StoreDataMap = BTreeMap<Vec<u8>, Vec<KeyVersion>>;
```

### L29 · type · `StagedTxMap` · privat
```rust
type StagedTxMap = BTreeMap<TxId, BTreeMap<Vec<u8>, StagedOp>>;
```

### L33 · struct · `InMemoryStorageEngine` · pub
```rust
pub struct InMemoryStorageEngine {
    data: Arc<RwLock<StoreDataMap>>,
    staged: Arc<RwLock<StagedTxMap>>,
    seq: Arc<AtomicU64>,
    last_tx: Arc<RwLock<TxId>>,
}
```

### L40 · impl · `Default for InMemoryStorageEngine`
```rust
impl Default for InMemoryStorageEngine {
    fn default() -> Self
}
```

### L51 · impl · `InMemoryStorageEngine`
```rust
impl InMemoryStorageEngine {
    pub fn new() -> Self
}
```

### L58 · impl · `StorageEngine for InMemoryStorageEngine`
```rust
impl StorageEngine for InMemoryStorageEngine {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn get_at_seq<'a>(&'a self, key: &'a [u8], seq: u64) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn put<'a>(&'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>>
    fn delete<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>>
    fn commit<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn rollback<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn rollback_to_tx<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>>
    fn stats<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>>
    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>>
    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>>
    fn pin_checkpoint<'a>(&'a self, _seq_no: u64) -> BoxFuture<'a, Result<()>>
    fn unpin_checkpoint<'a>(&'a self, _seq_no: u64) -> BoxFuture<'a, Result<()>>
    fn scan_prefix<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn scan_prefix_at<'a>( &'a self, prefix: &'a [u8], seq_no: u64, ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn scan<'a>( &'a self, start: std::ops::Bound<&'a [u8]>, end: std::ops::Bound<&'a [u8]>, limit: Option<usize>, ) -> BoxFuture<'a, Result<Vec<KvPair>>>
}
```


## `crates/contextra-store/src/erasure/filter.rs`

### L10 · type · `CollapseMap` · pub(crate)
```rust
pub(crate) type CollapseMap = BTreeMap<Vec<u8>, Seq>;
```

### L14 · enum · `Decision` · pub(crate)
```rust
pub(crate) enum Decision {
    Keep,
    Drop,
}
```

### L21 · struct · `EraseFilter` · pub(crate)
```rust
pub(crate) struct EraseFilter {
    jobs: Arc<GateSnapshot>,
    collapse: Arc<CollapseMap>,
}
```

### L26 · impl · `EraseFilter`
```rust
impl EraseFilter {
    pub fn new(jobs: Arc<GateSnapshot>, collapse: Arc<CollapseMap>) -> Self
    pub fn decide(&self, key: &[u8], raw_seq: u64, _tombstone: bool) -> Decision
}
```


## `crates/contextra-store/src/erasure/gate.rs`

- L34 · privat · `fn fixed_hasher() -> RandomState`
### L45 · enum · `GatePhase` · pub(crate)
```rust
pub(crate) enum GatePhase {
    Restricted,
    Erased,
}
```

### L52 · struct · `JobGate` · pub(crate)
```rust
pub(crate) struct JobGate {
    pub id: ErasureId,
    pub scope: Arc<KeyScope>,
    pub docs: Vec<DocScope>,
    pub up_to: Seq,
    pub phase: GatePhase,
    pub reinsert_after_sealed: bool,
    pub sealed: bool,
}
```

### L64 · struct · `SmallJobSet` · privat
```rust
struct SmallJobSet {
    indices: Vec<usize>,
}
```

### L68 · impl · `SmallJobSet`
```rust
impl SmallJobSet {
    fn insert(&mut self, idx: usize)
}
```

### L78 · struct · `KeyIndex` · pub(crate)
```rust
pub(crate) struct KeyIndex {
    exact: AHashMap<Box<[u8]>, SmallJobSet, RandomState>,
    by_len: BTreeMap<usize, AHashMap<Box<[u8]>, SmallJobSet, RandomState>>,
    fallback_linear: bool,
}
```

### L84 · impl · `Default for KeyIndex`
```rust
impl Default for KeyIndex {
    fn default() -> Self
}
```

### L94 · impl · `KeyIndex`
```rust
impl KeyIndex {
    fn build(jobs: &[Arc<JobGate>]) -> Self
    fn matching_jobs<'a>(&self, jobs: &'a [Arc<JobGate>], raw_key: &[u8]) -> Vec<&'a Arc<JobGate>>
}
```

### L171 · enum · `DocEntry` · privat
```rust
enum DocEntry {
    All(GatePhase),
    Set(BTreeMap<DocId, GatePhase>),
}
```

### L178 · struct · `DocIndex` · pub(crate)
```rust
pub(crate) struct DocIndex {
    tenants: BTreeMap<TenantId, GatePhase>,
    collections: BTreeMap<(TenantId, Box<str>), DocEntry>,
}
```

### L183 · impl · `DocIndex`
```rust
impl DocIndex {
    fn merge_phase(existing: GatePhase, new: GatePhase) -> GatePhase
    fn build(jobs: &[Arc<JobGate>]) -> Self
    fn check_doc(&self, tenant: TenantId, collection: &str, doc: DocId) -> GateDecision
}
```

### L273 · struct · `GateSnapshot` · pub(crate)
```rust
pub(crate) struct GateSnapshot {
    pub epoch: u64,
    pub jobs: Vec<Arc<JobGate>>,
    pub key_index: KeyIndex,
    pub docs: DocIndex,
}
```

### L280 · impl · `GateSnapshot`
```rust
impl GateSnapshot {
    pub fn from_jobs(epoch: u64, mut jobs: Vec<Arc<JobGate>>) -> Self
    pub fn with_upserted_job(&self, new_epoch: u64, job: JobGate) -> Self
    pub fn without_job(&self, new_epoch: u64, id: ErasureId) -> Self
    pub fn check_version(&self, raw_key: &[u8], version_seq: Seq) -> GateDecision
    pub fn discard_rule(&self, raw_key: &[u8], version_seq: Seq) -> DiscardRule
}
```

### L364 · struct · `StoreGate` · pub(crate)
```rust
pub(crate) struct StoreGate {
    active: AtomicBool,
    epoch: AtomicU64,
    snap: RwLock<Arc<GateSnapshot>>,
    fail_closed: AtomicBool,
}
```

### L371 · impl · `StoreGate`
```rust
impl StoreGate {
    pub fn new() -> Self
    pub fn set_fail_closed(&self)
    pub fn is_fail_closed(&self) -> bool
    pub fn snapshot(&self) -> Arc<GateSnapshot>
    pub fn install_snapshot( &self, mut build: impl FnMut(&GateSnapshot, u64) -> GateSnapshot, ) -> u64
}
```

### L423 · impl · `ReadGate for StoreGate`
```rust
impl ReadGate for StoreGate {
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


## `crates/contextra-store/src/erasure/journal.rs`

### L31 · type · `SharedJournalFile` · privat
```rust
type SharedJournalFile = Arc<Mutex<Box<dyn VfsFile>>>;
```

- L34 · privat · `fn len_u16(len: usize, what: &'static str) -> Result<u16, ErasureError>`
- L39 · pub(crate) · `pub(crate) fn encode_layer(layer: &WitnessLayer, out: &mut Vec<u8>) -> Result<(), ErasureError>`
- L72 · pub(crate) · `pub(crate) fn decode_layer(r: &mut ByteReader<'_>) -> Result<WitnessLayer, ErasureError>`
- L102 · pub(crate) · `pub(crate) fn layer_sort_key(layer: &WitnessLayer) -> (u8, &str)`
- L118 · pub(crate) · `pub(crate) fn encode_reason(r: &ErasureReason) -> u8`
- L129 · pub(crate) · `pub(crate) fn decode_reason(tag: u8) -> ErasureReason`
- L140 · privat · `fn encode_reinsert_policy(p: ReinsertPolicy) -> u8`
- L147 · privat · `fn decode_reinsert_policy(tag: u8) -> Result<ReinsertPolicy, ErasureError>`
- L155 · privat · `fn encode_target_kind(k: TargetKind) -> u8`
- L167 · privat · `fn decode_target_kind(tag: u8) -> Result<TargetKind, ErasureError>`
- L179 · pub(crate) · `pub(crate) fn encode_error_kind(k: LayerErrorKind) -> u8`
- L189 · pub(crate) · `pub(crate) fn decode_error_kind(tag: u8) -> Result<LayerErrorKind, ErasureError>`
- L200 · pub(crate) · `pub(crate) fn encode_exceptions( excs: &[ErasureException], out: &mut Vec<u8>, ) -> Result<(), ErasureError>`
- L248 · pub(crate) · `pub(crate) fn decode_exceptions( r: &mut ByteReader<'_>, ) -> Result<Vec<ErasureException>, ErasureError>`
- L298 · pub(crate) · `pub(crate) fn encode_resolved_scope(scope: &ResolvedScope) -> Result<Vec<u8>, ErasureError>`
- L370 · pub(crate) · `pub(crate) fn decode_resolved_scope(blob: &[u8]) -> Result<ResolvedScope, ErasureError>`
### L467 · enum · `JournalRecord` · pub(crate)
```rust
pub(crate) enum JournalRecord {
    Requested {
        id: ErasureId,
        target_hash: [u8; 32],
        reason: ErasureReason,
        policy: ErasurePolicy,
        ts: u64,
    },
    Planned {
        id: ErasureId,
        plan_hash: [u8; 32],
        expected_layers: Vec<WitnessLayer>,
        plan_blob: Vec<u8>,
        unprovenanced: u64,
    },
    GateIntent {
        id: ErasureId,
        ts: u64,
    },
    Gated {
        id: ErasureId,
        gated_seq: u64,
        epoch: u64,
        ts: u64,
    },
    KeysDestroying {
        id: ErasureId,
        vault_generation: u64,
    },
    PurgeStart {
        id: ErasureId,
        ts: u64,
    },
    LayerProgress {
        id: ErasureId,
        layer: WitnessLayer,
        cursor: Vec<u8>,
        units_done: u64,
        bytes_freed: u64,
        attempt: u32,
    },
    StoreProgress {
        id: ErasureId,
        phase: u8,
        cursor: Vec<u8>,
        units_done: u64,
        bytes_freed: u64,
        attempt: u32,
    },
    CollapseKeys {
        id: ErasureId,
        entries: Vec<(Vec<u8>, u64)>,
    },
    TempFile {
        id: ErasureId,
        path: String,
    },
    Verified {
        id: ErasureId,
        witness_root: [u8; 32],
        attempt: u32,
    },
    Sealed {
        id: ErasureId,
        guarantee: u8,
        exceptions: Vec<ErasureException>,
    },
    Completed {
        id: ErasureId,
        ts: u64,
    },
    Failed {
        id: ErasureId,
        layer: Option<WitnessLayer>,
        kind: LayerErrorKind,
        attempt: u32,
    },
    Quarantined {
        id: ErasureId,
        layer: WitnessLayer,
    },
    Summary {
        id_hmac: [u8; 32],
        plan_hmac: [u8; 32],
        guarantee: u8,
        completed_at: u64,
    },
}
```

### L556 · impl · `JournalRecord`
```rust
impl JournalRecord {
    pub(crate) fn encode_frame(&self, max_plan_bytes: u32) -> Result<Vec<u8>, ErasureError>
    pub(crate) fn decode_body(body: &[u8]) -> Result<Self, ErasureError>
}
```

### L963 · struct · `ByteReader` · pub(crate)
```rust
pub(crate) struct ByteReader<'a> {
    buf: &'a [u8],
    pos: usize,
}
```

### L968 · impl · `<'a> ByteReader<'a>`
```rust
impl<'a> ByteReader<'a> {
    pub(crate) fn new(buf: &'a [u8]) -> Self
    pub(crate) fn is_empty(&self) -> bool
    pub(crate) fn read_bytes(&mut self, len: usize) -> Result<&'a [u8], ErasureError>
    pub(crate) fn read_u8(&mut self) -> Result<u8, ErasureError>
    pub(crate) fn read_u16(&mut self) -> Result<u16, ErasureError>
    pub(crate) fn read_u32(&mut self) -> Result<u32, ErasureError>
    pub(crate) fn read_u64(&mut self) -> Result<u64, ErasureError>
    pub(crate) fn read_i64(&mut self) -> Result<i64, ErasureError>
    pub(crate) fn read_arr32_or_16(&mut self) -> Result<[u8; 16], ErasureError>
    pub(crate) fn read_arr32(&mut self) -> Result<[u8; 32], ErasureError>
}
```

### L1044 · struct · `JournalOpenResult` · pub(crate)
```rust
pub(crate) struct JournalOpenResult {
    pub journal: Journal,
    pub records: Vec<JournalRecord>,
    pub torn_tail_truncated: bool,
    pub corrupt: bool,
}
```

### L1052 · struct · `Journal` · pub(crate)
```rust
pub(crate) struct Journal {
    io: StoreIo,
    dir: PathBuf,
    path: PathBuf,
    file: Option<Arc<Mutex<Box<dyn VfsFile>>>>,
    offset: u64,
    reserved_len: u64,
    reserve_bytes: u64,
    max_plan_bytes: u32,
    poisoned: Arc<AtomicBool>,
    completed_since_compact: u64,
}
```

### L1065 · impl · `std::fmt::Debug for Journal`
```rust
impl std::fmt::Debug for Journal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L1077 · impl · `Journal`
```rust
impl Journal {
    pub async fn open( io: StoreIo, dir: PathBuf, reserve_bytes: u64, max_plan_bytes: u32, ) -> Result<JournalOpenResult, ErasureError>
    fn corrupt_stub( io: StoreIo, dir: PathBuf, path: PathBuf, reserve_bytes: u64, max_plan_bytes: u32, ) -> Self
    pub fn is_poisoned(&self) -> bool
    pub fn poison(&self)
    pub fn offset(&self) -> u64
    pub fn completed_since_compact(&self) -> u64
    async fn ensure_initialized(&mut self) -> Result<Arc<Mutex<Box<dyn VfsFile>>>, ErasureError>
    pub async fn append_batch(&mut self, records: &[JournalRecord]) -> Result<(), ErasureError>
    pub fn has_space_for(&self, estimated_bytes: u64) -> bool
    pub async fn compact(&mut self, records: &[JournalRecord]) -> Result<(), ErasureError>
}
```


## `crates/contextra-store/src/erasure/mod.rs`

### L61 · struct · `StoreErasureConfig` · pub
```rust
pub struct StoreErasureConfig {
    pub dir: PathBuf,
    pub reserve_bytes: u64,
    pub max_open_jobs: u32,
    pub max_plan_bytes: u32,
    pub erase_io_share: f32,
    pub pending_retry_limit: u32,
}
```

### L76 · impl · `StoreErasureConfig`
```rust
impl StoreErasureConfig {
    pub fn for_data_dir(data_dir: &Path) -> Self
}
```

### L92 · struct · `BootReport` · pub
```rust
pub struct BootReport {
    pub fail_closed: bool,
    pub jobs_open: u32,
    pub torn_tail_truncated: bool,
    pub pending_deleted: u32,
    pub orphans: Vec<PathBuf>,
}
```

- L106 · privat · `fn layer_map_key(layer: &WitnessLayer) -> (u8, String)`
### L112 · struct · `Job` · pub(crate)
```rust
pub(crate) struct Job {
    pub id: ErasureId,
    pub state: ErasureState,
    pub plan: Arc<ResolvedScope>,
    pub policy: ErasurePolicy,
    pub expected_layers: Vec<WitnessLayer>,
    pub gated_seq: Option<Seq>,
    pub layer_cursor: BTreeMap<(u8, String), LayerProgress>,
    pub layer_attempts: BTreeMap<(u8, String), u32>,
    pub layer_remaining: BTreeMap<(u8, String), u64>,
    pub collapse: CollapseMap,
    pub attempt: u32,
    pub guarantee_reached: Guarantee,
    pub exceptions: Vec<ErasureException>,
    pub holds: u32,
    pub requested_at: u64,
    pub gated_at: Option<u64>,
    pub sealed_at: Option<u64>,
    pub purge_started: bool,
    pub keys_destroyed: bool,
    pub sealed_flag: Arc<AtomicBool>,
    pub raw_records: Vec<JournalRecord>,
}
```

### L136 · impl · `Job`
```rust
impl Job {
    fn transition_to(&mut self, next: ErasureState) -> Result<(), ErasureError>
    fn to_job_gate(&self) -> JobGate
    fn to_status(&self) -> ErasureStatus
    fn to_job_view(&self) -> JobView
}
```

### L247 · struct · `KernelState` · pub(crate)
```rust
pub(crate) struct KernelState {
    pub jobs: BTreeMap<ErasureId, Job>,
    pub completed_summaries: BTreeMap<ErasureId, ErasureStatus>,
    pub summary_records: Vec<JournalRecord>,
    pub journal: Journal,
}
```

### L254 · impl · `KernelState`
```rust
impl KernelState {
    fn rebuild_collapse_map(&self) -> Arc<CollapseMap>
    fn open_job_count(&self) -> usize
}
```

### L283 · struct · `StoreErasureKernel` · pub
```rust
pub struct StoreErasureKernel {
    cfg: StoreErasureConfig,
    health: Arc<crate::lsm::health::HealthState>,
    clock: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::Clock>>>,
    deps: OnceLock<StoreDeps>,
    gate: Arc<StoreGate>,
    pending: Arc<PendingDelete>,
    state: Arc<crate::lsm::lock_order::OrderedMutex<KernelState>>,
    status_cache: Arc<parking_lot::RwLock<BTreeMap<ErasureId, ErasureStatus>>>,
    open_views_cache: Arc<parking_lot::RwLock<Vec<JobView>>>,
    sealed_flags_cache: Arc<parking_lot::RwLock<BTreeMap<ErasureId, Arc<AtomicBool>>>>,
    global_collapse: Arc<parking_lot::RwLock<Arc<CollapseMap>>>,
    erasure_log_key: [u8; 32],
    quarantine_first_seen: parking_lot::Mutex<BTreeMap<PathBuf, u64>>,
}
```

### L300 · impl · `StoreErasureKernel`
```rust
impl StoreErasureKernel {
    pub(crate) async fn begin_purge_inner( &self, id: ErasureId, ) -> Result<(Arc<ResolvedScope>, u32), ErasureError>
    pub(crate) async fn open_early( cfg: StoreErasureConfig, data_dir: PathBuf, io: crate::io_seam::StoreIo, health: Arc<crate::lsm::health::HealthState>, clock: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::Clock>>>, key_source: &dyn KeyMaterialSource, ) -> Result<(Self, BootReport), ErasureError>
    pub(crate) fn attach_deps(&self, deps: StoreDeps)
    fn deps_ref(&self) -> Result<&StoreDeps, ErasureError>
    fn apply_record_to_jobs( jobs: &mut BTreeMap<ErasureId, Job>, summary_records: &mut Vec<JournalRecord>, rec: &JournalRecord, ) -> Result<(), ErasureError>
    pub(crate) async fn finalize_boot_gates( &self, last_applied_seq: u64, ) -> Result<(), ErasureError>
    pub(crate) fn gate_ref(&self) -> &Arc<StoreGate>
    pub(crate) fn pending_ref(&self) -> &Arc<PendingDelete>
    pub(crate) fn collapse_snapshot(&self) -> Arc<CollapseMap>
    pub(crate) fn global_collapse_handle(&self) -> Arc<parking_lot::RwLock<Arc<CollapseMap>>>
    pub fn pending_delete_notify(&self) -> Arc<tokio::sync::Notify>
    pub async fn register_collapse( &self, id: ErasureId, entries: Vec<(Vec<u8>, u64)>, ) -> Result<(), ErasureError>
    fn refresh_caches(&self, ks: &KernelState)
    fn default_expected_layers() -> Vec<WitnessLayer>
    async fn erase_segment_layers( &self, deps: &StoreDeps, scope: &Arc<ResolvedScope>, cx: &PurgeCx<'_>, ) -> Result<(u64, u64), ErasureError>
    pub fn quarantine_has_blockers(&self) -> Result<bool, ErasureError>
    pub fn discard_quarantine(&self) -> Result<usize, ErasureError>
}
```

### L941 · impl · `ErasureKernel for StoreErasureKernel`
```rust
impl ErasureKernel for StoreErasureKernel {
    fn accept<'a>( &'a self, req: &'a EraseRequest, plan: &'a ResolvedScope, ) -> BoxFuture<'a, Result<AcceptReceipt, ErasureError>>
    fn publish_gate<'a>( &'a self, id: ErasureId, ) -> BoxFuture<'a, Result<GateReceipt, ErasureError>>
    fn begin_purge<'a>(&'a self, id: ErasureId) -> BoxFuture<'a, Result<(), ErasureError>>
    fn purge_store<'a>( &'a self, id: ErasureId, cx: &'a PurgeCx<'a>, ) -> BoxFuture<'a, Result<PurgeOutcome, ErasureError>>
    fn record_layer<'a>( &'a self, id: ErasureId, layer: &'a WitnessLayer, p: &'a LayerProgress, ) -> BoxFuture<'a, Result<(), ErasureError>>
    fn seal<'a>( &'a self, id: ErasureId, w: &'a [LayerWitness], ) -> BoxFuture<'a, Result<SealReceipt, ErasureError>>
    fn complete<'a>(&'a self, id: ErasureId) -> BoxFuture<'a, Result<(), ErasureError>>
    fn fail<'a>( &'a self, id: ErasureId, layer: Option<&'a WitnessLayer>, kind: LayerErrorKind, ) -> BoxFuture<'a, Result<ErasureState, ErasureError>>
    fn open_jobs(&self) -> Vec<JobView>
    fn status(&self, id: ErasureId) -> Option<ErasureStatus>
    fn privileged_reader(&self, id: ErasureId) -> Result<Arc<dyn PrivilegedRead>, ErasureError>
    fn gate(&self) -> Arc<dyn ReadGate>
    fn store_scanners(&self) -> Vec<Arc<dyn LayerScanner>>
}
```

### L1775 · impl · `StoreErasureKernel`
```rust
impl StoreErasureKernel {
    async fn erase_segment_layers( &self, deps: &StoreDeps, scope: &Arc<ResolvedScope>, cx: &PurgeCx<'_>, ) -> Result<(u64, u64), ErasureError>
    pub fn quarantine_has_blockers(&self) -> Result<bool, ErasureError>
    pub fn discard_quarantine(&self) -> Result<usize, ErasureError>
}
```

- L1862 · privat · `fn scan_and_prune_quarantine( io: &crate::io_seam::StoreIo, data_dir: &Path, retention: std::time::Duration, clock: &dyn contextra_ports::Clock, seen_map: &parking_lot::Mutex<BTreeMap<PathBuf, u64>>, ) -> Result<Vec<PathBuf>, ErasureError>`

## `crates/contextra-store/src/erasure/pending.rs`

### L20 · struct · `PendingDelete` · pub(crate)
```rust
pub(crate) struct PendingDelete {
    io: StoreIo,
    data_dir: PathBuf,
    list_path: PathBuf,
    state: Mutex<PendingState>,
    notify: Arc<Notify>,
    retry_limit: u32,
    leases: Arc<FileLeaseRegistry>,
    manifest: OnceLock<Arc<crate::manifest::Manifest>>,
}
```

### L33 · struct · `PendingState` · privat
```rust
struct PendingState {
    entries: BTreeSet<String>,
    retries: u32,
}
```

### L39 · impl · `PendingDelete`
```rust
impl PendingDelete {
    fn is_safe_relative(path: &Path) -> bool
    pub async fn open( io: StoreIo, erasure_dir: &Path, data_dir: PathBuf, retry_limit: u32, ) -> Result<Self, ErasureError>
    pub(crate) fn attach_manifest(&self, manifest: Arc<crate::manifest::Manifest>)
    pub fn leases(&self) -> &Arc<FileLeaseRegistry>
    pub fn notify_handle(&self) -> Arc<Notify>
    pub(crate) async fn snapshot_entries(&self) -> BTreeSet<String>
    fn to_absolute(&self, relative: &str) -> PathBuf
    fn encode(entries: &BTreeSet<String>) -> Result<Vec<u8>, ErasureError>
    fn decode(bytes: &[u8]) -> Result<BTreeSet<String>, ErasureError>
    pub async fn remove_after_commit(&self, paths: &[PathBuf]) -> Result<u32, ErasureError>
    pub async fn has_outstanding(&self) -> bool
    pub async fn any_outstanding(&self, paths: &[PathBuf]) -> bool
    pub async fn drain_pending(&self) -> Result<u32, ErasureError>
}
```


## `crates/contextra-store/src/erasure/purge_lsm.rs`

### L32 · struct · `StoreDeps` · pub(crate)
```rust
pub(crate) struct StoreDeps {
    pub data_dir: PathBuf,
    pub io: StoreIo,
    pub key_manager: Option<Arc<KeyManager>>,
    pub state: Arc<crate::lsm::lock_order::OrderedRwLock<LsmState>>,
    pub sstables: Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
    pub pipeline: crate::lsm::actor::Mfw5PipelineHandle,
    pub snapshot_registry: Arc<SnapshotRegistry>,
    pub manifest: Arc<Manifest>,
    pub block_cache: Arc<BlockCache>,
    pub budget: Arc<ResourceTracker>,
    pub flush_mutex: Arc<crate::lsm::lock_order::OrderedMutex<()>>,
    pub catalog_mutex: Arc<crate::lsm::lock_order::OrderedMutex<()>>,
    pub sealed_wal_paths: Arc<Mutex<Vec<PathBuf>>>,
    pub wal_anchor: Arc<parking_lot::Mutex<(u32, [u8; 16])>>,
    pub segment_counter: Arc<std::sync::atomic::AtomicU64>,
    pub quarantine_retention: std::time::Duration,
    pub staged_ssts: Arc<crate::lsm::ops::cutover::StagedSsts>,
    pub spawner: crate::lsm::lifetime::StoreSpawner,
}
```

- L56 · pub(crate) · `pub(crate) async fn finish<T>( handle: tokio::task::JoinHandle<Result<T, ErasureError>>, ) -> Result<T, ErasureError>`
- L69 · pub(crate) · `pub(crate) async fn commit_swap( deps: StoreDeps, pending: Arc<PendingDelete>, old: Arc<SstableReader>, replacement: Option<(PathBuf, Arc<SstableReader>)>, ) -> Result<bool, ErasureError>`
- L123 · pub(crate) · `pub(crate) async fn purge_memtables(deps: &StoreDeps, filter: &EraseFilter) -> (u64, u64)`
- L153 · privat · `fn sstable_overlaps_filter( sst: &SstableReader, scope: &ResolvedScope, collapse: &CollapseMap, ) -> bool`
### L177 · struct · `CompactTickJob` · pub(crate)
```rust
pub(crate) struct CompactTickJob<'a> {
    pub id: ErasureId,
    pub scope: &'a ResolvedScope,
    pub filter: &'a EraseFilter,
    pub collapse: &'a CollapseMap,
    pub reserve_bytes: u64,
    pub attempt: u32,
}
```

- L190 · pub(crate) · `pub(crate) async fn erase_compact_tick( deps: &StoreDeps, job: CompactTickJob<'_>, cx: &PurgeCx<'_>, pending: &Arc<PendingDelete>, journal: &crate::lsm::lock_order::OrderedMutex<crate::erasure::KernelState>, ) -> Result<(Option<Cursor>, u64, u64), ErasureError>`
- L433 · pub(crate) · `pub(crate) async fn erase_wal_cut( deps: &StoreDeps, gate: &Arc<StoreGate>, filter: &EraseFilter, pending: &Arc<PendingDelete>, ) -> Result<(u64, u64), ErasureError>`
- L451 · privat · `async fn erase_wal_cut_inner( deps: &StoreDeps, gate: &StoreGate, filter: &EraseFilter, pending: &PendingDelete, ) -> Result<(u64, u64), ErasureError>`
### L611 · struct · `StorePrivilegedReader` · pub(crate)
```rust
pub(crate) struct StorePrivilegedReader {
    deps: StoreDeps,
    scope: Arc<ResolvedScope>,
    sealed: Arc<AtomicBool>,
}
```

### L617 · impl · `StorePrivilegedReader`
```rust
impl StorePrivilegedReader {
    pub fn new(deps: StoreDeps, scope: Arc<ResolvedScope>, sealed: Arc<AtomicBool>) -> Self
    fn scope_err() -> ErasureError
    fn check_prefix_in_scope(&self, prefix: &[u8]) -> bool
}
```

### L644 · impl · `PrivilegedRead for StorePrivilegedReader`
```rust
impl PrivilegedRead for StorePrivilegedReader {
    fn get<'a>(&'a self, raw_key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>, ErasureError>>
    fn scan_prefix<'a>( &'a self, prefix: &'a [u8], after: Option<&'a [u8]>, limit: usize, ) -> BoxFuture<'a, Result<Vec<(Bytes, Bytes)>, ErasureError>>
}
```

### L773 · struct · `KernelStoreScanner` · pub(crate)
```rust
pub(crate) struct KernelStoreScanner {
    layer: WitnessLayer,
    deps: StoreDeps,
    detect: fn(&contextra_ports::erasure::KeyScope, &[u8]) -> bool,
}
```

### L780 · impl · `KernelStoreScanner`
```rust
impl KernelStoreScanner {
    pub fn new(layer: WitnessLayer, deps: StoreDeps) -> Self
    fn positive_control( &self, session: &mut ScanSession, probe: Option<Vec<u8>>, ) -> contextra_types::Result<()>
    fn is_canary_key(key: &[u8]) -> bool
}
```

### L833 · impl · `LayerScanner for KernelStoreScanner`
```rust
impl LayerScanner for KernelStoreScanner {
    fn layer(&self) -> WitnessLayer
    fn scan_units( &self, session: &mut ScanSession, _ctx: &RequestContext, scope: &ResolvedScope, ) -> contextra_types::Result<()>
}
```

- L958 · pub(crate) · `pub(crate) fn build_filter(gate: &StoreGate, collapse: &Arc<CollapseMap>) -> EraseFilter`
- L963 · pub(crate) · `pub(crate) fn collect_temp_file_paths(data_dir: &Path, records: &[JournalRecord]) -> Vec<PathBuf>`

## `crates/contextra-store/src/erasure/purge_segments.rs`

- L32 · pub(crate) · `pub(crate) fn payload_kind_matches(kind: Csg2Kind, want: Csg2Kind) -> bool`
- L38 · pub(crate) · `pub(crate) fn payload_slots( seg: &SegmentRef, bytes: Bytes, km: Option<&KeyManager>, ) -> Result<Vec<(ChunkSlot, Bytes)>>`
- L75 · privat · `fn residual_slots( seg: &SegmentRef, bytes: Bytes, km: Option<&KeyManager>, erase: &Eraser<'_>, ) -> Result<BTreeSet<ChunkSlot>>`
### L91 · struct · `Eraser` · pub(crate)
```rust
pub(crate) struct Eraser<'a> {
    keys: &'a KeyScope,
    gate: &'a GateSnapshot,
    chain_seq: Seq,
}
```

### L98 · impl · `Eraser<'_>`
```rust
impl Eraser<'_> {
    fn hits(&self, key: &[u8]) -> bool
}
```

- L106 · privat · `fn rewritten_name(old: &str, n: u64) -> String`
- L134 · privat · `fn rewrite_bytes( seg: &SegmentRef, bytes: Bytes, km: Option<&KeyManager>, erased: &BTreeSet<ChunkSlot>, ) -> Result<(Vec<u8>, [u8; 8])>`
### L164 · struct · `Rewrite` · privat
```rust
struct Rewrite {
    index: usize,
    erased: BTreeSet<ChunkSlot>,
    bytes: Bytes,
}
```

- L171 · privat · `async fn plan( deps: &StoreDeps, artifacts: &FusedFlushArtifacts, erase: &Eraser<'_>, ) -> std::result::Result<Vec<Rewrite>, ErasureError>`
- L199 · pub(crate) · `pub(crate) async fn erase_segments_cost( deps: &StoreDeps, keys: &KeyScope, gate: &GateSnapshot, ) -> std::result::Result<u64, ErasureError>`
- L225 · pub(crate) · `pub(crate) async fn erase_segments( deps: &StoreDeps, keys: Arc<KeyScope>, gate: Arc<GateSnapshot>, pending: &Arc<PendingDelete>, ) -> std::result::Result<(u64, u64), ErasureError>`
- L239 · privat · `async fn erase_segments_inner( deps: &StoreDeps, keys: &KeyScope, gate: &GateSnapshot, pending: &PendingDelete, ) -> std::result::Result<(u64, u64), ErasureError>`
- L348 · pub(crate) · `pub(crate) fn scan_segments_sync( deps: &StoreDeps, kind: Csg2Kind, mut visit: impl FnMut([u8; 32], &[u8]), ) -> Result<()>`

## `crates/contextra-store/src/file_lease.rs`

### L15 · enum · `LeaseCheck` · pub
```rust
pub enum LeaseCheck {
    Clear,
    PendingBackupLease,
}
```

### L24 · struct · `FileLeaseRegistry` · pub
```rust
pub struct FileLeaseRegistry {
    active: Mutex<BTreeMap<PathBuf, usize>>,
}
```

### L28 · impl · `FileLeaseRegistry`
```rust
impl FileLeaseRegistry {
    pub fn new() -> Self
    pub fn acquire(self: &Arc<Self>, paths: Vec<PathBuf>) -> FileLeaseGuard
    pub fn is_leased(&self, path: &Path) -> bool
    pub fn check_erase(&self, path: &Path) -> LeaseCheck
    pub fn active_path_count(&self) -> usize
}
```

### L77 · struct · `FileLeaseGuard` · pub
```rust
pub struct FileLeaseGuard {
    registry: Arc<FileLeaseRegistry>,
    paths: Vec<PathBuf>,
}
```

### L82 · impl · `FileLeaseGuard`
```rust
impl FileLeaseGuard {
    pub fn paths(&self) -> &[PathBuf]
}
```

### L90 · impl · `Drop for FileLeaseGuard`
```rust
impl Drop for FileLeaseGuard {
    fn drop(&mut self)
}
```


## `crates/contextra-store/src/io_budget.rs`

### L20 · struct · `TokenBucket` · pub
```rust
pub struct TokenBucket {
    bytes_written: u64,
    last_reset_nanos: u64,
    max_bps: u64,
    clock: Arc<dyn Clock>,
}
```

### L27 · impl · `std::fmt::Debug for TokenBucket`
```rust
impl std::fmt::Debug for TokenBucket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L37 · impl · `TokenBucket`
```rust
impl TokenBucket {
    pub fn new(max_bps: u64, clock: Arc<dyn Clock>) -> Self
    pub fn charge_step(&mut self, bytes: u64) -> Option<Duration>
    pub fn charge_step_with_limit(&mut self, bytes: u64, effective_bps: u64) -> Option<Duration>
    pub fn on_sleep_complete(&mut self)
    pub fn on_sleep_complete_with_limit(&mut self, effective_bps: u64)
    pub async fn charge(&mut self, bytes: u64)
}
```

### L105 · struct · `SharedBucketState` · privat
```rust
struct SharedBucketState {
    total_bucket: TokenBucket,
    erase_bucket: TokenBucket,
    last_compaction_waiter_nanos: u64,
    last_erase_waiter_nanos: u64,
    jitter_state: u64,
}
```

### L119 · struct · `StoreIoBudget` · pub
```rust
pub struct StoreIoBudget {
    state: Arc<Mutex<SharedBucketState>>,
    clock: Arc<dyn Clock>,
    pressure_rx: watch::Receiver<SystemPressure>,
    max_io_bytes_per_second: u64,
    erase_io_share: f32,
}
```

### L127 · impl · `StoreIoBudget`
```rust
impl StoreIoBudget {
    pub fn new( max_io_bytes_per_second: u64, erase_io_share: f32, clock: Arc<dyn Clock>, pressure_rx: watch::Receiver<SystemPressure>, ) -> Self
    fn next_jitter_ms(&self, base_ms: u64) -> u64
    fn effective_erase_bps( &self, now_nanos: u64, last_compaction_nanos: u64, hint: PressureHint, ) -> u64
    fn effective_compaction_bps(&self, now_nanos: u64, last_erase_nanos: u64) -> u64
}
```

### L212 · impl · `IoBudget for StoreIoBudget`
```rust
impl IoBudget for StoreIoBudget {
    fn acquire<'a>( &'a self, class: IoClass, bytes: u64, ) -> BoxFuture<'a, Result<(), ErasureError>>
    fn pressure(&self) -> PressureHint
}
```


## `crates/contextra-store/src/io_seam.rs`

- L25 · pub · `pub fn temp_path_for(target: &Path) -> PathBuf`
- L38 · pub(crate) · `pub(crate) fn parent_dir(path: &Path) -> &Path`
- L49 · pub · `pub fn is_legacy_temp_name(file_name: &str) -> bool`
- L64 · privat · `fn copy_durable_blocking(vfs: &dyn Vfs, from: &Path, to: &Path) -> Result<u64>`
- L98 · privat · `fn copy_range(src: &dyn VfsFile, dst: &dyn VfsFile, total: u64) -> Result<()>`
- L124 · privat · `fn write_all_at(dst: &dyn VfsFile, mut data: &[u8], mut offset: u64) -> Result<()>`
### L145 · struct · `StoreIo` · pub
```rust
pub struct StoreIo {
    vfs: Arc<dyn Vfs>,
    real_fs: bool,
}
```

### L151 · impl · `std::fmt::Debug for StoreIo`
```rust
impl std::fmt::Debug for StoreIo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L157 · impl · `StoreIo`
```rust
impl StoreIo {
    fn real() -> Self
    pub fn new(vfs: Arc<dyn Vfs>) -> Self
    pub fn supports_mmap(&self) -> bool
    pub fn open_mmap_source(&self, path: &Path) -> Result<Option<std::fs::File>>
    pub fn vfs(&self) -> &Arc<dyn Vfs>
    pub fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>>
    pub async fn open_async(&self, path: &Path, opts: VfsOpenOptions) -> Result<Box<dyn VfsFile>>
    pub async fn read(&self, path: &Path) -> Result<Vec<u8>>
    pub async fn read_at(&self, path: &Path, offset: u64, len: usize) -> Result<Vec<u8>>
    pub async fn write_atomic(&self, path: &Path, data: Vec<u8>) -> Result<()>
    pub async fn set_readonly(&self, path: &Path) -> Result<()>
    pub async fn copy_durable(&self, from: &Path, to: &Path) -> Result<u64>
    pub async fn create_dir_all(&self, path: &Path) -> Result<()>
    pub async fn remove_file(&self, path: &Path) -> Result<()>
    pub async fn rename(&self, from: &Path, to: &Path) -> Result<()>
    pub async fn exists(&self, path: &Path) -> Result<bool>
    pub async fn len(&self, path: &Path) -> Result<u64>
    pub async fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>>
    pub async fn sync_parent_dir(&self, path: &Path) -> Result<()>
    pub async fn sync_file(&self, path: &Path) -> Result<()>
    pub async fn sync_dir(&self, path: &Path) -> Result<()>
}
```


## `crates/contextra-store/src/io_seam/append_file.rs`

### L5 · struct · `AppendFile` · pub(crate)
```rust
pub(crate) struct AppendFile {
    file: Box<dyn VfsFile>,
    committed_len: u64,
    poisoned: bool,
}
```

### L12 · enum · `IoFault` · pub(crate)
```rust
pub(crate) enum IoFault {
    #[error("partial append failed after {written} bytes: {source}")]
    PartialWrite { written: usize, source: io::Error },
    #[error("append ran out of space after {written} bytes")]
    NoSpace { written: usize },
    #[error("sync failed after append: {0}")]
    SyncFailed(io::Error),
    #[error("append file handle is poisoned")]
    Poisoned,
    #[error("blocking append task failed: {0}")]
    TaskFailed(String),
    #[error("append returned zero bytes after {written} bytes")]
    WriteZero { written: usize },
}
```

### L27 · impl · `AppendFile`
```rust
impl AppendFile {
    pub(crate) fn new(file: Box<dyn VfsFile>, committed_len: u64) -> Self
    pub(crate) fn committed_len(&self) -> u64
    pub(crate) fn append_durable(&mut self, bytes: &[u8]) -> Result<(), IoFault>
    pub(crate) fn read_all(&self) -> io::Result<Vec<u8>>
    pub(crate) fn truncate_durable(&mut self, len: u64) -> io::Result<()>
    fn rollback_error(&mut self, error: IoFault, _written: usize) -> Result<(), IoFault>
    pub(crate) fn replace_file(&mut self, file: Box<dyn VfsFile>, committed_len: u64)
    pub(crate) fn sync_all(&mut self) -> Result<(), IoFault>
}
```


## `crates/contextra-store/src/io_seam/env.rs`

### L13 · type · `FreeSpaceProbe` · pub
```rust
pub type FreeSpaceProbe = dyn Fn(&Path) -> std::io::Result<u64> + Send + Sync;
```

### L17 · struct · `StoreEnv` · pub
```rust
pub struct StoreEnv {
    pub io: StoreIo,
    pub clock: Arc<dyn Clock>,
    pub rng: Arc<dyn Rng>,
    pub free_space: Arc<FreeSpaceProbe>,
}
```

### L28 · impl · `StoreEnv`
```rust
impl StoreEnv {
    pub fn system() -> Self
    pub fn with_io(io: StoreIo) -> Self
}
```

### L48 · impl · `Default for StoreEnv`
```rust
impl Default for StoreEnv {
    fn default() -> Self
}
```

### L54 · impl · `std::fmt::Debug for StoreEnv`
```rust
impl std::fmt::Debug for StoreEnv {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```


## `crates/contextra-store/src/io_seam/real_fs.rs`

- L11 · privat · `fn not_found_or_io(path: &Path, e: std::io::Error) -> ContextraError`
- L20 · pub(crate) · `pub(crate) fn set_readonly_verified(path: &Path) -> Result<()>`
- L51 · pub(crate) · `pub(crate) fn sync_written(file: &dyn VfsFile, grew: bool) -> std::io::Result<()>`
### L61 · struct · `RealFs` · pub
```rust
pub struct RealFs;
```

### L63 · impl · `RealFs`
```rust
impl RealFs {
    fn write_atomic_with(&self, path: &Path, data: &[u8], private: bool) -> Result<()>
}
```

### L108 · impl · `Vfs for RealFs`
```rust
impl Vfs for RealFs {
    fn open_sealed_source(&self, path: &Path) -> Result<Option<std::fs::File>>
    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>>
    fn read(&self, path: &Path) -> Result<Vec<u8>>
    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()>
    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> Result<()>
    fn create_dir_all(&self, path: &Path) -> Result<()>
    fn remove_file(&self, path: &Path) -> Result<()>
    fn rename(&self, from: &Path, to: &Path) -> Result<()>
    fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>>
    fn exists(&self, path: &Path) -> Result<bool>
    fn len(&self, path: &Path) -> Result<u64>
    fn set_readonly(&self, path: &Path) -> Result<()>
    fn list_dir(&self, path: &Path) -> Result<Vec<String>>
    fn sync_dir(&self, path: &Path) -> Result<()>
}
```

### L248 · struct · `RealFsFile` · pub
```rust
pub struct RealFsFile {
    file: std::fs::File,
}
```

### L252 · impl · `RealFsFile`
```rust
impl RealFsFile {
    pub fn new(file: std::fs::File) -> Self
    pub fn file(&self) -> &std::fs::File
}
```

### L264 · impl · `VfsFile for RealFsFile`
```rust
impl VfsFile for RealFsFile {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize>
    fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize>
    fn set_len(&self, len: u64) -> std::io::Result<()>
    fn len(&self) -> std::io::Result<u64>
    fn sync_data(&self) -> std::io::Result<()>
    fn sync_all(&self) -> std::io::Result<()>
}
```


## `crates/contextra-store/src/key_source.rs`

### L9 · trait · `KeyMaterialSource`
```rust
pub trait KeyMaterialSource: Send + Sync + Debug + 'static {
    fn fill_key_bytes(&self, dest: &mut [u8]) -> Result<()>;
}
```

### L17 · struct · `OsKeyMaterialSource` · pub
```rust
pub struct OsKeyMaterialSource;
```

### L19 · impl · `KeyMaterialSource for OsKeyMaterialSource`
```rust
impl KeyMaterialSource for OsKeyMaterialSource {
    fn fill_key_bytes(&self, dest: &mut [u8]) -> Result<()>
}
```

### L32 · struct · `StaticKeyMaterialSource` · pub
```rust
pub struct StaticKeyMaterialSource {
    key_stream: std::sync::Arc<parking_lot::Mutex<Vec<u8>>>,
}
```

### L36 · impl · `StaticKeyMaterialSource`
```rust
impl StaticKeyMaterialSource {
    pub fn new(bytes: Vec<u8>) -> Self
}
```

### L45 · impl · `KeyMaterialSource for StaticKeyMaterialSource`
```rust
impl KeyMaterialSource for StaticKeyMaterialSource {
    fn fill_key_bytes(&self, dest: &mut [u8]) -> Result<()>
}
```


## `crates/contextra-store/src/limits.rs`

- L30 · pub(crate) · `pub(crate) fn validate_key(key: &[u8]) -> Result<()>`
- L43 · pub(crate) · `pub(crate) fn validate_value(value: &[u8]) -> Result<()>`
- L55 · pub(crate) · `pub(crate) fn check_replayable(ops: &[WalOp], commit_seq: u64) -> Result<()>`
- L77 · privat · `fn encoded_op_len(op: &WalOp) -> usize`
- L98 · pub(crate) · `pub(crate) fn validate_ops(ops: &[WalOp]) -> Result<()>`

## `crates/contextra-store/src/loom_api.rs`

### L13 · struct · `GateModel` · pub
```rust
pub struct GateModel {
    inner: StoreGate,
}
```

### L17 · impl · `Default for GateModel`
```rust
impl Default for GateModel {
    fn default() -> Self
}
```

### L23 · impl · `GateModel`
```rust
impl GateModel {
    pub fn new() -> Self
    pub fn install_restricted(&self, id: u8, prefix: &[u8]) -> u64
    pub fn install_empty(&self) -> u64
    pub fn set_fail_closed(&self)
    pub fn is_fail_closed(&self) -> bool
    pub fn is_active(&self) -> bool
    pub fn check(&self, raw_key: &[u8]) -> GateDecision
}
```


## `crates/contextra-store/src/lsm/actor.rs`

### L59 · struct · `FlushBarrierSnapshot` · pub
```rust
pub struct FlushBarrierSnapshot {
    pub cut_seq: CommitSeq,
    pub memtable: Option<Arc<MemTable>>,
    pub time_index_bytes: Vec<u8>,
    pub actor_state_bytes: Vec<u8>,
    pub frozen_views: FrozenViews,
    pub wal_checkpoint: WalCheckpoint,
    pub sealed_wal_path: Option<PathBuf>,
}
```

### L82 · struct · `FlushTrigger` · pub(crate)
```rust
pub(crate) struct FlushTrigger {
    pub(crate) notify: Arc<tokio::sync::Notify>,
    pub(crate) limit_bytes: usize,
}
```

### L88 · struct · `ActorInit` · pub
```rust
pub struct ActorInit {
    pub(crate) reserve: Arc<crate::lsm::reserve::EraseReserve>,
    pub data_dir: PathBuf,
    pub durability_mode: DurabilityMode,
    pub max_segment_bytes: u64,
    pub key_manager: Option<Arc<KeyManager>>,
    pub clock: Arc<dyn Clock>,
    pub rng: Arc<dyn Rng>,
    pub applier: Arc<dyn CommitApplier>,
    pub state: Arc<OrderedRwLock<LsmState>>,
    pub snapshots: Arc<SnapshotRegistry>,
    pub budget: Arc<BudgetLedger>,
    pub initial_seq: CommitSeq,
    pub initial_time_index: TimeIndex,
    pub active_seg_id: u32,
    pub active_seg_path: PathBuf,
    pub active_seg_offset: u64,
    pub active_header_written: bool,
    pub initial_prev_tag: [u8; 16],
    pub initial_catalog_state: CatalogState,
    pub write_deadline: std::time::Duration,
    pub(crate) spawner: crate::lsm::lifetime::StoreSpawner,
    pub(crate) gate: Arc<StoreGate>,
    pub(crate) io: crate::io_seam::StoreIo,
    pub(crate) flush_trigger: Option<FlushTrigger>,
    #[cfg(feature = "fault-injection")]
    pub faults: crate::wal::WalFaults,
}
```

### L126 · enum · `ViewFreeze` · pub
```rust
pub enum ViewFreeze {
    Full,
    DeltaSince(CommitSeq),
}
```

### L133 · enum · `WriterCmd` · privat
```rust
enum WriterCmd {
    Commit {
        req: CommitRequest,
        reservation: BudgetReservation,
        reply: oneshot::Sender<CommitOutcome>,
    },
    FlushBarrier {
        views: ViewFreeze,
        reply: oneshot::Sender<Result<FlushBarrierSnapshot>>,
    },
    SetReadOnlyDegraded {
        degraded: bool,
    },
    StageInfo {
        tenant: TenantId,
        col: CatalogColId,
        reply: oneshot::Sender<Result<StageInfo>>,
    },
    SourceInfo {
        tenant: TenantId,
        col: CatalogColId,
        doc_key: DocKey,
        reply: oneshot::Sender<Result<Option<DocState>>>,
    },
    MarkSourcePurged {
        tenant: TenantId,
        col: CatalogColId,
        doc_key: DocKey,
        reply: oneshot::Sender<Result<()>>,
    },
    Shutdown {
        reply: oneshot::Sender<Result<()>>,
    },
}
```

### L174 · struct · `StageInfo` · pub(crate)
```rust
pub(crate) struct StageInfo {
    pub last_mutation: CommitSeq,
    pub generation: GenerationId,
    pub docs: Vec<(DocKey, u64)>,
}
```

### L184 · enum · `ApplierMsg` · privat
```rust
enum ApplierMsg {
    Batch {
        batch: Arc<DurableBatch>,
        reservation: BudgetReservation,
        reply: oneshot::Sender<CommitOutcome>,
    },
    FlushBarrier {
        cut_seq: CommitSeq,
        views: ViewFreeze,
        actor_state_bytes: Vec<u8>,
        wal_checkpoint: WalCheckpoint,
        sealed_wal_path: Option<PathBuf>,
        reply: oneshot::Sender<Result<FlushBarrierSnapshot>>,
    },
    StageBarrier {
        info: StageInfo,
        reply: oneshot::Sender<Result<StageInfo>>,
    },
    Shutdown {
        reply: oneshot::Sender<Result<()>>,
    },
}
```

### L210 · struct · `Mfw5PipelineHandle` · pub
```rust
pub struct Mfw5PipelineHandle {
    reserve: Arc<crate::lsm::reserve::EraseReserve>,
    tx: mpsc::Sender<WriterCmd>,
    visible_seq: Arc<AtomicU64>,
    visible_watch_rx: watch::Receiver<CommitSeq>,
    snapshots: Arc<SnapshotRegistry>,
    budget: Arc<BudgetLedger>,
    clock: Arc<dyn Clock>,
    write_deadline: std::time::Duration,
    flush_notify: Option<Arc<tokio::sync::Notify>>,
    poisoned_code: Arc<AtomicU8>,
    read_only_degraded: Arc<AtomicBool>,
    time_index: Arc<parking_lot::RwLock<TimeIndex>>,
    applier: Arc<dyn CommitApplier>,
    #[cfg(feature = "fault-injection")]
    pub(crate) faults: crate::wal::WalFaults,
}
```

### L228 · impl · `std::fmt::Debug for Mfw5PipelineHandle`
```rust
impl std::fmt::Debug for Mfw5PipelineHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L238 · impl · `Mfw5PipelineHandle`
```rust
impl Mfw5PipelineHandle {
    pub fn spawn(init: ActorInit) -> Result<Self>
    pub async fn submit(&self, req: CommitRequest) -> CommitOutcome
    async fn reserve_budget(&self, req: &CommitRequest) -> Result<BudgetReservation>
    pub async fn flush_barrier(&self, views: ViewFreeze) -> Result<FlushBarrierSnapshot>
    pub(crate) async fn stage_info( &self, tenant: TenantId, col: CatalogColId, ) -> Result<StageInfo>
    pub(crate) async fn source_info( &self, tenant: TenantId, col: CatalogColId, doc_key: DocKey, ) -> Result<Option<DocState>>
    pub(crate) async fn mark_source_purged( &self, tenant: TenantId, col: CatalogColId, doc_key: DocKey, ) -> Result<()>
    fn poisoned_error(&self) -> ContextraError
    pub async fn set_read_only_degraded(&self, degraded: bool)
    pub async fn shutdown(&self) -> Result<()>
    pub fn pin_current(&self) -> crate::txn::SnapshotGuard
    pub fn gc_horizon(&self) -> u64
    pub fn visible_atomic(&self) -> &AtomicU64
    pub fn visible_seq_u64(&self) -> u64
    pub fn watch_visible(&self) -> watch::Receiver<CommitSeq>
    pub fn resolve_time_at(&self, unix_ms: u64) -> Option<CommitSeq>
    pub fn ensure_unpoisoned(&self) -> Result<()>
    pub fn is_poisoned(&self) -> bool
    pub fn poison_cause(&self) -> Option<PoisonCauseKind>
    pub fn is_read_only_degraded(&self) -> bool
    pub fn budget(&self) -> &Arc<BudgetLedger>
    pub fn applier(&self) -> &Arc<dyn CommitApplier>
}
```

- L618 · privat · `fn send_reply<T>(tx: oneshot::Sender<T>, value: T)`
- L627 · privat · `fn poison_once(code: &AtomicU8, cause: PoisonCauseKind)`
- L641 · privat · `fn encode_poison_code(cause: PoisonCauseKind) -> u8`
- L655 · pub(crate) · `pub(crate) fn ensure_unpoisoned(code: &AtomicU8) -> Result<()>`
- L665 · privat · `fn decode_poison_code(code: u8) -> PoisonCauseKind`
### L676 · struct · `WalWriterActorCtx` · privat
```rust
struct WalWriterActorCtx {
    reserve: Arc<crate::lsm::reserve::EraseReserve>,
    prealloc_unsynced: bool,
    rx: mpsc::Receiver<WriterCmd>,
    cancel: tokio_util::sync::CancellationToken,
    apply_tx: mpsc::Sender<ApplierMsg>,
    data_dir: PathBuf,
    durability_mode: DurabilityMode,
    max_segment_bytes: u64,
    key_manager: Option<Arc<KeyManager>>,
    clock: Arc<dyn Clock>,
    rng: Arc<dyn Rng>,
    poisoned_code: Arc<AtomicU8>,
    read_only_degraded: Arc<AtomicBool>,
    next_seq: CommitSeq,
    last_unix_ms: u64,
    seg_id: u32,
    seg_path: PathBuf,
    seg_offset: u64,
    preallocated_len: u64,
    header_written: bool,
    seg_file: Option<Arc<dyn contextra_ports::VfsFile>>,
    write_buf: Vec<u8>,
    prev_tag: [u8; 16],
    boot_random: [u8; 8],
    frame_counter: u32,
    catalog: CatalogState,
    col_mutation: BTreeMap<(TenantId, CatalogColId), CommitSeq>,
    mutation_floor: CommitSeq,
    gate: Arc<StoreGate>,
    io: crate::io_seam::StoreIo,
    #[cfg(feature = "fault-injection")]
    faults: crate::wal::WalFaults,
}
```

### L720 · impl · `WalWriterActorCtx`
```rust
impl WalWriterActorCtx {
    fn poison(&self, cause: PoisonCauseKind)
    fn is_poisoned(&self) -> bool
    fn stage_info(&self, tenant: TenantId, col: CatalogColId) -> Result<StageInfo>
    fn admit_request(&mut self, req: CommitRequest) -> Result<DurableBatch>
    fn prepare_segment_rotation(&mut self) -> Option<PathBuf>
    async fn prefill_wal(&mut self, bound: u64) -> std::io::Result<()>
    fn discard_unwritten_segment(&mut self) -> Result<()>
    async fn ensure_wal_space(&mut self, bound: u64) -> Result<()>
}
```

- L1141 · privat · `async fn release_reserve(reserve: &Arc<crate::lsm::reserve::EraseReserve>)`
- L1150 · privat · `fn into_io(error: ContextraError) -> std::io::Error`
- L1157 · privat · `fn open_segment( io: &crate::io_seam::StoreIo, path: &std::path::Path, ) -> Result<Arc<dyn contextra_ports::VfsFile>>`
- L1169 · privat · `fn prefill_target(preallocated: u64, need: u64, max_segment: u64) -> u64`
- L1175 · privat · `fn prezero(file: &dyn contextra_ports::VfsFile, from: u64, to: u64) -> std::io::Result<()>`
- L1192 · privat · `fn check_erasure_gate(gate: &StoreGate, ops: &[WalOp]) -> Result<()>`
- L1213 · privat · `fn validate_vector(meta: &ColMeta, dim: u32, vals: &[f32]) -> Result<()>`
- L1234 · privat · `fn reject_system_key(key: &[u8]) -> Result<()>`
- L1244 · pub(crate) · `pub(crate) fn col_prefix(tenant: TenantId, col: CatalogColId) -> Vec<u8>`
- L1249 · privat · `fn last_mutation( col_mutation: &BTreeMap<(TenantId, CatalogColId), CommitSeq>, floor: CommitSeq, tenant: TenantId, col: CatalogColId, ) -> CommitSeq`
- L1264 · privat · `fn op_collection(op: &WalOp) -> Option<(TenantId, CatalogColId)>`
- L1279 · privat · `fn split_decimal(bytes: &[u8]) -> Option<(u64, &[u8])>`
- L1285 · privat · `fn col_not_found(tenant: TenantId, col: CatalogColId) -> ContextraError`
- L1296 · privat · `fn is_delete_only(req: &CommitRequest) -> bool`
### L1315 · struct · `WalBatchWrite` · privat
```rust
struct WalBatchWrite {
    do_sync: bool,
    need_header: bool,
    unsynced_growth: bool,
    preallocated_len: u64,
    max_segment_bytes: u64,
    torn_write: Option<usize>,
    injected_sync_errno: Option<i32>,
}
```

- L1331 · privat · `fn write_wal_batch( io: &crate::io_seam::StoreIo, seg_path: &std::path::Path, cached: Option<Arc<dyn contextra_ports::VfsFile>>, bytes: &[u8], offset: u64, ctl: WalBatchWrite, ) -> std::result::Result<(Arc<dyn contextra_ports::VfsFile>, u64), (PoisonCauseKind, String)>`
- L1422 · privat · `fn estimate_request_bytes(req: &CommitRequest) -> u64`
- L1470 · privat · `async fn run_wal_writer_actor(mut ctx: WalWriterActorCtx)`
### L1777 · type · `WalIo` · privat
```rust
type WalIo = std::result::Result<
    (Arc<dyn contextra_ports::VfsFile>, u64),
    (PoisonCauseKind, String),
>;
```

### L1917 · struct · `ApplierTaskCtx` · privat
```rust
struct ApplierTaskCtx {
    state: Arc<OrderedRwLock<LsmState>>,
    time_index: Arc<parking_lot::RwLock<TimeIndex>>,
    applier: Arc<dyn CommitApplier>,
    visible_seq: Arc<AtomicU64>,
    visible_watch_tx: watch::Sender<CommitSeq>,
    poisoned_code: Arc<AtomicU8>,
    flush_trigger: Option<FlushTrigger>,
}
```

- L1927 · privat · `async fn run_applier_task(mut rx: mpsc::Receiver<ApplierMsg>, ctx: ApplierTaskCtx)`
- L2072 · pub(crate) · `pub(crate) fn apply_batch_to_memtable(memtable: &MemTable, batch: &DurableBatch)`
- L2080 · pub(crate) · `pub(crate) fn apply_op_to_memtable(memtable: &MemTable, op: &WalOp, seq: u64)`

## `crates/contextra-store/src/lsm/catalog_state.rs`

### L19 · type · `ColKey` · privat
```rust
type ColKey = (TenantId, CatalogColId);
```

### L20 · type · `DocMapKey` · privat
```rust
type DocMapKey = (TenantId, CatalogColId, DocKey);
```

### L21 · type · `SlotKey` · privat
```rust
type SlotKey = (TenantId, CatalogColId, ChunkSlot);
```

### L25 · struct · `ColMeta` · pub(crate)
```rust
pub(crate) struct ColMeta {
    pub generation: GenerationId,
    pub next_slot: u32,
    pub fingerprint: Option<(u32, Vec<u8>)>,
}
```

### L32 · impl · `Default for ColMeta`
```rust
impl Default for ColMeta {
    fn default() -> Self
}
```

### L44 · enum · `SourceState` · pub
```rust
pub enum SourceState {
    Active,
    Retired,
    #[default]
    Purged,
}
```

### L54 · impl · `SourceState`
```rust
impl SourceState {
    fn to_byte(self) -> u8
    fn from_byte(b: u8) -> Result<Self>
}
```

### L79 · struct · `DocState` · pub
```rust
pub struct DocState {
    pub state: SourceState,
    pub version: u64,
    pub gen: GenerationId,
    pub slots: BTreeSet<ChunkSlot>,
}
```

### L86 · impl · `Default for DocState`
```rust
impl Default for DocState {
    fn default() -> Self
}
```

### L97 · impl · `DocState`
```rust
impl DocState {
    pub fn present(&self) -> bool
}
```

### L106 · struct · `SourceRecord` · pub
```rust
pub struct SourceRecord {
    pub state: SourceState,
    pub version: u64,
    pub gen: GenerationId,
    pub slots: Vec<ChunkSlot>,
}
```

### L117 · impl · `From<DocState> for SourceRecord`
```rust
impl From<DocState> for SourceRecord {
    fn from(d: DocState) -> Self
}
```

- L132 · privat · `fn manifest_slots(bytes: &[u8]) -> Result<Option<(GenerationId, Vec<ChunkSlot>)>>`
### L141 · enum · `ColMetaKey` · privat
```rust
enum ColMetaKey {
    Fingerprint,
    Generation,
}
```

- L147 · privat · `fn decode_col_meta_key(key: &[u8]) -> Option<(ColKey, ColMetaKey)>`
- L164 · pub(crate) · `pub(crate) fn fingerprint_key(tenant: TenantId, col: CatalogColId) -> Bytes`
- L169 · privat · `fn require_current_gen(meta: &ColMeta, gen: GenerationId) -> Result<()>`
- L181 · pub(crate) · `pub(crate) fn generation_key(tenant: TenantId, col: CatalogColId) -> Bytes`
- L186 · pub(crate) · `pub(crate) fn generation_value(generation: GenerationId, next_slot: u32) -> Bytes`
- L196 · pub(crate) · `pub(crate) fn is_system_key(key: &[u8]) -> bool`
- L203 · privat · `fn not_found(tenant: TenantId, col: CatalogColId) -> ContextraError`
- L214 · privat · `fn bad_value(what: &str) -> ContextraError`
### L220 · struct · `CatalogState` · pub
```rust
pub struct CatalogState {
    names: BTreeMap<(TenantId, CollectionName), CatalogColId>,
    cols: BTreeMap<ColKey, ColMeta>,
    docs: BTreeMap<DocMapKey, DocState>,
    retired: BTreeSet<SlotKey>,
    next_col_ids: BTreeMap<TenantId, u32>,
}
```

### L230 · enum · `Undo` · privat
```rust
enum Undo {
    Name((TenantId, CollectionName), Option<CatalogColId>),
    Col(ColKey, Option<ColMeta>),
    Doc(DocMapKey, Option<DocState>),
    RetiredInserted(SlotKey),
    RetiredRemoved(Vec<SlotKey>),
    NextColId(TenantId, Option<u32>),
}
```

### L239 · impl · `CatalogState`
```rust
impl CatalogState {
    pub(crate) fn col_id(&self, tenant: TenantId, name: &CollectionName) -> Option<CatalogColId>
    pub(crate) fn col(&self, tenant: TenantId, col: CatalogColId) -> Option<&ColMeta>
    pub(crate) fn doc(&self, tenant: TenantId, col: CatalogColId, doc_key: &DocKey) -> DocState
    pub(crate) fn source( &self, tenant: TenantId, col: CatalogColId, doc_key: &DocKey, ) -> Option<DocState>
    pub(crate) fn mark_purged( &mut self, tenant: TenantId, col: CatalogColId, doc_key: &DocKey, ) -> Result<()>
    pub(crate) fn present_docs(&self, tenant: TenantId, col: CatalogColId) -> Vec<(DocKey, u64)>
    pub(crate) fn next_col_id(&self, tenant: TenantId) -> Result<CatalogColId>
    pub(crate) fn begin(&mut self) -> CatalogTxn<'_>
    pub(crate) fn apply_batch(&mut self, ops: &[WalOp]) -> Result<()>
    pub fn encode(&self) -> Result<Vec<u8>>
    pub fn decode(data: &[u8]) -> Result<Self>
}
```

### L336 · struct · `CatalogTxn` · pub(crate)
```rust
pub(crate) struct CatalogTxn<'a> {
    state: &'a mut CatalogState,
    undo: Vec<Undo>,
    docs_in_batch: BTreeSet<DocMapKey>,
    committed: bool,
}
```

### L344 · impl · `CatalogTxn<'_>`
```rust
impl CatalogTxn<'_> {
    pub(crate) fn state(&self) -> &CatalogState
    pub(crate) fn commit(mut self)
    fn set_name(&mut self, key: (TenantId, CollectionName), val: Option<CatalogColId>)
    fn set_col(&mut self, key: ColKey, val: ColMeta)
    fn set_doc(&mut self, key: DocMapKey, val: DocState)
    fn existing_col(&self, tenant: TenantId, col: CatalogColId) -> Result<ColMeta>
    pub(crate) fn apply(&mut self, op: &WalOp) -> Result<()>
    fn claim_doc(&mut self, key: &DocMapKey) -> Result<()>
    fn apply_kv_put(&mut self, key: &[u8], value: &[u8]) -> Result<()>
    fn apply_kv_delete(&mut self, key: &[u8]) -> Result<()>
}
```

### L612 · impl · `Drop for CatalogTxn<'_>`
```rust
impl Drop for CatalogTxn<'_> {
    fn drop(&mut self)
}
```

- L653 · pub(crate) · `pub(crate) fn catalog_put(tenant: TenantId, name: &CollectionName, id: CatalogColId) -> WalOp`
- L661 · pub(crate) · `pub(crate) fn manifest_delete(tenant: TenantId, col: CatalogColId, doc_key: &DocKey) -> WalOp`
### L673 · struct · `Writer` · privat
```rust
struct Writer(Vec<u8>);
```

### L675 · impl · `Writer`
```rust
impl Writer {
    fn u32(&mut self, v: u32)
    fn u64(&mut self, v: u64)
    fn len(&mut self, n: usize) -> Result<()>
    fn bytes(&mut self, b: &[u8]) -> Result<()>
}
```

### L695 · struct · `Reader` · privat
```rust
struct Reader<'a>(&'a [u8]);
```

### L697 · impl · `<'a> Reader<'a>`
```rust
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]>
    fn arr<const N: usize>(&mut self) -> Result<[u8; N]>
    fn u8(&mut self) -> Result<u8>
    fn u32(&mut self) -> Result<u32>
    fn u64(&mut self) -> Result<u64>
    fn len(&mut self) -> Result<usize>
    fn bytes(&mut self) -> Result<&'a [u8]>
}
```

### L732 · impl · `CatalogState`
```rust
impl CatalogState {
    pub fn encode(&self) -> Result<Vec<u8>>
    pub fn decode(data: &[u8]) -> Result<Self>
}
```


## `crates/contextra-store/src/lsm/config.rs`

### L19 · struct · `LsmConfig` · pub
```rust
pub struct LsmConfig {
    pub path: PathBuf,
    pub memtable_size_limit: usize,
    pub max_ram_mb: u64,
    pub tx_timeout: Duration,
    pub compaction: CompactionConfig,
    #[serde(skip)]
    pub encryption_passphrase: Option<std::sync::Arc<contextra_crypto::SecretString>>,
    pub wal_flusher_window_micros: Option<u64>,
    pub block_cache_shards: usize,
    pub durability_mode: DurabilityMode,
    #[serde(skip)]
    pub env: crate::io_seam::StoreEnv,
    pub dir_lock_wait: Duration,
    #[serde(skip)]
    pub wal_tail_policy: crate::wal::mfw5::WalTailPolicy,
    pub quarantine_retention: Duration,
    pub erase_reserve_bytes: u64,
}
```

### L74 · enum · `RecoveryPolicy` · pub
```rust
pub enum RecoveryPolicy {
    #[default]
    Quarantine,
    Fail,
    Adopt,
}
```

### L84 · impl · `LsmConfig`
```rust
impl LsmConfig {
    pub fn default_max_ram_mb() -> u64
}
```

### L93 · impl · `Default for LsmConfig`
```rust
impl Default for LsmConfig {
    fn default() -> Self
}
```


## `crates/contextra-store/src/lsm/engine.rs`

### L29 · enum · `StorageHealth` · pub
```rust
pub enum StorageHealth {
    Healthy,
    FlushFailing,
    JournalPoisoned,
    DiskFull,
}
```

### L44 · struct · `LsmStorage` · pub
```rust
pub struct LsmStorage {
    pub(super) config: LsmConfig,
    pub(super) state: Arc<crate::lsm::lock_order::OrderedRwLock<LsmState>>,
    pub(super) sstables: Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
    pub(super) tx_buffer: TxBuffer<(Vec<u8>, Vec<u8>)>,
    pub(super) budget: Arc<ResourceTracker>,
    pub(super) pipeline: Mfw5PipelineHandle,
    pub(super) open_report: OpenReport,
    pub snapshot_registry: Arc<SnapshotRegistry>,
    pub(super) pins: Arc<super::pins::DurablePins>,
    pub(super) compaction_engine: Arc<CompactionEngine>,
    pub(super) manifest: Arc<crate::manifest::Manifest>,
    pub(super) flush_notify: Arc<tokio::sync::Notify>,
    pub(super) health: Arc<super::health::HealthState>,
    pub(super) lifetime: super::lifetime::StoreLifetime,
    pub(super) closed: std::sync::atomic::AtomicBool,
    pub(super) close_outcome: tokio::sync::OnceCell<bool>,
    pub(super) pressure_rx: tokio::sync::watch::Receiver<crate::system_pressure::SystemPressure>,
    pub(super) clock: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::Clock>>>,
    pub(super) metrics_sink: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::MetricsSink>>>,
    pub(super) erasure: Arc<crate::erasure::StoreErasureKernel>,
    pub(super) erasure_boot_report: crate::erasure::BootReport,
    pub(super) flush_ctx: super::ops::compaction::FlushCtx,
}
```

### L76 · impl · `Drop for LsmStorage`
```rust
impl Drop for LsmStorage {
    fn drop(&mut self)
}
```

### L82 · impl · `LsmStorage`
```rust
impl LsmStorage {
    pub async fn open(config: LsmConfig) -> Result<Self>
    pub async fn open_with_applier( config: LsmConfig, applier: Arc<dyn CommitApplier>, ) -> Result<Self>
    pub async fn open_with_merge_operator( config: LsmConfig, merge_operator: Arc<dyn MergeOperator>, ) -> Result<Self>
    pub fn pressure_receiver( &self, ) -> tokio::sync::watch::Receiver<crate::system_pressure::SystemPressure>
    pub fn open_report(&self) -> &OpenReport
    pub async fn latest_fused_artifacts(&self) -> crate::manifest::FusedFlushArtifacts
    pub async fn submit_commit(&self, req: CommitRequest) -> CommitOutcome
    pub async fn source_record( &self, tenant: TenantId, col: CatalogColId, doc_key: &DocKey, ) -> Result<Option<SourceRecord>>
    pub async fn mark_source_purged( &self, tenant: TenantId, col: CatalogColId, doc_key: &DocKey, ) -> Result<()>
    pub fn watch_visible_seq(&self) -> watch::Receiver<CommitSeq>
    pub fn resolve_time_at(&self, unix_ms: u64) -> Option<CommitSeq>
    pub fn pin_current(&self) -> SnapshotGuard
    pub fn is_poisoned(&self) -> bool
    pub fn is_read_only_degraded(&self) -> bool
    pub fn budget_ledger(&self) -> &Arc<BudgetLedger>
    pub fn erasure_kernel(&self) -> Arc<dyn contextra_ports::ErasureKernel>
    pub async fn register_erasure_collapse( &self, id: contextra_types::ErasureId, entries: Vec<(Vec<u8>, u64)>, ) -> std::result::Result<(), contextra_types::ErasureError>
    pub fn file_leases(&self) -> Arc<crate::file_lease::FileLeaseRegistry>
    pub fn erasure_pending_delete_notify(&self) -> Arc<tokio::sync::Notify>
    pub fn erasure_boot_report(&self) -> crate::erasure::BootReport
    pub fn quarantine_has_blockers(&self) -> Result<bool>
    pub fn discard_quarantine(&self) -> Result<usize>
    pub fn shutdown(&self)
    pub async fn wait_shutdown(&self)
    pub fn is_closed(&self) -> bool
    pub(super) fn ensure_open(&self) -> Result<()>
    pub async fn scan_bytes( &self, start: std::ops::Bound<&[u8]>, end: std::ops::Bound<&[u8]>, limit: Option<usize>, ) -> Result<Vec<(bytes::Bytes, bytes::Bytes)>>
    pub async fn close(&self) -> Result<()>
    async fn close_once(&self) -> Result<()>
    pub fn faults(&self) -> &crate::wal::WalFaults
    pub fn metrics_sink(&self) -> Arc<dyn contextra_ports::MetricsSink>
    pub fn set_metrics_sink(&self, sink: Arc<dyn contextra_ports::MetricsSink>)
    pub fn with_metrics_sink(self, sink: Arc<dyn contextra_ports::MetricsSink>) -> Self
    pub fn clock(&self) -> Arc<dyn contextra_ports::Clock>
    pub fn set_clock(&self, clock: Arc<dyn contextra_ports::Clock>)
    pub fn with_clock(self, clock: Arc<dyn contextra_ports::Clock>) -> Self
    pub async fn get_tracked( &self, tx_id: contextra_types::TxId, key: &[u8], ) -> Result<Option<Bytes>>
    pub async fn get_at_seq_tracked( &self, tx_id: contextra_types::TxId, key: &[u8], snapshot_seq: u64, ) -> Result<Option<Bytes>>
    pub async fn scan_prefix_tracked( &self, tx_id: contextra_types::TxId, prefix: &[u8], ) -> Result<Vec<KvPair>>
    pub fn last_applied_seq(&self) -> u64
    pub fn health(&self) -> StorageHealth
    pub fn request_flush(&self)
    pub fn next_seq_no_for_test(&self) -> u64
    pub fn sstables_for_test( &self, ) -> Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>
    pub fn block_cache_for_test(&self) -> Arc<crate::sstable::BlockCache>
    pub fn budget_for_test(&self) -> Arc<ResourceTracker>
    pub fn manifest_for_test(&self) -> Arc<crate::manifest::Manifest>
    pub async fn maybe_compact_for_test(&self) -> Result<bool>
    pub fn data_path(&self) -> &std::path::Path
    pub fn vfs(&self) -> &std::sync::Arc<dyn contextra_ports::Vfs>
}
```


## `crates/contextra-store/src/lsm/flush.rs`

### L9 · impl · `LsmStorage`
```rust
impl LsmStorage {
    pub async fn force_flush(&self) -> Result<()>
    pub async fn force_segment_merge(&self) -> Result<u64>
    pub fn set_segment_merge_paused(&self, paused: bool)
    pub fn merged_segment_windows(&self) -> u64
    pub fn failed_segment_merges(&self) -> u64
    pub async fn maybe_compact(&self) -> Result<bool>
}
```

- L75 · pub(crate) · `pub(crate) async fn run_space_recovery( pipeline: crate::lsm::actor::Mfw5PipelineHandle, free_space: Arc<crate::io_seam::FreeSpaceProbe>, data_dir: std::path::PathBuf, required_free: u64, reserve: Arc<crate::lsm::reserve::EraseReserve>, flush_notify: Arc<tokio::sync::Notify>, cancel: tokio_util::sync::CancellationToken, )`
- L126 · pub(crate) · `pub(crate) async fn run_flush_loop( ctx: crate::lsm::ops::compaction::FlushCtx, notify: Arc<tokio::sync::Notify>, health: Arc<super::health::HealthState>, cancel: tokio_util::sync::CancellationToken, )`

## `crates/contextra-store/src/lsm/guard.rs`

### L6 · struct · `LsmState` · pub
```rust
pub struct LsmState {
    pub(crate) memtable: Arc<MemTable>,
    pub(crate) immutable_memtables: Vec<Arc<MemTable>>,
}
```


## `crates/contextra-store/src/lsm/health.rs`

### L9 · struct · `HealthState` · pub(crate)
```rust
pub(crate) struct HealthState {
    journal_poisoned: AtomicBool,
    flush_failing: AtomicBool,
    merge_failing: AtomicBool,
}
```

### L16 · impl · `HealthState`
```rust
impl HealthState {
    pub(crate) fn poison_journal(&self)
    pub(crate) fn set_flush_failing(&self, failing: bool)
    pub(crate) fn set_merge_failing(&self, failing: bool)
    pub(crate) fn is_journal_poisoned(&self) -> bool
    pub(crate) fn is_background_failing(&self) -> bool
}
```


## `crates/contextra-store/src/lsm/lifetime.rs`

- L47 · pub(crate) · `pub(crate) async fn acquire_dir_lock( dir: &Path, durability_mode: DurabilityMode, wait: Duration, clock: &dyn Clock, ) -> Result<StoreDirLock>`
### L78 · type · `DirLockShare` · privat
```rust
type DirLockShare = Arc<Mutex<Option<StoreDirLock>>>;
```

### L82 · struct · `StoreLifetime` · pub(crate)
```rust
pub(crate) struct StoreLifetime {
    dir_lock: DirLockShare,
    tracker: TaskTracker,
    cancel: CancellationToken,
}
```

### L89 · impl · `StoreLifetime`
```rust
impl StoreLifetime {
    pub(crate) fn new(dir_lock: StoreDirLock) -> Self
    pub(crate) fn spawner(&self) -> StoreSpawner
    pub(crate) fn cancel(&self)
    pub(crate) async fn shutdown(&self)
    pub(crate) fn release_lock(&self)
}
```

### L131 · struct · `StoreSpawner` · pub(crate)
```rust
pub(crate) struct StoreSpawner {
    dir_lock: DirLockShare,
    tracker: TaskTracker,
    cancel: CancellationToken,
}
```

### L137 · impl · `StoreSpawner`
```rust
impl StoreSpawner {
    pub(crate) fn cancel_token(&self) -> CancellationToken
    pub(crate) fn run_to_completion<F>(&self, future: F) -> tokio::task::JoinHandle<F::Output> where F: Future + Send + 'static, F::Output: Send + 'static,
    pub(crate) fn spawn<F>(&self, future: F) where F: Future<Output = ()> + Send + 'static,
}
```


## `crates/contextra-store/src/lsm/lock_order.rs`

- L56 · pub · `pub const fn allows_same_rank(rank: u32) -> bool`
### L65 · enum · `Owner` · privat
```rust
enum Owner {
    Operation(u64),
    Task(tokio::task::Id),
    Thread(std::thread::ThreadId),
}
```

### L76 · struct · `Held` · pub
```rust
pub struct Held(u64);
```

### L83 · struct · `Scope` · privat
```rust
struct Scope(Option<u64>);
```

### L85 · impl · `Scope`
```rust
impl Scope {
    fn set(id: u64) -> Self
}
```

### L92 · impl · `Drop for Scope`
```rust
impl Drop for Scope {
    fn drop(&mut self)
}
```

- L98 · pub · `pub async fn operation<T>(fut: impl std::future::Future<Output = T>) -> T`
- L108 · pub · `pub fn enter(rank: u32) -> Held`
### L137 · impl · `Drop for Held`
```rust
impl Drop for Held {
    fn drop(&mut self)
}
```

### L150 · struct · `Held` · pub
```rust
pub struct Held;
```

- L153 · pub · `pub fn enter(_rank: u32) -> Held`
- L158 · pub · `pub async fn operation<T>(fut: impl std::future::Future<Output = T>) -> T`
### L169 · struct · `Ranked` · pub
```rust
pub struct Ranked<G> {
    guard: G,
    _held: Held,
}
```

### L174 · impl · `<G: Deref> Deref for Ranked<G>`
```rust
impl<G: Deref> Deref for Ranked<G> {
    type Target = G::Target;
    fn deref(&self) -> &Self::Target
}
```

### L181 · impl · `<G: DerefMut> DerefMut for Ranked<G>`
```rust
impl<G: DerefMut> DerefMut for Ranked<G> {
    fn deref_mut(&mut self) -> &mut Self::Target
}
```

- L188 · pub · `pub fn ranked<G>(rank: u32, acquire: impl FnOnce() -> G) -> Ranked<G>`
### L198 · struct · `OrderedMutex` · pub
```rust
pub struct OrderedMutex<T> {
    rank: u32,
    inner: Arc<tokio::sync::Mutex<T>>,
}
```

### L203 · impl · `<T> OrderedMutex<T>`
```rust
impl<T> OrderedMutex<T> {
    pub fn new(rank: u32, value: T) -> Self
    pub async fn lock(&self) -> Ranked<tokio::sync::MutexGuard<'_, T>>
    pub fn try_lock(&self) -> Result<tokio::sync::MutexGuard<'_, T>, tokio::sync::TryLockError>
    pub async fn lock_owned(&self) -> Ranked<tokio::sync::OwnedMutexGuard<T>>
}
```

### L237 · struct · `OrderedRwLock` · pub
```rust
pub struct OrderedRwLock<T> {
    rank: u32,
    inner: tokio::sync::RwLock<T>,
}
```

### L242 · impl · `<T> OrderedRwLock<T>`
```rust
impl<T> OrderedRwLock<T> {
    pub fn new(rank: u32, value: T) -> Self
    pub async fn read(&self) -> Ranked<tokio::sync::RwLockReadGuard<'_, T>>
    pub fn try_read( &self, ) -> Result<tokio::sync::RwLockReadGuard<'_, T>, tokio::sync::TryLockError>
    pub async fn write(&self) -> Ranked<tokio::sync::RwLockWriteGuard<'_, T>>
}
```

- L310 · privat · `async fn joined_operations_are_checked_separately()`
- L326 · privat · `async fn nested_operation_inherits_the_outer_locks()`

## `crates/contextra-store/src/lsm/merge.rs`

### L26 · struct · `KeyRange` · pub(super)
```rust
pub(super) struct KeyRange<'a> {
    pub(super) start: Bound<&'a [u8]>,
    pub(super) end: Bound<&'a [u8]>,
}
```

### L31 · impl · `KeyRange<'_>`
```rust
impl KeyRange<'_> {
    fn after_start(&self, key: &[u8]) -> bool
    fn before_end(&self, key: &[u8]) -> bool
}
```

### L51 · struct · `Visibility` · pub(super)
```rust
pub(super) struct Visibility {
    pub(super) snapshot_seq: u64,
    pub(super) last_tx: u64,
}
```

### L56 · impl · `Visibility`
```rust
impl Visibility {
    fn sees(&self, seq: u64, tx: u64) -> bool
}
```

### L64 · struct · `Version` · pub(super)
```rust
pub(super) struct Version {
    pub(super) key: Bytes,
    pub(super) value: Bytes,
    pub(super) seq: u64,
}
```

- L70 · privat · `fn newer(candidate: u64, current: u64) -> bool`
### L74 · enum · `Source` · privat
```rust
enum Source {
    Sst {
        cursor: SstableCursor<Arc<SstableReader>>,
        peeked: Option<(Bytes, Bytes, u64, u64)>,
    },
    Mem {
        table: Arc<MemTable>,
        batch: VecDeque<(Bytes, Vec<MemTableVersion>)>,
        cursor: Option<Bytes>,
        batch_size: usize,
        exhausted: bool,
    },
}
```

### L89 · impl · `Source`
```rust
impl Source {
    fn next_visible(&mut self, range: KeyRange<'_>, vis: Visibility) -> Result<Option<Version>>
}
```

### L155 · struct · `MergeScan` · pub(super)
```rust
pub(super) struct MergeScan<'a> {
    range: KeyRange<'a>,
    vis: Visibility,
    sources: Vec<(Source, Option<Version>)>,
}
```

### L162 · impl · `<'a> MergeScan<'a>`
```rust
impl<'a> MergeScan<'a> {
    pub(super) fn new( range: KeyRange<'a>, vis: Visibility, sstables: impl IntoIterator<Item = Arc<SstableReader>>, memtables: impl IntoIterator<Item = Arc<MemTable>>, limit_hint: Option<usize>, ) -> Result<Self>
    pub(super) fn next_version(&mut self) -> Result<Option<Version>>
}
```


## `crates/contextra-store/src/lsm/ops.rs`

### L15 · impl · `StorageEngine for LsmStorage`
```rust
impl StorageEngine for LsmStorage {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn get_at_seq<'a>( &'a self, key: &'a [u8], seq_no: u64, ) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn multi_get_at<'a>( &'a self, keys: &'a [&'a [u8]], seq_no: u64, ) -> BoxFuture<'a, Result<Vec<Option<Bytes>>>>
    fn get_tracked<'a>( &'a self, tx_id: TxId, key: &'a [u8], ) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn get_at_seq_tracked<'a>( &'a self, tx_id: TxId, key: &'a [u8], seq: u64, ) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn scan_prefix<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn scan_prefix_tracked<'a>( &'a self, tx_id: TxId, prefix: &'a [u8], ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn supports_ssi_tracking(&self) -> bool
    fn scan_prefix_bounded<'a>( &'a self, prefix: &'a [u8], limit: usize, cursor: Option<&'a [u8]>, ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>
    fn scan_prefix_at<'a>( &'a self, prefix: &'a [u8], seq_no: u64, ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn scan_bounded<'a>( &'a self, start: std::ops::Bound<&'a [u8]>, end: std::ops::Bound<&'a [u8]>, limit: usize, cursor: Option<&'a [u8]>, ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>
    fn scan<'a>( &'a self, start: std::ops::Bound<&'a [u8]>, end: std::ops::Bound<&'a [u8]>, limit: Option<usize>, ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn put<'a>(&'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>>
    fn put_if_absent<'a>( &'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8], ) -> BoxFuture<'a, Result<bool>>
    fn delete_many<'a>(&'a self, tx_id: TxId, keys: Vec<Vec<u8>>) -> BoxFuture<'a, Result<u64>>
    fn delete_prefix<'a>(&'a self, tx_id: TxId, prefix: &'a [u8]) -> BoxFuture<'a, Result<u64>>
    fn delete<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>>
    fn commit<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn rollback<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn rollback_to_tx<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn pin_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>
    fn unpin_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>
    fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>>
    fn stats<'a>(&'a self) -> BoxFuture<'a, Result<contextra_ports::StorageStats>>
    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>>
    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>>
}
```


## `crates/contextra-store/src/lsm/ops/compaction.rs`

- L22 · pub(crate) · `pub(crate) fn is_enospc_error(err: &ContextraError) -> bool`
- L33 · pub(crate) · `pub(crate) fn is_enospc_io(io_err: &std::io::Error) -> bool`
### L46 · struct · `FlushCtx` · pub(crate)
```rust
pub(crate) struct FlushCtx {
    pub(crate) deps: crate::erasure::purge_lsm::StoreDeps,
    pub(crate) erasure: Arc<crate::erasure::StoreErasureKernel>,
    pub(crate) health: Arc<crate::lsm::health::HealthState>,
    pub(crate) merge: Arc<super::segment_merge::MergeJob>,
}
```

- L56 · pub(crate) · `pub(crate) async fn flush(ctx: &FlushCtx) -> Result<()>`
- L65 · privat · `async fn flush_inner(ctx: &FlushCtx) -> Result<()>`
### L179 · struct · `ChainBase` · pub(crate)
```rust
pub(crate) struct ChainBase {
    artifacts: crate::manifest::FusedFlushArtifacts,
    since: Option<CommitSeq>,
}
```

### L187 · impl · `ChainBase`
```rust
impl ChainBase {
    pub(crate) async fn from_manifest(manifest: &crate::manifest::Manifest) -> Self
    pub(crate) fn view_freeze(&self) -> ViewFreeze
}
```

- L210 · pub(crate) · `pub(crate) async fn write_fused_artifacts( storage: &crate::erasure::purge_lsm::StoreDeps, gate: &crate::erasure::gate::StoreGate, pending_delete: &PendingDelete, cut_seq: CommitSeq, time_index_bytes: &[u8], actor_state_bytes: &[u8], frozen_views: &contextra_ports::FrozenViews, chain_base: &ChainBase, ) -> Result<crate::manifest::FusedFlushArtifacts>`
- L308 · privat · `fn restrict_to_delta( col: &contextra_ports::FrozenCollectionView, since: CommitSeq, cut: CommitSeq, ) -> contextra_ports::FrozenCollectionView`
- L366 · privat · `fn slot_costs(col: &contextra_ports::FrozenCollectionView) -> std::collections::BTreeMap<u32, u64>`
- L395 · privat · `fn segment_slot_ranges( col: &contextra_ports::FrozenCollectionView, max_part: u64, ) -> Vec<(u32, u32)>`
- L429 · privat · `async fn write_collection_segments( io: &crate::io_seam::StoreIo, data_dir: &std::path::Path, segment_counter: &std::sync::atomic::AtomicU64, manifest_names: &mut std::collections::BTreeSet<String>, pending_names: &std::collections::BTreeSet<String>, seq_val: u64, col: &contextra_ports::FrozenCollectionView, (lo, hi): (u32, u32), gated_slots: &std::collections::BTreeSet<contextra_types::ChunkSlot>, km: Option<&contextra_crypto::KeyManager>, out: &mut Vec<crate::manifest::SegmentRef>, ) -> Result<()>`
- L538 · privat · `async fn build_and_commit_flush_sstable( ctx: &FlushCtx, flush_lock: crate::lsm::lock_order::Ranked<OwnedMutexGuard<()>>, to_flush: Vec<Arc<MemTable>>, sst_path: PathBuf, cut_seq: CommitSeq, wal_checkpoint: WalCheckpoint, time_index_bytes: Vec<u8>, actor_state_bytes: Vec<u8>, frozen_views: contextra_ports::FrozenViews, chain_base: ChainBase, ) -> Result<()>`
- L672 · privat · `async fn cleanup_sealed_wals( sealed_wal_paths: &Arc<Mutex<Vec<PathBuf>>>, pending_delete: &Arc<PendingDelete>, )`
- L695 · privat · `fn gated_slots_at_freeze( gate: &crate::erasure::gate::StoreGate, col: &contextra_ports::FrozenCollectionView, ) -> std::collections::BTreeSet<contextra_types::ChunkSlot>`
- L715 · pub(crate) · `pub(crate) fn derived_artifact_names( artifacts: &crate::manifest::FusedFlushArtifacts, ) -> std::collections::BTreeSet<String>`
- L733 · pub(crate) · `pub(crate) fn is_derived_file(name: &str) -> bool`
- L746 · privat · `fn wal_segment_id(name: &str) -> Option<u32>`
- L761 · privat · `async fn cleanup_obsolete_artifacts( io: &crate::io_seam::StoreIo, data_dir: &std::path::Path, keep: &std::collections::BTreeSet<String>, min_replay_seg_id: u32, pending_delete: &Arc<PendingDelete>, ) -> Result<()>`
### L791 · struct · `FlushCommit` · privat
```rust
struct FlushCommit {
    io: crate::io_seam::StoreIo,
    data_dir: PathBuf,
    keep_artifacts: std::collections::BTreeSet<String>,
    _flush_lock: crate::lsm::lock_order::Ranked<OwnedMutexGuard<()>>,
    catalog_lock: crate::lsm::lock_order::Ranked<OwnedMutexGuard<()>>,
    manifest: Arc<crate::manifest::Manifest>,
    manifest_entries: Vec<crate::manifest::ManifestEntry>,
    output_guard: OutputGuard,
    state: Arc<crate::lsm::lock_order::OrderedRwLock<LsmState>>,
    sstables: Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
    reader: Arc<SstableReader>,
    sealed_wal_paths: Arc<Mutex<Vec<PathBuf>>>,
    wal_anchor: Arc<parking_lot::Mutex<(u32, [u8; 16])>>,
    wal_anchor_next: (u32, [u8; 16]),
    pending_delete: Arc<PendingDelete>,
    budget: Arc<ResourceTracker>,
    budget_ledger: Arc<crate::budget::BudgetLedger>,
    to_flush: Vec<Arc<MemTable>>,
}
```

### L812 · impl · `FlushCommit`
```rust
impl FlushCommit {
    async fn run(mut self) -> Result<u64>
}
```


## `crates/contextra-store/src/lsm/ops/cutover.rs`

### L49 · type · `StagedSsts` · pub(crate)
```rust
pub(crate) type StagedSsts = parking_lot::Mutex<BTreeSet<PathBuf>>;
```

### L53 · struct · `CompactCollectionReport` · pub
```rust
pub struct CompactCollectionReport {
    pub new_gen: GenerationId,
    pub records: u32,
    pub manifests: usize,
    pub cutover_seq: CommitSeq,
}
```

### L65 · struct · `StagePlan` · privat
```rust
struct StagePlan {
    new_gen: GenerationId,
    records: u32,
    manifests: Vec<(DocKey, Option<u64>, Bytes)>,
    sst: Option<(PathBuf, SstableBuilder)>,
    expected_mutation: CommitSeq,
}
```

### L73 · impl · `LsmStorage`
```rust
impl LsmStorage {
    pub async fn compact_collection( &self, tenant: TenantId, col: CatalogColId, ) -> Result<CompactCollectionReport>
    async fn stage_collection( &self, deps: &StoreDeps, tenant: TenantId, col: CatalogColId, ) -> Result<StagePlan>
}
```

- L249 · privat · `fn ensure_not_erasing(gate: &impl ReadGate, tenant: TenantId, col: CatalogColId) -> Result<()>`
- L259 · pub(crate) · `pub(crate) fn is_orphan_stage(sst: &SstableReader, catalog: &CatalogState) -> bool`
- L273 · privat · `fn stale(tenant: TenantId, col: CatalogColId) -> ContextraError`
### L285 · struct · `CutoverJob` · privat
```rust
struct CutoverJob {
    deps: StoreDeps,
    pending: Arc<crate::erasure::pending::PendingDelete>,
    staged: Arc<StagedSsts>,
    tenant: TenantId,
    col: CatalogColId,
}
```

### L293 · impl · `CutoverJob`
```rust
impl CutoverJob {
    async fn run(self, plan: StagePlan) -> Result<CompactCollectionReport>
    async fn register(&self, path: PathBuf, builder: SstableBuilder) -> Result<Arc<SstableReader>>
}
```


## `crates/contextra-store/src/lsm/ops/maintenance.rs`

- L10 · pub(super) · `pub(super) async fn rollback(storage: &LsmStorage, tx_id: TxId) -> Result<()>`
- L15 · pub(super) · `pub(super) async fn rollback_to_tx(storage: &LsmStorage, tx_id: TxId) -> Result<()>`
- L25 · pub(super) · `pub(super) async fn pin_checkpoint(storage: &LsmStorage, seq_no: u64) -> Result<()>`
- L36 · pub(super) · `pub(super) async fn unpin_checkpoint(storage: &LsmStorage, seq_no: u64) -> Result<()>`
- L47 · pub(super) · `pub(super) async fn stats(storage: &LsmStorage) -> Result<StorageStats>`
- L68 · pub(super) · `pub(super) async fn last_seq_no(storage: &LsmStorage) -> Result<u64>`
- L72 · pub(super) · `pub(super) async fn last_tx_id(storage: &LsmStorage) -> Result<TxId>`

## `crates/contextra-store/src/lsm/ops/read.rs`

- L13 · pub(crate) · `pub(crate) async fn get_tracked( storage: &LsmStorage, _tx_id: contextra_types::TxId, key: &[u8], ) -> Result<Option<Bytes>>`
- L23 · pub(crate) · `pub(crate) async fn get_at_seq_tracked( storage: &LsmStorage, _tx_id: contextra_types::TxId, key: &[u8], snapshot_seq: u64, ) -> Result<Option<Bytes>>`
- L33 · pub(crate) · `pub(crate) async fn scan_prefix_tracked( storage: &LsmStorage, _tx_id: contextra_types::TxId, prefix: &[u8], ) -> Result<Vec<KvPair>>`
- L45 · pub(in crate::lsm) · `pub(in crate::lsm) fn ensure_history( sst: &crate::sstable::SstableReader, eff_seq: u64, ) -> Result<()>`
- L55 · pub(super) · `pub(super) async fn get(storage: &LsmStorage, key: &[u8]) -> Result<Option<Bytes>>`
- L61 · pub(super) · `pub(super) async fn get_at_seq( storage: &LsmStorage, key: &[u8], seq_no: u64, ) -> Result<Option<Bytes>>`
- L140 · pub(super) · `pub(super) async fn multi_get_at( storage: &LsmStorage, keys: &[&[u8]], seq_no: u64, ) -> Result<Vec<Option<Bytes>>>`
- L222 · pub(super) · `pub(super) async fn scan_prefix(storage: &LsmStorage, prefix: &[u8]) -> Result<Vec<KvPair>>`
- L227 · pub(super) · `pub(super) async fn scan( storage: &LsmStorage, start: std::ops::Bound<&[u8]>, end: std::ops::Bound<&[u8]>, limit: Option<usize>, ) -> Result<Vec<KvPair>>`
- L236 · pub(super) · `pub(super) async fn scan_prefix_bounded( storage: &LsmStorage, prefix: &[u8], limit: usize, cursor: Option<&[u8]>, ) -> Result<(Vec<KvPair>, Option<Bytes>)>`
- L256 · privat · `fn with_next_cursor(page: ScanPage) -> (Vec<KvPair>, Option<Bytes>)`
- L264 · pub(super) · `pub(super) async fn scan_prefix_at( storage: &LsmStorage, prefix: &[u8], seq_no: u64, ) -> Result<Vec<KvPair>>`
- L283 · pub(super) · `pub(super) async fn scan_bounded( storage: &LsmStorage, start: std::ops::Bound<&[u8]>, end: std::ops::Bound<&[u8]>, limit: usize, cursor: Option<&[u8]>, ) -> Result<(Vec<KvPair>, Option<Bytes>)>`
- L304 · pub(in crate::lsm) · `pub(in crate::lsm) async fn scan_bytes( storage: &LsmStorage, start: std::ops::Bound<&[u8]>, end: std::ops::Bound<&[u8]>, limit: Option<usize>, ) -> Result<Vec<KvPair>>`

## `crates/contextra-store/src/lsm/ops/segment_merge.rs`

### L32 · struct · `MergeJob` · pub(crate)
```rust
pub(crate) struct MergeJob {
    notify: tokio::sync::Notify,
    paused: AtomicBool,
    merged_windows: AtomicU64,
    failed_passes: AtomicU64,
    max_bps: u64,
    clock: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::Clock>>>,
}
```

### L46 · impl · `MergeJob`
```rust
impl MergeJob {
    pub(crate) fn new( max_bps: u64, clock: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::Clock>>>, ) -> Self
    pub(crate) fn request(&self)
    pub(crate) fn set_paused(&self, paused: bool)
    pub(crate) fn merged_windows(&self) -> u64
    pub(crate) fn failed_passes(&self) -> u64
}
```

- L82 · pub(crate) · `pub(crate) async fn run_merge_loop(ctx: FlushCtx, cancel: tokio_util::sync::CancellationToken)`
- L97 · pub(crate) · `pub(crate) async fn merge_pass( ctx: &FlushCtx, cancel: &tokio_util::sync::CancellationToken, ) -> Result<u64>`
- L112 · privat · `async fn merge_windows( ctx: &FlushCtx, cancel: &tokio_util::sync::CancellationToken, ) -> Result<u64>`
### L165 · struct · `StagedMergeSegment` · pub(crate)
```rust
pub(crate) struct StagedMergeSegment {
    pub(crate) staged_path: std::path::PathBuf,
    pub(crate) segment: crate::manifest::SegmentRef,
}
```

- L170 · privat · `async fn remove_best_effort(io: &crate::io_seam::StoreIo, path: &std::path::Path, what: &str)`
- L178 · pub(crate) · `pub(crate) async fn commit_window( ctx: &FlushCtx, inputs: &[crate::manifest::SegmentRef], staged: StagedMergeSegment, ) -> Result<bool>`
- L280 · pub(crate) · `pub(crate) fn pick_merge_window( segments: &[crate::manifest::SegmentRef], max_part: u64, ) -> Option<Vec<usize>>`
### L284 · type · `ChainKey` · privat
```rust
type ChainKey = (u64, u32, u64, u8);
```

- L319 · pub(crate) · `pub(crate) async fn merge_window( io: &crate::io_seam::StoreIo, data_dir: &std::path::Path, seq_val: u64, merge_no: u32, km: Option<&contextra_crypto::KeyManager>, parts: &[crate::manifest::SegmentRef], ) -> Result<StagedMergeSegment>`

## `crates/contextra-store/src/lsm/ops/write.rs`

- L15 · pub(super) · `pub(super) async fn put(storage: &LsmStorage, tx_id: TxId, key: &[u8], value: &[u8]) -> Result<()>`
### L33 · struct · `InsertClaimGuard` · privat
```rust
struct InsertClaimGuard<'a> {
    buffer: &'a crate::txn::TxBuffer<(Vec<u8>, Vec<u8>)>,
    tx_id: TxId,
    key: &'a [u8],
    armed: bool,
}
```

### L40 · impl · `Drop for InsertClaimGuard<'_>`
```rust
impl Drop for InsertClaimGuard<'_> {
    fn drop(&mut self)
}
```

- L48 · pub(super) · `pub(super) async fn put_if_absent( storage: &LsmStorage, tx_id: TxId, key: &[u8], value: &[u8], ) -> Result<bool>`
- L89 · pub(super) · `pub(super) async fn delete(storage: &LsmStorage, tx_id: TxId, key: &[u8]) -> Result<()>`
- L106 · pub(super) · `pub(super) async fn delete_many( storage: &LsmStorage, tx_id: TxId, keys: Vec<Vec<u8>>, ) -> Result<u64>`
- L146 · pub(super) · `pub(super) async fn delete_prefix(storage: &LsmStorage, tx_id: TxId, prefix: &[u8]) -> Result<u64>`
- L160 · pub(super) · `pub(super) async fn commit(storage: &LsmStorage, tx_id: TxId) -> Result<()>`
- L181 · privat · `async fn commit_internal(storage: &LsmStorage, tx_id: TxId) -> Result<()>`
### L186 · struct · `CommitTrackGuard` · privat
```rust
struct CommitTrackGuard<'a> {
    buffer: &'a crate::txn::TxBuffer<(Vec<u8>, Vec<u8>)>,
    tx_id: TxId,
    ops: Vec<IndexOp<(Vec<u8>, Vec<u8>)>>,
}
```

### L192 · impl · `Drop for CommitTrackGuard<'_>`
```rust
impl Drop for CommitTrackGuard<'_> {
    fn drop(&mut self)
}
```


## `crates/contextra-store/src/lsm/pins.rs`

### L20 · type · `Counts` · privat
```rust
type Counts = BTreeMap<u64, u32>;
```

- L22 · privat · `fn corrupt(reason: &str) -> ContextraError`
- L26 · privat · `fn encode(counts: &Counts) -> Result<Vec<u8>>`
- L41 · privat · `fn decode(data: &[u8]) -> Result<Counts>`
### L77 · struct · `DurablePins` · pub(crate)
```rust
pub(crate) struct DurablePins {
    dir: PathBuf,
    io: StoreIo,
    registry: Arc<SnapshotRegistry>,
    counts: tokio::sync::Mutex<Counts>,
}
```

### L84 · impl · `DurablePins`
```rust
impl DurablePins {
    pub(crate) async fn load( dir: PathBuf, io: StoreIo, registry: Arc<SnapshotRegistry>, ) -> Result<Self>
    async fn persist(&self, counts: &Counts) -> Result<()>
    pub(crate) async fn pin(&self, seq: u64) -> Result<()>
    pub(crate) async fn unpin(&self, seq: u64) -> Result<()>
}
```


## `crates/contextra-store/src/lsm/recovery.rs`

- L30 · privat · `fn map_fs_class(sys: SysFsClass) -> FsClass`
- L47 · privat · `async fn open_or_create_keys( store_io: &crate::io_seam::StoreIo, dir: &std::path::Path, passphrase: &contextra_crypto::SecretString, ) -> Result<KeyManager>`
- L81 · privat · `async fn remove_stale_wal_segments( store_io: &crate::io_seam::StoreIo, dir: &std::path::Path, segments: &mut Vec<(u32, std::path::PathBuf)>, min_replay_seg_id: u32, ) -> u64`
- L107 · privat · `fn count_quarantine_files( store_io: &crate::io_seam::StoreIo, dir: &std::path::Path, ) -> Result<u64>`
- L125 · pub(super) · `pub(super) async fn directory_is_pristine( store_io: &crate::io_seam::StoreIo, path: &std::path::Path, ) -> Result<bool>`
- L160 · privat · `async fn preflight( config: &LsmConfig, store_io: &crate::io_seam::StoreIo, ) -> Result<StoreOpenKind>`
- L186 · privat · `fn contains_legacy_tx_intent_key(sst: &SstableReader) -> Result<bool>`
### L211 · impl · `LsmStorage`
```rust
impl LsmStorage {
    pub async fn new(config: LsmConfig) -> Result<Self>
    pub async fn new_with_recovery_policy( config: LsmConfig, recovery_policy: super::config::RecoveryPolicy, ) -> Result<Self>
    pub async fn open_with_recovery_policy( config: LsmConfig, recovery_policy: super::config::RecoveryPolicy, ) -> Result<Self>
    pub async fn new_with_merge_operator( config: LsmConfig, merge_operator: Option<Arc<dyn MergeOperator>>, ) -> Result<Self>
    pub(super) async fn open_full( config: LsmConfig, merge_operator: Option<Arc<dyn MergeOperator>>, recovery_policy: super::config::RecoveryPolicy, applier: Arc<dyn CommitApplier>, ) -> Result<Self>
}
```


## `crates/contextra-store/src/lsm/reserve.rs`

### L18 · struct · `EraseReserve` · pub(crate)
```rust
pub(crate) struct EraseReserve {
    io: StoreIo,
    data_dir: PathBuf,
    bytes: u64,
    lock: parking_lot::Mutex<()>,
}
```

### L25 · impl · `EraseReserve`
```rust
impl EraseReserve {
    pub(crate) fn new(io: StoreIo, data_dir: PathBuf, bytes: u64) -> Self
    pub(crate) fn bytes(&self) -> u64
    pub(crate) fn enabled(&self) -> bool
    pub(crate) fn release(&self) -> Result<()>
    pub(crate) fn refill(&self) -> Result<()>
    fn fill(&self, path: &std::path::Path) -> Result<()>
    fn remove(&self) -> Result<()>
}
```

- L100 · privat · `fn fault_to_error(fault: IoFault) -> ContextraError`

## `crates/contextra-store/src/lsm/scan.rs`

### L12 · enum · `ScanMode` · pub(super)
```rust
pub(super) enum ScanMode<'a> {
    Prefix(&'a [u8]),
    Range(Bound<&'a [u8]>, Bound<&'a [u8]>),
}
```

- L21 · privat · `fn upper_bound_for_prefix(prefix: &[u8]) -> Option<Vec<u8>>`
- L33 · privat · `fn overlaps(sst: &SstableReader, start: Bound<&[u8]>, end: Bound<&[u8]>) -> bool`
### L53 · struct · `ScanPage` · pub(super)
```rust
pub(super) struct ScanPage {
    pub(super) entries: Vec<(Bytes, Bytes)>,
    pub(super) has_more: bool,
}
```

### L60 · struct · `ScanRequest` · pub(super)
```rust
pub(super) struct ScanRequest<'a> {
    pub(super) mode: ScanMode<'a>,
    pub(super) cursor: Option<&'a [u8]>,
    pub(super) max_seq: u64,
    pub(super) limit: Option<usize>,
    pub(super) probe_more: bool,
    pub(super) context: &'static str,
}
```

### L73 · impl · `LsmStorage`
```rust
impl LsmStorage {
    pub async fn point_lookup_metrics(&self, key: &[u8]) -> (usize, usize, usize, usize, bool)
    pub(super) async fn merge_visible(&self, request: ScanRequest<'_>) -> Result<ScanPage>
}
```


## `crates/contextra-store/src/lsm/validate.rs`

- L7 · pub · `pub fn derive_doc_id(key: &[u8]) -> DocId`

## `crates/contextra-store/src/manifest/core.rs`

### L32 · enum · `StoreOpenKind` · pub(crate)
```rust
pub(crate) enum StoreOpenKind {
    Fresh,
    Existing { state: Box<ManifestState> },
}
```

- L39 · privat · `async fn append_durable( file: Arc<parking_lot::Mutex<AppendFile>>, bytes: Vec<u8>, ) -> std::result::Result<(), IoFault>`
- L48 · privat · `async fn truncate_durable(file: Arc<parking_lot::Mutex<AppendFile>>, len: u64) -> Result<()>`
- L57 · privat · `async fn read_append_file(file: Arc<parking_lot::Mutex<AppendFile>>) -> Result<Vec<u8>>`
- L66 · privat · `async fn sync_all_file(file: Arc<parking_lot::Mutex<AppendFile>>) -> Result<()>`
- L75 · privat · `fn has_crc_mismatch(raw: &[u8]) -> bool`
- L88 · privat · `fn parse_manifest_bytes(data: &[u8]) -> Result<(Vec<ManifestEntry>, usize, u8)>`
### L234 · struct · `Manifest` · pub
```rust
pub struct Manifest {
    pub(super) path: PathBuf,
    pub(super) io: StoreIo,
    pub(super) file: Arc<parking_lot::Mutex<AppendFile>>,
    pub(super) operation_lock: Arc<crate::lsm::lock_order::OrderedMutex<()>>,
    pub(super) state: Arc<tokio::sync::Mutex<ManifestState>>,
    pub(super) is_poisoned: Arc<AtomicBool>,
}
```

### L243 · impl · `std::fmt::Debug for Manifest`
```rust
impl std::fmt::Debug for Manifest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L251 · impl · `Manifest`
```rust
impl Manifest {
    pub(crate) async fn state_snapshot(&self) -> ManifestState
    pub(crate) fn try_latest_artifacts(&self) -> Option<super::FusedFlushArtifacts>
    pub async fn open(path: impl AsRef<Path>) -> Result<Self>
    pub(crate) async fn create_fresh(path: &Path, io: &StoreIo) -> Result<()>
    pub(crate) async fn open_with_io(path: impl AsRef<Path>, io: StoreIo) -> Result<Self>
    pub fn is_poisoned(&self) -> bool
    pub async fn append(&self, entry: &ManifestEntry) -> Result<()>
    pub async fn append_batch(&self, entries: &[ManifestEntry]) -> Result<()>
    pub async fn load(path: &Path) -> Result<Vec<ManifestEntry>>
    pub(crate) async fn load_with_io(path: &Path, io: StoreIo) -> Result<Vec<ManifestEntry>>
    pub fn reconstruct_valid_sstables(entries: &[ManifestEntry]) -> Vec<(PathBuf, u64)>
    pub fn reconstruct_dead_sstables( entries: &[ManifestEntry], ) -> std::collections::BTreeSet<PathBuf>
    pub fn extract_high_water_mark(entries: &[ManifestEntry]) -> Option<[u8; 32]>
    pub fn path(&self) -> &Path
    pub(crate) async fn inspect_store_format(dir: &Path, io: &StoreIo) -> Result<StoreOpenKind>
}
```


## `crates/contextra-store/src/manifest/entry.rs`

### L20 · struct · `SstName` · pub(crate)
```rust
pub(crate) struct SstName(String);
```

### L22 · impl · `SstName`
```rust
impl SstName {
    pub(crate) fn try_from_path(path: &Path) -> Result<Self>
    pub(crate) fn as_path(&self) -> &Path
    pub(crate) fn to_path_buf(&self) -> PathBuf
}
```

### L45 · impl · `Borrow<Path> for SstName`
```rust
impl Borrow<Path> for SstName {
    fn borrow(&self) -> &Path
}
```

- L51 · privat · `fn checked_u32_len(len: usize, field: &str) -> Result<u32>`
- L57 · privat · `fn u32_len_to_usize(len: u32, field: &str) -> Result<usize>`
- L65 · privat · `fn encode_name(path: &Path, out: &mut Vec<u8>) -> Result<()>`
- L83 · privat · `fn encode_str_opt(opt: &Option<String>, out: &mut Vec<u8>) -> Result<()>`
- L98 · privat · `fn encode_hnsw_item((covered, name): &(u32, String), out: &mut Vec<u8>) -> Result<()>`
- L103 · privat · `fn decode_hnsw_item(data: &[u8], pos: &mut usize) -> Result<(u32, String)>`
- L110 · privat · `fn decode_str_opt(data: &[u8], pos: &mut usize) -> Result<Option<String>>`
- L124 · privat · `fn encode_v2_entry(entry: &ManifestEntry, out: &mut Vec<u8>) -> Result<()>`
- L205 · privat · `fn finish_v2_frame(tag: u8, body: Vec<u8>) -> Result<Vec<u8>>`
- L230 · pub(crate) · `pub(crate) fn encode_batch_frame(entries: &[ManifestEntry]) -> Result<Vec<u8>>`
- L239 · pub(crate) · `pub(crate) fn encode_snapshot_frame( live: &BTreeMap<SstName, u64>, dead: &BTreeSet<SstName>, rollbacks: &BTreeSet<u64>, wal_hwm: Option<[u8; 32]>, ) -> Result<Vec<u8>>`
- L269 · privat · `fn take<'a>(data: &'a [u8], pos: &mut usize, len: usize) -> Result<&'a [u8]>`
- L280 · privat · `fn take_u16(data: &[u8], pos: &mut usize) -> Result<u16>`
- L286 · privat · `fn take_u32(data: &[u8], pos: &mut usize) -> Result<u32>`
- L292 · privat · `fn take_u64(data: &[u8], pos: &mut usize) -> Result<u64>`
- L298 · privat · `fn take_name(data: &[u8], pos: &mut usize) -> Result<std::path::PathBuf>`
- L312 · privat · `fn decode_v2_entry(data: &[u8], pos: &mut usize) -> Result<ManifestEntry>`
- L441 · pub(crate) · `pub(crate) fn decode_v2_frame(raw: &[u8]) -> Result<Vec<ManifestEntry>>`
### L554 · struct · `FusedFlushArtifacts` · pub
```rust
pub struct FusedFlushArtifacts {
    pub time_index_file: Option<String>,
    pub actor_state_file: Option<String>,
    pub vis_table_file: Option<String>,
    pub segments: Vec<SegmentRef>,
    pub hnsw_snapshots: Vec<(u32, String)>,
}
```

### L573 · struct · `SegmentRef` · pub
```rust
pub struct SegmentRef {
    pub kind: crate::csg2::Csg2Kind,
    pub tenant: contextra_types::TenantId,
    pub col: contextra_types::CatalogColId,
    pub gen: contextra_types::GenerationId,
    pub slot_lo: u32,
    pub slot_hi: u32,
    pub file: String,
    pub blake3_prefix: [u8; 8],
    pub len: u64,
}
```

- L597 · privat · `fn encode_segment_refs(refs: &[SegmentRef], out: &mut Vec<u8>) -> Result<()>`
- L617 · privat · `fn decode_segment_refs(data: &[u8], pos: &mut usize) -> Result<Vec<SegmentRef>>`
### L671 · enum · `ManifestEntry` · pub
```rust
pub enum ManifestEntry {
    Add { path: PathBuf, max_tx: u64 },
    Remove { path: PathBuf },
    RollbackComplete { target_tx: u64 },
    Replace {
        removed: Vec<PathBuf>,
        added: PathBuf,
        added_max_tx: u64,
    },
    WalCheckpoint { hmac: [u8; 32] },
    StoreFormat { version: u32 },
    WalCheckpointV5(crate::wal::mfw5::WalCheckpoint),
    FusedFlush {
        applied_seq: contextra_types::CommitSeq,
        sst_files: Vec<PathBuf>,
        artifacts: FusedFlushArtifacts,
    },
}
```

### L698 · impl · `ManifestEntry`
```rust
impl ManifestEntry {
    pub fn to_bytes(&self) -> Result<Vec<u8>>
    pub fn from_bytes(data: &[u8]) -> Result<Self>
}
```


## `crates/contextra-store/src/manifest/recovery.rs`

- L13 · pub(super) · `pub(super) fn is_valid_tail_truncation_candidate(claimed_len: usize, partial: &[u8]) -> bool`
- L135 · pub(super) · `pub(super) fn is_valid_v2_tail_truncation_candidate( claimed_len: usize, entry_pos: usize, partial: &[u8], ) -> bool`
### L143 · enum · `Step` · privat
```rust
enum Step<T> {
    Parsed(T),
    Truncated,
}
```

- L148 · privat · `fn read_u8(buf: &[u8], pos: &mut usize) -> Step<u8>`
- L156 · privat · `fn read_u16(buf: &[u8], pos: &mut usize) -> Step<u16>`
- L170 · privat · `fn read_u32(buf: &[u8], pos: &mut usize) -> Step<u32>`
- L184 · privat · `fn skip_bytes(buf: &[u8], pos: &mut usize, len: usize) -> Step<()>`
- L195 · privat · `fn skip_name(buf: &[u8], pos: &mut usize) -> Option<Step<()>>`
- L207 · privat · `fn skip_str_opt(buf: &[u8], pos: &mut usize) -> Option<Step<()>>`
- L220 · privat · `fn skip_fused_flush(buf: &[u8], pos: &mut usize) -> Option<Step<()>>`

## `crates/contextra-store/src/manifest/rollover.rs`

- L15 · privat · `async fn write_durable_temp(io: &StoreIo, path: &Path, contents: Vec<u8>) -> Result<()>`
### L41 · impl · `Manifest`
```rust
impl Manifest {
    pub async fn rollover(&self) -> Result<()>
    pub async fn maybe_rollover(&self, threshold_bytes: u64) -> Result<bool>
}
```

### L217 · struct · `PoisonOnDrop` · privat
```rust
struct PoisonOnDrop<'a> {
    flag: &'a std::sync::atomic::AtomicBool,
    armed: bool,
}
```

### L222 · impl · `Drop for PoisonOnDrop<'_>`
```rust
impl Drop for PoisonOnDrop<'_> {
    fn drop(&mut self)
}
```


## `crates/contextra-store/src/manifest/state.rs`

### L9 · struct · `ManifestState` · pub(crate)
```rust
pub(crate) struct ManifestState {
    live: BTreeMap<SstName, u64>,
    dead: BTreeSet<SstName>,
    rollbacks: BTreeSet<u64>,
    wal_hwm: Option<[u8; 32]>,
    store_format: Option<u32>,
    wal_checkpoint_v5: Option<WalCheckpoint>,
    applied_seq: CommitSeq,
    latest_artifacts: FusedFlushArtifacts,
    artifacts_seq: CommitSeq,
}
```

- L25 · pub(crate) · `pub(crate) const fn wire_seq_to_commit(raw: u64) -> CommitSeq`
### L29 · impl · `Default for ManifestState`
```rust
impl Default for ManifestState {
    fn default() -> Self
}
```

### L45 · impl · `ManifestState`
```rust
impl ManifestState {
    pub(crate) fn from_entries(entries: &[ManifestEntry]) -> Result<Self>
    pub(crate) fn apply_checked(&mut self, entry: &ManifestEntry) -> Result<()>
    pub(crate) fn apply(&mut self, entry: &ManifestEntry) -> Result<()>
    pub(crate) fn live(&self) -> &BTreeMap<SstName, u64>
    pub(crate) fn dead(&self) -> &BTreeSet<SstName>
    pub(crate) fn store_format(&self) -> Option<u32>
    pub(crate) fn wal_checkpoint_v5(&self) -> Option<WalCheckpoint>
    pub(crate) fn applied_seq(&self) -> CommitSeq
    pub(crate) fn artifacts_seq(&self) -> CommitSeq
    pub(crate) fn latest_artifacts(&self) -> &FusedFlushArtifacts
    pub(crate) fn restorable_views_seq(&self) -> Option<CommitSeq>
    pub(crate) fn rollover_fused_entries(&self) -> Vec<ManifestEntry>
    pub(crate) fn replace_artifacts_entries( &self, artifacts: FusedFlushArtifacts, ) -> Vec<ManifestEntry>
    pub(crate) fn snapshot_frame(&self) -> Result<Vec<u8>>
}
```


## `crates/contextra-store/src/manifest/tests.rs`

- L64 · privat · `async fn manifest_append_batch_is_one_frame_and_validation_is_atomic()`
- L134 · privat · `async fn manifest_rollover_keeps_wal_hwm_and_dead_sstables()`
- L169 · privat · `async fn manifest_rollover_racing_append_keeps_both_catalog_entries()`
- L210 · privat · `async fn manifest_load_propagates_vfs_read_errors()`
- L223 · privat · `async fn manifest_open_truncates_torn_tail_before_next_append()`
- L265 · privat · `async fn manifest_rollover_post_rename_fault_poisons_handle()`
- L312 · privat · `async fn manifest_rollover_crash_vfs_preserves_previously_committed_state()`
- L356 · privat · `async fn manifest_append_enospc_midframe()`
- L406 · privat · `async fn manifest_v1_is_migrated_with_backup_to_v2_snapshot()`
- L465 · privat · `async fn test_manifest_crc_corruption_detection()`
- L502 · privat · `async fn manifest_rejects_complete_malformed_final_frame()`
- L552 · privat · `async fn test_manifest_truncated_tail_recovery()`
- L588 · privat · `async fn test_manifest_replace_tail_truncation_discards_incomplete_replace()`
- L682 · privat · `async fn test_manifest_rollover_reduces_size_and_preserves_live_sstables()`
- L764 · privat · `async fn test_manifest_rollover_crash_injection_preserves_old_manifest()`
- L837 · privat · `async fn test_manifest_rollover_restart_recovery()`
- L878 · privat · `async fn test_manifest_explicit_rollover()`
- L898 · privat · `async fn test_manifest_poisoning_on_fsync_failure()`

## `crates/contextra-store/src/memtable.rs`

- L53 · pub · `pub const fn is_tombstone(seq: u64) -> bool`
- L59 · pub · `pub fn is_valid_range_bounds(start: Bound<&[u8]>, end: Bound<&[u8]>) -> bool`
### L69 · type · `SequenceNumber` · privat
```rust
type SequenceNumber = u64;
```

### L70 · type · `TransactionId` · privat
```rust
type TransactionId = u64;
```

### L71 · type · `MemTableEntry` · privat
```rust
type MemTableEntry = (SequenceNumber, Bytes, TransactionId);
```

### L72 · type · `MemTableMap` · privat
```rust
type MemTableMap = BTreeMap<Bytes, Vec<MemTableEntry>>;
```

### L85 · type · `MemTableVersion` · pub
```rust
pub type MemTableVersion = (u64, Bytes, u64);
```

### L88 · struct · `ShardRun` · privat
```rust
struct ShardRun<'a> {
    key: &'a Bytes,
    versions: &'a [MemTableEntry],
    rest: btree_map::Range<'a, Bytes, Vec<MemTableEntry>>,
}
```

### L94 · impl · `PartialEq for ShardRun<'_>`
```rust
impl PartialEq for ShardRun<'_> {
    fn eq(&self, other: &Self) -> bool
}
```

### L100 · impl · `Eq for ShardRun<'_>`
```rust
impl Eq for ShardRun<'_> {
}
```

### L102 · impl · `PartialOrd for ShardRun<'_>`
```rust
impl PartialOrd for ShardRun<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering>
}
```

### L108 · impl · `Ord for ShardRun<'_>`
```rust
impl Ord for ShardRun<'_> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering
}
```

### L117 · struct · `MemTableShard` · privat
```rust
struct MemTableShard {
    entries: RwLock<MemTableMap>,
}
```

### L122 · struct · `MemTable` · pub
```rust
pub struct MemTable {
    shards: [MemTableShard; SHARD_COUNT],
    size: AtomicUsize,
    min_tx: AtomicU64,
    max_tx: AtomicU64,
}
```

### L131 · impl · `MemTable`
```rust
impl MemTable {
    pub fn new() -> Self
    pub fn shard_for(key: &[u8]) -> usize
    fn merge_range<F>(&self, start: Bound<&[u8]>, end: Bound<&[u8]>, mut visit: F) where F: FnMut(&Bytes, &[MemTableEntry]) -> bool,
    pub fn next_batch( &self, range: (Bound<&[u8]>, Bound<&[u8]>), cursor: &mut Option<Bytes>, batch_size: usize, ) -> Vec<(Bytes, Vec<MemTableVersion>)>
    pub fn put(&self, key: Bytes, value: Bytes, seq_no: u64, tx_id: u64)
    pub fn tx_range(&self) -> (u64, u64)
    pub fn rollback(&self, tx_id: u64)
    pub fn retain<F>(&self, mut drop: F) -> (u64, u64) where F: FnMut(&[u8], u64, bool) -> bool,
    pub fn get(&self, key: &[u8]) -> Option<(Bytes, u64)>
    pub fn get_at_seq(&self, key: &[u8], seq_no: u64, max_tx: u64) -> Option<(Bytes, u64, u64)>
    fn saturating_sub_size(&self, n: usize)
    pub fn size(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn iter(&self) -> Vec<(Bytes, Bytes, u64, u64)>
    fn collect_sorted( &self, latest_only: bool, estimated_entries: usize, ) -> Vec<(Bytes, Bytes, u64, u64)>
    pub fn scan_prefix_into( &self, prefix: &[u8], seq_no: u64, max_tx: TxId, target: &mut BTreeMap<Bytes, (Bytes, u64)>, )
    pub fn scan_prefix_into_matching<F>( &self, prefix: &[u8], seq_no: u64, max_tx: TxId, target: &mut BTreeMap<Bytes, (Bytes, u64)>, predicate: F, ) where F: Fn(&[u8], u64, u64) -> bool,
    pub fn scan_range_into( &self, start: Bound<&[u8]>, end: Bound<&[u8]>, seq_no: u64, max_tx: TxId, target: &mut BTreeMap<Bytes, (Bytes, u64)>, )
    pub fn scan_range_into_matching<F>( &self, start: Bound<&[u8]>, end: Bound<&[u8]>, seq_no: u64, max_tx: TxId, target: &mut BTreeMap<Bytes, (Bytes, u64)>, predicate: F, ) where F: Fn(&[u8], u64, u64) -> bool,
    pub fn iter_latest(&self) -> Vec<(Bytes, Bytes, u64, u64)>
    pub fn shard_entry_counts(&self) -> [usize; SHARD_COUNT]
    fn shard_at(&self, idx: usize) -> &MemTableShard
}
```

### L712 · impl · `Default for MemTable`
```rust
impl Default for MemTable {
    fn default() -> Self
}
```


## `crates/contextra-store/src/record.rs`

### L32 · struct · `RecordFlags` · pub
```rust
pub struct RecordFlags {
    pub tainted: bool,
    pub detector_version: u8,
}
```

### L37 · impl · `RecordFlags`
```rust
impl RecordFlags {
    pub const fn new(tainted: bool, detector_version: u8) -> Self
    pub const fn encode(self) -> u16
    pub fn decode(raw: u16) -> Result<Self>
}
```

### L67 · enum · `MetadataScalar` · pub
```rust
pub enum MetadataScalar {
    Null,
    Bool(bool),
    Int(i64),
    FloatBits(u64),
    Str(String),
}
```

### L77 · struct · `ChunkRecord` · pub
```rust
pub struct ChunkRecord {
    pub doc_key: DocKey,
    pub chunk_index: u32,
    pub section_id: String,
    pub flags: RecordFlags,
    pub metadata: BTreeMap<String, MetadataScalar>,
    pub text: String,
}
```

### L88 · struct · `ManifestSource` · pub
```rust
pub struct ManifestSource {
    pub uri: String,
    pub mime: String,
    pub pages: u32,
}
```

### L96 · struct · `DocumentManifest` · pub
```rust
pub struct DocumentManifest {
    pub content_hash: [u8; 32],
    pub chunk_count: u32,
    pub chunk_slots: Vec<ChunkSlot>,
    pub gen: GenerationId,
    pub source: ManifestSource,
    pub acl_labels: BTreeSet<String>,
    pub embedding_fingerprint: Vec<u8>,
    pub ingested_at_ms: u64,
    pub version: u64,
}
```

### L110 · enum · `ChunkSlotRef` · pub
```rust
pub enum ChunkSlotRef {
    Existing(ChunkSlot),
    New(u32),
}
```

### L119 · struct · `StagedDocumentManifest` · pub
```rust
pub struct StagedDocumentManifest {
    pub content_hash: [u8; 32],
    pub chunk_slots: Vec<ChunkSlotRef>,
    pub source: ManifestSource,
    pub acl_labels: BTreeSet<String>,
    pub embedding_fingerprint: Vec<u8>,
    pub ingested_at_ms: u64,
    pub version: u64,
}
```

### L131 · enum · `UpsertPlan` · pub
```rust
pub enum UpsertPlan {
    NoOp { existing_version: u64 },
    PutManifestOnly,
    ReplaceChunks,
}
```

- L141 · pub · `pub fn record_key( tenant: TenantId, col_id: CatalogColId, gen: GenerationId, slot: ChunkSlot, ) -> Bytes`
- L156 · pub · `pub fn wal_op_key(op: &contextra_ports::WalOp) -> Option<Bytes>`
- L184 · pub · `pub fn record_prefix(tenant: TenantId, col_id: CatalogColId, gen: GenerationId) -> Vec<u8>`
- L195 · pub · `pub fn manifest_key(tenant: TenantId, col_id: CatalogColId, doc_key: &DocKey) -> Bytes`
- L205 · pub · `pub fn manifest_prefix(tenant: TenantId, col_id: CatalogColId) -> Vec<u8>`
- L210 · pub · `pub fn catalog_key(tenant: TenantId, name: &str) -> Bytes`
- L215 · pub · `pub fn decode_record_key(key: &[u8]) -> Option<(TenantId, CatalogColId, GenerationId, ChunkSlot)>`
- L246 · pub · `pub fn decode_manifest_key(key: &[u8]) -> Option<(TenantId, CatalogColId, DocKey)>`
- L273 · pub · `pub fn decode_catalog_key(key: &[u8]) -> Option<(TenantId, contextra_types::CollectionName)>`
### L282 · impl · `ChunkRecord`
```rust
impl ChunkRecord {
    pub fn encode(&self) -> Result<Vec<u8>>
    pub fn decode(data: &[u8]) -> Result<Self>
}
```

- L409 · pub · `pub fn can_reuse_slot( existing_record_bytes: &[u8], new_record: &ChunkRecord, stored_fingerprint: &[u8], new_fingerprint: &[u8], has_vector: bool, ) -> Result<bool>`
### L423 · impl · `DocumentManifest`
```rust
impl DocumentManifest {
    pub fn encode(&self) -> Result<Vec<u8>>
    pub fn decode(data: &[u8]) -> Result<Self>
    pub fn classify_upsert( &self, content_hash: [u8; 32], embedding_fingerprint: &[u8], source: &ManifestSource, acl_labels: &BTreeSet<String>, ) -> UpsertPlan
}
```

### L539 · impl · `StagedDocumentManifest`
```rust
impl StagedDocumentManifest {
    pub fn encode(&self) -> Result<Vec<u8>>
    pub fn decode(data: &[u8]) -> Result<Self>
    pub fn resolve( self, tenant: TenantId, col: CatalogColId, gen: GenerationId, assigned_chunks: &[(TenantId, CatalogColId, ChunkSlot)], ) -> Result<DocumentManifest>
}
```

- L695 · privat · `fn write_str_u16(out: &mut Vec<u8>, s: &str) -> Result<()>`
- L704 · privat · `fn write_str_u32(out: &mut Vec<u8>, s: &str) -> Result<()>`
### L718 · struct · `Cursor` · privat
```rust
struct Cursor<'a> {
    rest: &'a [u8],
}
```

### L722 · impl · `<'a> Cursor<'a>`
```rust
impl<'a> Cursor<'a> {
    fn new(rest: &'a [u8]) -> Self
    fn is_eof(&self) -> bool
    fn read_exact(&mut self, n: usize) -> Result<&'a [u8]>
    fn read_array<const N: usize>(&mut self) -> Result<[u8; N]>
    fn read_u8(&mut self) -> Result<u8>
    fn read_u16_le(&mut self) -> Result<u16>
    fn read_u32_le(&mut self) -> Result<u32>
    fn read_u64_le(&mut self) -> Result<u64>
    fn read_str_u16(&mut self) -> Result<String>
    fn read_str_u32(&mut self) -> Result<String>
}
```


## `crates/contextra-store/src/sealed_blob.rs`

### L22 · enum · `BlobClass` · pub(crate)
```rust
pub(crate) enum BlobClass {
    ActorState,
    TimeIndex,
    SstIndex,
    SstBloom,
}
```

### L33 · impl · `BlobClass`
```rust
impl BlobClass {
    fn id(self) -> u8
    fn info(self) -> &'static [u8]
    fn aad(self) -> [u8; 5]
}
```

- L58 · privat · `fn corrupt(class: BlobClass, what: &str) -> ContextraError`
- L63 · pub(crate) · `pub(crate) fn seal(km: Option<&KeyManager>, class: BlobClass, plain: &[u8]) -> Result<Vec<u8>>`
- L86 · pub(crate) · `pub(crate) fn open(km: Option<&KeyManager>, class: BlobClass, stored: &[u8]) -> Result<Vec<u8>>`

## `crates/contextra-store/src/segments.rs`

- L19 · pub(crate) · `pub(crate) async fn choose_unique_segment_name( io: &crate::io_seam::StoreIo, data_dir: &std::path::Path, counter: &std::sync::atomic::AtomicU64, manifest_names: &std::collections::BTreeSet<String>, pending_names: &std::collections::BTreeSet<String>, mut format_candidate: impl FnMut(u32) -> String, ) -> Result<String>`
- L45 · pub(crate) · `pub(crate) fn finish_segment_frame(magic: &[u8; 4], body: &[u8]) -> Vec<u8>`
- L55 · pub(crate) · `pub(crate) fn verify_segment_frame<'a>( data: &'a [u8], expected_magic: &[u8; 4], what: &str, ) -> Result<&'a [u8]>`

## `crates/contextra-store/src/sstable/block_cache.rs`

### L30 · struct · `SieveCacheBackend` · pub
```rust
pub struct SieveCacheBackend {
    state: RwLock<SieveCacheState>,
}
```

### L34 · struct · `SieveNode` · privat
```rust
struct SieveNode {
    key: (u64, u64),
    value: Bytes,
    visited: std::sync::atomic::AtomicBool,
}
```

### L40 · struct · `SieveCacheState` · privat
```rust
struct SieveCacheState {
    map: ahash::AHashMap<(u64, u64), Arc<SieveNode>>,
    nodes: std::collections::VecDeque<Arc<SieveNode>>,
    hand: usize,
    current_bytes: usize,
    capacity_bytes: usize,
}
```

### L48 · impl · `BlockCacheBackend for SieveCacheBackend`
```rust
impl BlockCacheBackend for SieveCacheBackend {
    fn new(capacity_bytes: usize) -> Self
    fn get(&self, key: &(u64, u64)) -> Option<Bytes>
    fn insert(&self, key: (u64, u64), value: Bytes)
    fn len(&self) -> usize
    fn current_bytes(&self) -> usize
    fn capacity_bytes(&self) -> usize
    fn evict_file(&self, file_id: u64)
}
```

### L185 · trait · `BlockCacheBackend`
```rust
pub trait BlockCacheBackend: Send + Sync {
    fn new(capacity: usize) -> Self where Self: Sized;
    fn get(&self, key: &(u64, u64)) -> Option<Bytes>;
    fn insert(&self, key: (u64, u64), value: Bytes);
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool
    fn contains(&self, key: &(u64, u64)) -> bool
    fn current_bytes(&self) -> usize;
    fn capacity_bytes(&self) -> usize;
    fn evict_file(&self, file_id: u64);
}
```

### L220 · type · `BlockCacheShard` · pub
```rust
pub type BlockCacheShard = SieveCacheBackend;
```

### L222 · struct · `BlockCache` · pub
```rust
pub struct BlockCache {
    shards: Vec<BlockCacheShard>,
    hash_builder: ahash::RandomState,
    hits: std::sync::atomic::AtomicU64,
    misses: std::sync::atomic::AtomicU64,
}
```

### L229 · impl · `BlockCache`
```rust
impl BlockCache {
    pub fn new(capacity_per_shard: usize) -> Self
    pub fn new_with_shards(capacity_per_shard: usize, num_shards: usize) -> Self
    pub fn shard_idx(&self, file_id: u64, offset: u64) -> usize
    fn shard(&self, file_id: u64, offset: u64) -> Option<&BlockCacheShard>
    pub fn get(&self, file_id: u64, offset: u64) -> Option<Bytes>
    pub fn insert(&self, file_id: u64, offset: u64, data: Bytes)
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn contains(&self, file_id: u64, offset: u64) -> bool
    pub fn hits(&self) -> u64
    pub fn misses(&self) -> u64
    pub fn current_bytes(&self) -> usize
    pub fn capacity_bytes(&self) -> usize
    pub fn evict_file(&self, file_id: u64)
}
```

- L352 · pub · `pub fn create_block_cache(capacity_mb: usize) -> Arc<BlockCache>`
- L360 · pub · `pub fn create_block_cache_with_shards(capacity_mb: usize, num_shards: usize) -> Arc<BlockCache>`

## `crates/contextra-store/src/sstable/block_search.rs`

- L9 · pub · `pub fn get_entry_at_index( block_data: &[u8], offsets_start: usize, idx: usize, is_v3: bool, ) -> Result<(usize, usize)>`
- L98 · pub · `pub fn get_entry_key_at_index( block_data: &[u8], offsets_start: usize, idx: usize, is_v3: bool, ) -> Result<&[u8]>`
- L121 · pub · `pub fn binary_search_first_index_in_block( block_data: &[u8], offsets_start: usize, num_offsets: usize, key: &[u8], is_v3: bool, ) -> Result<Option<usize>>`
- L153 · pub · `pub fn binary_search_index_in_block( block_data: &[u8], offsets_start: usize, num_offsets: usize, key: &[u8], is_v3: bool, ) -> Result<std::result::Result<usize, usize>>`
- L197 · pub · `pub fn binary_search_entry_in_block( block_data: &[u8], offsets_start: usize, num_offsets: usize, key: &[u8], is_v3: bool, ) -> Result<Option<(usize, usize)>>`
- L213 · pub · `pub fn block_binary_search( block_data: &[u8], offsets_start: usize, num_offsets: usize, key: &[u8], is_v3: bool, ) -> Result<Option<usize>>`

## `crates/contextra-store/src/sstable/bloom.rs`

### L12 · enum · `BloomHash` · pub
```rust
pub enum BloomHash {
    Blake3Legacy,
    #[default]
    Xxh3_128,
}
```

### L20 · impl · `BloomHash`
```rust
impl BloomHash {
    pub fn id(self) -> u8
    pub fn from_id(id: u8) -> Result<Self>
    pub(super) fn for_format(format_version: u16) -> Self
    pub fn pair(self, key: &[u8]) -> (u64, u64)
}
```

### L79 · struct · `BloomFilter` · pub
```rust
pub struct BloomFilter {
    pub(super) bits: Vec<u64>,
    pub(super) num_hashes: usize,
    pub(super) num_bits: usize,
    pub(super) hash: BloomHash,
}
```

### L86 · impl · `BloomFilter`
```rust
impl BloomFilter {
    pub fn new(expected_elements: usize, fpr: f64) -> Self
    pub fn with_hash(mut self, hash: BloomHash) -> Self
    pub fn hash(&self) -> BloomHash
    pub fn insert(&mut self, key: &[u8])
    pub fn may_contain(&self, key: &[u8]) -> bool
    pub fn to_bytes(&self) -> Vec<u8>
    pub fn from_bytes(data: &[u8]) -> Result<Self>
}
```


## `crates/contextra-store/src/sstable/builder.rs`

### L24 · struct · `BlockBuilder` · pub
```rust
pub struct BlockBuilder {
    data: BytesMut,
    offsets: Vec<u32>,
    pub(super) block_size: usize,
    key_hashes: Vec<(u64, u64)>,
    v3_bloom: [u64; 4],
    format_version: u16,
}
```

### L33 · impl · `BlockBuilder`
```rust
impl BlockBuilder {
    pub fn new(block_size: usize) -> Self
    pub fn new_with_version(block_size: usize, format_version: u16) -> Self
    fn update_bloom(&mut self, key: &[u8])
    pub fn add(&mut self, key: &[u8], value: &[u8], seq_no: u64, tx_id: u64) -> bool
    pub fn current_size(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn build(mut self) -> Bytes
}
```

### L203 · struct · `SstableMetadata` · pub
```rust
pub struct SstableMetadata {
    pub first_key: Bytes,
    pub last_key: Bytes,
    pub file_size: u64,
    pub min_tx_id: u64,
    pub max_tx_id: u64,
    pub min_seq: u64,
    pub max_seq: u64,
}
```

### L219 · struct · `SstableBuilder` · pub
```rust
pub struct SstableBuilder {
    path: PathBuf,
    tmp_path: PathBuf,
    file: Option<Box<dyn VfsFile>>,
    vfs: Arc<dyn Vfs>,
    block_builder: BlockBuilder,
    block_size: usize,
    index: Vec<(Bytes, u64)>,
    first_key: Option<Bytes>,
    last_key: Option<Bytes>,
    prev_key_last_seq: Option<u64>,
    offset: u64,
    key_manager: Option<Arc<KeyManager>>,
    bloom_filter: BloomFilter,
    key_count: usize,
    min_tx_id: u64,
    max_tx_id: u64,
    min_seq: u64,
    max_seq: u64,
    max_seq_override: Option<u64>,
    max_tx_override: Option<u64>,
    format_version: u16,
    poisoned: bool,
    finished: bool,
}
```

### L246 · impl · `SstableBuilder`
```rust
impl SstableBuilder {
    pub async fn create(path: impl AsRef<Path>) -> Result<Self>
    pub async fn create_with_key_manager( path: impl AsRef<Path>, key_manager: Option<Arc<KeyManager>>, ) -> Result<Self>
    pub async fn create_with_vfs( path: impl AsRef<Path>, key_manager: Option<Arc<KeyManager>>, vfs: Arc<dyn Vfs>, ) -> Result<Self>
    pub fn with_max_seq_override(mut self, max_seq: u64) -> Self
    pub fn with_max_tx_override(mut self, max_tx: u64) -> Self
    fn write_to_file(&mut self, buf: &[u8], offset: u64) -> Result<()>
    pub fn set_format_version(&mut self, version: u16)
    pub async fn add(&mut self, key: &[u8], value: &[u8], seq_no: u64, tx_id: u64) -> Result<()>
    async fn flush_block(&mut self) -> Result<()>
    fn discard_tmp(&self)
    fn seal_section( &mut self, class: crate::sealed_blob::BlobClass, plain: &[u8], ) -> Result<Vec<u8>>
    pub async fn finish(mut self) -> Result<SstableMetadata>
}
```

### L688 · impl · `Drop for SstableBuilder`
```rust
impl Drop for SstableBuilder {
    fn drop(&mut self)
}
```


## `crates/contextra-store/src/sstable/cursor.rs`

### L14 · struct · `EntryRef` · pub(super)
```rust
pub(super) struct EntryRef {
    pub(super) key: Range<usize>,
    pub(super) seq: u64,
    pub(super) tx: u64,
    pub(super) value: Range<usize>,
}
```

- L21 · privat · `fn malformed(what: &str) -> ContextraError`
- L27 · pub(super) · `pub(super) fn decode_entry( block: &[u8], offsets_start: usize, idx: usize, is_v3: bool, ) -> Result<EntryRef>`
### L65 · struct · `LoadedBlock` · privat
```rust
struct LoadedBlock {
    data: Bytes,
    offsets_start: usize,
    num_offsets: usize,
    next_entry: usize,
}
```

### L73 · struct · `SstableCursor` · pub(crate)
```rust
pub(crate) struct SstableCursor<R> {
    reader: R,
    next_block: usize,
    block: Option<LoadedBlock>,
    seek: Option<Bytes>,
}
```

### L81 · impl · `<R: Deref<Target = SstableReader>> SstableCursor<R>`
```rust
impl<R: Deref<Target = SstableReader>> SstableCursor<R> {
    pub(crate) fn new(reader: R, start: Bound<&[u8]>) -> Self
    pub(crate) fn next_raw(&mut self) -> Result<Option<(Bytes, Bytes, u64, u64)>>
    pub(super) fn next_with<T>( &mut self, take: impl FnOnce(&Bytes, EntryRef) -> T, ) -> Result<Option<T>>
    fn load_next_block(&mut self) -> Result<bool>
}
```


## `crates/contextra-store/src/sstable/io.rs`

- L8 · pub(super) · `pub(super) fn pread_exact( file: &dyn VfsFile, mut buf: &mut [u8], mut offset: u64, ) -> std::io::Result<()>`

## `crates/contextra-store/src/sstable/reader.rs`

- L26 · pub · `pub fn parse_block_trailer( block_data: &[u8], format_version: u16, ) -> Result<(usize, usize, &[u8])>`
- L144 · pub(super) · `pub(super) fn may_contain_key_in_block_bloom( bloom_bytes: &[u8], key: &[u8], format_version: u16, hash: BloomHash, ) -> bool`
### L229 · struct · `MapOwner` · privat
```rust
struct MapOwner(Arc<SealedMap>);
```

### L231 · impl · `AsRef<[u8]> for MapOwner`
```rust
impl AsRef<[u8]> for MapOwner {
    fn as_ref(&self) -> &[u8]
}
```

### L239 · enum · `BlockSource` · pub(super)
```rust
pub(super) enum BlockSource {
    Mapped { bytes: Bytes, map: Arc<SealedMap> },
    File(Arc<dyn VfsFile>),
}
```

### L246 · impl · `BlockSource`
```rust
impl BlockSource {
    fn open(vfs: &dyn Vfs, path: &Path) -> Result<(Self, u64)>
    fn read(&self, offset: u64, len: usize) -> std::io::Result<Bytes>
}
```

### L298 · struct · `SstableReader` · pub
```rust
pub struct SstableReader {
    pub(super) source: BlockSource,
    pub(super) index: Vec<(Bytes, u64)>,
    pub(super) metadata: SstableMetadata,
    pub(super) index_offset: u64,
    pub(super) file_path: PathBuf,
    pub(super) file_id: u64,
    pub(super) block_cache: Arc<BlockCache>,
    pub(super) key_manager: Option<Arc<KeyManager>>,
    pub(super) bloom_filter: Option<BloomFilter>,
    pub(super) bloom_hash: BloomHash,
    read_ahead_advised: AtomicBool,
    pub(super) has_crc: bool,
    pub format_version: u16,
    history_floor: AtomicU64,
}
```

### L327 · impl · `Drop for SstableReader`
```rust
impl Drop for SstableReader {
    fn drop(&mut self)
}
```

### L337 · impl · `SstableReader`
```rust
impl SstableReader {
    pub fn first_key(&self) -> &Bytes
    pub fn last_key(&self) -> &Bytes
    pub fn min_tx_id(&self) -> u64
    pub fn max_tx_id(&self) -> u64
    pub fn file_path(&self) -> &Path
    pub fn file_id(&self) -> u64
    pub async fn open(path: impl AsRef<Path>, block_cache: Arc<BlockCache>) -> Result<Self>
    pub async fn open_with_key_manager( path: impl AsRef<Path>, block_cache: Arc<BlockCache>, key_manager: Option<Arc<KeyManager>>, ) -> Result<Self>
    pub async fn open_with_vfs( path: impl AsRef<Path>, block_cache: Arc<BlockCache>, key_manager: Option<Arc<KeyManager>>, vfs: Arc<dyn Vfs>, ) -> Result<Self>
    fn read_block_from( source: &BlockSource, offset: u64, next_offset: u64, key_manager: &Option<Arc<KeyManager>>, has_crc: bool, path: &Path, ) -> Result<Bytes>
    pub(super) fn get_block_sync(&self, offset: u64, next_offset: u64) -> Result<Bytes>
    pub(crate) fn scan_keys_sync( &self, mut on_key: impl FnMut(&[u8], u64) -> Result<bool>, ) -> Result<()>
    pub(super) fn advise_sequential_read(&self)
    pub fn is_memory_mapped(&self) -> bool
    pub async fn get_at( &self, key: &[u8], max_seq: u64, max_tx: u64, ) -> Result<Option<(Bytes, u64, u64)>>
    pub(crate) fn get_at_sync( &self, key: &[u8], max_seq: u64, max_tx: u64, ) -> Result<Option<(Bytes, u64, u64)>>
    pub async fn get(&self, key: &[u8]) -> Result<Option<(Bytes, u64, u64)>>
    pub async fn lookup_metrics(&self, key: &[u8]) -> (bool, bool, bool, bool)
    pub fn metadata(&self) -> &SstableMetadata
    pub(crate) fn history_floor(&self) -> u64
    pub(crate) fn raise_history_floor(&self, floor: u64)
    pub async fn stream(self: &Arc<Self>) -> Result<SstableStream>
    pub async fn iter(&self) -> Result<Vec<(Bytes, Bytes, u64)>>
}
```


## `crates/contextra-store/src/sstable/reader_ext.rs`

### L14 · impl · `SstableReader`
```rust
impl SstableReader {
    pub async fn scan_prefix(&self, prefix: &[u8]) -> Result<Vec<(Bytes, Bytes, u64, u64)>>
    pub(super) fn seek_start_block(&self, start: Bound<&[u8]>) -> usize
    pub async fn scan_range( &self, start: Bound<&[u8]>, end: Bound<&[u8]>, ) -> Result<Vec<(Bytes, Bytes, u64, u64)>>
}
```


## `crates/contextra-store/src/sstable/stream.rs`

### L15 · struct · `SstableStream` · pub
```rust
pub struct SstableStream {
    pub(super) cursor: SstableCursor<Arc<SstableReader>>,
    pub(super) since_budget: u32,
}
```

### L20 · impl · `SstableStream`
```rust
impl SstableStream {
    pub async fn next(&mut self) -> Result<Option<(Bytes, Bytes, u64, u64)>>
    pub async fn next_entry(&mut self) -> Result<Option<(Bytes, Bytes, u64, u64)>>
}
```


## `crates/contextra-store/src/sstable/tests.rs`

- L48 · privat · `async fn test_block_bloom_filter_v4()`
- L140 · privat · `async fn test_sstable_bloom_integration()`
- L162 · privat · `async fn test_mmap_read_correct_values()`
- L193 · privat · `async fn test_mmap_concurrent_readers()`
- L231 · privat · `async fn test_sstable_scan_prefix()`
- L259 · privat · `async fn test_sstable_scan_range()`
- L301 · privat · `async fn test_sstable_v2_multi_version_get_at()`
- L340 · privat · `async fn test_mfsx_bloom_filter_crc_recovery_no_false_rejections()`
- L394 · privat · `async fn test_bloom_filter_integration()`
- L475 · privat · `async fn test_sstable_block_crc_corruption()`
- L529 · privat · `async fn test_block_cache_eviction_under_load()`
- L564 · privat · `async fn test_block_cache_byte_capacity_eviction_threshold()`
- L594 · privat · `async fn test_sstable_builder_duplicate_keys_coexist()`
- L672 · privat · `async fn test_sstable_builder_rejects_empty_and_oversized_inputs()`
- L770 · privat · `async fn test_sharded_block_cache_concurrency_stress()`
- L806 · privat · `async fn test_block_cache_shards_config_validation()`
- L869 · privat · `async fn test_block_cache_32_concurrent_readers_hotset_latency()`

## `crates/contextra-store/src/sync.rs`

### L22 · struct · `Mutex` · pub
```rust
pub struct Mutex<T>(loom::sync::Mutex<T>);
```

### L24 · impl · `<T> Mutex<T>`
```rust
impl<T> Mutex<T> {
    pub fn new(value: T) -> Self
    pub fn lock(&self) -> MutexGuard<'_, T>
    pub fn try_lock(&self) -> Option<MutexGuard<'_, T>>
}
```

### L41 · impl · `<T: Default> Default for Mutex<T>`
```rust
impl<T: Default> Default for Mutex<T> {
    fn default() -> Self
}
```

### L49 · struct · `RwLock` · pub
```rust
pub struct RwLock<T>(loom::sync::RwLock<T>);
```

### L51 · impl · `<T> RwLock<T>`
```rust
impl<T> RwLock<T> {
    pub fn new(value: T) -> Self
    pub fn read(&self) -> RwLockReadGuard<'_, T>
    pub fn write(&self) -> RwLockWriteGuard<'_, T>
    pub fn try_read(&self) -> Option<RwLockReadGuard<'_, T>>
    pub fn try_write(&self) -> Option<RwLockWriteGuard<'_, T>>
}
```

### L78 · impl · `<T: Default> Default for RwLock<T>`
```rust
impl<T: Default> Default for RwLock<T> {
    fn default() -> Self
}
```


## `crates/contextra-store/src/system_pressure.rs`

### L44 · enum · `PressureLevel` · pub
```rust
pub enum PressureLevel {
    Normal,
    Elevated,
    Critical,
}
```

### L51 · struct · `SystemPressure` · pub
```rust
pub struct SystemPressure {
    pub wal_queue_depth: usize,
    pub scheduler_queue_depth: f32,
    pub blocking_util: f32,
    pub embedding_queue_depth: usize,
    pub pressure_level: PressureLevel,
}
```

### L59 · struct · `SystemPressureMonitor` · pub
```rust
pub struct SystemPressureMonitor {
    pressure_tx: tokio::sync::watch::Sender<SystemPressure>,
    pub pressure_rx: tokio::sync::watch::Receiver<SystemPressure>,
    sampling_interval: Duration,
    pub(crate) clock: Arc<dyn contextra_ports::Clock>,
}
```

### L66 · impl · `SystemPressureMonitor`
```rust
impl SystemPressureMonitor {
    pub fn new(sampling_interval: Duration) -> Self
    pub fn new_with_clock( sampling_interval: Duration, clock: Arc<dyn contextra_ports::Clock>, ) -> Self
    pub fn with_clock(mut self, clock: Arc<dyn contextra_ports::Clock>) -> Self
    pub fn compute_pressure( &self, wal_depth: usize, scheduler_queue_depth: f32, blocking_util: f32, embedding_queue: usize, max_permits: usize, ) -> SystemPressure
    pub async fn run( self, cancellation: CancellationToken, wal_queue_depth_fn: impl Fn() -> usize + Send + 'static, embedding_permits_fn: impl Fn() -> usize + Send + 'static, max_embedding_permits: usize, )
    pub async fn run_with_metrics_sink( self, cancellation: CancellationToken, wal_queue_depth_fn: impl Fn() -> usize + Send + 'static, embedding_permits_fn: impl Fn() -> usize + Send + 'static, max_embedding_permits: usize, metrics_sink: Option<Arc<parking_lot::RwLock<Arc<dyn contextra_ports::MetricsSink>>>>, )
}
```


## `crates/contextra-store/src/tenant_codec.rs`

### L31 · struct · `TenantKeyCodec` · pub
```rust
pub struct TenantKeyCodec {
    tenant_id: TenantId,
    scan_prefix_cache: Vec<u8>,
}
```

### L37 · impl · `TenantKeyCodec`
```rust
impl TenantKeyCodec {
    pub fn new(tenant_id: TenantId) -> Self
    pub fn encode_chunk_key(&self, collection: &CollectionId, doc_id: DocId) -> Vec<u8>
    pub fn scan_prefix(&self) -> &[u8]
    pub fn decode_tenant_id(key: &[u8]) -> Option<TenantId>
    pub fn decode_chunk_key(key: &[u8]) -> Option<(TenantId, CollectionId, DocId)>
}
```

### L107 · trait · `StorageEngineHandle`
```rust
pub trait StorageEngineHandle: Send + Sync + 'static {
    fn get_handle<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>>>;
    fn get_at_seq_handle<'a>( &'a self, key: &'a [u8], seq_no: u64, ) -> BoxFuture<'a, Result<Option<Bytes>>>;
    fn get_tracked_handle<'a>( &'a self, tx_id: TxId, key: &'a [u8], ) -> BoxFuture<'a, Result<Option<Bytes>>>;
    fn get_at_seq_tracked_handle<'a>( &'a self, tx_id: TxId, key: &'a [u8], seq: u64, ) -> BoxFuture<'a, Result<Option<Bytes>>>;
    fn scan_prefix_tracked_handle<'a>( &'a self, tx_id: TxId, prefix: &'a [u8], ) -> BoxFuture<'a, Result<Vec<KvPair>>>;
    fn supports_ssi_tracking_handle(&self) -> bool;
    fn put_handle<'a>( &'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8], ) -> BoxFuture<'a, Result<()>>;
    fn put_if_absent_handle<'a>( &'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8], ) -> BoxFuture<'a, Result<bool>>;
    fn put_batch_handle<'a>( &'a self, tx_id: TxId, entries: &'a [KvPair], ) -> BoxFuture<'a, Result<()>>;
    fn delete_handle<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>>;
    fn delete_many_handle<'a>( &'a self, tx_id: TxId, keys: Vec<Vec<u8>>, ) -> BoxFuture<'a, Result<u64>>;
    fn delete_prefix_handle<'a>( &'a self, tx_id: TxId, prefix: &'a [u8], ) -> BoxFuture<'a, Result<u64>>;
    fn commit_handle<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>;
    fn rollback_handle<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>;
    fn rollback_to_tx_handle<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>;
    fn flush_handle<'a>(&'a self) -> BoxFuture<'a, Result<()>>;
    fn stats_handle<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>>;
    fn last_seq_no_handle<'a>(&'a self) -> BoxFuture<'a, Result<u64>>;
    fn last_tx_id_handle<'a>(&'a self) -> BoxFuture<'a, Result<TxId>>;
    fn pin_checkpoint_handle<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>;
    fn unpin_checkpoint_handle<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>;
    fn scan_prefix_handle<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<KvPair>>>;
    fn scan_prefix_bounded_handle<'a>( &'a self, prefix: &'a [u8], limit: usize, cursor: Option<&'a [u8]>, ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>;
    fn scan_prefix_at_handle<'a>( &'a self, prefix: &'a [u8], seq_no: u64, ) -> BoxFuture<'a, Result<Vec<KvPair>>>;
    fn scan_handle<'a>( &'a self, start: Bound<&'a [u8]>, end: Bound<&'a [u8]>, limit: Option<usize>, ) -> BoxFuture<'a, Result<Vec<KvPair>>>;
    fn scan_bounded_handle<'a>( &'a self, start: Bound<&'a [u8]>, end: Bound<&'a [u8]>, limit: usize, cursor: Option<&'a [u8]>, ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>;
}
```

### L201 · impl · `StorageEngineHandle for LsmStorage`
```rust
impl StorageEngineHandle for LsmStorage {
    fn get_handle<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn get_at_seq_handle<'a>( &'a self, key: &'a [u8], seq_no: u64, ) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn get_tracked_handle<'a>( &'a self, tx_id: TxId, key: &'a [u8], ) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn get_at_seq_tracked_handle<'a>( &'a self, tx_id: TxId, key: &'a [u8], seq: u64, ) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn scan_prefix_tracked_handle<'a>( &'a self, tx_id: TxId, prefix: &'a [u8], ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn supports_ssi_tracking_handle(&self) -> bool
    fn put_handle<'a>( &'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8], ) -> BoxFuture<'a, Result<()>>
    fn put_if_absent_handle<'a>( &'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8], ) -> BoxFuture<'a, Result<bool>>
    fn put_batch_handle<'a>( &'a self, tx_id: TxId, entries: &'a [KvPair], ) -> BoxFuture<'a, Result<()>>
    fn delete_handle<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>>
    fn delete_many_handle<'a>( &'a self, tx_id: TxId, keys: Vec<Vec<u8>>, ) -> BoxFuture<'a, Result<u64>>
    fn delete_prefix_handle<'a>( &'a self, tx_id: TxId, prefix: &'a [u8], ) -> BoxFuture<'a, Result<u64>>
    fn commit_handle<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn rollback_handle<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn rollback_to_tx_handle<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn flush_handle<'a>(&'a self) -> BoxFuture<'a, Result<()>>
    fn stats_handle<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>>
    fn last_seq_no_handle<'a>(&'a self) -> BoxFuture<'a, Result<u64>>
    fn last_tx_id_handle<'a>(&'a self) -> BoxFuture<'a, Result<TxId>>
    fn pin_checkpoint_handle<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>
    fn unpin_checkpoint_handle<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>
    fn scan_prefix_handle<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn scan_prefix_bounded_handle<'a>( &'a self, prefix: &'a [u8], limit: usize, cursor: Option<&'a [u8]>, ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>
    fn scan_prefix_at_handle<'a>( &'a self, prefix: &'a [u8], seq_no: u64, ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn scan_handle<'a>( &'a self, start: Bound<&'a [u8]>, end: Bound<&'a [u8]>, limit: Option<usize>, ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn scan_bounded_handle<'a>( &'a self, start: Bound<&'a [u8]>, end: Bound<&'a [u8]>, limit: usize, cursor: Option<&'a [u8]>, ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>
}
```

### L341 · impl · `<S: StorageEngine> StorageEngineHandle for Arc<S>`
```rust
impl<S: StorageEngine> StorageEngineHandle for Arc<S> {
    fn get_handle<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn get_at_seq_handle<'a>( &'a self, key: &'a [u8], seq_no: u64, ) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn get_tracked_handle<'a>( &'a self, tx_id: TxId, key: &'a [u8], ) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn get_at_seq_tracked_handle<'a>( &'a self, tx_id: TxId, key: &'a [u8], seq: u64, ) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn scan_prefix_tracked_handle<'a>( &'a self, tx_id: TxId, prefix: &'a [u8], ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn supports_ssi_tracking_handle(&self) -> bool
    fn put_handle<'a>( &'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8], ) -> BoxFuture<'a, Result<()>>
    fn put_if_absent_handle<'a>( &'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8], ) -> BoxFuture<'a, Result<bool>>
    fn put_batch_handle<'a>( &'a self, tx_id: TxId, entries: &'a [KvPair], ) -> BoxFuture<'a, Result<()>>
    fn delete_handle<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>>
    fn delete_many_handle<'a>( &'a self, tx_id: TxId, keys: Vec<Vec<u8>>, ) -> BoxFuture<'a, Result<u64>>
    fn delete_prefix_handle<'a>( &'a self, tx_id: TxId, prefix: &'a [u8], ) -> BoxFuture<'a, Result<u64>>
    fn commit_handle<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn rollback_handle<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn rollback_to_tx_handle<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn flush_handle<'a>(&'a self) -> BoxFuture<'a, Result<()>>
    fn stats_handle<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>>
    fn last_seq_no_handle<'a>(&'a self) -> BoxFuture<'a, Result<u64>>
    fn last_tx_id_handle<'a>(&'a self) -> BoxFuture<'a, Result<TxId>>
    fn pin_checkpoint_handle<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>
    fn unpin_checkpoint_handle<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>
    fn scan_prefix_handle<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn scan_prefix_bounded_handle<'a>( &'a self, prefix: &'a [u8], limit: usize, cursor: Option<&'a [u8]>, ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>
    fn scan_prefix_at_handle<'a>( &'a self, prefix: &'a [u8], seq_no: u64, ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn scan_handle<'a>( &'a self, start: Bound<&'a [u8]>, end: Bound<&'a [u8]>, limit: Option<usize>, ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn scan_bounded_handle<'a>( &'a self, start: Bound<&'a [u8]>, end: Bound<&'a [u8]>, limit: usize, cursor: Option<&'a [u8]>, ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>
}
```

### L482 · struct · `TenantScopedStorage` · pub
```rust
pub struct TenantScopedStorage<S> {
    inner: S,
    codec: TenantKeyCodec,
}
```

### L487 · impl · `<S> TenantScopedStorage<S>`
```rust
impl<S> TenantScopedStorage<S> {
    pub fn new(inner: S, tenant_id: TenantId) -> Self
    pub fn tenant_id(&self) -> TenantId
    fn make_key(&self, key: &[u8]) -> Vec<u8>
    fn strip_key(&self, key: &Bytes) -> Option<Bytes>
    fn filter_strip_batch(&self, batch: Vec<KvPair>) -> Vec<KvPair>
}
```

- L525 · privat · `fn upper_bound_for_prefix(prefix: &[u8]) -> Option<Vec<u8>>`
- L536 · privat · `fn bound_as_ref(bound: &Bound<Vec<u8>>) -> Bound<&[u8]>`
### L544 · impl · `<S: StorageEngineHandle> StorageEngine for TenantScopedStorage<S>`
```rust
impl<S: StorageEngineHandle> StorageEngine for TenantScopedStorage<S> {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn get_at_seq<'a>( &'a self, key: &'a [u8], seq_no: u64, ) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn get_tracked<'a>( &'a self, tx_id: TxId, key: &'a [u8], ) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn get_at_seq_tracked<'a>( &'a self, tx_id: TxId, key: &'a [u8], seq: u64, ) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn scan_prefix_tracked<'a>( &'a self, tx_id: TxId, prefix: &'a [u8], ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn supports_ssi_tracking(&self) -> bool
    fn put<'a>(&'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>>
    fn put_if_absent<'a>( &'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8], ) -> BoxFuture<'a, Result<bool>>
    fn put_batch<'a>(&'a self, tx_id: TxId, entries: &'a [KvPair]) -> BoxFuture<'a, Result<()>>
    fn delete<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>>
    fn delete_many<'a>(&'a self, tx_id: TxId, keys: Vec<Vec<u8>>) -> BoxFuture<'a, Result<u64>>
    fn delete_prefix<'a>(&'a self, tx_id: TxId, prefix: &'a [u8]) -> BoxFuture<'a, Result<u64>>
    fn commit<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn rollback<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn rollback_to_tx<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>>
    fn stats<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>>
    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>>
    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>>
    fn pin_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>
    fn unpin_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>
    fn scan_prefix<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn scan_prefix_bounded<'a>( &'a self, prefix: &'a [u8], limit: usize, cursor: Option<&'a [u8]>, ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>
    fn scan_prefix_at<'a>( &'a self, prefix: &'a [u8], seq_no: u64, ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn scan<'a>( &'a self, start: Bound<&'a [u8]>, end: Bound<&'a [u8]>, limit: Option<usize>, ) -> BoxFuture<'a, Result<Vec<KvPair>>>
    fn scan_bounded<'a>( &'a self, start: Bound<&'a [u8]>, end: Bound<&'a [u8]>, limit: usize, cursor: Option<&'a [u8]>, ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>
}
```


## `crates/contextra-store/src/time_index.rs`

### L10 · struct · `TimeIndex` · pub
```rust
pub struct TimeIndex {
    entries: Vec<(u64, CommitSeq)>,
}
```

### L14 · impl · `TimeIndex`
```rust
impl TimeIndex {
    pub fn new() -> Self
    pub fn from_decoded(entries: Vec<(u64, CommitSeq)>) -> Result<Self>
    pub fn with_capacity(cap: usize) -> Self
    pub fn record(&mut self, commit_unix_ms: u64, seq: CommitSeq) -> Result<()>
    pub fn resolve_at_or_before(&self, query_unix_ms: u64) -> Option<CommitSeq>
    pub fn entries(&self) -> &[(u64, CommitSeq)]
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn prune_before(&mut self, min_seq: CommitSeq)
    pub fn encode(&self) -> Result<Vec<u8>>
    pub fn decode_raw(data: &[u8]) -> Result<Vec<(u64, u64)>>
}
```


## `crates/contextra-store/src/txn/buffer.rs`

### L70 · struct · `TxBufferConfig` · pub
```rust
pub struct TxBufferConfig {
    pub tx_timeout: Duration,
    pub max_active_tx: usize,
    pub max_ops_per_tx: usize,
    pub max_tx_staged_bytes: usize,
    pub max_total_staged_bytes: usize,
}
```

### L87 · impl · `Default for TxBufferConfig`
```rust
impl Default for TxBufferConfig {
    fn default() -> Self
}
```

### L102 · enum · `IndexOp` · pub
```rust
pub enum IndexOp<T: Clone> {
    Insert {
        doc_id: DocId,
        data: T,
    },
    Delete {
        doc_id: DocId,
        data: Option<T>,
    },
}
```

### L119 · impl · `<T: Clone> IndexOp<T>`
```rust
impl<T: Clone> IndexOp<T> {
    pub fn doc_id(&self) -> DocId
}
```

### L132 · trait · `StagedOpSize`
```rust
pub trait StagedOpSize {
    fn staged_bytes(&self) -> usize;
}
```

### L137 · impl · `<T> StagedOpSize for Vec<T>`
```rust
impl<T> StagedOpSize for Vec<T> {
    fn staged_bytes(&self) -> usize
}
```

### L143 · impl · `StagedOpSize for (Vec<u8>, Vec<u8>)`
```rust
impl StagedOpSize for (Vec<u8>, Vec<u8>) {
    fn staged_bytes(&self) -> usize
}
```

### L149 · impl · `StagedOpSize for Bytes`
```rust
impl StagedOpSize for Bytes {
    fn staged_bytes(&self) -> usize
}
```

### L155 · impl · `StagedOpSize for (Bytes, Bytes)`
```rust
impl StagedOpSize for (Bytes, Bytes) {
    fn staged_bytes(&self) -> usize
}
```

### L162 · trait · `StagedKey`
```rust
pub trait StagedKey {
    fn staged_key(&self) -> Bytes;
}
```

### L167 · impl · `StagedKey for (Vec<u8>, Vec<u8>)`
```rust
impl StagedKey for (Vec<u8>, Vec<u8>) {
    fn staged_key(&self) -> Bytes
}
```

### L173 · impl · `StagedKey for (Bytes, Bytes)`
```rust
impl StagedKey for (Bytes, Bytes) {
    fn staged_key(&self) -> Bytes
}
```

### L179 · impl · `StagedOpSize for String`
```rust
impl StagedOpSize for String {
    fn staged_bytes(&self) -> usize
}
```

### L185 · impl · `StagedOpSize for usize`
```rust
impl StagedOpSize for usize {
    fn staged_bytes(&self) -> usize
}
```

### L191 · impl · `StagedOpSize for u64`
```rust
impl StagedOpSize for u64 {
    fn staged_bytes(&self) -> usize
}
```

### L197 · impl · `StagedOpSize for u8`
```rust
impl StagedOpSize for u8 {
    fn staged_bytes(&self) -> usize
}
```

### L203 · impl · `<T: Clone + StagedOpSize> IndexOp<T>`
```rust
impl<T: Clone + StagedOpSize> IndexOp<T> {
    pub fn estimated_bytes(&self) -> usize
}
```

### L216 · struct · `TxShard` · privat
```rust
struct TxShard<T: Clone> {
    ops: AHashMap<TxId, (Vec<IndexOp<T>>, u64)>,
    staged_bytes: AHashMap<TxId, usize>,
}
```

### L221 · impl · `<T: Clone> TxShard<T>`
```rust
impl<T: Clone> TxShard<T> {
    fn new() -> Self
}
```

### L231 · struct · `KeyShard` · privat
```rust
struct KeyShard {
    staged: AHashMap<Bytes, AHashMap<TxId, bool>>,
}
```

### L235 · impl · `KeyShard`
```rust
impl KeyShard {
    fn new() -> Self
}
```

### L249 · struct · `TxBuffer` · pub
```rust
pub struct TxBuffer<T: Clone> {
    shards: Vec<RwLock<TxShard<T>>>,
    key_shards: Vec<RwLock<KeyShard>>,
    tx_timeout: Duration,
    config: TxBufferConfig,
    global_staged_bytes: AtomicUsize,
    clock: StdArc<dyn Clock>,
}
```

### L258 · impl · `<T: Clone> std::fmt::Debug for TxBuffer<T>`
```rust
impl<T: Clone> std::fmt::Debug for TxBuffer<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L269 · impl · `<T: Clone> TxBuffer<T>`
```rust
impl<T: Clone> TxBuffer<T> {
    pub fn new() -> Self
    pub fn new_with_config_ext( shard_count: usize, _tx_timeout: Duration, config: TxBufferConfig, ) -> Self
    pub fn new_with_clock_and_config( clock: StdArc<dyn Clock>, shard_count: usize, config: TxBufferConfig, ) -> Self
    pub fn new_with_time_fn_and_config<F>( time_fn: F, shard_count: usize, config: TxBufferConfig, ) -> Self where F: Fn() -> u64 + Send + Sync + 'static,
    struct ClosureClock<F>(F);
    impl<F: Fn() -> u64 + Send + Sync + 'static> Clock for ClosureClock<F>
    pub fn with_clock(mut self, clock: StdArc<dyn Clock>) -> Self
    pub fn with_time_fn<F>(self, time_fn: F) -> Self where F: Fn() -> u64 + Send + Sync + 'static,
    struct ClosureClock<F>(F);
    impl<F: Fn() -> u64 + Send + Sync + 'static> Clock for ClosureClock<F>
    pub fn clock(&self) -> &StdArc<dyn Clock>
    pub fn staged_bytes(&self) -> usize
    fn shard_idx(&self, tx: TxId) -> usize
    fn key_shard_idx(&self, key: &[u8]) -> usize
    pub fn has_tx(&self, tx: TxId) -> bool
    pub fn begin_at(&self, tx: TxId, at_nanos: u64)
    pub fn begin(&self, tx: TxId)
    pub fn stage(&self, tx: TxId, op: IndexOp<T>) -> Result<()> where T: StagedOpSize,
    pub fn stage_bounded(&self, tx: TxId, op: IndexOp<T>) -> Result<()> where T: StagedOpSize,
    pub fn stage_many(&self, tx: TxId, ops: impl IntoIterator<Item = IndexOp<T>>) -> Result<()> where T: StagedOpSize,
    pub fn validate_pending_ops(&self, tx: TxId) -> Result<()>
    pub fn drain(&self, tx: TxId) -> Vec<IndexOp<T>>
    pub fn discard(&self, tx: TxId)
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn reap_orphans_at(&self, now_nanos: u64) -> Vec<TxId>
    pub fn reap_orphans(&self) -> Vec<TxId>
    pub fn reap_orphans_bounded_at(&self, max: usize, now_nanos: u64) -> Vec<TxId>
    fn reap_collect(&self, max: usize, now_nanos: u64) -> Vec<(TxId, Vec<IndexOp<T>>)>
    pub fn reap_orphans_bounded(&self, max: usize) -> Vec<TxId>
    pub fn get_ops(&self, tx: TxId) -> Option<Vec<IndexOp<T>>>
    pub fn tx_timeout(&self) -> Duration
}
```

### L712 · impl · `<T: Clone + StagedOpSize + StagedKey> TxBuffer<T>`
```rust
impl<T: Clone + StagedOpSize + StagedKey> TxBuffer<T> {
    fn op_data(op: &IndexOp<T>) -> Option<(&T, bool)>
    fn track_key_stage(&self, tx: TxId, key: Bytes, is_insert: bool)
    fn untrack_key(&self, tx: TxId, key: &[u8])
    fn untrack_key_ops_kv(&self, tx: TxId, ops: &[IndexOp<T>])
    pub fn stage_kv(&self, tx: TxId, op: IndexOp<T>) -> Result<()>
    pub fn drain_kv(&self, tx: TxId) -> Vec<IndexOp<T>>
    pub fn drain_kv_keep_tracked(&self, tx: TxId) -> Vec<IndexOp<T>>
    pub fn finish_commit_kv(&self, tx: TxId, ops: &[IndexOp<T>])
    pub fn try_claim_insert(&self, tx: TxId, key: Bytes) -> bool
    pub fn unclaim_insert(&self, tx: TxId, key: &[u8])
    pub fn discard_kv(&self, tx: TxId)
    pub fn reap_orphans_kv(&self) -> Vec<TxId>
    pub fn reap_orphans_kv_at(&self, now_nanos: u64) -> Vec<TxId>
    pub fn reap_orphans_kv_bounded_at(&self, max: usize, now_nanos: u64) -> Vec<TxId>
    pub fn is_key_staged_for_tx(&self, tx_id: TxId, key: &[u8]) -> bool
    pub fn staged_status(&self, key: &[u8]) -> Option<bool>
}
```

### L893 · impl · `<T: Clone> Default for TxBuffer<T>`
```rust
impl<T: Clone> Default for TxBuffer<T> {
    fn default() -> Self
}
```


## `crates/contextra-store/src/txn/pins.rs`

### L45 · struct · `SnapshotRegistryConfig` · pub
```rust
pub struct SnapshotRegistryConfig {
    pub max_active_snapshots: usize,
    pub max_snapshot_age: Duration,
}
```

### L52 · impl · `Default for SnapshotRegistryConfig`
```rust
impl Default for SnapshotRegistryConfig {
    fn default() -> Self
}
```

### L69 · struct · `RegistrationId` · pub
```rust
pub struct RegistrationId(u64);
```

### L76 · enum · `RegistrationKind` · pub
```rust
pub enum RegistrationKind {
    Guard,
    Pin,
}
```

### L91 · struct · `RevokeReport` · pub
```rust
pub struct RevokeReport {
    pub revoked: usize,
    pub retained_tenantless: usize,
    pub retained_min_seq: Option<u64>,
}
```

### L107 · struct · `Blocker` · pub
```rust
pub struct Blocker {
    pub seq: u64,
    pub kind: RegistrationKind,
    pub tenant: Option<TenantId>,
    pub age: Duration,
}
```

### L126 · struct · `ReapPolicy` · pub
```rust
pub struct ReapPolicy {
    pub max_pin_age: Duration,
    pub max_guard_age: Option<Duration>,
}
```

### L133 · impl · `Default for ReapPolicy`
```rust
impl Default for ReapPolicy {
    fn default() -> Self
}
```

### L147 · struct · `Reaped` · pub
```rust
pub struct Reaped {
    pub seq: u64,
    pub kind: RegistrationKind,
    pub tenant: Option<TenantId>,
    pub age: Duration,
}
```

### L160 · struct · `SnapshotMeta` · privat
```rust
struct SnapshotMeta {
    id: RegistrationId,
    kind: RegistrationKind,
    tenant: Option<TenantId>,
    created_at: u64,
    revoked: Arc<AtomicBool>,
}
```

### L180 · struct · `SnapshotRegistry` · pub
```rust
pub struct SnapshotRegistry {
    inner: Arc<Inner>,
}
```

### L185 · struct · `Inner` · privat
```rust
struct Inner {
    active: Mutex<BTreeMap<u64, Vec<SnapshotMeta>>>,
    min_active_seqno: AtomicU64,
    next_id: AtomicU64,
    clock: StdArc<dyn Clock>,
    config: Mutex<SnapshotRegistryConfig>,
}
```

### L193 · impl · `std::fmt::Debug for SnapshotRegistry`
```rust
impl std::fmt::Debug for SnapshotRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L202 · impl · `Default for SnapshotRegistry`
```rust
impl Default for SnapshotRegistry {
    fn default() -> Self
}
```

### L208 · impl · `SnapshotRegistry`
```rust
impl SnapshotRegistry {
    pub fn new() -> Self
    pub fn with_clock(clock: StdArc<dyn Clock>) -> Self
    pub fn with_clock_and_config(clock: StdArc<dyn Clock>, config: SnapshotRegistryConfig) -> Self
    pub fn with_time_fn<F>(time_fn: F) -> Self where F: Fn() -> u64 + Send + Sync + 'static,
    struct ClosureClock<F>(F);
    impl<F: Fn() -> u64 + Send + Sync + 'static> Clock for ClosureClock<F>
    pub fn clock(&self) -> &StdArc<dyn Clock>
    pub fn config(&self) -> SnapshotRegistryConfig
    pub fn set_config(&mut self, config: SnapshotRegistryConfig)
    pub fn oldest_active_snapshot(&self) -> Option<u64>
    pub fn try_register(&self, seq_no: u64) -> Result<SnapshotGuard>
    pub fn try_register_at(&self, seq_no: u64, at_nanos: u64) -> Result<SnapshotGuard>
    pub fn try_register_for_tenant(&self, tenant: TenantId, seq_no: u64) -> Result<SnapshotGuard>
    fn insert_meta_locked( &self, active: &mut BTreeMap<u64, Vec<SnapshotMeta>>, kind: RegistrationKind, tenant: Option<TenantId>, seq_no: u64, at_nanos: u64, ) -> (RegistrationId, Arc<AtomicBool>)
    fn register_guard_unbounded( &self, tenant: Option<TenantId>, seq_no: u64, at_nanos: u64, ) -> SnapshotGuard
    pub fn try_register_for_tenant_at( &self, tenant: Option<TenantId>, seq_no: u64, at_nanos: u64, ) -> Result<SnapshotGuard>
    pub fn register(&self, seq_no: u64) -> SnapshotGuard
    pub fn register_for_tenant(&self, tenant: TenantId, seq_no: u64) -> SnapshotGuard
    pub fn register_for_tenant_at( &self, tenant: TenantId, seq_no: u64, at_nanos: u64, ) -> SnapshotGuard
    pub fn register_at(&self, seq_no: u64, at_nanos: u64) -> SnapshotGuard
    pub fn min_active_seqno(&self) -> u64
    pub fn min_read_snapshot(&self) -> Option<u64>
    pub fn min_for_compaction(&self, current_seq: u64) -> u64
    pub fn pin_current(&self, visible: &AtomicU64) -> SnapshotGuard
    pub fn try_pin_current( &self, tenant: Option<TenantId>, visible: &AtomicU64, ) -> Result<SnapshotGuard>
    pub fn gc_horizon(&self, visible: &AtomicU64) -> u64
    pub fn revoke_covering( &self, tenant: TenantId, range: std::ops::Range<u64>, gated_seq: u64, ) -> usize
    pub fn revoke_covering_report( &self, tenant: TenantId, range: std::ops::Range<u64>, gated_seq: u64, ) -> RevokeReport
    pub fn blockers_up_to(&self, up_to: u64, limit: usize) -> Vec<Blocker>
    pub fn pin(&self, seq_no: u64)
    pub fn pin_for_tenant(&self, tenant: TenantId, seq_no: u64)
    pub fn pin_for_tenant_at(&self, tenant: TenantId, seq_no: u64, at_nanos: u64)
    pub fn pin_at(&self, seq_no: u64, at_nanos: u64)
    pub fn unpin(&self, seq_no: u64)
    pub fn longest_active_pin_at(&self, now_nanos: u64) -> Option<(u64, Duration)>
    pub fn longest_active_pin(&self) -> Option<(u64, Duration)>
    pub fn reap_expired_now(&self) -> Vec<Reaped>
    pub fn reap_expired(&self, policy: ReapPolicy, now_nanos: u64) -> Vec<Reaped>
    pub fn reap_expired_pins_at(&self, max_pin_duration: Duration, now_nanos: u64) -> Vec<u64>
    pub fn reap_expired_pins(&self, max_pin_duration: Duration) -> Vec<u64>
}
```

### L833 · impl · `Inner`
```rust
impl Inner {
    pub(crate) fn release_by_id(&self, seq_no: u64, id: RegistrationId)
    fn update_min(&self, active: &BTreeMap<u64, Vec<SnapshotMeta>>)
}
```

### L864 · struct · `SnapshotGuard` · pub
```rust
pub struct SnapshotGuard {
    registry: Arc<Inner>,
    id: RegistrationId,
    seq_no: u64,
    tenant: Option<TenantId>,
    revoked: Arc<AtomicBool>,
}
```

### L872 · impl · `SnapshotGuard`
```rust
impl SnapshotGuard {
    pub fn seq_no(&self) -> u64
    pub fn commit_seq(&self) -> contextra_types::CommitSeq
    pub fn tenant(&self) -> Option<TenantId>
    pub fn is_revoked(&self) -> bool
    pub fn check_valid(&self) -> Result<()>
}
```

### L908 · impl · `Drop for SnapshotGuard`
```rust
impl Drop for SnapshotGuard {
    fn drop(&mut self)
}
```

### L1868 · struct · `SplitClock` · privat
```rust
struct SplitClock {
    unix: AtomicU64,
    mono: AtomicU64,
}
```

### L1873 · impl · `Clock for SplitClock`
```rust
impl Clock for SplitClock {
    fn now_unix_nanos(&self) -> u64
    fn monotonic_nanos(&self) -> u64
}
```


## `crates/contextra-store/src/util.rs`

### L24 · struct · `StoreDirLock` · pub(crate)
```rust
pub(crate) struct StoreDirLock {
    _locks: Option<(contextra_sys::DirLock, contextra_sys::DirLock)>,
}
```

### L29 · impl · `StoreDirLock`
```rust
impl StoreDirLock {
    pub(crate) fn try_acquire(dir: &Path, durability_mode: DurabilityMode) -> Result<Option<Self>>
}
```

- L71 · pub(crate) · `pub(crate) fn next_temp_file_counter() -> u64`
- L87 · pub(crate) · `pub(crate) fn slice_at<'a>( buf: &'a [u8], start: usize, end: usize, what: &str, ) -> Result<&'a [u8]>`
- L109 · pub(crate) · `pub(crate) fn array_at<const N: usize>(buf: &[u8], start: usize, what: &str) -> Result<[u8; N]>`
- L123 · pub(crate) · `pub(crate) fn le_u16_at(buf: &[u8], start: usize, what: &str) -> Result<u16>`
- L132 · pub(crate) · `pub(crate) fn le_u32_at(buf: &[u8], start: usize, what: &str) -> Result<u32>`
- L141 · pub(crate) · `pub(crate) fn le_u64_at(buf: &[u8], start: usize, what: &str) -> Result<u64>`
- L151 · pub(crate) · `pub(crate) fn usize_from_u64(v: u64, what: &str) -> Result<usize>`
- L163 · pub(crate) · `pub(crate) fn hash_index(h: u64, m: usize) -> usize`
- L184 · pub(crate) · `pub(crate) fn saturating_f64_to_u64(x: f64) -> u64`
- L192 · pub(crate) · `pub(crate) fn saturating_f64_to_usize(x: f64) -> usize`

## `crates/contextra-store/src/vis_table.rs`

- L16 · pub(crate) · `pub(crate) fn ret_to_wire(ret: Option<CommitSeq>) -> u64`
- L21 · pub(crate) · `pub(crate) fn ins_from_wire(raw: u64) -> CommitSeq`
- L26 · pub(crate) · `pub(crate) fn ret_from_wire(raw: u64) -> Option<CommitSeq>`
### L32 · struct · `DecodedVisCollection` · pub
```rust
pub struct DecodedVisCollection {
    pub tenant: TenantId,
    pub col: CatalogColId,
    pub gen: GenerationId,
    pub entries: Vec<(ChunkSlot, CommitSeq, Option<CommitSeq>)>,
}
```

- L40 · pub · `pub fn encode_vis_table_snapshot(collections: &[FrozenCollectionView]) -> Result<Vec<u8>>`
- L62 · pub · `pub fn decode_vis_table_snapshot(data: &[u8]) -> Result<Vec<DecodedVisCollection>>`

## `crates/contextra-store/src/wal/fault.rs`

### L20 · enum · `TxMatch` · pub
```rust
pub enum TxMatch {
    Any,
    Tx(u64),
    Nth(u32),
}
```

### L31 · enum · `Action` · pub
```rust
pub enum Action {
    Fail(ErrorKind),
    PartialWrite { bytes: usize },
    FailTruncate,
    Block(Latch),
}
```

### L44 · struct · `Latch` · pub
```rust
pub struct Latch(Arc<LatchState>);
```

### L47 · struct · `LatchState` · privat
```rust
struct LatchState {
    entered: Notify,
    release: Notify,
}
```

### L52 · impl · `Latch`
```rust
impl Latch {
    pub fn new() -> Self
    pub async fn entered(&self)
    pub fn release(&self)
    pub fn release_after(&self, delay: Duration)
    async fn block(&self)
}
```

### L84 · struct · `Rule` · privat
```rust
struct Rule {
    id: u64,
    tx: TxMatch,
    action: Action,
    seen: u32,
}
```

### L93 · struct · `SyncRule` · privat
```rust
struct SyncRule {
    id: u64,
    remaining: u32,
    errno: i32,
}
```

### L100 · struct · `State` · privat
```rust
struct State {
    next_id: AtomicU64,
    rules: Mutex<Vec<Rule>>,
    sync: Mutex<Vec<SyncRule>>,
    torn: Mutex<Vec<(u64, usize)>>,
    sync_block: Mutex<Option<(u64, Latch)>>,
    drop_after_sync_id: Mutex<Option<u64>>,
}
```

### L113 · struct · `WalFaults` · pub
```rust
pub struct WalFaults(Arc<State>);
```

### L118 · struct · `FaultGuard` · pub
```rust
pub struct FaultGuard {
    state: Arc<State>,
    id: u64,
    latch: Option<Latch>,
}
```

### L124 · impl · `Drop for FaultGuard`
```rust
impl Drop for FaultGuard {
    fn drop(&mut self)
}
```

### L143 · impl · `WalFaults`
```rust
impl WalFaults {
    fn next_id(&self) -> u64
    pub fn arm(&self, tx: TxMatch, action: Action) -> FaultGuard
    pub fn fail_next_syncs(&self, n: u32, errno: i32) -> FaultGuard
    pub(crate) async fn on_append( &self, tx_ids: impl Iterator<Item = u64> + Clone, ) -> Option<ErrorKind>
    pub fn block_next_sync(&self, latch: Latch) -> FaultGuard
    pub(crate) async fn on_append_sync(&self)
    pub(crate) fn take_torn_write(&self) -> Option<usize>
    pub fn drop_flusher_after_next_sync(&self) -> FaultGuard
    pub(crate) fn take_drop_after_sync(&self) -> bool
    pub(crate) fn take_sync_failure(&self) -> Option<i32>
}
```


## `crates/contextra-store/src/wal/mfw5.rs`

### L41 · enum · `WalTailPolicy` · pub
```rust
pub enum WalTailPolicy {
    #[default]
    Quarantine,
    Fail,
}
```

### L51 · struct · `WalTailLossReport` · pub
```rust
pub struct WalTailLossReport {
    pub segment: u32,
    pub offset: u64,
    pub bytes: usize,
    pub quarantine_path: PathBuf,
}
```

### L64 · struct · `OpenReport` · pub
```rust
pub struct OpenReport {
    pub wal_tail_loss: Option<WalTailLossReport>,
    pub wal_torn_tail_total: u64,
    pub recovered_with_loss: bool,
    pub frames_replayed: u64,
    pub visible_seq: CommitSeq,
    pub segments_loaded: u64,
    pub orphan_derived_deleted: u64,
    pub stale_wal_deleted: u64,
    pub quarantine_files: u64,
}
```

### L87 · impl · `Default for OpenReport`
```rust
impl Default for OpenReport {
    fn default() -> Self
}
```

### L105 · struct · `WalCheckpoint` · pub
```rust
pub struct WalCheckpoint {
    pub min_replay_seg_id: u32,
    pub min_replay_offset: u64,
    pub anchor_tag: [u8; 16],
    pub retired_hwm_seq: CommitSeq,
}
```

### L118 · struct · `Mfw5Header` · pub
```rust
pub struct Mfw5Header {
    pub version: u8,
    pub flags: u8,
    pub first_seq: CommitSeq,
    pub seg_id: u32,
}
```

### L125 · impl · `Mfw5Header`
```rust
impl Mfw5Header {
    pub const fn is_encrypted(self) -> bool
    pub fn encode(self) -> [u8; MFW5_HEADER_LEN]
    pub fn decode(bytes: &[u8]) -> Result<Self>
}
```

- L208 · privat · `fn header_crc(buf: &[u8; MFW5_HEADER_LEN]) -> u32`
- L216 · pub · `pub fn encode_batch_payload(batch: &DurableBatch) -> Result<Vec<u8>>`
- L325 · pub · `pub fn decode_batch_payload(data: &[u8], frame_offset: u64) -> Result<DurableBatch>`
- L457 · pub · `pub fn build_frame_aad(seg_id: u32, frame_offset: u64, prev_tag: &[u8; 16]) -> [u8; 28]`
- L466 · pub · `pub fn build_frame_nonce(boot_random: &[u8; 8], frame_counter: u32) -> [u8; 12]`
- L476 · pub · `pub fn encode_frame( batch: &DurableBatch, seg_id: u32, frame_offset: u64, prev_tag: &[u8; 16], boot_random: &[u8; 8], frame_counter: u32, key_manager: Option<&KeyManager>, ) -> Result<(Vec<u8>, [u8; 16])>`
### L520 · struct · `Mfw5ReplayReport` · pub
```rust
pub struct Mfw5ReplayReport {
    pub frames_replayed: u64,
    pub last_seq: Option<CommitSeq>,
    pub valid_end_offset: u64,
    pub last_tag: [u8; 16],
    pub wal_torn_tail_total: u64,
    pub wal_tail_loss: Option<WalTailLossReport>,
    pub recovered_with_loss: bool,
}
```

### L531 · enum · `FrameCheck` · privat
```rust
enum FrameCheck {
    CleanEof,
    Torn,
    AmbiguousOrCorrupt {
        frame_len: usize,
        reason: String,
    },
    Valid {
        batch: DurableBatch,
        frame_len: usize,
        tag: [u8; 16],
    },
}
```

- L545 · privat · `fn inspect_frame_slice( buf: &[u8], header: Mfw5Header, frame_offset: u64, prev_tag: &[u8; 16], key_manager: Option<&KeyManager>, ) -> FrameCheck`
- L664 · pub · `pub fn fuzz_inspect_frame_slice( buf: &[u8], header: Mfw5Header, frame_offset: u64, prev_tag: &[u8; 16], key_manager: Option<&KeyManager>, )`
- L674 · privat · `fn vfs_read_chunk_at( file: &dyn contextra_ports::VfsFile, offset: u64, buf: &mut [u8], ) -> Result<usize>`
- L683 · privat · `fn remaining_stream_is_all_zeros( file: &dyn contextra_ports::VfsFile, read_pos: &mut u64, read_chunk: &mut [u8], eof_reached: &mut bool, ) -> Result<bool>`
- L710 · pub(crate) · `pub(crate) fn is_unwritten_segment(io: &crate::io_seam::StoreIo, path: &Path) -> Result<bool>`
- L716 · privat · `fn tail_is_all_zeros( io: &crate::io_seam::StoreIo, path: &Path, start: u64, end: u64, ) -> Result<bool>`
- L734 · privat · `fn vfs_read_exact_at( file: &dyn contextra_ports::VfsFile, offset: u64, mut buf: &mut [u8], ) -> Result<()>`
- L760 · privat · `fn has_subsequent_valid_frame( file: &dyn contextra_ports::VfsFile, start_offset: u64, file_len: u64, header: Mfw5Header, ) -> Result<bool>`
### L846 · struct · `Mfw5SegmentReader` · pub
```rust
pub struct Mfw5SegmentReader {
    vfs: Arc<dyn contextra_ports::Vfs>,
    file: Box<dyn contextra_ports::VfsFile>,
    file_len: u64,
    quarantine_dir: PathBuf,
    key_manager: Option<Arc<KeyManager>>,
    tail_policy: WalTailPolicy,
    durability_mode: DurabilityMode,
    min_expected_seq: CommitSeq,
    header: Mfw5Header,
    report: Mfw5ReplayReport,
    buf: Vec<u8>,
    read_chunk: Vec<u8>,
    offset: u64,
    read_pos: u64,
    eof_reached: bool,
    expected_seq: Option<CommitSeq>,
    finished: bool,
}
```

### L866 · impl · `Mfw5SegmentReader`
```rust
impl Mfw5SegmentReader {
    pub fn open( io: &crate::io_seam::StoreIo, seg_path: &Path, quarantine_dir: &Path, key_manager: Option<&Arc<KeyManager>>, tail_policy: WalTailPolicy, durability_mode: DurabilityMode, min_expected_seq: CommitSeq, initial_prev_tag: [u8; 16], ) -> Result<Self>
    pub fn next_batch(&mut self) -> Result<Option<DurableBatch>>
    pub fn finish(self) -> (Mfw5Header, Mfw5ReplayReport)
}
```

- L1168 · pub · `pub fn replay_segment_streaming<F>( io: &crate::io_seam::StoreIo, seg_path: &Path, quarantine_dir: &Path, key_manager: Option<&Arc<KeyManager>>, tail_policy: WalTailPolicy, durability_mode: DurabilityMode, min_expected_seq: CommitSeq, initial_prev_tag: [u8; 16], mut on_batch: F, ) -> Result<(Mfw5Header, Mfw5ReplayReport)> where F: FnMut(DurableBatch) -> Result<()>,`
- L1199 · pub · `pub fn list_mfw5_segments(io: &crate::io_seam::StoreIo, dir: &Path) -> Result<Vec<(u32, PathBuf)>>`
- L1224 · pub(crate) · `pub(crate) fn read_segment_header(io: &crate::io_seam::StoreIo, path: &Path) -> Result<Vec<u8>>`
- L1235 · privat · `fn frames_end_offset( io: &crate::io_seam::StoreIo, path: &Path, overhead: u64, frames: u64, ) -> Result<(u64, u64)>`
- L1263 · pub · `pub fn scan_segment_readonly<F>( io: &crate::io_seam::StoreIo, seg_path: &Path, key_manager: Option<&Arc<KeyManager>>, initial_prev_tag: [u8; 16], mut on_batch: F, ) -> Result<[u8; 16]> where F: FnMut(&DurableBatch) -> Result<bool>,`
- L1374 · privat · `fn write_bytes_u32(out: &mut Vec<u8>, bytes: &[u8]) -> Result<()>`
### L1382 · struct · `PayloadCursor` · privat
```rust
struct PayloadCursor<'a> {
    rest: &'a [u8],
    frame_offset: u64,
}
```

### L1387 · impl · `<'a> PayloadCursor<'a>`
```rust
impl<'a> PayloadCursor<'a> {
    fn new(rest: &'a [u8], frame_offset: u64) -> Self
    fn is_eof(&self) -> bool
    fn read_exact(&mut self, n: usize) -> Result<&'a [u8]>
    fn read_array<const N: usize>(&mut self) -> Result<[u8; N]>
    fn read_u8(&mut self) -> Result<u8>
    fn read_u16_le(&mut self) -> Result<u16>
    fn read_u32_le(&mut self) -> Result<u32>
    fn read_u64_le(&mut self) -> Result<u64>
    fn read_bytes_u32(&mut self) -> Result<&'a [u8]>
}
```

### L1445 · struct · `WalSegmentInspection` · pub
```rust
pub struct WalSegmentInspection {
    pub seg_id: u32,
    pub path: PathBuf,
    pub encrypted: bool,
    pub frames_ok: u64,
    pub tail_issue: bool,
    pub error: Option<String>,
}
```

- L1461 · pub · `pub fn inspect_wal_dir( io: &crate::io_seam::StoreIo, dir: &Path, key_manager: Option<&Arc<KeyManager>>, ) -> Result<Vec<WalSegmentInspection>>`
- L1546 · pub · `pub fn repair_wal_dir( io: &crate::io_seam::StoreIo, dir: &Path, quarantine_dir: &Path, key_manager: Option<&Arc<KeyManager>>, policy: WalTailPolicy, ) -> Result<Vec<Mfw5ReplayReport>>`

