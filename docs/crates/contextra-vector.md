# Crate `contextra-vector`

- Ring: Ring 0 · Reife: beta · Pfad: `crates/contextra-vector`
- Items: 459 (struct 61, enum 12, union 0, trait 1, type 11, impl 78, fn 296)

## `crates/contextra-vector/src/acorn/gamma_augmentation.rs`

- L29 · pub · `pub fn compute_gamma_edge_budget(base_degree: usize, predicate_selectivity: f32) -> usize`

## `crates/contextra-vector/src/acorn/mod.rs`

### L16 · trait · `FilteredIndex`
```rust
pub trait FilteredIndex {
    type Predicate: ?Sized;
    fn search_knn_acorn( &self, query: &[f32], k: usize, predicate: &Self::Predicate, gamma: u32, ) -> Result<Vec<(ChunkSlot, f32)>, AcornError>;
}
```

### L30 · enum · `AcornError` · pub
```rust
pub enum AcornError {
    DimensionMismatch {
        expected: usize,
        got: usize,
    },
    InvalidK {
        k: usize,
    },
    InvalidGamma(u32),
    Internal(String),
}
```

### L52 · impl · `std::fmt::Display for AcornError`
```rust
impl std::fmt::Display for AcornError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L71 · impl · `std::error::Error for AcornError`
```rust
impl std::error::Error for AcornError {
}
```


## `crates/contextra-vector/src/acorn/naive_reference.rs`

### L21 · struct · `NaiveReferenceIndex` · pub
```rust
pub struct NaiveReferenceIndex {
    vectors: Vec<(ChunkSlot, Vec<f32>)>,
    metric: DistanceMetric,
}
```

### L26 · impl · `NaiveReferenceIndex`
```rust
impl NaiveReferenceIndex {
    pub fn new(metric: DistanceMetric) -> Self
    pub fn from_vectors(vectors: Vec<(ChunkSlot, Vec<f32>)>) -> Self
    pub fn insert(&mut self, id: ChunkSlot, vector: Vec<f32>)
}
```

### L49 · impl · `FilteredIndex for NaiveReferenceIndex`
```rust
impl FilteredIndex for NaiveReferenceIndex {
    type Predicate = dyn Fn(ChunkSlot) -> bool;
    fn search_knn_acorn( &self, query: &[f32], k: usize, predicate: &Self::Predicate, _gamma: u32, ) -> Result<Vec<(ChunkSlot, f32)>, AcornError>
}
```


## `crates/contextra-vector/src/casting.rs`

- L10 · pub(crate) · `pub(crate) fn to_u32(val: usize) -> Result<u32>`
- L17 · pub(crate) · `pub(crate) fn u64_to_usize(val: u64) -> Result<usize>`
- L31 · pub(crate) · `pub(crate) fn to_u8(val: usize) -> Result<u8>`
- L38 · pub(crate) · `pub(crate) fn to_u64(val: usize) -> u64`
- L44 · pub(crate) · `pub(crate) fn f32_to_usize(val: f32) -> Result<usize>`
- L61 · pub(crate) · `pub(crate) fn f64_to_usize(val: f64) -> Result<usize>`

## `crates/contextra-vector/src/distance.rs`

### L13 · struct · `CosineSimilarityPartsU8` · pub
```rust
pub struct CosineSimilarityPartsU8 {
    pub dot: u32,
    pub norm_a_sq: u32,
    pub norm_b_sq: u32,
}
```

- L31 · pub · `pub fn validate_vector(vec: &[f32]) -> Result<()>`
- L44 · pub(crate) · `pub(crate) fn kernel_metric(metric: DistanceMetric) -> Result<KernelMetric>`
- L56 · privat · `fn map_simd_err(err: contextra_simd::SimdError) -> VectorError`
- L63 · pub · `pub fn compute_distance(a: &[f32], b: &[f32], metric: DistanceMetric) -> Result<f32>`
- L72 · pub · `pub fn compute_distance_trusted(a: &[f32], b: &[f32], metric: DistanceMetric) -> Result<f32>`
- L79 · pub · `pub fn compute_distance_f32_bytes_trusted( a: &[f32], b_bytes: &[u8], metric: DistanceMetric, ) -> Result<f32>`
- L89 · pub · `pub fn cosine_distance(a: &[f32], b: &[f32]) -> Result<f32>`
- L94 · pub · `pub fn dot_product_distance(a: &[f32], b: &[f32]) -> Result<f32>`
- L99 · pub · `pub fn euclidean_distance(a: &[f32], b: &[f32]) -> Result<f32>`
- L105 · pub · `pub fn try_euclidean_distance_sq_u8(a: &[u8], b: &[u8]) -> Result<u32>`
- L111 · pub · `pub fn try_dot_product_u8(a: &[u8], b: &[u8]) -> Result<u32>`
- L117 · pub · `pub fn try_cosine_similarity_parts_u8(a: &[u8], b: &[u8]) -> Result<CosineSimilarityPartsU8>`
- L130 · pub · `pub fn euclidean_distance_sq_f32_u8(a: &[f32], b: &[u8], alphas: &[f32], mins: &[f32]) -> f32`

## `crates/contextra-vector/src/error.rs`

### L12 · enum · `FormatError` · pub
```rust
pub enum FormatError {
    #[error("unsupported format version")]
    UnsupportedVersion,
    #[error("unsupported required flags")]
    UnsupportedFlags,
    #[error("doc id width mismatch")]
    DocIdWidth,
    #[error("bad magic")]
    BadMagic,
    #[error("header size does not match format version")]
    HeaderSize,
    #[error("section offsets out of order")]
    OffsetOrder,
    #[error("section exceeds file bounds")]
    SectionBounds,
}
```

### L34 · enum · `CorruptKind` · pub
```rust
pub enum CorruptKind {
    #[error("truncated")]
    Truncated,
    #[error("checksum mismatch")]
    Checksum,
    #[error("offset or length out of bounds")]
    OutOfBounds,
    #[error("bad neighbor")]
    BadNeighbor,
}
```

### L47 · enum · `Section` · pub
```rust
pub enum Section {
    #[error("header")]
    Header,
    #[error("nodes")]
    Nodes,
    #[error("vectors")]
    Vectors,
    #[error("connections")]
    Connections,
    #[error("calibration")]
    Calibration,
    #[error("trailer")]
    Trailer,
}
```

### L65 · enum · `VectorError` · pub
```rust
pub enum VectorError {
    #[error("format: {0}")]
    Format(FormatError),
    #[error("corrupt: {section} @{offset}: {kind}")]
    Corrupt {
        section: Section,
        offset: u64,
        kind: CorruptKind,
    },
    #[error("durability poisoned")]
    DurabilityPoisoned,
    #[error("index needs repair")]
    Poisoned,
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("index error: {0}")]
    Index(String),
    #[error("dimension mismatch: expected {expected}, got {actual}")]
    DimensionMismatch {
        expected: usize,
        actual: usize,
    },
    #[error("HNSW connectivity degraded: deleted ratio {deleted_ratio:.4}")]
    ConnectivityDegraded {
        deleted_ratio: f64,
    },
    #[error("graph repair failed: {0}")]
    GraphRepairFailed(String),
    #[error("node not found for doc {0:?}")]
    NodeNotFound(ChunkSlot),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("concurrency error: {0}")]
    Concurrency(String),
    #[error("io error: {0}")]
    Io(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("limit exceeded: {0}")]
    Limit(String),
    #[error("unsupported capability: {0}")]
    Unsupported(String),
    #[error("directory sync unavailable: {0}")]
    DirSyncUnavailable(String),
    #[error("cancelled")]
    Cancelled,
}
```

### L152 · type · `Result` · pub
```rust
pub type Result<T> = std::result::Result<T, VectorError>;
```

### L154 · impl · `VectorError`
```rust
impl VectorError {
    pub fn is_recoverable_by_rebuild(&self) -> bool
}
```

### L170 · impl · `From<std::io::Error> for VectorError`
```rust
impl From<std::io::Error> for VectorError {
    fn from(err: std::io::Error) -> Self
}
```

### L176 · impl · `From<contextra_sys::durable::DurableError> for VectorError`
```rust
impl From<contextra_sys::durable::DurableError> for VectorError {
    fn from(e: contextra_sys::durable::DurableError) -> Self
}
```


## `crates/contextra-vector/src/fixed_hasher.rs`

- L14 · pub(crate) · `pub(crate) fn fixed_hasher() -> RandomState`
### L19 · type · `FixedHashSet` · pub
```rust
pub type FixedHashSet<T> = AHashSet<T, RandomState>;
```

- L22 · pub(crate) · `pub(crate) fn new_fixed_hashset<T>(capacity: usize) -> FixedHashSet<T>`

## `crates/contextra-vector/src/flat.rs`

### L37 · struct · `Sq8Params` · privat
```rust
struct Sq8Params {
    lo: f32,
    step: f32,
    csum: f32,
    norm_sq: f32,
}
```

- L47 · privat · `fn quantize_into(vector: &[f32], out: &mut [u8]) -> Sq8Params`
### L89 · struct · `Query` · privat
```rust
struct Query {
    code: Vec<u8>,
    params: Sq8Params,
    n: f32,
    norm_sq: f32,
}
```

### L98 · impl · `Query`
```rust
impl Query {
    fn prepare(&mut self, query: &[f32])
}
```

- L115 · privat · `fn sq8_distance(metric: DistanceMetric, q: &Query, code: &[u8], x: Sq8Params) -> Result<f32>`
### L142 · struct · `FlatScratch` · pub
```rust
pub struct FlatScratch {
    query: Query,
    heap: BinaryHeap<HeapCandidate>,
}
```

### L149 · struct · `Page` · privat
```rust
struct Page {
    codes: Vec<u8>,
    params: Vec<Sq8Params>,
    raw: Vec<f32>,
    present: u128,
}
```

### L157 · impl · `Page`
```rust
impl Page {
    fn new(dimension: usize) -> Self
    fn has(&self, off: usize) -> bool
}
```

### L173 · impl · `Drop for Page`
```rust
impl Drop for Page {
    fn drop(&mut self)
}
```

- L190 · privat · `fn locate(slot: u32) -> Option<(usize, usize)>`
- L199 · privat · `fn span(off: usize, dimension: usize) -> Option<std::ops::Range<usize>>`
### L206 · struct · `HeapCandidate` · privat
```rust
struct HeapCandidate {
    distance: f32,
    slot: u32,
}
```

### L211 · impl · `PartialEq for HeapCandidate`
```rust
impl PartialEq for HeapCandidate {
    fn eq(&self, other: &Self) -> bool
}
```

### L217 · impl · `Eq for HeapCandidate`
```rust
impl Eq for HeapCandidate {
}
```

### L219 · impl · `PartialOrd for HeapCandidate`
```rust
impl PartialOrd for HeapCandidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering>
}
```

### L225 · impl · `Ord for HeapCandidate`
```rust
impl Ord for HeapCandidate {
    fn cmp(&self, other: &Self) -> Ordering
}
```

### L238 · struct · `FlatIndex` · pub
```rust
pub struct FlatIndex {
    dimension: usize,
    metric: DistanceMetric,
    pages: Vec<Option<Arc<Page>>>,
    len: usize,
    next_slot: u32,
}
```

### L247 · impl · `FlatIndex`
```rust
impl FlatIndex {
    pub fn new(dimension: usize, metric: DistanceMetric) -> Result<Self>
    pub fn insert(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<()>
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn next_slot(&self) -> u32
    pub fn dimension(&self) -> usize
    pub fn metric(&self) -> DistanceMetric
    fn page_of(&self, slot: u32) -> Option<(&Page, usize)>
    pub fn get_raw_vector(&self, slot: ChunkSlot) -> Option<&[f32]>
    pub fn slots_from(&self, start: u32) -> impl Iterator<Item = u32> + '_
    pub fn search( &self, query: &[f32], k: usize, allowed: &RoaringBitmap, ) -> Result<Vec<(ChunkSlot, f32)>>
    pub(crate) fn check_dimension(&self, query: &[f32]) -> Result<()>
    pub fn search_into( &self, query: &[f32], k: usize, allowed: &RoaringBitmap, scratch: &mut FlatScratch, out: &mut Vec<(ChunkSlot, f32)>, ) -> Result<()>
    pub(crate) fn search_range_into( &self, query: &[f32], k: usize, allowed: &RoaringBitmap, min_slot: u32, scratch: &mut FlatScratch, out: &mut Vec<(ChunkSlot, f32)>, ) -> Result<()>
}
```


## `crates/contextra-vector/src/hnsw/acorn_filtered.rs`

### L21 · struct · `EpochVisitedSet` · pub(crate)
```rust
pub(crate) struct EpochVisitedSet {
    epochs: Vec<u32>,
    current_epoch: u32,
}
```

### L26 · impl · `EpochVisitedSet`
```rust
impl EpochVisitedSet {
    fn reset(&mut self, node_cap: usize)
    fn contains(&self, idx: usize) -> bool
    fn insert(&mut self, idx: usize) -> bool
}
```

### L64 · struct · `HnswScratch` · pub(crate)
```rust
pub(crate) struct HnswScratch {
    visited: EpochVisitedSet,
    candidates: BinaryHeap<Reverse<Candidate>>,
    results: BinaryHeap<Hit>,
    expansion: Vec<(usize, ChunkSlot)>,
    ep_buf: Vec<usize>,
    neighbors: Vec<u32>,
    hop2_neighbors: Vec<u32>,
    query_sq8: Vec<u8>,
}
```

### L77 · struct · `Hit` · privat
```rust
struct Hit {
    index: usize,
    slot: ChunkSlot,
    distance: f32,
}
```

### L83 · impl · `Eq for Hit`
```rust
impl Eq for Hit {
}
```

### L85 · impl · `PartialOrd for Hit`
```rust
impl PartialOrd for Hit {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering>
}
```

### L91 · impl · `Ord for Hit`
```rust
impl Ord for Hit {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering
}
```

### L99 · impl · `HnswIndexCore`
```rust
impl HnswIndexCore {
    fn admit( &self, idx: usize, ctx: &SearchContext<'_>, deleted: &roaring::RoaringTreemap, predicate: &dyn Fn(ChunkSlot) -> bool, ) -> Result<Option<ChunkSlot>>
    fn greedy_descent_layer( &self, ctx: &SearchContext<'_>, deleted: &roaring::RoaringTreemap, query: &[f32], use_sq8: bool, layer: usize, scratch: &mut HnswScratch, ) -> Result<()>
}
```

### L123 · impl · `HnswIndexCore`
```rust
impl HnswIndexCore {
    fn greedy_descent_layer( &self, ctx: &SearchContext<'_>, deleted: &roaring::RoaringTreemap, query: &[f32], use_sq8: bool, layer: usize, scratch: &mut HnswScratch, ) -> Result<()>
}
```

### L190 · impl · `HnswIndex`
```rust
impl HnswIndex {
    pub(crate) fn search_acorn( &self, query: &[f32], k: usize, ef: usize, predicate: &dyn Fn(ChunkSlot) -> bool, ) -> Result<Vec<(ChunkSlot, f32)>>
    pub(crate) fn search_acorn_into( &self, query: &[f32], k: usize, ef: usize, predicate: &dyn Fn(ChunkSlot) -> bool, scratch: &mut HnswScratch, out: &mut Vec<(ChunkSlot, f32)>, ) -> Result<()>
}
```

### L368 · impl · `FilteredIndex for HnswIndex`
```rust
impl FilteredIndex for HnswIndex {
    type Predicate = dyn Fn(ChunkSlot) -> bool;
    fn search_knn_acorn( &self, query: &[f32], k: usize, predicate: &Self::Predicate, gamma: u32, ) -> std::result::Result<Vec<(ChunkSlot, f32)>, AcornError>
}
```


## `crates/contextra-vector/src/hnsw/adaptive_ef.rs`

### L12 · struct · `AdaptiveEfPolicy` · pub
```rust
pub struct AdaptiveEfPolicy {
    pub min_ef: usize,
    pub max_ef: usize,
    pub growth_factor: f32,
    pub convergence_window: usize,
    pub stability_threshold: f32,
}
```

### L25 · impl · `AdaptiveEfPolicy`
```rust
impl AdaptiveEfPolicy {
    pub(crate) fn validate(&self) -> Result<()>
}
```

### L58 · impl · `Default for AdaptiveEfPolicy`
```rust
impl Default for AdaptiveEfPolicy {
    fn default() -> Self
}
```

### L72 · struct · `AdaptiveEfStats` · pub
```rust
pub struct AdaptiveEfStats {
    pub final_ef: usize,
    pub rounds: usize,
    pub converged: bool,
}
```

### L83 · struct · `AdaptiveEfStateMachine` · pub
```rust
pub struct AdaptiveEfStateMachine {
    policy: AdaptiveEfPolicy,
    k: usize,
    current_ef: usize,
    previous_top_k: Vec<ChunkSlot>,
    stable_rounds: usize,
    round_count: usize,
    is_terminated: bool,
    converged: bool,
}
```

### L94 · impl · `AdaptiveEfStateMachine`
```rust
impl AdaptiveEfStateMachine {
    pub(crate) fn new(policy: AdaptiveEfPolicy, k: usize) -> Self
    pub(crate) fn current_ef(&self) -> usize
    pub(crate) fn stats(&self) -> AdaptiveEfStats
    pub(crate) fn step(&mut self, current_top_k: &[ChunkSlot]) -> bool
}
```


## `crates/contextra-vector/src/hnsw/arena.rs`

### L18 · type · `BacklinkKey` · pub
```rust
pub type BacklinkKey = (usize, usize);
```

### L22 · struct · `BacklinkTable` · pub
```rust
pub struct BacklinkTable {
    pub map: BTreeMap<BacklinkKey, Vec<u32>>,
}
```

### L26 · impl · `BacklinkTable`
```rust
impl BacklinkTable {
    pub(crate) fn new() -> Self
    pub(crate) fn get(&self, neighbor_ram_idx: usize, layer: usize) -> Option<&Vec<u32>>
    pub(crate) fn insert(&mut self, neighbor_ram_idx: usize, layer: usize, connections: Vec<u32>)
}
```

### L50 · struct · `HnswArena` · pub
```rust
pub struct HnswArena {
    pub arena: RwLock<Vec<u32>>,
    pub offsets: RwLock<Vec<usize>>,
    pub capacities: RwLock<Vec<usize>>,
    pub count_offsets: RwLock<Vec<usize>>,
    pub counts: RwLock<Vec<u8>>,
}
```

### L58 · impl · `Default for HnswArena`
```rust
impl Default for HnswArena {
    fn default() -> Self
}
```

### L64 · impl · `HnswArena`
```rust
impl HnswArena {
    pub(crate) fn new() -> Self
    pub(crate) fn layer_offset(node_offset: usize, layer: usize, m: usize) -> usize
    pub(crate) fn align_capacity(raw_capacity: usize) -> usize
    pub(crate) fn allocate_node( &self, max_layer: usize, m: usize, final_connections: &[Vec<u32>], ) -> Result<usize>
    pub(crate) fn next_slot_is(&self, ram_idx: usize) -> bool
    pub(crate) fn get_ram_node_connections( &self, ram_idx: usize, layer: usize, m: usize, ) -> Vec<u32>
    pub(crate) fn read_ram_node_connections_into( &self, ram_idx: usize, layer: usize, m: usize, out: &mut Vec<u32>, )
    pub(crate) fn update_backlink( &self, ram_idx: usize, layer: usize, m: usize, updated_connections: &[u32], ) -> Result<()>
}
```


## `crates/contextra-vector/src/hnsw/batch.rs`

### L9 · struct · `PreparedInsert` · pub
```rust
pub struct PreparedInsert {
    pub doc_id: ChunkSlot,
    pub vector_data: VectorData,
    pub new_layer: usize,
    pub new_idx: usize,
    pub final_connections: Vec<Vec<u32>>,
    pub neighbor_backlinks: Vec<NeighborBacklink>,
    pub should_update_entry_point: bool,
    pub should_update_ram_entry_point: bool,
}
```

### L22 · struct · `NeighborBacklink` · pub
```rust
pub struct NeighborBacklink {
    pub neighbor_ram_idx: usize,
    pub layer: usize,
    pub updated_connections: Vec<u32>,
}
```

### L30 · struct · `BatchContext` · pub
```rust
pub struct BatchContext {
    pub running_max_layer: usize,
    pub has_entry_point: bool,
    pub has_ram_entry_point: bool,
    pub backlink_map: BacklinkTable,
}
```

### L37 · impl · `BatchContext`
```rust
impl BatchContext {
    pub fn new(core: &HnswIndexCore) -> Self
}
```

- L49 · pub(super) · `pub(super) fn get_neighbor_conns_in_batch( core: &HnswIndexCore, neighbor_idx: usize, layer: usize, base_batch_idx: usize, mmap_node_count: usize, prior_prepared: &[PreparedInsert], batch_ctx: &BatchContext, ) -> Vec<u32>`
### L81 · struct · `SearchContext` · pub(super)
```rust
pub(super) struct SearchContext<'a> {
    pub(super) nodes: &'a [HnswNode],
    pub(super) mmap: Option<&'a crate::persistence::MmapIndex>,
    pub(super) mmap_node_count: usize,
    pub(super) prior_prepared: &'a [PreparedInsert],
    pub(super) backlink_map: Option<&'a BacklinkTable>,
    pub(super) quantizer: Option<Cow<'a, crate::quantize::ScalarQuantizer>>,
    pub(super) arena: &'a HnswArena,
}
```


## `crates/contextra-vector/src/hnsw/clock.rs`

### L10 · struct · `MonotonicCounterClock` · pub
```rust
pub struct MonotonicCounterClock {
    nanos: AtomicU64,
}
```

### L14 · impl · `MonotonicCounterClock`
```rust
impl MonotonicCounterClock {
    pub(crate) fn new(initial_nanos: u64) -> Self
}
```

### L29 · impl · `Default for MonotonicCounterClock`
```rust
impl Default for MonotonicCounterClock {
    fn default() -> Self
}
```

### L35 · impl · `Clock for MonotonicCounterClock`
```rust
impl Clock for MonotonicCounterClock {
    fn now_unix_nanos(&self) -> u64
    fn monotonic_nanos(&self) -> u64
}
```


## `crates/contextra-vector/src/hnsw/config.rs`

### L8 · struct · `HnswConfig` · pub
```rust
pub struct HnswConfig {
    pub dimension: usize,
    pub max_elements: usize,
    pub m: usize,
    pub ef_construction: usize,
    pub ef_search: usize,
    pub distance_metric: DistanceMetric,
    pub rebuild_threshold: f64,
    pub backoff_base_delay: std::time::Duration,
    pub backoff_max_delay: std::time::Duration,
    pub backoff_alert_threshold: u32,
    pub quantize: bool,
    pub quantizer_recalibration_sample_size: usize,
    pub quantizer_drift_threshold: f32,
    pub block_cache_bytes: usize,
}
```

### L40 · impl · `Default for HnswConfig`
```rust
impl Default for HnswConfig {
    fn default() -> Self
}
```

- L62 · pub(super) · `pub(super) fn validate_vector(vec: &[f32]) -> Result<()>`
### L69 · impl · `HnswConfig`
```rust
impl HnswConfig {
    pub(crate) fn validate(&self) -> Result<()>
}
```


## `crates/contextra-vector/src/hnsw/core_insert.rs`

### L14 · impl · `HnswIndexCore`
```rust
impl HnswIndexCore {
    pub(super) fn resolve_connections<'a>( &self, idx: usize, layer: usize, ctx: &'a SearchContext, ) -> Result<Cow<'a, [u32]>>
    pub(super) fn resolve_connections_into( &self, idx: usize, layer: usize, ctx: &SearchContext<'_>, out: &mut Vec<u32>, ) -> Result<()>
    pub(crate) fn compute_insert(&self, id: ChunkSlot, vector: &[f32]) -> Result<PreparedInsert>
    pub(crate) fn compute_insert_with_context( &self, id: ChunkSlot, vector: &[f32], offset: usize, prior_prepared: &mut [PreparedInsert], batch_ctx: &mut BatchContext, ) -> Result<PreparedInsert>
    pub(crate) fn apply_insert(&self, prepared: PreparedInsert, tx_id: u64) -> Result<()>
    pub(super) fn do_insert(&self, id: ChunkSlot, vector: &[f32], tx_id: u64) -> Result<()>
}
```


## `crates/contextra-vector/src/hnsw/core_rebuild.rs`

### L43 · impl · `HnswIndexCore`
```rust
impl HnswIndexCore {
    pub(super) fn random_layer(&self) -> usize
    fn compute_distance_with_data( &self, query_exact: &[f32], query_quantized: Option<&[u8]>, data: &VectorData, quantizer_opt: Option<&crate::quantize::ScalarQuantizer>, ) -> Result<f32>
    fn compute_distance_with_mmap( &self, query_exact: &[f32], query_quantized: Option<&[u8]>, mmap: &crate::persistence::MmapIndex, record: &crate::persistence::NodeRecord, quantizer_opt: Option<&crate::quantize::ScalarQuantizer>, ) -> Result<f32>
    fn compute_symmetric_distance(&self, data_a: &VectorData, data_b: &VectorData) -> Result<f32>
    pub(super) fn resolve_dist( &self, idx: usize, query: &[f32], query_q: Option<&[u8]>, ctx: &SearchContext, ) -> Result<f32>
    pub(super) fn resolve_doc_id(&self, idx: usize, ctx: &SearchContext) -> Result<ChunkSlot>
    fn resolve_vector_data_with_batch( &self, idx: usize, ctx: &SearchContext, pending_idx: usize, pending_vector: &VectorData, prior_prepared: &[PreparedInsert], ) -> Result<VectorData>
    pub(super) fn compute_symmetric_distance_hybrid_with_batch( &self, idx_a: usize, idx_b: usize, ctx: &SearchContext, pending_idx: usize, pending_vector: &VectorData, prior_prepared: &[PreparedInsert], ) -> Result<f32>
    pub(super) fn select_neighbors_heuristic_with_batch( &self, ctx: &SearchContext, candidates: &[Candidate], m: usize, pending_idx: usize, pending_vector: &VectorData, prior_prepared: &[PreparedInsert], ) -> Result<Vec<u32>>
}
```


## `crates/contextra-vector/src/hnsw/core_search.rs`

### L21 · struct · `SearchQuery` · pub(super)
```rust
pub(super) struct SearchQuery<'a> {
    pub(super) f32: &'a [f32],
    pub(super) sq8: Option<&'a [u8]>,
}
```

### L27 · struct · `LayerSearchBatch` · pub(super)
```rust
pub(super) struct LayerSearchBatch<'a> {
    pub(super) prior_prepared: &'a [PreparedInsert],
    pub(super) backlink_map: Option<&'a BacklinkTable>,
}
```

### L32 · impl · `HnswIndexCore`
```rust
impl HnswIndexCore {
    pub(super) fn search_layer_with_context( &self, query: &[f32], query_quantized: Option<&[u8]>, entry_points: &[usize], ef: usize, layer: usize, batch: LayerSearchBatch<'_>, ) -> Result<Vec<Candidate>>
    pub(super) fn traverse( &self, ctx: &SearchContext<'_>, deleted: &RoaringTreemap, query: SearchQuery<'_>, entry_points: &[usize], ef: usize, layer: usize, ) -> Result<Vec<Candidate>>
}
```

### L374 · impl · `HnswIndex`
```rust
impl HnswIndex {
    fn ensure_valid_config(&self) -> Result<()>
    pub(crate) fn insert_sync(&self, id: ChunkSlot, embedding: &[f32]) -> Result<()>
    pub(crate) fn search_allowed_prefix_into( &self, req: &crate::index::SearchRequest<'_>, covered: u32, scratch: &mut super::HnswScratch, out: &mut Vec<(ChunkSlot, f32)>, ) -> Result<()>
}
```


## `crates/contextra-vector/src/hnsw/slot_table.rs`

### L20 · struct · `SlotTable` · pub
```rust
pub struct SlotTable {
    entries: Vec<Option<usize>>,
    len: usize,
}
```

- L25 · privat · `fn pos(slot: ChunkSlot) -> usize`
### L30 · impl · `SlotTable`
```rust
impl SlotTable {
    pub(crate) fn new() -> Self
    pub(crate) fn check_insertable(&self, slot: ChunkSlot) -> Result<()>
    pub(crate) fn insert(&mut self, slot: ChunkSlot, node_idx: usize) -> Result<Option<usize>>
}
```


## `crates/contextra-vector/src/hnsw/sq8_bias.rs`

### L11 · struct · `Sq8Bias` · pub
```rust
pub struct Sq8Bias {
    pub mean_bias: f32,
    pub variance_bias: f32,
    pub sample_count: u64,
}
```

### L20 · impl · `Default for Sq8Bias`
```rust
impl Default for Sq8Bias {
    fn default() -> Self
}
```

### L30 · impl · `Sq8Bias`
```rust
impl Sq8Bias {
    pub fn new(mean_bias: f32, variance_bias: f32, sample_count: u64) -> Self
    pub fn calibrate( batch: &[&[f32]], quantizer: &crate::quantize::ScalarQuantizer, metric: crate::types::DistanceMetric, ) -> Self
}
```


## `crates/contextra-vector/src/hnsw/test_support.rs`

### L19 · impl · `HnswIndex`
```rust
impl HnswIndex {
    pub(crate) fn search_for_test(&self, query: &[f32], k: usize) -> Result<Vec<(ChunkSlot, f32)>>
    pub(crate) fn install_quantizer_for_test(&self, samples: &[&[f32]])
    pub(crate) fn live_len(&self) -> usize
}
```


## `crates/contextra-vector/src/hnsw/tests.rs`

- L12 · privat · `fn test_config(dim: usize) -> HnswConfig`
### L195 · type · `MetricCounterEntry` · privat
```rust
type MetricCounterEntry = (String, u64, Vec<(String, String)>);
```

### L196 · type · `MetricHistogramEntry` · privat
```rust
type MetricHistogramEntry = (String, f64, Vec<(String, String)>);
```

### L199 · struct · `TestMetricsSink` · privat
```rust
struct TestMetricsSink {
    counters: Mutex<Vec<MetricCounterEntry>>,
    histograms: Mutex<Vec<MetricHistogramEntry>>,
}
```

### L204 · impl · `crate::types::MetricsSink for TestMetricsSink`
```rust
impl crate::types::MetricsSink for TestMetricsSink {
    fn record_counter(&self, name: &str, value: u64, labels: &[(&str, &str)])
    fn record_gauge(&self, _name: &str, _value: f64, _labels: &[(&str, &str)])
    fn record_histogram(&self, name: &str, value: f64, labels: &[(&str, &str)])
}
```

- L506 · privat · `fn queue_writer<T: 'static + Send + Sync>( index: &Arc<HnswIndex>, lock: fn(&HnswIndex) -> &parking_lot::RwLock<T>, ) -> std::thread::JoinHandle<()>`
- L520 · privat · `fn lock_test_index(dir: &std::path::Path) -> Arc<HnswIndex>`
- L535 · privat · `fn within_deadline(name: &str, search: impl FnOnce() + Send + 'static)`

## `crates/contextra-vector/src/hnsw/types.rs`

### L27 · enum · `VectorData` · pub
```rust
pub enum VectorData {
    F32(Vec<f32>),
    U8(Vec<u8>),
}
```

### L34 · impl · `Drop for VectorData`
```rust
impl Drop for VectorData {
    fn drop(&mut self)
}
```

### L46 · struct · `HnswNode` · pub
```rust
pub struct HnswNode {
    pub(crate) doc_id: ChunkSlot,
    pub(crate) vector: VectorData,
    #[cfg(test)]
    pub(crate) max_layer: usize,
    pub(crate) committed_tx: u64,
}
```

### L61 · impl · `PartialEq for Candidate`
```rust
impl PartialEq for Candidate {
    fn eq(&self, other: &Self) -> bool
}
```

### L66 · impl · `Eq for Candidate`
```rust
impl Eq for Candidate {
}
```

### L68 · impl · `PartialOrd for Candidate`
```rust
impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering>
}
```

### L74 · impl · `Ord for Candidate`
```rust
impl Ord for Candidate {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering
}
```

### L93 · struct · `HnswIndex` · pub
```rust
pub struct HnswIndex {
    pub(crate) inner: std::sync::Arc<HnswIndexCore>,
}
```

### L123 · struct · `HnswHotCore` · pub
```rust
pub struct HnswHotCore {
    pub nodes: RwLock<Vec<HnswNode>>,
    pub doc_to_node: RwLock<super::slot_table::SlotTable>,
    pub entry_point: AtomicU32,
    pub ram_entry_point: AtomicU32,
    pub max_layer: AtomicU64,
    pub ml: f64,
    #[cfg(test)]
    pub deleted_count: AtomicU64,
    pub write_mutex: Mutex<()>,
    #[cfg(test)]
    pub last_tx_id: AtomicU64,
    #[cfg(test)]
    pub rebuilding: AtomicBool,
    #[cfg(test)]
    pub rebuild_condvar: parking_lot::Condvar,
    pub(crate) layout_lock: RwLock<()>,
    #[cfg(test)]
    pub(crate) after_traversal_hook: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    #[cfg(test)]
    pub(crate) before_traversal_hook: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    pub arena: HnswArena,
}
```

### L155 · impl · `HnswHotCore`
```rust
impl HnswHotCore {
    pub(crate) fn get_entry_point(&self) -> Option<usize>
    pub(crate) fn set_entry_point(&self, ep: Option<usize>)
    pub(crate) fn get_ram_entry_point(&self) -> Option<usize>
    pub(crate) fn set_ram_entry_point(&self, ep: Option<usize>)
    pub(crate) fn get_ram_node_connections( &self, ram_idx: usize, layer: usize, m: usize, ) -> Vec<u32>
}
```

### L214 · struct · `HnswColdCore` · pub
```rust
pub struct HnswColdCore {
    pub config: HnswConfig,
    pub validation_error: Option<String>,
    pub quantizer: RwLock<Option<crate::quantize::ScalarQuantizer>>,
    #[cfg(test)]
    pub sq8_bias: RwLock<Sq8Bias>,
    pub mmap_index: RwLock<Option<crate::persistence::MmapIndex>>,
    #[cfg(test)]
    pub durability: crate::persistence::durable::DurabilityState,
    #[cfg(test)]
    pub save_mutex: Mutex<()>,
    #[cfg(test)]
    pub rebuild_count: AtomicU64,
    pub visited_dead_nodes: AtomicU64,
    pub deleted_nodes: RwLock<RoaringTreemap>,
    #[cfg(test)]
    pub erased_docs: RwLock<std::sync::Arc<std::collections::BTreeSet<ChunkSlot>>>,
    pub rng: std::sync::Arc<dyn crate::types::Rng>,
    #[cfg(test)]
    pub clock: RwLock<std::sync::Arc<dyn crate::types::Clock>>,
    #[cfg(test)]
    pub metrics_sink: RwLock<std::sync::Arc<dyn crate::types::MetricsSink>>,
    #[cfg(test)]
    pub last_rebuild_nanos: AtomicU64,
    #[cfg(test)]
    pub consecutive_rapid_rebuilds: AtomicU32,
    #[cfg(test)]
    pub fault_injection_insert_target: AtomicU64,
    #[cfg(test)]
    pub fault_injection_insert_count: AtomicU64,
}
```

### L264 · impl · `HnswIndex`
```rust
impl HnswIndex {
    pub(crate) fn try_new_with_rng_and_clock( config: HnswConfig, rng: std::sync::Arc<dyn crate::types::Rng>, clock: std::sync::Arc<dyn crate::types::Clock>, ) -> Result<Self>
    pub fn try_new(config: HnswConfig) -> Result<Self>
}
```


## `crates/contextra-vector/src/hnsw/view.rs`

### L20 · struct · `ReadView` · pub(super)
```rust
pub(super) struct ReadView<'a> {
    core: &'a HnswIndexCore,
    nodes: RwLockReadGuard<'a, Vec<HnswNode>>,
    deleted: RwLockReadGuard<'a, RoaringTreemap>,
    mmap: RwLockReadGuard<'a, Option<MmapIndex>>,
    quantizer: Option<RwLockReadGuard<'a, Option<ScalarQuantizer>>>,
    mmap_node_count: usize,
}
```

### L30 · impl · `HnswIndexCore`
```rust
impl HnswIndexCore {
    pub(super) fn read_view(&self) -> Result<ReadView<'_>>
}
```

### L56 · impl · `ReadView<'_>`
```rust
impl ReadView<'_> {
    pub(super) fn ctx(&self) -> SearchContext<'_>
    pub(super) fn deleted(&self) -> &RoaringTreemap
    pub(super) fn total_nodes(&self) -> usize
    pub(super) fn quantizer(&self) -> Option<&ScalarQuantizer>
    pub(super) fn entry_points_into(&self, ep: &mut Vec<usize>)
}
```


## `crates/contextra-vector/src/index.rs`

- L38 · privat · `fn resolve_flat_threshold(configured: usize, dim: usize) -> usize`
### L50 · struct · `VectorConfig` · pub
```rust
pub struct VectorConfig {
    pub metric: DistanceMetric,
    pub flat_threshold: usize,
    pub tail_limit: usize,
    pub build_seed: u64,
}
```

### L63 · impl · `VectorConfig`
```rust
impl VectorConfig {
    pub fn new(metric: DistanceMetric) -> Self
}
```

### L78 · enum · `InsertOutcome` · pub
```rust
pub enum InsertOutcome {
    Inserted,
    TailFull,
}
```

### L88 · struct · `VectorStats` · pub
```rust
pub struct VectorStats {
    pub len: usize,
    pub covered: u32,
    pub tail_len: usize,
    pub retired_in_graph: usize,
    pub acorn_fallback_total: u64,
}
```

### L106 · enum · `PublishOutcome` · pub
```rust
pub enum PublishOutcome {
    Published,
    Stale,
}
```

### L118 · struct · `BuildJob` · pub
```rust
pub struct BuildJob {
    flat: FlatIndex,
    upto: u32,
    retired: RoaringBitmap,
    metric: DistanceMetric,
    seed: u64,
    generation: u64,
    rewrite_seq: u64,
}
```

### L131 · impl · `BuildJob`
```rust
impl BuildJob {
    pub fn run(self, cancel: &AtomicBool) -> Result<BuiltGraph>
    pub fn upto(&self) -> u32
}
```

### L180 · struct · `FrozenVectors` · pub
```rust
pub struct FrozenVectors {
    pub metric: DistanceMetric,
    pub dimension: usize,
    pub present: RoaringBitmap,
    slots: Vec<u32>,
    flat: Option<FlatIndex>,
}
```

### L191 · impl · `FrozenVectors`
```rust
impl FrozenVectors {
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn iter(&self) -> impl Iterator<Item = (ChunkSlot, &[f32])> + '_
}
```

### L215 · struct · `BuiltGraph` · pub
```rust
pub struct BuiltGraph {
    hnsw: HnswIndex,
    graph_len: usize,
    upto: u32,
    retired: RoaringBitmap,
    generation: u64,
    rewrite_seq: u64,
}
```

### L226 · struct · `SearchRequest` · pub
```rust
pub struct SearchRequest<'a> {
    pub query: &'a [f32],
    pub k: usize,
    pub allowed: &'a RoaringBitmap,
    pub ef: Option<usize>,
}
```

### L237 · impl · `<'a> SearchRequest<'a>`
```rust
impl<'a> SearchRequest<'a> {
    pub fn new(query: &'a [f32], k: usize, allowed: &'a RoaringBitmap) -> Self
    pub fn with_ef(mut self, ef: usize) -> Self
}
```

### L271 · struct · `EfCertificate` · pub
```rust
pub struct EfCertificate {
    pub ef: usize,
    pub target_recall: f32,
    pub sample_count: usize,
    pub seed: u64,
}
```

- L284 · pub · `pub fn recommended_ef(k: usize) -> usize`
- L292 · pub · `pub fn recommended_ef_with_cert(k: usize, cert: Option<EfCertificate>) -> usize`
### L306 · struct · `SegmentHeader` · pub
```rust
pub struct SegmentHeader {
    pub version: u32,
    pub dimension: u32,
    pub metric: DistanceMetric,
    pub vector_count: u64,
    pub payload_blake3: [u8; 32],
}
```

- L315 · pub · `pub fn parse_segment_header(bytes: &[u8]) -> Result<SegmentHeader>`
### L384 · struct · `SearchScratch` · pub
```rust
pub struct SearchScratch {
    flat: crate::flat::FlatScratch,
    hnsw: crate::hnsw::HnswScratch,
    tail_hits: Vec<(ChunkSlot, f32)>,
}
```

- L392 · privat · `fn validate_request(req: &SearchRequest<'_>) -> Result<()>`
### L412 · struct · `View` · privat
```rust
struct View {
    flat: Option<FlatIndex>,
    hnsw: Option<Arc<HnswIndex>>,
    covered: u32,
    tail_len: usize,
    retired_in_graph: usize,
    graph_len: usize,
    flat_threshold: usize,
    acorn_fallbacks: Arc<AtomicU64>,
    ef_cert: Option<EfCertificate>,
}
```

### L431 · impl · `View`
```rust
impl View {
    fn empty(flat_threshold: usize) -> Self
    fn len(&self) -> usize
    fn stats(&self) -> VectorStats
    fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>>
    fn search_into( &self, req: &SearchRequest<'_>, scratch: &mut SearchScratch, out: &mut Vec<(ChunkSlot, f32)>, ) -> Result<()>
}
```

### L545 · struct · `VectorReader` · pub
```rust
pub struct VectorReader {
    published: PublishCell<View>,
}
```

### L549 · impl · `VectorReader`
```rust
impl VectorReader {
    pub fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>>
    pub fn search_into( &self, req: &SearchRequest<'_>, scratch: &mut SearchScratch, out: &mut Vec<(ChunkSlot, f32)>, ) -> Result<()>
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn stats(&self) -> VectorStats
    pub fn ef_certificate(&self) -> Option<EfCertificate>
}
```

### L591 · struct · `VectorWriter` · pub
```rust
pub struct VectorWriter {
    work: View,
    published: PublishCell<View>,
    config: VectorConfig,
    retired: RoaringBitmap,
    generation: u64,
    rewrite_seq: u64,
}
```

### L604 · impl · `VectorWriter`
```rust
impl VectorWriter {
    pub fn new(config: VectorConfig) -> Self
    pub fn reader(&self) -> VectorReader
    pub fn publish(&self)
    pub fn insert(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<InsertOutcome>
    pub fn retire(&mut self, slot: ChunkSlot) -> Result<()>
    pub fn plan_build(&self) -> Option<BuildJob>
    pub fn build_job(&self, upto: u32) -> Option<BuildJob>
    pub fn publish_build(&mut self, built: BuiltGraph) -> Result<PublishOutcome>
    pub fn calibrate_ef(&mut self, sample_count: usize, seed: u64) -> Result<EfCertificate>
    pub fn raw_vector(&self, slot: ChunkSlot) -> Option<&[f32]>
    pub fn slots(&self) -> impl Iterator<Item = u32> + '_
    pub fn freeze(&self, skip: &RoaringBitmap) -> FrozenVectors
    pub fn from_frozen<'a>( config: VectorConfig, entries: impl IntoIterator<Item = (ChunkSlot, &'a [f32])>, ) -> Result<Self>
    pub fn compact_into(&self, old_to_new: &[u32], keep: &RoaringBitmap) -> Result<VectorWriter>
    pub fn hnsw_covered(&self) -> usize
    pub fn stats(&self) -> VectorStats
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn config(&self) -> VectorConfig
    pub fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>>
    pub fn flush_segment(&self, dir: &Path, segment_id: u64) -> Result<PathBuf>
    pub fn open_segment( dir: &Path, segment_id: u64, flat_threshold: usize, tail_limit: usize, ) -> Result<Self>
}
```

### L1157 · struct · `VectorIndex` · pub
```rust
pub struct VectorIndex {
    writer: VectorWriter,
}
```

### L1161 · impl · `VectorIndex`
```rust
impl VectorIndex {
    pub fn new(metric: DistanceMetric, flat_threshold: usize) -> Self
    pub fn with_default_threshold(metric: DistanceMetric) -> Self
    pub fn insert(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<()>
    pub fn delete(&mut self, slot: ChunkSlot) -> Result<()>
    pub fn build_hnsw_upto(&mut self, upto: u32) -> Result<()>
    pub fn hnsw_covered(&self) -> usize
    pub fn len(&self) -> usize
    pub fn stats(&self) -> VectorStats
    pub fn is_empty(&self) -> bool
    pub fn flat_threshold(&self) -> usize
    pub fn flush_segment(&self, dir: &Path, segment_id: u64) -> Result<PathBuf>
    pub fn open_segment(dir: &Path, segment_id: u64, flat_threshold: usize) -> Result<Self>
    pub fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>>
    pub fn search_into( &self, req: &SearchRequest<'_>, scratch: &mut SearchScratch, out: &mut Vec<(ChunkSlot, f32)>, ) -> Result<()>
}
```


## `crates/contextra-vector/src/persistence/cache.rs`

### L39 · struct · `Block` · pub(crate)
```rust
pub(crate) struct Block(Vec<u8>);
```

### L41 · impl · `std::ops::Deref for Block`
```rust
impl std::ops::Deref for Block {
    type Target = [u8];
    fn deref(&self) -> &[u8]
}
```

### L49 · impl · `Drop for Block`
```rust
impl Drop for Block {
    fn drop(&mut self)
}
```

### L57 · struct · `BlockCacheStats` · pub
```rust
pub struct BlockCacheStats {
    pub budget_bytes: usize,
    pub charged_bytes: usize,
    pub blocks: usize,
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
}
```

### L73 · struct · `Entry` · privat
```rust
struct Entry {
    block: Arc<Block>,
    freq: u8,
}
```

### L79 · struct · `State` · privat
```rust
struct State {
    map: BTreeMap<u64, Entry>,
    small: VecDeque<u64>,
    main: VecDeque<u64>,
    ghost: VecDeque<u64>,
    ghost_set: BTreeSet<u64>,
    small_bytes: usize,
    main_bytes: usize,
    hits: u64,
    misses: u64,
    evictions: u64,
}
```

- L92 · privat · `fn cost(block: &Block) -> usize`
### L96 · impl · `State`
```rust
impl State {
    fn hit(&mut self, key: u64) -> Option<Arc<Block>>
    fn insert(&mut self, key: u64, block: Arc<Block>, budget: usize)
    fn evict_one(&mut self, budget: usize) -> bool
    fn remember_ghost(&mut self, key: u64)
}
```

### L183 · struct · `BlockCache` · pub(crate)
```rust
pub(crate) struct BlockCache {
    budget: usize,
    state: Mutex<State>,
}
```

### L190 · impl · `std::panic::RefUnwindSafe for BlockCache`
```rust
impl std::panic::RefUnwindSafe for BlockCache {
}
```

### L192 · impl · `BlockCache`
```rust
impl BlockCache {
    pub(crate) fn new(budget_bytes: usize) -> Self
    fn lock(&self) -> MutexGuard<'_, State>
    fn lock(&self) -> MutexGuard<'_, State>
    pub(crate) fn get_or_load<E>( &self, key: u64, load: impl FnOnce() -> std::result::Result<Vec<u8>, E>, ) -> std::result::Result<Arc<Block>, E>
    pub(crate) fn stats(&self) -> BlockCacheStats
}
```

- L289 · privat · `fn load(cache: &BlockCache, key: u64) -> Arc<Block>`

## `crates/contextra-vector/src/persistence/header.rs`

### L26 · struct · `HnswHeader` · pub
```rust
pub struct HnswHeader {
    magic: u32,
    version: u16,
    dimension: u32,
    m: u32,
    metric: u8,
    quantized: u8,
    q_min: f32,
    q_max: f32,
    node_count: u64,
    entry_point: i64,
    nodes_offset: u64,
    connections_offset: u64,
    last_tx_id: u64,
    quant_calibration_offset: u64,
    quant_calibration_len: u32,
    sq8_bias_mean: f32,
    sq8_bias_variance: f32,
    doc_id_width: u8,
}
```

### L51 · struct · `HnswHeaderFields` · pub
```rust
pub struct HnswHeaderFields {
    pub dimension: u32,
    pub m: u32,
    pub metric: u8,
    pub quantized: u8,
    pub q_min: f32,
    pub q_max: f32,
    pub node_count: u64,
    pub entry_point: i64,
    pub nodes_offset: u64,
    pub connections_offset: u64,
    pub last_tx_id: u64,
    pub quant_calibration_offset: u64,
    pub quant_calibration_len: u32,
    pub sq8_bias_mean: f32,
    pub sq8_bias_variance: f32,
}
```

### L69 · impl · `HnswHeader`
```rust
impl HnswHeader {
    pub const fn compiled_doc_id_width() -> u8
    pub fn v2(f: HnswHeaderFields) -> Self
    pub fn v3(f: HnswHeaderFields) -> Self
    pub fn v4(f: HnswHeaderFields) -> Self
    pub fn version(&self) -> u16
    pub(crate) fn nodes_offset(&self) -> u64
    pub(crate) fn connections_offset(&self) -> u64
    pub fn node_count(&self) -> u64
    pub(crate) fn quant_calibration_offset(&self) -> u64
    pub(crate) fn quant_calibration_len(&self) -> u32
    pub fn sq8_bias_mean(&self) -> f32
    pub fn sq8_bias_variance(&self) -> f32
    pub(crate) fn dimension(&self) -> u32
    pub(crate) fn is_quantized(&self) -> bool
    pub(crate) fn encoded_len(prefix: &[u8]) -> Result<usize>
    pub fn try_from_bytes(bytes: &[u8]) -> Result<Self>
    pub fn to_bytes(self) -> [u8; Self::SIZE]
}
```

- L468 · pub(crate) · `pub(crate) fn verify_v3_trailer_tail(trailer: &[u8], file_len: usize) -> Result<usize>`

## `crates/contextra-vector/src/persistence/mmap.rs`

### L17 · enum · `OpenMode` · pub
```rust
pub enum OpenMode {
    Fast,
    Full,
}
```

- L25 · privat · `fn trailer_checksum_error(file_len: usize) -> VectorError`
- L34 · privat · `fn verify_trailer(source: &ByteSource, mode: OpenMode) -> Result<usize>`
- L53 · privat · `fn nodes_end(header: &HnswHeader) -> Result<u64>`
- L62 · privat · `fn validate_layout(header: &HnswHeader, header_len: usize, payload_end: usize) -> Result<()>`
### L115 · struct · `MmapIndex` · pub
```rust
pub struct MmapIndex {
    source: std::sync::Arc<ByteSource>,
    header: HnswHeader,
}
```

### L120 · impl · `MmapIndex`
```rust
impl MmapIndex {
    pub fn header(&self) -> &HnswHeader
    pub fn cache_stats(&self) -> Option<BlockCacheStats>
    pub(crate) fn read_range( &self, offset: usize, len: usize, missing: &'static str, ) -> Result<Bytes<'_>>
    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self>
    pub fn open_with(path: impl AsRef<std::path::Path>, mode: OpenMode) -> Result<Self>
    pub fn open_paged( path: impl AsRef<std::path::Path>, mode: OpenMode, cache_budget_bytes: usize, ) -> Result<Self>
    fn open_file(path: &std::path::Path) -> Result<std::fs::File>
    fn from_source(source: ByteSource, mode: OpenMode) -> Result<Self>
    pub fn verify_integrity(&self) -> Result<()>
    pub fn get_node_record(&self, index: usize) -> Result<NodeRecord>
    pub(crate) fn get_vector(&self, record: &NodeRecord) -> Result<Bytes<'_>>
    pub fn get_connections(&self, record: &NodeRecord, layer: usize) -> Result<Vec<u32>>
}
```


## `crates/contextra-vector/src/persistence/node.rs`

### L10 · struct · `NodeRecord` · pub
```rust
pub struct NodeRecord {
    pub doc_id: u64,
    pub max_layer: u8,
    pub vector_offset: u64,
    pub connections_offset: u64,
}
```

### L17 · impl · `NodeRecord`
```rust
impl NodeRecord {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self>
    pub fn to_bytes(self) -> Vec<u8>
}
```


## `crates/contextra-vector/src/persistence/source.rs`

### L17 · enum · `Bytes` · pub(crate)
```rust
pub(crate) enum Bytes<'a> {
    #[cfg(feature = "mmap")]
    Mapped(&'a [u8]),
    Block {
        block: Arc<Block>,
        start: usize,
        end: usize,
    },
    Owned(
        zeroize::Zeroizing<Vec<u8>>,
        std::marker::PhantomData<&'a ()>,
    ),
}
```

### L31 · impl · `Deref for Bytes<'_>`
```rust
impl Deref for Bytes<'_> {
    type Target = [u8];
    fn deref(&self) -> &[u8]
}
```

- L46 · privat · `fn read_exact_at(file: &File, buf: &mut [u8], offset: u64) -> std::io::Result<()>`
- L51 · privat · `fn read_exact_at(file: &File, mut buf: &mut [u8], mut offset: u64) -> std::io::Result<()>`
- L68 · privat · `fn read_exact_at(_file: &File, _buf: &mut [u8], _offset: u64) -> std::io::Result<()>`
### L73 · struct · `PagedFile` · pub(crate)
```rust
pub(crate) struct PagedFile {
    file: File,
    len: usize,
    cache: BlockCache,
}
```

### L79 · impl · `PagedFile`
```rust
impl PagedFile {
    fn io_error(offset: usize, e: &std::io::Error) -> VectorError
    fn block(&self, number: usize) -> Result<Arc<Block>>
    fn read(&self, offset: usize, end: usize) -> Result<Bytes<'_>>
}
```

### L129 · enum · `ByteSource` · pub(crate)
```rust
pub(crate) enum ByteSource {
    #[cfg(feature = "mmap")]
    Mapped(contextra_sys::ReadOnlyMap),
    Paged(PagedFile),
}
```

### L135 · impl · `ByteSource`
```rust
impl ByteSource {
    pub(crate) fn paged(file: File, cache_budget_bytes: usize) -> Result<Self>
    pub(crate) fn mapped(file: &File) -> Result<Self>
    pub(crate) fn len(&self) -> usize
    pub(crate) fn read(&self, offset: usize, len: usize) -> Result<Option<Bytes<'_>>>
    pub(crate) fn hash_prefix(&self, len: usize) -> Result<blake3::Hash>
    pub(crate) fn cache_stats(&self) -> Option<BlockCacheStats>
}
```


## `crates/contextra-vector/src/persistence/tests.rs`

### L574 · type · `Fingerprint` · privat
```rust
type Fingerprint = (Vec<(u64, Vec<u8>, Vec<Vec<u32>>)>, Vec<Vec<(u32, u32)>>);
```

- L576 · privat · `fn fingerprint( reader: MmapIndex, config: crate::hnsw::HnswConfig, queries: &[Vec<f32>], ) -> crate::error::Result<Fingerprint>`

## `crates/contextra-vector/src/publish.rs`

### L20 · struct · `PublishCell` · pub
```rust
pub struct PublishCell<T> {
    current: Arc<RwLock<Arc<T>>>,
}
```

### L24 · impl · `<T> Clone for PublishCell<T>`
```rust
impl<T> Clone for PublishCell<T> {
    fn clone(&self) -> Self
}
```

### L32 · impl · `<T> PublishCell<T>`
```rust
impl<T> PublishCell<T> {
    pub fn new(initial: T) -> Self
    pub fn load(&self) -> Arc<T>
    pub fn store(&self, next: T)
    fn read_guard(&self) -> parking_lot::RwLockReadGuard<'_, Arc<T>>
    fn write_guard(&self) -> parking_lot::RwLockWriteGuard<'_, Arc<T>>
    fn read_guard(&self) -> loom::sync::RwLockReadGuard<'_, Arc<T>>
    fn write_guard(&self) -> loom::sync::RwLockWriteGuard<'_, Arc<T>>
}
```


## `crates/contextra-vector/src/quantize/mod.rs`

### L37 · struct · `ScalarQuantizer` · pub
```rust
pub struct ScalarQuantizer {
    pub(crate) mins: Vec<f32>,
    pub(crate) maxes: Vec<f32>,
    pub(crate) scales: Vec<f32>,
    pub(crate) inv_scales: Vec<f32>,
    pub(crate) dimension: usize,
    #[serde(skip, default)]
    pub(crate) total_queries: AtomicU64,
    #[serde(skip, default)]
    pub(crate) out_of_range_queries: AtomicU64,
}
```

### L49 · impl · `Clone for ScalarQuantizer`
```rust
impl Clone for ScalarQuantizer {
    fn clone(&self) -> Self
}
```

### L63 · impl · `ScalarQuantizer`
```rust
impl ScalarQuantizer {
    pub fn try_train(batch: &[&[f32]], dimension: usize) -> crate::error::Result<Self>
    pub(crate) fn try_train_with_percentiles( batch: &[&[f32]], dimension: usize, p_low: f32, p_high: f32, ) -> crate::error::Result<Self>
    pub fn train(batch: &[&[f32]], dimension: usize) -> Self
    pub fn mins(&self) -> &[f32]
    pub fn maxes(&self) -> &[f32]
    pub fn max_reconstruction_error_per_dim(&self, dim: usize) -> Option<f32>
    pub fn quantize(&self, vector: &[f32]) -> crate::error::Result<Vec<u8>>
    pub(crate) fn quantize_into( &self, vector: &[f32], out: &mut Vec<u8>, ) -> crate::error::Result<()>
    pub fn dequantize(&self, vector: &[u8]) -> crate::error::Result<Vec<f32>>
    pub fn asymmetric_dist( &self, query: &[f32], quantized: &[u8], metric: DistanceMetric, ) -> crate::error::Result<f32>
    pub fn symmetric_dist( &self, q1: &[u8], q2: &[u8], metric: DistanceMetric, ) -> crate::error::Result<f32>
}
```


## `crates/contextra-vector/src/scan.rs`

### L14 · enum · `ScanMeasurement` · pub
```rust
pub enum ScanMeasurement {
    Complete,
    Sample,
    Declared,
    NotMeasured,
}
```

### L27 · struct · `ScanReport` · pub
```rust
pub struct ScanReport {
    pub measurement: ScanMeasurement,
    pub bytes_scanned: usize,
    pub hits: usize,
}
```

### L37 · struct · `VectorScanner` · pub
```rust
pub struct VectorScanner;
```

### L39 · impl · `VectorScanner`
```rust
impl VectorScanner {
    pub fn scan_bytes(bytes: &[u8], markers: &[&[f32]]) -> ScanReport
    pub fn scan_file(path: &Path, markers: &[&[f32]]) -> Result<ScanReport>
    pub fn scan_writer(writer: &VectorWriter, markers: &[&[f32]]) -> ScanReport
}
```


## `crates/contextra-vector/src/types.rs`

- L12 · pub(crate) · `pub(crate) fn slot_from_raw(raw: u64) -> Option<ChunkSlot>`
### L29 · struct · `SlotHit` · pub
```rust
pub struct SlotHit {
    pub doc_id: ChunkSlot,
    pub score: f32,
    pub distance: f32,
}
```

### L38 · impl · `SlotHit`
```rust
impl SlotHit {
    pub fn new(doc_id: ChunkSlot, score: f32, distance: f32) -> Self
}
```

- L65 · pub · `pub fn layer_rng(seed: u64) -> SeededRng`
### L72 · struct · `VectorIndexStats` · pub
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


