# Crate `contextra-testkit`

- Ring: Tooling · Reife: beta · Pfad: `crates/contextra-testkit`
- Items: 621 (struct 56, enum 17, union 0, trait 5, type 16, impl 76, fn 451)

## `crates/contextra-testkit/src/bench_support.rs`

- L11 · pub · `pub fn require_real_fsync() -> io::Result<()>`
- L17 · pub · `pub fn bench_data_dir() -> io::Result<PathBuf>`
- L23 · pub · `pub fn require_real_fsync_in(path: &Path) -> io::Result<()>`
- L65 · privat · `fn probe_directory() -> io::Result<PathBuf>`
- L80 · privat · `fn filesystem_type(path: &Path) -> Option<String>`
- L94 · privat · `fn duration_micros(elapsed: Duration) -> f64`
- L99 · privat · `fn measure_fsync(path: &Path) -> io::Result<f64>`

## `crates/contextra-testkit/src/canary.rs`

### L19 · struct · `Canary` · pub
```rust
pub struct Canary {
    pub value_needle: Vec<u8>,
    pub key_needle: Vec<u8>,
    pub doc_id_needles: Vec<Vec<u8>>,
}
```

### L28 · impl · `Canary`
```rust
impl Canary {
    pub fn from_seed(seed: u64, doc_id: u64) -> Self
}
```

### L59 · struct · `ScanOpts` · pub
```rust
pub struct ScanOpts {
    pub include_mmap_regions: bool,
    pub exclude: Vec<PathBuf>,
}
```

### L69 · enum · `FileKind` · pub
```rust
pub enum FileKind {
    Wal,
    SealedWal,
    Sst,
    Manifest,
    Journal,
    Quarantine,
    PendingDelete,
    Temp,
    Other,
}
```

- L82 · pub · `pub fn classify(relative: &Path) -> FileKind`
### L121 · struct · `Hit` · pub
```rust
pub struct Hit {
    pub path: PathBuf,
    pub offset: Option<u64>,
    pub needle: usize,
    pub kind: FileKind,
}
```

- L134 · privat · `fn positions<'a>(hay: &'a [u8], needle: &'a [u8]) -> impl Iterator<Item = usize> + 'a`
- L141 · privat · `fn scan_name(path: &Path, name: &[u8], needles: &[&[u8]], hits: &mut Vec<Hit>)`
- L154 · privat · `fn scan_file(path: &Path, needles: &[&[u8]], hits: &mut Vec<Hit>) -> io::Result<()>`
- L189 · pub · `pub fn scan_tree(root: &Path, needles: &[&[u8]], opts: ScanOpts) -> io::Result<Vec<Hit>>`
- L242 · pub · `pub fn canary_scan(root: &Path, canary: &Canary) -> io::Result<Vec<Hit>>`
- L260 · privat · `fn json_escape_contents(bytes: &[u8]) -> Option<Vec<u8>>`

## `crates/contextra-testkit/src/conformance/clock.rs`

- L24 · pub · `pub fn run_clock_suite<C: Clock>(clock: &C) -> ConformanceResult`

## `crates/contextra-testkit/src/conformance/erasure_layer.rs`

### L28 · enum · `FaultSpec` · pub
```rust
pub enum FaultSpec {
    Io,
    Corrupt,
    Timeout,
    BrokenScanner,
}
```

### L39 · impl · `FaultSpec`
```rust
impl FaultSpec {
    pub fn expected_error(self) -> (LayerErrorKind, &'static str)
}
```

### L55 · trait · `LayerFixture`
```rust
pub trait LayerFixture: Send + Sync {
    type Layer: ErasureLayer;
    fn new(vfs: CrashVfs) -> Self;
    fn layer(&self) -> &Self::Layer;
    fn seed(&self, n_scope: usize, n_neighbor: usize);
    fn scope(&self) -> ResolvedScope;
    fn neighbor_docs(&self) -> Vec<DocId>;
    fn neighbor_digest(&self) -> [u8; 32];
    fn state_digest(&self) -> [u8; 32];
    fn plant_residue(&self);
    fn inject_fault(&self, f: FaultSpec);
    fn reader(&self) -> Arc<dyn PrivilegedRead>;
    fn foreign_key(&self) -> Vec<u8>;
    fn gate(&self) -> Arc<dyn ReadGate>;
    fn is_visible(&self, doc: DocId) -> bool;
    fn direct_blocked_reads(&self) -> u64;
}
```

### L96 · struct · `CountdownCancel` · privat
```rust
struct CountdownCancel {
    after: Option<usize>,
    polls: AtomicUsize,
}
```

### L101 · impl · `CountdownCancel`
```rust
impl CountdownCancel {
    fn new(after: Option<usize>) -> Self
    fn fired(&self) -> bool
}
```

### L115 · impl · `Cancel for CountdownCancel`
```rust
impl Cancel for CountdownCancel {
    fn is_cancelled(&self) -> bool
    fn cancelled(&self) -> BoxFuture<'_, ()>
}
```

### L136 · struct · `PollLimit` · privat
```rust
struct PollLimit<F> {
    inner: Pin<Box<F>>,
    left: usize,
}
```

### L141 · impl · `<F: Future> Future for PollLimit<F>`
```rust
impl<F: Future> Future for PollLimit<F> {
    type Output = Option<F::Output>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>
}
```

- L162 · privat · `fn limit<F: Future>(inner: F, left: usize) -> PollLimit<F>`
- L169 · privat · `fn fail(case: &'static str, message: impl Into<String>) -> ConformanceFailure`
- L173 · privat · `fn ensure(case: &'static str, ok: bool, message: &str) -> ConformanceResult`
- L181 · privat · `fn scope_docs(s: &ResolvedScope) -> Vec<DocId>`
### L192 · struct · `Harness` · privat
```rust
struct Harness<F: LayerFixture> {
    fix: F,
    scope: ResolvedScope,
}
```

### L197 · impl · `<F: LayerFixture> Harness<F>`
```rust
impl<F: LayerFixture> Harness<F> {
    fn new(make: &impl Fn(CrashVfs) -> F, case: &'static str) -> Result<Self, ConformanceFailure>
    async fn gate(&self, case: &'static str) -> ConformanceResult
    async fn step( &self, cursor: Option<Cursor>, cancel: &dyn Cancel, ) -> Result<PurgeOutcome, LayerError>
    async fn drive( &self, case: &'static str, mut cursor: Option<Cursor>, ) -> Result<(Vec<Cursor>, u64), ConformanceFailure>
    fn witness(&self) -> contextra_types::Result<LayerWitness>
    fn ensure_purged(&self, case: &'static str) -> ConformanceResult
}
```

- L305 · privat · `async fn reference<F: LayerFixture>( make: &impl Fn(CrashVfs) -> F, case: &'static str, ) -> Result<(Vec<Cursor>, [u8; 32]), ConformanceFailure>`
- L323 · pub · `pub async fn c1_idempotence<F: LayerFixture>(make: impl Fn(CrashVfs) -> F) -> ConformanceResult`
- L340 · pub · `pub async fn c2_resumption<F: LayerFixture>(make: impl Fn(CrashVfs) -> F) -> ConformanceResult`
- L377 · pub · `pub async fn c3_scope_isolation<F: LayerFixture>( make: impl Fn(CrashVfs) -> F, ) -> ConformanceResult`
- L405 · pub · `pub async fn c4_witness_honesty<F: LayerFixture>( make: impl Fn(CrashVfs) -> F, ) -> ConformanceResult`
- L434 · pub · `pub async fn c5_fault_injection<F: LayerFixture>( make: impl Fn(CrashVfs) -> F, ) -> ConformanceResult`
- L456 · pub · `pub async fn c6_cancel_safety<F: LayerFixture>(make: impl Fn(CrashVfs) -> F) -> ConformanceResult`
- L509 · pub · `pub async fn c7_gate_respect<F: LayerFixture>(make: impl Fn(CrashVfs) -> F) -> ConformanceResult`
- L532 · pub · `pub async fn k1_gate_idempotent<F: LayerFixture>( make: impl Fn(CrashVfs) -> F, ) -> ConformanceResult`
- L559 · pub · `pub async fn k2_determinism<F: LayerFixture>(make: impl Fn(CrashVfs) -> F) -> ConformanceResult`

## `crates/contextra-testkit/src/conformance/failure.rs`

### L20 · struct · `ConformanceFailure` · pub
```rust
pub struct ConformanceFailure {
    pub suite_name: &'static str,
    pub test_case: &'static str,
    pub details: String,
}
```

### L29 · impl · `ConformanceFailure`
```rust
impl ConformanceFailure {
    pub fn new( suite_name: &'static str, test_case: &'static str, details: impl Into<String>, ) -> Self
}
```

### L46 · impl · `fmt::Display for ConformanceFailure`
```rust
impl fmt::Display for ConformanceFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L57 · impl · `std::error::Error for ConformanceFailure`
```rust
impl std::error::Error for ConformanceFailure {
}
```

### L61 · type · `ConformanceResult` · pub
```rust
pub type ConformanceResult = Result<(), ConformanceFailure>;
```

- L66 · pub(crate) · `pub(crate) fn setup_step<T, E: fmt::Debug>( suite_name: &'static str, result: Result<T, E>, ) -> Result<T, ConformanceFailure>`

## `crates/contextra-testkit/src/conformance/graph.rs`

- L24 · privat · `fn fehler(test: &'static str, msg: String) -> ConformanceFailure`
- L28 · privat · `fn knoten(id: u64) -> Entity`
- L32 · privat · `fn kante(from: u64, to: u64) -> Edge`
- L36 · privat · `fn ids(treffer: &[(EntityId, f32)]) -> Vec<EntityId>`
- L45 · pub · `pub fn run_graph_index_suite<F, G>(factory: F) -> ConformanceResult where F: Fn(&[Entity], &[Edge]) -> G, G: GraphIndex,`

## `crates/contextra-testkit/src/conformance/macros.rs`

- L41 · privat · `async fn $case()`

## `crates/contextra-testkit/src/conformance/metrics.rs`

- L22 · pub · `pub fn run_metrics_sink_suite<M: MetricsSink>(sink: &M) -> ConformanceResult`

## `crates/contextra-testkit/src/conformance/rng.rs`

- L26 · pub · `pub fn run_rng_suite<R: Rng>(rng: &R) -> ConformanceResult`

## `crates/contextra-testkit/src/conformance/storage.rs`

- L39 · pub · `pub async fn run_storage_engine_suite<F, Fut, S>(factory: F) -> ConformanceResult where F: Fn() -> Fut, Fut: Future<Output = S>, S: StorageEngine,`

## `crates/contextra-testkit/src/conformance/text.rs`

- L31 · pub · `pub async fn run_text_index_suite<F, Fut, T>(factory: F) -> ConformanceResult where F: Fn() -> Fut, Fut: Future<Output = T>, T: TextIndexUnderTest,`

## `crates/contextra-testkit/src/conformance/vector.rs`

- L37 · pub · `pub async fn run_vector_index_suite<F, Fut, V>(factory: F) -> ConformanceResult where F: Fn() -> Fut, Fut: Future<Output = V>, V: VectorIndexUnderTest,`

## `crates/contextra-testkit/src/conformance/vfs.rs`

- L24 · pub · `pub fn run_vfs_suite<V: Vfs>(vfs: &V) -> ConformanceResult`

## `crates/contextra-testkit/src/contract/conformance.rs`

- L36 · pub · `pub fn assert_checkpoint_contract<T: Checkpoint>(t: &T, tx: TxId, state: &WorkflowState)`
- L44 · pub · `pub async fn assert_checkpoint_coordinator_contract<T: CheckpointCoordinator>(t: &T, tx: TxId)`
- L55 · pub · `pub fn assert_vector_index_contract<T: VectorIndexUnderTest + HybridSearchProvider>( t: &T, doc: DocId, )`
- L66 · pub · `pub fn assert_graph_index_contract<T: GraphIndex>(t: &T, e1: EntityId, e2: EntityId)`
- L73 · pub · `pub fn assert_lifecycle_contract< T: GroundingValidator + ResponseGroundingValidator + ContextPreparer, >( t: &T, chunks: &[ContextChunk], assessment: &GroundingAssessment, budget: &TokenBudget, )`
- L89 · pub · `pub fn assert_embedding_contract< T: EmbeddingProvider + LlmTextGeneratorStreaming + TextEmbeddingEngine + LlmTextGenerator + TextGenerator, >( t: &T, tenant: TenantId, seg: &[ContextSegment], )`
- L110 · pub · `pub fn assert_observability_contract<T: DriftStatusProvider>(t: &T)`
- L115 · pub · `pub fn assert_reranker_contract<T: Reranker>(t: &T, results: &[RerankResult])`
- L122 · pub · `pub fn assert_text_index_contract<T: SyncTextIndex + SegmentSynthesizer>(t: &T)`
- L129 · pub · `pub fn assert_storage_engine_contract<T: StorageEngine>( t: &T, key: &[u8], val: &[u8], tx: TxId, )`
- L151 · pub · `pub fn assert_vfs_file_contract<F: contextra_ports::vfs::VfsFile>(f: &F, buf: &mut [u8])`
- L159 · pub · `pub fn assert_read_gate_contract<G: contextra_ports::gate::ReadGate>( g: &G, raw_key: &[u8], seq: contextra_ports::Seq, tenant: TenantId, doc: DocId, )`
- L177 · pub · `pub fn assert_seal_contract<S: crate::contract::seal::RecordSealer>( s: &S, ctx: &crate::contract::seal::SealCtx, key: &[u8], scope: &contextra_ports::erasure::KeyScope, )`
- L190 · pub · `pub fn assert_erasure_contract< E: contextra_ports::erasure::ErasureLayer, K: contextra_ports::erasure::ErasureKernel, >( e: &E, k: &K, scope: &contextra_ports::erasure::ResolvedScope, cx: &contextra_ports::erasure::PurgeCx<'_>, req: &contextra_ports::erasure::EraseRequest, id: contextra_ports::ErasureId, )`
- L218 · pub · `pub fn assert_egress_policy_contract<T: contextra_ports::policy::EgressPolicy>( t: &T, ctx: &RequestContext, payload: &str, )`

## `crates/contextra-testkit/src/contract/seal.rs`

### L11 · struct · `SealCtx` · pub
```rust
pub struct SealCtx {
    pub epoch: u64,
}
```

### L16 · impl · `SealCtx`
```rust
impl SealCtx {
    pub const fn new(epoch: u64) -> Self
}
```

### L23 · impl · `fmt::Debug for SealCtx`
```rust
impl fmt::Debug for SealCtx {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L31 · struct · `Envelope` · pub
```rust
pub struct Envelope {
    payload: Vec<u8>,
}
```

### L35 · impl · `Envelope`
```rust
impl Envelope {
    pub fn new(payload: Vec<u8>) -> Self
    pub fn payload(&self) -> &[u8]
}
```

### L47 · impl · `fmt::Debug for Envelope`
```rust
impl fmt::Debug for Envelope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L55 · trait · `RecordSealer`
```rust
pub trait RecordSealer: Send + Sync {
    fn seal<'a>( &'a self, ctx: &'a SealCtx, key: &'a [u8], plain: &'a [u8], ) -> BoxFuture<'a, Result<Envelope, String>>;
    fn open<'a>(&'a self, key: &'a [u8], env: &'a [u8]) -> BoxFuture<'a, Result<Vec<u8>, String>>;
    fn evict(&self, scope: &KeyScope);
    fn make_slots_durable(&self) -> BoxFuture<'_, Result<(), String>>;
}
```


## `crates/contextra-testkit/src/crash_vfs.rs`

### L37 · struct · `CrashSeed` · pub
```rust
pub struct CrashSeed(pub u64);
```

### L41 · struct · `XorShift` · pub(crate)
```rust
pub(crate) struct XorShift(u64);
```

### L43 · impl · `XorShift`
```rust
impl XorShift {
    pub(crate) fn new(seed: u64) -> Self
    pub(crate) fn next_u64(&mut self) -> u64
    pub(crate) fn below(&mut self, n: u64) -> u64
}
```

### L71 · enum · `OpKind` · pub
```rust
pub enum OpKind {
    Create,
    Write,
    SetLen,
    Rename,
    Remove,
    SyncData,
    SyncAll,
    SyncDir,
    WriteAtomic,
    Link,
}
```

### L96 · struct · `OpRecord` · pub
```rust
pub struct OpRecord {
    pub kind: OpKind,
    pub path_hash: u64,
}
```

- L104 · pub · `pub fn path_hash(path: &Path) -> u64`
### L115 · enum · `ErrKind` · pub
```rust
pub enum ErrKind {
    NoSpace,
    Io,
    ReadOnly,
}
```

### L124 · impl · `ErrKind`
```rust
impl ErrKind {
    fn to_error(self) -> io::Error
}
```

### L136 · enum · `CrashPolicy` · pub
```rust
pub enum CrashPolicy {
    DropUnsynced,
    TornTail {
        sector: u32,
    },
    PartialNamespace,
    KeepAll,
    BitFlip {
        path_prefix: PathBuf,
    },
}
```

### L157 · struct · `FileState` · pub
```rust
pub struct FileState {
    pub durable: Option<Vec<u8>>,
    pub volatile: Option<Vec<u8>>,
}
```

### L166 · struct · `TreeSnapshot` · pub
```rust
pub struct TreeSnapshot {
    pub files: BTreeMap<PathBuf, FileState>,
}
```

### L171 · impl · `TreeSnapshot`
```rust
impl TreeSnapshot {
    pub fn find(&self, needle: &[u8]) -> Vec<PathBuf>
}
```

### L188 · enum · `DataOp` · privat
```rust
enum DataOp {
    Write { offset: u64, data: Vec<u8> },
    SetLen(u64),
}
```

### L194 · struct · `Inode` · privat
```rust
struct Inode {
    durable: Vec<u8>,
    volatile: Vec<u8>,
    unsynced: Vec<DataOp>,
}
```

### L200 · impl · `Inode`
```rust
impl Inode {
    fn synced(data: Vec<u8>) -> Self
    fn sync(&mut self)
}
```

### L216 · struct · `Names` · privat
```rust
struct Names {
    files: BTreeMap<PathBuf, u64>,
    dirs: BTreeSet<PathBuf>,
}
```

### L221 · impl · `Names`
```rust
impl Names {
    fn apply(&mut self, op: &NsOp)
    fn prune_orphans(&mut self)
}
```

- L272 · privat · `fn join_rel(base: &Path, rel: &Path) -> PathBuf`
- L280 · privat · `fn is_root(p: &Path) -> bool`
- L284 · privat · `fn parent_exists(dirs: &BTreeSet<PathBuf>, p: &Path) -> bool`
- L289 · privat · `fn under(path: &Path, dir: &Path) -> bool`
### L298 · enum · `NsOp` · privat
```rust
enum NsOp {
    Mkdir(PathBuf),
    Link {
        path: PathBuf,
        ino: u64,
    },
    Unlink(PathBuf),
    Rename {
        from: PathBuf,
        to: PathBuf,
        ino: u64,
    },
    RenameDir {
        from: PathBuf,
        to: PathBuf,
    },
}
```

### L316 · impl · `NsOp`
```rust
impl NsOp {
    fn names(&self) -> Vec<PathBuf>
}
```

### L328 · struct · `Pending` · privat
```rust
struct Pending {
    op: NsOp,
    uncovered: Vec<PathBuf>,
}
```

### L335 · struct · `Fault` · privat
```rust
struct Fault {
    prefix: PathBuf,
    remaining: u64,
    kind: ErrKind,
}
```

### L342 · struct · `State` · privat
```rust
struct State {
    seed: CrashSeed,
    inodes: BTreeMap<u64, Inode>,
    next_ino: u64,
    volatile: Names,
    durable: Names,
    pending: Vec<Pending>,
    op_count: u64,
    crash_after: Option<u64>,
    crash_before: Option<u64>,
    crashed: bool,
    sync_faults: Vec<Fault>,
    write_faults: Vec<Fault>,
    log: Vec<OpRecord>,
    marks: Vec<(String, u64)>,
}
```

- L359 · privat · `fn interrupted() -> io::Error`
- L363 · privat · `fn not_found(p: &Path) -> io::Error`
- L367 · privat · `fn invalid(msg: &'static str) -> io::Error`
- L371 · privat · `fn splice(buf: &mut Vec<u8>, offset: usize, data: &[u8]) -> io::Result<()>`
- L387 · privat · `fn checked_size(n: u64) -> io::Result<usize>`
### L394 · impl · `State`
```rust
impl State {
    fn alive(&self) -> io::Result<()>
    fn begin(&mut self) -> io::Result<()>
    fn finish(&mut self, kind: OpKind, path: &Path)
    fn fault(faults: &mut [Fault], path: &Path) -> io::Result<()>
    fn inode(&mut self, ino: u64) -> io::Result<&mut Inode>
    fn file(&self, path: &Path) -> io::Result<u64>
    fn dir_exists(&self, p: &Path) -> bool
    fn require_parent(&self, p: &Path) -> io::Result<()>
    fn require_free_file_name(&self, p: &Path) -> io::Result<()>
    fn alloc(&mut self, inode: Inode) -> u64
    fn namespace(&mut self, op: NsOp)
    fn sync_names(&mut self, dir: &Path)
    fn commit_names(&mut self, covers: impl Fn(&Path) -> bool)
    fn survivors(&self, policy: &CrashPolicy) -> (Names, BTreeMap<u64, Vec<u8>>)
    fn open(&mut self, path: &Path, opts: &VfsOpenOptions) -> io::Result<u64>
    fn write_atomic(&mut self, path: &Path, data: &[u8]) -> io::Result<()>
    fn create_dir_all(&mut self, path: &Path) -> io::Result<()>
    fn remove(&mut self, path: &Path) -> io::Result<()>
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()>
    fn sync_dir(&mut self, path: &Path) -> io::Result<()>
    fn list_dir(&self, path: &Path) -> io::Result<Vec<String>>
}
```

- L572 · privat · `fn torn(inode: &Inode, sector: u64, rng: &mut XorShift) -> Vec<u8>`
### L618 · struct · `CrashVfs` · pub
```rust
pub struct CrashVfs {
    state: Arc<Mutex<State>>,
}
```

- L622 · privat · `fn lift<T>(r: io::Result<T>) -> Result<T>`
- L628 · privat · `fn lift_nf<T>(r: io::Result<T>) -> Result<T>`
### L638 · impl · `CrashVfs`
```rust
impl CrashVfs {
    pub fn new(seed: CrashSeed) -> Self
    fn from_parts(seed: CrashSeed, names: Names, data: BTreeMap<u64, Vec<u8>>, next: u64) -> Self
    pub fn seed(&self) -> CrashSeed
    pub fn op_count(&self) -> u64
    pub fn is_crashed(&self) -> bool
    pub fn crash_after(&self, n: u64)
    pub fn crash_before(&self, n: u64)
    pub fn restart(&self, policy: CrashPolicy) -> CrashVfs
    pub fn fail_sync(&self, path_prefix: &Path, after: u64, errno: ErrKind)
    pub fn fail_write(&self, path_prefix: &Path, after: u64, errno: ErrKind)
    pub fn link(&self, from: &Path, to: &Path) -> io::Result<()>
    pub fn snapshot_tree(&self) -> TreeSnapshot
    pub fn last_ops(&self) -> Vec<OpRecord>
    pub fn mark(&self, name: &str)
    pub fn marks(&self) -> Vec<(String, u64)>
}
```

### L778 · struct · `CrashFile` · privat
```rust
struct CrashFile {
    state: Arc<Mutex<State>>,
    ino: u64,
    path: PathBuf,
    opts: VfsOpenOptions,
}
```

### L785 · impl · `CrashFile`
```rust
impl CrashFile {
    fn sync(&self, kind: OpKind) -> io::Result<()>
    fn require_write(&self) -> io::Result<()>
}
```

### L807 · impl · `VfsFile for CrashFile`
```rust
impl VfsFile for CrashFile {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize>
    fn write_at(&self, buf: &[u8], offset: u64) -> io::Result<usize>
    fn set_len(&self, len: u64) -> io::Result<()>
    fn len(&self) -> io::Result<u64>
    fn sync_data(&self) -> io::Result<()>
    fn sync_all(&self) -> io::Result<()>
}
```

### L881 · impl · `State`
```rust
impl State {
    fn open(&mut self, path: &Path, opts: &VfsOpenOptions) -> io::Result<u64>
    fn write_atomic(&mut self, path: &Path, data: &[u8]) -> io::Result<()>
    fn create_dir_all(&mut self, path: &Path) -> io::Result<()>
    fn remove(&mut self, path: &Path) -> io::Result<()>
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()>
    fn sync_dir(&mut self, path: &Path) -> io::Result<()>
    fn list_dir(&self, path: &Path) -> io::Result<Vec<String>>
}
```

### L1040 · impl · `Vfs for CrashVfs`
```rust
impl Vfs for CrashVfs {
    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>>
    fn read(&self, path: &Path) -> Result<Vec<u8>>
    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()>
    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> Result<()>
    fn create_dir_all(&self, path: &Path) -> Result<()>
    fn remove_file(&self, path: &Path) -> Result<()>
    fn rename(&self, from: &Path, to: &Path) -> Result<()>
    fn exists(&self, path: &Path) -> Result<bool>
    fn len(&self, path: &Path) -> Result<u64>
    fn list_dir(&self, path: &Path) -> Result<Vec<String>>
    fn sync_dir(&self, path: &Path) -> Result<()>
}
```

### L1104 · struct · `Scenario` · pub
```rust
pub struct Scenario {
    run: Box<dyn FnOnce() -> std::result::Result<(), String>>,
}
```

### L1108 · impl · `Scenario`
```rust
impl Scenario {
    pub fn new(run: impl FnOnce() -> std::result::Result<(), String> + 'static) -> Self
}
```

### L1117 · struct · `CrashPoint` · pub
```rust
pub struct CrashPoint {
    pub n: u64,
    pub policy: CrashPolicy,
    pub ops: Vec<OpRecord>,
}
```

### L1128 · struct · `CrashLoopConfig` · pub
```rust
pub struct CrashLoopConfig {
    pub seed: CrashSeed,
    pub max_points: usize,
}
```

### L1135 · impl · `Default for CrashLoopConfig`
```rust
impl Default for CrashLoopConfig {
    fn default() -> Self
}
```

### L1146 · struct · `CrashReport` · pub
```rust
pub struct CrashReport {
    pub total_ops: u64,
    pub runs: usize,
    pub sampled: bool,
}
```

### L1157 · struct · `CrashLoopFailure` · pub
```rust
pub struct CrashLoopFailure {
    pub point: Option<(u64, CrashPolicy)>,
    pub message: String,
}
```

### L1164 · impl · `std::fmt::Display for CrashLoopFailure`
```rust
impl std::fmt::Display for CrashLoopFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L1170 · impl · `std::error::Error for CrashLoopFailure`
```rust
impl std::error::Error for CrashLoopFailure {
}
```

- L1172 · privat · `fn run_guarded( setup: &impl Fn(&CrashVfs) -> Scenario, vfs: &CrashVfs, ) -> std::result::Result<std::result::Result<(), String>, String>`
- L1187 · pub · `pub fn for_each_crash_point_with<F>( config: &CrashLoopConfig, setup: impl Fn(&CrashVfs) -> Scenario, policies: &[CrashPolicy], check: F, ) -> std::result::Result<CrashReport, CrashLoopFailure> where F: Fn(&CrashVfs, CrashPoint) -> std::result::Result<(), String>,`
- L1269 · pub · `pub fn for_each_crash_point<F>( setup: impl Fn(&CrashVfs) -> Scenario, policies: &[CrashPolicy], check: F, ) -> std::result::Result<CrashReport, CrashLoopFailure> where F: Fn(&CrashVfs, CrashPoint) -> std::result::Result<(), String>,`

## `crates/contextra-testkit/src/erasure_mocks.rs`

- L33 · pub(crate) · `pub(crate) fn yield_now() -> impl Future<Output = ()> + Send`
### L34 · struct · `Yield` · privat
```rust
struct Yield(bool);
```

### L35 · impl · `Future for Yield`
```rust
impl Future for Yield {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()>
}
```

### L53 · struct · `MockPrivilegedRead` · pub
```rust
pub struct MockPrivilegedRead {
    scope: KeyScope,
    data: Mutex<BTreeMap<Vec<u8>, Bytes>>,
    violations: AtomicU64,
}
```

- L60 · privat · `fn tenant() -> TenantId`
- L64 · privat · `fn scope_violation() -> ErasureError`
### L71 · impl · `MockPrivilegedRead`
```rust
impl MockPrivilegedRead {
    pub fn new(scope: KeyScope) -> Self
    pub fn insert(&self, key: impl Into<Vec<u8>>, value: impl Into<Bytes>)
    pub fn violations(&self) -> u64
    fn deny(&self) -> ErasureError
}
```

### L97 · impl · `PrivilegedRead for MockPrivilegedRead`
```rust
impl PrivilegedRead for MockPrivilegedRead {
    fn get<'a>(&'a self, raw_key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>, ErasureError>>
    fn scan_prefix<'a>( &'a self, prefix: &'a [u8], after: Option<&'a [u8]>, limit: usize, ) -> BoxFuture<'a, Result<Vec<(Bytes, Bytes)>, ErasureError>>
}
```

### L138 · struct · `MockProgressSink` · pub
```rust
pub struct MockProgressSink {
    records: Mutex<Vec<(WitnessLayer, LayerProgress)>>,
    fail_after: Mutex<Option<usize>>,
}
```

### L143 · impl · `MockProgressSink`
```rust
impl MockProgressSink {
    pub fn new() -> Self
    pub fn fail_after(&self, n: usize)
    pub fn records(&self) -> Vec<(WitnessLayer, LayerProgress)>
}
```

### L160 · impl · `ProgressSink for MockProgressSink`
```rust
impl ProgressSink for MockProgressSink {
    fn record<'a>( &'a self, layer: &'a WitnessLayer, p: &'a LayerProgress, ) -> BoxFuture<'a, Result<(), ErasureError>>
}
```

### L178 · struct · `ManualIoBudget` · pub
```rust
pub struct ManualIoBudget {
    remaining: Mutex<Option<u64>>,
    pressure: Mutex<PressureHint>,
    log: Mutex<Vec<(IoClass, u64)>>,
}
```

### L184 · impl · `Default for ManualIoBudget`
```rust
impl Default for ManualIoBudget {
    fn default() -> Self
}
```

### L194 · impl · `ManualIoBudget`
```rust
impl ManualIoBudget {
    pub fn unlimited() -> Self
    pub fn set_remaining(&self, bytes: Option<u64>)
    pub fn set_pressure(&self, hint: PressureHint)
    pub fn log(&self) -> Vec<(IoClass, u64)>
}
```

### L216 · impl · `IoBudget for ManualIoBudget`
```rust
impl IoBudget for ManualIoBudget {
    fn acquire<'a>( &'a self, class: IoClass, bytes: u64, ) -> BoxFuture<'a, Result<(), ErasureError>>
    fn pressure(&self) -> PressureHint
}
```

### L246 · struct · `Job` · privat
```rust
struct Job {
    target: EraseTarget,
    scope: Arc<ResolvedScope>,
    state: ErasureState,
    gated_seq: Option<Seq>,
    layers_done: Vec<WitnessLayer>,
    attempt: u32,
}
```

### L256 · struct · `KernelState` · privat
```rust
struct KernelState {
    jobs: BTreeMap<ErasureId, Job>,
    next_seq: u64,
    epoch: u64,
}
```

- L262 · privat · `fn advance(job: &mut Job, next: ErasureState) -> Result<(), ErasureError>`
### L275 · struct · `MockErasureKernel` · pub
```rust
pub struct MockErasureKernel {
    state: Arc<Mutex<KernelState>>,
    expected_layers: Vec<WitnessLayer>,
    reader_data: Arc<Mutex<BTreeMap<Vec<u8>, Bytes>>>,
}
```

### L281 · impl · `MockErasureKernel`
```rust
impl MockErasureKernel {
    pub fn new(expected_layers: Vec<WitnessLayer>) -> Self
    pub fn insert_data(&self, key: impl Into<Vec<u8>>, value: impl Into<Bytes>)
    fn with_job<T>( &self, id: ErasureId, f: impl FnOnce(&mut Job, &mut u64, &mut u64) -> Result<T, ErasureError>, ) -> Result<T, ErasureError>
}
```

### L311 · struct · `MockKernelGate` · privat
```rust
struct MockKernelGate(Arc<Mutex<KernelState>>);
```

### L313 · impl · `MockKernelGate`
```rust
impl MockKernelGate {
    fn blocked_seq(&self, matches: impl Fn(&ResolvedScope) -> bool) -> Option<Seq>
}
```

- L325 · privat · `fn doc_in_scope(s: &ResolvedScope, tenant: TenantId, collection: &str, doc: DocId) -> bool`
### L340 · impl · `ReadGate for MockKernelGate`
```rust
impl ReadGate for MockKernelGate {
    fn is_active(&self) -> bool
    fn epoch(&self) -> u64
    fn check(&self, raw_key: &[u8]) -> GateDecision
    fn check_version(&self, raw_key: &[u8], _version_seq: Seq) -> GateDecision
    fn check_prefix(&self, prefix: &[u8]) -> RangeGate
    fn discard_rule(&self, raw_key: &[u8], version_seq: Seq) -> DiscardRule
    fn check_doc(&self, tenant: TenantId, collection: &str, doc: DocId) -> GateDecision
    fn gated_seq(&self, raw_key: &[u8]) -> Option<Seq>
}
```

### L386 · impl · `ErasureKernel for MockErasureKernel`
```rust
impl ErasureKernel for MockErasureKernel {
    fn accept<'a>( &'a self, req: &'a EraseRequest, plan: &'a ResolvedScope, ) -> BoxFuture<'a, Result<AcceptReceipt, ErasureError>>
    fn publish_gate<'a>( &'a self, id: ErasureId, ) -> BoxFuture<'a, Result<GateReceipt, ErasureError>>
    fn begin_purge<'a>(&'a self, id: ErasureId) -> BoxFuture<'a, Result<(), ErasureError>>
    fn purge_store<'a>( &'a self, id: ErasureId, _cx: &'a PurgeCx<'a>, ) -> BoxFuture<'a, Result<PurgeOutcome, ErasureError>>
    fn record_layer<'a>( &'a self, id: ErasureId, layer: &'a WitnessLayer, p: &'a LayerProgress, ) -> BoxFuture<'a, Result<(), ErasureError>>
    fn seal<'a>( &'a self, id: ErasureId, w: &'a [LayerWitness], ) -> BoxFuture<'a, Result<SealReceipt, ErasureError>>
    fn complete<'a>(&'a self, id: ErasureId) -> BoxFuture<'a, Result<(), ErasureError>>
    fn fail<'a>( &'a self, id: ErasureId, layer: Option<&'a WitnessLayer>, _kind: LayerErrorKind, ) -> BoxFuture<'a, Result<ErasureState, ErasureError>>
    fn open_jobs(&self) -> Vec<JobView>
    fn status(&self, id: ErasureId) -> Option<ErasureStatus>
    fn privileged_reader(&self, id: ErasureId) -> Result<Arc<dyn PrivilegedRead>, ErasureError>
    fn gate(&self) -> Arc<dyn ReadGate>
    fn store_scanners(&self) -> Vec<Arc<dyn LayerScanner>>
}
```

### L659 · enum · `Defect` · pub
```rust
pub enum Defect {
    #[default]
    None,
    RecountsOnRerun,
    SkipsOnResume,
    TouchesNeighbor,
    BlindScanner,
    PartialOkOnFault,
    ProgressBeforeEffect,
    IgnoresGate,
    DirectRead,
    NonIdempotentGate,
    NondeterministicOutput,
}
```

- L690 · privat · `fn doc_id(n: u64) -> DocId`
- L699 · privat · `fn parse_cursor(bytes: &[u8]) -> Option<DocId>`
- L703 · privat · `fn key_of(doc: DocId) -> Vec<u8>`
- L707 · privat · `fn file_of(doc: DocId) -> PathBuf`
### L711 · struct · `Shared` · privat
```rust
struct Shared {
    vfs: CrashVfs,
    scope: ResolvedScope,
    defect: Defect,
    hidden: Mutex<BTreeSet<DocId>>,
    scope_docs: Mutex<Vec<DocId>>,
    neighbors: Mutex<Vec<DocId>>,
    fault: Mutex<Option<FaultSpec>>,
    direct_blocked_reads: AtomicU64,
    gate_calls: AtomicU64,
    instance: u64,
}
```

### L726 · struct · `MockLayer` · pub
```rust
pub struct MockLayer(Arc<Shared>);
```

### L728 · impl · `MockLayer`
```rust
impl MockLayer {
    fn error(&self, kind: LayerErrorKind, detail: &'static str) -> LayerError
    fn io(&self) -> impl Fn(contextra_types::ContextraError) -> LayerError + '_
    fn present(&self, doc: DocId) -> bool
    fn scope_docs(s: &ResolvedScope) -> Vec<DocId>
    async fn run_purge( &self, s: &ResolvedScope, cx: &PurgeCx<'_>, ) -> Result<PurgeOutcome, LayerError>
}
```

### L870 · impl · `ErasureLayer for MockLayer`
```rust
impl ErasureLayer for MockLayer {
    fn layer(&self) -> WitnessLayer
    fn on_gate<'a>(&'a self, s: &'a ResolvedScope) -> BoxFuture<'a, Result<(), LayerError>>
    fn purge<'a>( &'a self, s: &'a ResolvedScope, cx: &'a PurgeCx<'a>, ) -> BoxFuture<'a, Result<PurgeOutcome, LayerError>>
    fn scanner(&self) -> &dyn LayerScanner
}
```

### L905 · impl · `LayerScanner for MockLayer`
```rust
impl LayerScanner for MockLayer {
    fn layer(&self) -> WitnessLayer
    fn scan_units( &self, session: &mut ScanSession, _ctx: &RequestContext, _scope: &ResolvedScope, ) -> contextra_types::Result<()>
}
```

### L939 · struct · `MockLayerFixture` · pub
```rust
pub struct MockLayerFixture {
    layer: MockLayer,
    reader: Arc<MockPrivilegedRead>,
}
```

### L946 · impl · `MockLayerFixture`
```rust
impl MockLayerFixture {
    pub fn with_defect(vfs: CrashVfs, defect: Defect) -> Self
}
```

- L988 · privat · `fn write_doc(vfs: &CrashVfs, doc: DocId) -> bool`
### L996 · impl · `LayerFixture for MockLayerFixture`
```rust
impl LayerFixture for MockLayerFixture {
    type Layer = MockLayer;
    fn new(vfs: CrashVfs) -> Self
    fn layer(&self) -> &MockLayer
    fn seed(&self, n_scope: usize, n_neighbor: usize)
    fn scope(&self) -> ResolvedScope
    fn neighbor_docs(&self) -> Vec<DocId>
    fn neighbor_digest(&self) -> [u8; 32]
    fn state_digest(&self) -> [u8; 32]
    fn plant_residue(&self)
    fn inject_fault(&self, f: FaultSpec)
    fn reader(&self) -> Arc<dyn PrivilegedRead>
    fn foreign_key(&self) -> Vec<u8>
    fn gate(&self) -> Arc<dyn ReadGate>
    fn is_visible(&self, doc: DocId) -> bool
    fn direct_blocked_reads(&self) -> u64
}
```

- L1106 · privat · `fn digest(parts: impl Iterator<Item = Option<Vec<u8>>>) -> [u8; 32]`
- L1130 · pub · `pub fn mock_fixture(defect: Defect) -> MockLayerFixture`

## `crates/contextra-testkit/src/erasure_model.rs`

### L15 · struct · `DocRecord` · pub
```rust
pub struct DocRecord {
    pub key: String,
    pub body: Vec<u8>,
    pub embedding: Vec<u8>,
    pub terms: BTreeSet<String>,
}
```

### L28 · struct · `ObjRef` · pub
```rust
pub struct ObjRef {
    pub tenant: TenantId,
    pub name: String,
}
```

### L37 · enum · `Op` · pub
```rust
pub enum Op {
    Insert {
        tenant: TenantId,
        collection: String,
        doc: DocId,
        record: DocRecord,
    },
    Update {
        tenant: TenantId,
        collection: String,
        doc: DocId,
        record: DocRecord,
    },
    Delete {
        tenant: TenantId,
        collection: String,
        doc: DocId,
    },
    Link {
        obj: ObjRef,
        collection: String,
        doc: DocId,
    },
    Checkpoint {
        name: String,
    },
}
```

### L87 · enum · `Entry` · pub
```rust
pub enum Entry {
    Version {
        key: Vec<u8>,
        seq: u64,
        value: Option<Vec<u8>>,
    },
    Doc {
        tenant: TenantId,
        collection: String,
        doc: DocId,
        record: DocRecord,
    },
    Posting {
        tenant: TenantId,
        collection: String,
        term: String,
        doc: DocId,
    },
    Edge {
        obj: ObjRef,
        collection: String,
        doc: DocId,
    },
    Checkpoint {
        name: String,
        seq: u64,
        collections: BTreeSet<(TenantId, String)>,
    },
}
```

### L140 · type · `Inventory` · pub
```rust
pub type Inventory = BTreeSet<Entry>;
```

### L143 · trait · `SystemUnderTest`
```rust
pub trait SystemUnderTest {
    fn inventory(&self) -> Result<Inventory, String>;
    fn visible(&self, tenant: TenantId) -> Result<BTreeSet<(String, DocId)>, String>;
}
```

### L152 · struct · `ModelDiff` · pub
```rust
pub struct ModelDiff {
    pub missing: Inventory,
    pub unexpected: Inventory,
    pub notes: Vec<String>,
}
```

### L161 · impl · `std::fmt::Display for ModelDiff`
```rust
impl std::fmt::Display for ModelDiff {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L171 · impl · `std::error::Error for ModelDiff`
```rust
impl std::error::Error for ModelDiff {
}
```

- L174 · pub · `pub fn kv_key(tenant: TenantId, collection: &str, doc: DocId) -> Vec<u8>`
- L183 · privat · `fn doc_bytes(doc: DocId) -> [u8; 16]`
### L187 · type · `DocKey` · privat
```rust
type DocKey = (TenantId, String, DocId);
```

### L191 · struct · `ErasureModel` · pub
```rust
pub struct ErasureModel {
    kv: ReferenceModel,
    docs: BTreeMap<DocKey, DocRecord>,
    postings: BTreeMap<(TenantId, String, String), BTreeSet<DocId>>,
    graph: BTreeMap<ObjRef, BTreeSet<(String, DocId)>>,
    checkpoints: BTreeMap<String, (u64, BTreeSet<(TenantId, String)>)>,
    history_keys: BTreeMap<Vec<u8>, (DocKey, BTreeSet<String>)>,
}
```

### L201 · impl · `ErasureModel`
```rust
impl ErasureModel {
    pub fn new() -> Self
    fn unindex(&mut self, id: &DocKey) -> bool
    fn write(&mut self, id: DocKey, record: DocRecord)
    pub fn apply(&mut self, op: Op)
    pub fn erase(&mut self, target: &EraseTarget)
    pub fn expected_visible(&self, tenant: TenantId) -> BTreeSet<(String, DocId)>
    pub fn get_at_seq( &self, tenant: TenantId, collection: &str, doc: DocId, seq: u64, ) -> Option<Vec<u8>>
    pub fn seq(&self) -> u64
    pub fn inventory(&self) -> Inventory
    pub fn assert_matches<S: SystemUnderTest>(&self, sut: &S) -> Result<(), ModelDiff>
}
```


## `crates/contextra-testkit/src/fault_vfs.rs`

### L40 · struct · `FaultConfig` · pub
```rust
pub struct FaultConfig {
    pub fail_writes_after: Option<usize>,
    pub fail_syncs_after: Option<usize>,
    pub fail_reads_after: Option<usize>,
    pub fail_all: bool,
}
```

### L62 · struct · `FaultVfs` · pub
```rust
pub struct FaultVfs {
    files: Arc<RwLock<BTreeMap<PathBuf, Vec<u8>>>>,
    read_count: Arc<AtomicUsize>,
    write_count: Arc<AtomicUsize>,
    sync_count: Arc<AtomicUsize>,
    config: Arc<RwLock<FaultConfig>>,
    crashed: Arc<AtomicBool>,
}
```

### L77 · impl · `FaultVfs`
```rust
impl FaultVfs {
    pub fn new() -> Self
    pub fn set_config(&self, config: FaultConfig)
    pub fn trigger_crash(&self)
    pub fn reset_counters(&self)
    fn check_write_fault(&self) -> io::Result<()>
    fn check_read_fault(&self) -> io::Result<()>
    pub fn write_file(&self, path: &Path, data: &[u8]) -> io::Result<()>
    pub fn read_file(&self, path: &Path) -> io::Result<Vec<u8>>
    pub fn sync(&self) -> io::Result<()>
    pub fn write_count(&self) -> usize
    pub fn read_count(&self) -> usize
    pub fn sync_count(&self) -> usize
}
```

### L240 · impl · `contextra_ports::Vfs for FaultVfs`
```rust
impl contextra_ports::Vfs for FaultVfs {
    fn open( &self, path: &Path, options: &VfsOpenOptions, ) -> contextra_types::Result<Box<dyn VfsFile>>
    fn read(&self, path: &Path) -> contextra_types::Result<Vec<u8>>
    fn write_atomic(&self, path: &Path, data: &[u8]) -> contextra_types::Result<()>
    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> contextra_types::Result<()>
    fn create_dir_all(&self, path: &Path) -> contextra_types::Result<()>
    fn remove_file(&self, path: &Path) -> contextra_types::Result<()>
    fn rename(&self, from: &Path, to: &Path) -> contextra_types::Result<()>
    fn exists(&self, path: &Path) -> contextra_types::Result<bool>
    fn len(&self, path: &Path) -> contextra_types::Result<u64>
    fn list_dir(&self, path: &Path) -> contextra_types::Result<Vec<String>>
    fn sync_dir(&self, _path: &Path) -> contextra_types::Result<()>
}
```

### L363 · struct · `FaultVfsFile` · privat
```rust
struct FaultVfsFile {
    vfs: FaultVfs,
    path: PathBuf,
}
```

### L368 · impl · `VfsFile for FaultVfsFile`
```rust
impl VfsFile for FaultVfsFile {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize>
    fn write_at(&self, buf: &[u8], offset: u64) -> io::Result<usize>
    fn set_len(&self, len: u64) -> io::Result<()>
    fn len(&self) -> io::Result<u64>
    fn sync_data(&self) -> io::Result<()>
    fn sync_all(&self) -> io::Result<()>
}
```


## `crates/contextra-testkit/src/gates.rs`

### L13 · struct · `AlwaysOpenGate` · pub
```rust
pub struct AlwaysOpenGate;
```

### L15 · impl · `ReadGate for AlwaysOpenGate`
```rust
impl ReadGate for AlwaysOpenGate {
    fn is_active(&self) -> bool
    fn epoch(&self) -> u64
    fn check(&self, _raw_key: &[u8]) -> GateDecision
    fn check_version(&self, _raw_key: &[u8], _version_seq: Seq) -> GateDecision
    fn check_prefix(&self, _prefix: &[u8]) -> RangeGate
    fn discard_rule(&self, _raw_key: &[u8], _version_seq: Seq) -> DiscardRule
    fn check_doc(&self, _tenant: TenantId, _collection: &str, _doc: DocId) -> GateDecision
    fn gated_seq(&self, _raw_key: &[u8]) -> Option<Seq>
}
```

### L44 · struct · `AlwaysRestrictedGate` · pub
```rust
pub struct AlwaysRestrictedGate;
```

### L46 · impl · `ReadGate for AlwaysRestrictedGate`
```rust
impl ReadGate for AlwaysRestrictedGate {
    fn is_active(&self) -> bool
    fn epoch(&self) -> u64
    fn check(&self, _raw_key: &[u8]) -> GateDecision
    fn check_version(&self, _raw_key: &[u8], _version_seq: Seq) -> GateDecision
    fn check_prefix(&self, _prefix: &[u8]) -> RangeGate
    fn discard_rule(&self, _raw_key: &[u8], _version_seq: Seq) -> DiscardRule
    fn check_doc(&self, _tenant: TenantId, _collection: &str, _doc: DocId) -> GateDecision
    fn gated_seq(&self, _raw_key: &[u8]) -> Option<Seq>
}
```

### L76 · enum · `GateCall` · pub
```rust
pub enum GateCall {
    IsActive,
    Epoch,
    Check(Vec<u8>),
    CheckVersion(Vec<u8>, Seq),
    CheckPrefix(Vec<u8>),
    DiscardRule(Vec<u8>, Seq),
    CheckDoc(TenantId, String, DocId),
    GatedSeq(Vec<u8>),
}
```

### L97 · struct · `RecordingGate` · pub
```rust
pub struct RecordingGate {
    inner: Arc<dyn ReadGate>,
    calls: Arc<Mutex<Vec<GateCall>>>,
}
```

### L102 · impl · `RecordingGate`
```rust
impl RecordingGate {
    pub fn new(inner: Arc<dyn ReadGate>) -> Self
    pub fn calls(&self) -> Vec<GateCall>
    fn record(&self, call: GateCall)
}
```

### L121 · impl · `ReadGate for RecordingGate`
```rust
impl ReadGate for RecordingGate {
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


## `crates/contextra-testkit/src/in_memory_graph.rs`

### L23 · enum · `StagedGraphOp` · privat
```rust
enum StagedGraphOp {
    AddEntity(Entity),
    AddEdge(Edge),
    RemoveEdge { from: EntityId, to: EntityId },
}
```

### L33 · type · `EntityMap` · privat
```rust
type EntityMap = BTreeMap<EntityId, Entity>;
```

### L35 · type · `EdgeMap` · privat
```rust
type EdgeMap = BTreeMap<(EntityId, EntityId), Edge>;
```

### L37 · type · `StagedGraphTxMap` · privat
```rust
type StagedGraphTxMap = BTreeMap<TxId, Vec<StagedGraphOp>>;
```

### L48 · struct · `InMemoryGraphIndex` · pub
```rust
pub struct InMemoryGraphIndex {
    entities: Arc<RwLock<EntityMap>>,
    edges: Arc<RwLock<EdgeMap>>,
    staged: Arc<RwLock<StagedGraphTxMap>>,
    last_tx: Arc<RwLock<TxId>>,
}
```

### L55 · impl · `Default for InMemoryGraphIndex`
```rust
impl Default for InMemoryGraphIndex {
    fn default() -> Self
}
```

### L66 · impl · `InMemoryGraphIndex`
```rust
impl InMemoryGraphIndex {
    pub fn new() -> Self
    pub fn from_parts(entities: &[Entity], edges: &[Edge]) -> Self
    pub fn add_entity(&self, tx: TxId, entity: Entity)
    pub fn add_edge(&self, tx: TxId, edge: Edge)
    pub fn remove_edge(&self, tx: TxId, from: EntityId, to: EntityId)
    fn stage(&self, tx: TxId, op: StagedGraphOp)
    pub fn commit(&self, tx: TxId)
    pub fn rollback(&self, tx: TxId)
    pub fn last_tx_id(&self) -> TxId
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn neighbors(&self, start_node: EntityId) -> Vec<EntityId>
    pub fn traverse(&self, start_node: EntityId, max_hops: usize) -> Vec<(EntityId, f32)>
    fn traverse_scoped( &self, start_node: EntityId, max_hops: usize, scope: &dyn SourceScope, ) -> Vec<(EntityId, f32)>
    fn page_rank( &self, seeds: &[EntityId], config: &PprConfig, scope: &dyn SourceScope, ) -> Vec<(EntityId, f32)>
}
```

### L272 · impl · `GraphIndex for InMemoryGraphIndex`
```rust
impl GraphIndex for InMemoryGraphIndex {
    fn traverse_at( &self, start_node: EntityId, max_hops: usize, scope: &dyn SourceScope, ) -> Result<Vec<(EntityId, f32)>>
    fn personalized_page_rank_at( &self, seed_nodes: &[EntityId], config: &PprConfig, scope: &dyn SourceScope, ) -> Result<Vec<(EntityId, f32)>>
    fn stats(&self) -> Result<GraphIndexStats>
}
```


## `crates/contextra-testkit/src/in_memory_store.rs`

### L39 · enum · `StagedOp` · privat
```rust
enum StagedOp {
    Put(Vec<u8>),
    Delete,
}
```

### L47 · type · `StoreDataMap` · privat
```rust
type StoreDataMap = BTreeMap<Vec<u8>, (Vec<u8>, u64)>;
```

### L49 · type · `StagedTxMap` · privat
```rust
type StagedTxMap = BTreeMap<TxId, BTreeMap<Vec<u8>, StagedOp>>;
```

### L64 · struct · `InMemoryStorageEngine` · pub
```rust
pub struct InMemoryStorageEngine {
    data: Arc<RwLock<StoreDataMap>>,
    staged: Arc<RwLock<StagedTxMap>>,
    seq: Arc<AtomicU64>,
    last_tx: Arc<RwLock<TxId>>,
}
```

### L75 · impl · `Default for InMemoryStorageEngine`
```rust
impl Default for InMemoryStorageEngine {
    fn default() -> Self
}
```

### L86 · impl · `InMemoryStorageEngine`
```rust
impl InMemoryStorageEngine {
    pub fn new() -> Self
}
```

### L95 · impl · `StorageEngine for InMemoryStorageEngine`
```rust
impl StorageEngine for InMemoryStorageEngine {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn get_at_seq<'a>(&'a self, key: &'a [u8], seq: u64) -> BoxFuture<'a, Result<Option<Bytes>>>
    fn put<'a>(&'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>>
    fn put_if_absent<'a>( &'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8], ) -> BoxFuture<'a, Result<bool>>
    fn delete<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>>
    fn commit<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn rollback<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn rollback_to_tx<'a>(&'a self, _tx_id: TxId) -> BoxFuture<'a, Result<()>>
    fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>>
    fn stats<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>>
    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>>
    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>>
    fn pin_checkpoint<'a>(&'a self, _seq_no: u64) -> BoxFuture<'a, Result<()>>
    fn unpin_checkpoint<'a>(&'a self, _seq_no: u64) -> BoxFuture<'a, Result<()>>
    fn scan_prefix<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<(Bytes, Bytes)>>>
    fn scan_prefix_at<'a>( &'a self, prefix: &'a [u8], seq_no: u64, ) -> BoxFuture<'a, Result<Vec<(Bytes, Bytes)>>>
    fn scan<'a>( &'a self, start: std::ops::Bound<&'a [u8]>, end: std::ops::Bound<&'a [u8]>, limit: Option<usize>, ) -> BoxFuture<'a, Result<Vec<(Bytes, Bytes)>>>
}
```


## `crates/contextra-testkit/src/in_memory_text.rs`

### L24 · enum · `StagedTextOp` · privat
```rust
enum StagedTextOp {
    Insert(String),
    Delete,
}
```

### L32 · type · `TextMap` · privat
```rust
type TextMap = BTreeMap<DocId, String>;
```

### L34 · type · `StagedTextTxMap` · privat
```rust
type StagedTextTxMap = BTreeMap<TxId, BTreeMap<DocId, StagedTextOp>>;
```

### L42 · struct · `InMemoryTextIndex` · pub
```rust
pub struct InMemoryTextIndex {
    data: Arc<RwLock<TextMap>>,
    staged: Arc<RwLock<StagedTextTxMap>>,
    last_tx: Arc<RwLock<TxId>>,
}
```

### L51 · impl · `Default for InMemoryTextIndex`
```rust
impl Default for InMemoryTextIndex {
    fn default() -> Self
}
```

### L61 · impl · `InMemoryTextIndex`
```rust
impl InMemoryTextIndex {
    pub fn new() -> Self
    fn normalize_term(term: &str) -> String
}
```

### L80 · impl · `TextIndexUnderTest for InMemoryTextIndex`
```rust
impl TextIndexUnderTest for InMemoryTextIndex {
    fn insert(&self, tx: TxId, id: DocId, text: &str) -> Result<()>
    fn delete(&self, tx: TxId, id: DocId) -> Result<()>
    fn commit(&self, tx: TxId) -> Result<()>
    fn rollback(&self, tx: TxId) -> Result<()>
    fn rollback_to_tx(&self, _tx_id: TxId) -> Result<()>
    fn last_tx_id(&self) -> Result<TxId>
    fn search(&self, query: &str, k: usize) -> Result<Vec<ScoredDocument>>
    fn len(&self) -> usize
    fn stats(&self) -> Result<TextIndexStats>
}
```


## `crates/contextra-testkit/src/in_memory_vector.rs`

### L29 · enum · `StagedVectorOp` · privat
```rust
enum StagedVectorOp {
    Insert(Vec<f32>),
    Delete,
}
```

### L37 · type · `VectorMap` · privat
```rust
type VectorMap = BTreeMap<DocId, Vec<f32>>;
```

### L39 · type · `StagedVectorTxMap` · privat
```rust
type StagedVectorTxMap = BTreeMap<TxId, BTreeMap<DocId, StagedVectorOp>>;
```

### L52 · struct · `InMemoryVectorIndex` · pub
```rust
pub struct InMemoryVectorIndex {
    dim: usize,
    data: Arc<RwLock<VectorMap>>,
    staged: Arc<RwLock<StagedVectorTxMap>>,
    last_tx: Arc<RwLock<TxId>>,
}
```

### L63 · impl · `InMemoryVectorIndex`
```rust
impl InMemoryVectorIndex {
    pub fn new(dim: usize) -> Self
}
```

### L77 · impl · `VectorIndexUnderTest for InMemoryVectorIndex`
```rust
impl VectorIndexUnderTest for InMemoryVectorIndex {
    fn insert(&self, tx: TxId, id: DocId, embedding: &[f32]) -> Result<()>
    fn delete(&self, tx: TxId, id: DocId) -> Result<()>
    fn commit(&self, tx: TxId) -> Result<()>
    fn rollback(&self, tx: TxId) -> Result<()>
    fn rollback_to_tx(&self, _tx_id: TxId) -> Result<()>
    fn last_tx_id(&self) -> Result<TxId>
    fn all_doc_ids(&self) -> Result<Vec<DocId>>
    fn search(&self, query: &[f32], k: usize) -> Result<Vec<ScoredDocument>>
    fn len(&self) -> usize
    fn stats(&self) -> Result<VectorIndexStats>
}
```


## `crates/contextra-testkit/src/index_api.rs`

### L17 · trait · `TextIndexUnderTest`
```rust
pub trait TextIndexUnderTest {
    fn insert(&self, tx: TxId, id: DocId, text: &str) -> Result<()>;
    fn delete(&self, tx: TxId, id: DocId) -> Result<()>;
    fn commit(&self, tx: TxId) -> Result<()>;
    fn rollback(&self, tx: TxId) -> Result<()>;
    fn rollback_to_tx(&self, tx_id: TxId) -> Result<()>;
    fn last_tx_id(&self) -> Result<TxId>;
    fn search(&self, query: &str, k: usize) -> Result<Vec<ScoredDocument>>;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool
    fn stats(&self) -> Result<TextIndexStats>;
}
```

### L68 · trait · `VectorIndexUnderTest`
```rust
pub trait VectorIndexUnderTest {
    fn insert(&self, tx: TxId, id: DocId, embedding: &[f32]) -> Result<()>;
    fn delete(&self, tx: TxId, id: DocId) -> Result<()>;
    fn commit(&self, tx: TxId) -> Result<()>;
    fn rollback(&self, tx: TxId) -> Result<()>;
    fn rollback_to_tx(&self, tx_id: TxId) -> Result<()>;
    fn last_tx_id(&self) -> Result<TxId>;
    fn all_doc_ids(&self) -> Result<Vec<DocId>>;
    fn search(&self, query: &[f32], k: usize) -> Result<Vec<ScoredDocument>>;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool
    fn stats(&self) -> Result<VectorIndexStats>;
}
```


## `crates/contextra-testkit/src/lib.rs`

- L147 · pub · `pub fn mint_witness_for_tests( layer: impl Into<contextra_ports::scanner::WitnessLayer>, scanned: u64, remaining: u64, technique: contextra_ports::scanner::ScanTechnique, ) -> contextra_types::Result<contextra_ports::scanner::LayerWitness>`
### L155 · struct · `SyntheticScanner` · privat
```rust
struct SyntheticScanner {
    layer: WitnessLayer,
    scanned: u64,
    remaining: u64,
}
```

### L161 · impl · `LayerScanner for SyntheticScanner`
```rust
impl LayerScanner for SyntheticScanner {
    fn layer(&self) -> WitnessLayer
    fn scan_units( &self, session: &mut ScanSession, _ctx: &contextra_types::RequestContext, _scope: &contextra_ports::erasure::ResolvedScope, ) -> contextra_types::Result<()>
}
```


## `crates/contextra-testkit/src/manual_clock.rs`

### L41 · struct · `ManualClock` · pub
```rust
pub struct ManualClock {
    nanos: AtomicU64,
}
```

### L46 · impl · `Default for ManualClock`
```rust
impl Default for ManualClock {
    fn default() -> Self
}
```

### L54 · impl · `ManualClock`
```rust
impl ManualClock {
    pub fn new(initial_nanos: u64) -> Self
    pub fn advance(&self, duration: Duration)
    pub fn set_nanos(&self, nanos: u64)
    pub fn now_nanos(&self) -> u64
    pub fn now_secs_f64(&self) -> f64
    pub fn now_system_time(&self) -> SystemTime
}
```

### L113 · impl · `Clock for ManualClock`
```rust
impl Clock for ManualClock {
    fn now_unix_nanos(&self) -> u64
    fn monotonic_nanos(&self) -> u64
}
```


## `crates/contextra-testkit/src/mocks.rs`

### L35 · struct · `MockEmbedder` · pub
```rust
pub struct MockEmbedder {
    pub dim: usize,
    pub fixed_output: Option<Vec<f32>>,
}
```

### L42 · impl · `MockEmbedder`
```rust
impl MockEmbedder {
    pub fn new(dim: usize) -> Self
    pub fn with_fixed_output(fixed_output: Vec<f32>) -> Self
}
```

### L68 · impl · `EmbeddingProvider for MockEmbedder`
```rust
impl EmbeddingProvider for MockEmbedder {
    fn provider_name(&self) -> &str
    fn embed<'a>(&'a self, _text: &'a str) -> BoxFuture<'a, Result<Vec<f32>, EmbeddingError>>
    fn embedding_dim(&self) -> usize
}
```

### L100 · enum · `MetricEvent` · pub
```rust
pub enum MetricEvent {
    Counter {
        name: String,
        value: u64,
        labels: Vec<(String, String)>,
    },
    Gauge {
        name: String,
        value: f64,
        labels: Vec<(String, String)>,
    },
    Histogram {
        name: String,
        value: f64,
        labels: Vec<(String, String)>,
    },
}
```

### L136 · struct · `TestMetricsSink` · pub
```rust
pub struct TestMetricsSink {
    events: std::sync::Arc<std::sync::Mutex<Vec<MetricEvent>>>,
}
```

### L141 · impl · `TestMetricsSink`
```rust
impl TestMetricsSink {
    pub fn new() -> Self
    pub fn events(&self) -> Vec<MetricEvent>
    pub fn clear(&self)
}
```

### L170 · impl · `MetricsSink for TestMetricsSink`
```rust
impl MetricsSink for TestMetricsSink {
    fn record_counter(&self, name: &str, value: u64, labels: &[(&str, &str)])
    fn record_gauge(&self, name: &str, value: f64, labels: &[(&str, &str)])
    fn record_histogram(&self, name: &str, value: f64, labels: &[(&str, &str)])
}
```


## `crates/contextra-testkit/src/reference_model.rs`

### L31 · enum · `RefOp` · pub
```rust
pub enum RefOp {
    Put { key: Vec<u8>, value: Vec<u8> },
    Delete { key: Vec<u8> },
}
```

### L50 · struct · `ReferenceModel` · pub
```rust
pub struct ReferenceModel {
    #[allow(clippy::type_complexity)]
    history: BTreeMap<Vec<u8>, Vec<(u64, Option<Vec<u8>>)>>,
    pending_writes: Vec<RefOp>,
    current_seq: u64,
}
```

### L60 · impl · `ReferenceModel`
```rust
impl ReferenceModel {
    pub fn new() -> Self
    pub fn put(&mut self, key: &[u8], value: &[u8])
    pub fn delete(&mut self, key: &[u8])
    pub fn rollback(&mut self)
    pub fn commit(&mut self) -> u64
    pub fn commit_batch(&mut self, ops: Vec<RefOp>) -> u64
    pub fn snapshot_seq(&self) -> u64
    pub fn get_at(&self, key: &[u8], seq: u64) -> Option<Vec<u8>>
    pub fn scan_prefix_at(&self, prefix: &[u8], seq: u64) -> Vec<(Vec<u8>, Vec<u8>)>
    pub fn scan_range_at( &self, start: Bound<&[u8]>, end: Bound<&[u8]>, seq: u64, ) -> Vec<(Vec<u8>, Vec<u8>)>
    pub fn get_latest(&self, key: &[u8]) -> Option<Vec<u8>>
    pub fn scan_prefix_latest(&self, prefix: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)>
    pub fn snapshot_map_at(&self, seq: u64) -> BTreeMap<Vec<u8>, Vec<u8>>
    pub fn erase_key(&mut self, key: &[u8])
    pub fn versions(&self) -> impl Iterator<Item = (&[u8], u64, Option<&[u8]>)>
}
```


