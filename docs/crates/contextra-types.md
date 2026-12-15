# Crate `contextra-types`

- Ring: Ring 0 · Reife: beta · Pfad: `crates/contextra-types`
- Items: 514 (struct 72, enum 37, union 0, trait 1, type 6, impl 117, fn 281)

## `crates/contextra-types/src/codec.rs`

### L18 · enum · `CodecFault` · pub
```rust
pub enum CodecFault {
    #[error("abgeschnitten: {need} Byte benötigt, {have} vorhanden")]
    Truncated {
        need: usize,
        have: usize,
    },
    #[error("CRC-Prüfsumme passt nicht")]
    CrcMismatch,
    #[error("Länge passt nicht in das Längenpräfix")]
    Overflow,
    #[error("Text ist kein gültiges UTF-8")]
    InvalidUtf8,
}
```

### L40 · struct · `ByteReader` · pub
```rust
pub struct ByteReader<'a> {
    rest: &'a [u8],
}
```

### L44 · impl · `<'a> ByteReader<'a>`
```rust
impl<'a> ByteReader<'a> {
    pub fn new(buf: &'a [u8]) -> Self
    pub fn remaining(&self) -> usize
    pub fn bytes(&mut self, n: usize) -> Result<&'a [u8], CodecFault>
    fn array<const N: usize>(&mut self) -> Result<[u8; N], CodecFault>
    pub fn u8(&mut self) -> Result<u8, CodecFault>
    pub fn u16_le(&mut self) -> Result<u16, CodecFault>
    pub fn u32_le(&mut self) -> Result<u32, CodecFault>
    pub fn u64_le(&mut self) -> Result<u64, CodecFault>
    pub fn str_u16(&mut self) -> Result<&'a str, CodecFault>
    pub fn bytes_u32(&mut self) -> Result<&'a [u8], CodecFault>
}
```

### L143 · struct · `ByteWriter` · pub
```rust
pub struct ByteWriter {
    buf: Vec<u8>,
}
```

### L147 · impl · `ByteWriter`
```rust
impl ByteWriter {
    pub fn new() -> Self
    pub fn with_capacity(capacity: usize) -> Self
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn bytes(&mut self, raw: &[u8])
    pub fn u8(&mut self, v: u8)
    pub fn u16_le(&mut self, v: u16)
    pub fn u32_le(&mut self, v: u32)
    pub fn u64_le(&mut self, v: u64)
    pub fn str_u16(&mut self, text: &str) -> Result<(), CodecFault>
    pub fn bytes_u32(&mut self, raw: &[u8]) -> Result<(), CodecFault>
    pub fn into_vec(self) -> Vec<u8>
}
```

- L227 · pub · `pub fn seal_crc(body: &[u8]) -> Vec<u8>`
- L239 · pub · `pub fn open_crc(framed: &[u8]) -> Result<&[u8], CodecFault>`

## `crates/contextra-types/src/durability.rs`

### L10 · enum · `DurabilityMode` · pub
```rust
pub enum DurabilityMode {
    #[default]
    Synced,
    Buffered,
    MemoryOnly,
}
```

### L20 · impl · `DurabilityMode`
```rust
impl DurabilityMode {
    pub const fn survives_power_loss(self) -> bool
}
```

### L27 · impl · `std::fmt::Display for DurabilityMode`
```rust
impl std::fmt::Display for DurabilityMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```


## `crates/contextra-types/src/erasure.rs`

### L28 · enum · `TargetKind` · pub
```rust
pub enum TargetKind {
    Document,
    Subject,
    Collection,
    Tenant,
    DocumentReplace,
    Superseded,
}
```

### L43 · impl · `fmt::Display for TargetKind`
```rust
impl fmt::Display for TargetKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L61 · enum · `EraseTarget` · pub
```rust
pub enum EraseTarget {
    Document {
        tenant: TenantId,
        collection: String,
        key: String,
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

### L85 · impl · `fmt::Debug for EraseTarget`
```rust
impl fmt::Debug for EraseTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

- L107 · privat · `fn validate_collection_name(collection: &str) -> Result<(), ErasureError>`
- L131 · privat · `fn validate_doc_key(key: &str) -> Result<(), ErasureError>`
- L150 · privat · `fn push_len_prefixed_str(buf: &mut Vec<u8>, s: &str)`
### L156 · impl · `EraseTarget`
```rust
impl EraseTarget {
    pub fn kind(&self) -> TargetKind
    pub fn tenant(&self) -> TenantId
    pub fn validate(&self) -> Result<(), ErasureError>
    pub fn canonical_bytes(&self) -> Vec<u8>
    pub fn target_hash(&self, key: &[u8; 32]) -> [u8; 32]
}
```

### L251 · enum · `ErasureReason` · pub
```rust
pub enum ErasureReason {
    UserRequest,
    LegalRequest,
    RetentionExpiry,
    OperatorAction,
    TenantOffboarding,
}
```

### L266 · enum · `ReinsertPolicy` · pub
```rust
pub enum ReinsertPolicy {
    #[default]
    Deny,
    AllowAfterSealed,
}
```

### L276 · enum · `AwaitLevel` · pub
```rust
pub enum AwaitLevel {
    Accepted,
    #[default]
    Gated,
    Purged,
}
```

### L288 · struct · `ErasurePolicy` · pub
```rust
pub struct ErasurePolicy {
    pub reinsert: ReinsertPolicy,
    pub sla_secs: u64,
    pub allow_g2_unavailable: bool,
}
```

### L301 · struct · `Guarantee` · pub
```rust
pub struct Guarantee {
    pub gated: bool,
    pub purged: bool,
    pub crypto_erased: bool,
}
```

### L310 · impl · `Guarantee`
```rust
impl Guarantee {
    pub const fn new(gated: bool, purged: bool, crypto_erased: bool) -> Result<Self, ErasureError>
    pub const fn meet(self, o: Self) -> Self
    pub fn label(&self) -> &'static str
}
```

### L364 · enum · `ErasureException` · pub
```rust
pub enum ErasureException {
    OutOfScopeExternalCopies,
    LegalHold {
        checkpoint: String,
    },
    NotMeasured {
        layer: String,
    },
    FeatureDisabled {
        layer: String,
    },
    Unprovenanced {
        objects: u64,
    },
    OverlappingSnapshotPinned {
        min_seq: u64,
    },
}
```

### L397 · enum · `ErasureState` · pub
```rust
pub enum ErasureState {
    Requested,
    Planned,
    Gating,
    Gated,
    KeysDestroying,
    Purging,
    Verifying,
    Sealed,
    Completed,
    Failed {
        layer: Option<String>,
        attempt: u32,
    },
    Quarantined {
        layer: String,
    },
}
```

### L430 · impl · `ErasureState`
```rust
impl ErasureState {
    pub fn can_transition_to(&self, next: &ErasureState) -> bool
    pub fn reached(&self) -> Guarantee
    pub fn is_terminal(&self) -> bool
    pub fn gate_active(&self) -> bool
}
```

### L503 · enum · `LayerState` · pub
```rust
pub enum LayerState {
    Pending,
    Gated,
    Purging,
    Purged,
    Verified,
    Failed,
    Quarantined,
}
```

### L522 · struct · `LayerStatus` · pub
```rust
pub struct LayerStatus {
    pub layer: String,
    pub state: LayerState,
    pub attempt: u32,
    pub remaining: Option<u64>,
}
```

### L535 · struct · `ErasureStatus` · pub
```rust
pub struct ErasureStatus {
    pub id: ErasureId,
    pub state: ErasureState,
    pub reached: Guarantee,
    pub layers: Vec<LayerStatus>,
    pub exceptions: Vec<ErasureException>,
    pub requested_at: u64,
    pub gated_at: Option<u64>,
    pub sealed_at: Option<u64>,
}
```

### L556 · struct · `Cursor` · pub
```rust
pub struct Cursor(Vec<u8>);
```

### L558 · impl · `Cursor`
```rust
impl Cursor {
    pub fn new(b: Vec<u8>) -> Result<Self, ErasureError>
    pub fn as_bytes(&self) -> &[u8]
}
```

### L584 · struct · `LayerProgress` · pub
```rust
pub struct LayerProgress {
    pub cursor: Option<Cursor>,
    pub units_done: u64,
    pub bytes_freed: u64,
}
```

### L595 · enum · `LayerErrorKind` · pub
```rust
pub enum LayerErrorKind {
    Retryable,
    Permanent,
    Poisoned,
    ScopeViolation,
    Cancelled,
}
```

### L611 · enum · `ErasureError` · pub
```rust
pub enum ErasureError {
    #[error("invalid erase target: {0}")]
    InvalidTarget(&'static str),
    #[error("invalid cursor")]
    InvalidCursor,
    #[error("erasure id reused with different plan")]
    IdempotencyConflict,
    #[error("scope ambiguous (key collision)")]
    ScopeAmbiguous,
    #[error("tenant isolation violated")]
    TenantViolation,
    #[error("unknown erasure id")]
    NotFound,
    #[error("invalid state transition")]
    InvalidTransition,
    #[error("erasure journal poisoned")]
    JournalPoisoned,
    #[error("too many active erasure jobs ({active})")]
    Busy {
        active: u32,
    },
    #[error("insufficient space: need {needed}, have {available}")]
    InsufficientSpace {
        needed: u64,
        available: u64,
    },
    #[error("layer {layer} failed ({kind:?})")]
    Layer {
        layer: String,
        kind: LayerErrorKind,
    },
    #[error("cancelled")]
    Cancelled,
    #[error("io: {0}")]
    Io(String),
}
```

### L666 · impl · `ErasureError`
```rust
impl ErasureError {
    pub fn kind(&self) -> LayerErrorKind
}
```

### L687 · impl · `From<ErasureError> for ContextraError`
```rust
impl From<ErasureError> for ContextraError {
    fn from(err: ErasureError) -> Self
}
```


## `crates/contextra-types/src/error.rs`

### L34 · enum · `HnswDeletionError` · pub
```rust
pub enum HnswDeletionError {
    #[error("Node for doc_id {0:?} not found in HNSW index")]
    NodeNotFound(DocId),
    #[error("Graph repair resulted in disconnected component for node {0:?}")]
    DisconnectedComponent(DocId),
    #[error("Verification failed: {remaining_pointers} remaining ghost pointers found")]
    VerificationFailed {
        remaining_pointers: usize,
    },
}
```

### L57 · struct · `StepId` · pub
```rust
pub struct StepId(pub u64);
```

### L59 · impl · `StepId`
```rust
impl StepId {
    pub const fn new(id: u64) -> Self
    pub const fn inner(self) -> u64
}
```

### L71 · impl · `std::fmt::Display for StepId`
```rust
impl std::fmt::Display for StepId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L77 · impl · `From<u64> for StepId`
```rust
impl From<u64> for StepId {
    fn from(id: u64) -> Self
}
```

### L86 · enum · `CacheDirective` · pub
```rust
pub enum CacheDirective {
    Pin {
        ttl: Option<std::time::Duration>,
    },
    NeverCache,
    Auto,
    ReleaseAfterStep {
        step_id: StepId,
    },
}
```

### L103 · impl · `Default for CacheDirective`
```rust
impl Default for CacheDirective {
    fn default() -> Self
}
```

### L112 · enum · `PoisonCauseKind` · pub
```rust
pub enum PoisonCauseKind {
    FsyncFailed,
    WriteFailed,
    TruncateFailed,
    #[deprecated(note = "D-92: WAL-HMAC-Kette entfernt; wird nicht mehr erzeugt")]
    HmacChainDiverged,
    TornWrite,
    ApplyInvariantViolated,
}
```

### L135 · struct · `WalCorruptionDetail` · pub
```rust
pub struct WalCorruptionDetail {
    pub segment: u32,
    pub offset: u64,
    pub reason: Box<str>,
}
```

### L146 · struct · `SegmentCorruptDetail` · pub
```rust
pub struct SegmentCorruptDetail {
    pub file: Box<str>,
    pub block: u32,
    pub reason: Box<str>,
}
```

### L157 · struct · `ChecksumMismatchDetail` · pub
```rust
pub struct ChecksumMismatchDetail {
    pub path: String,
    pub block_id: u64,
}
```

### L166 · struct · `TimeoutDetail` · pub
```rust
pub struct TimeoutDetail {
    pub operation: String,
    pub timeout_ms: u64,
}
```

### L175 · struct · `CapabilityUnsupportedDetail` · pub
```rust
pub struct CapabilityUnsupportedDetail {
    pub capability: String,
    pub reason: String,
}
```

### L184 · struct · `LimitExceededDetail` · pub
```rust
pub struct LimitExceededDetail {
    pub limit: usize,
    pub context: String,
}
```

### L193 · struct · `ModelLoadDetail` · pub
```rust
pub struct ModelLoadDetail {
    pub path: String,
    pub reason: String,
}
```

### L202 · struct · `OrphanedVectorReferenceDetail` · pub
```rust
pub struct OrphanedVectorReferenceDetail {
    pub doc_id: String,
    pub index_id: String,
}
```

### L211 · struct · `WalTruncationDetectedDetail` · pub
```rust
pub struct WalTruncationDetectedDetail {
    pub expected_hmac: [u8; 32],
    pub actual_hmac: [u8; 32],
}
```

### L220 · struct · `CrossDeviceLinkDetail` · pub
```rust
pub struct CrossDeviceLinkDetail {
    pub source_path: String,
    pub target_path: String,
}
```

### L229 · struct · `ModelMismatchDetail` · pub
```rust
pub struct ModelMismatchDetail {
    pub collection: String,
    pub stored: String,
    pub offered: String,
}
```

### L241 · enum · `FsClass` · pub
```rust
pub enum FsClass {
    Local,
    CowWithHint,
    Network,
    Fuse,
    CloudSync,
    FatExfat,
    Unknown,
}
```

### L258 · impl · `FsClass`
```rust
impl FsClass {
    pub const fn is_rejected(self) -> bool
    pub const fn is_cow_hint(self) -> bool
}
```

### L277 · struct · `WalTailAmbiguousDetail` · pub
```rust
pub struct WalTailAmbiguousDetail {
    pub segment: u32,
    pub offset: u64,
    pub reason: Box<str>,
}
```

### L288 · type · `Result` · pub
```rust
pub type Result<T> = std::result::Result<T, ContextraError>;
```

### L302 · enum · `ContextraError` · pub
```rust
pub enum ContextraError {
    #[error("Internal error: {0}")]
    Internal(Box<str>),
    #[error("Invalid input: {0}")]
    InvalidInput(Box<str>),
    #[error("Not found: {0}")]
    NotFound(Box<str>),
    #[error("Policy violation: {0}")]
    PolicyViolation(Box<str>),
    #[error("Storage error: {0}")]
    Storage(Box<str>),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("WAL corruption detected in segment {} at offset {}: {}", .0.segment, .0.offset, .0.reason)]
    WalCorruption(Box<WalCorruptionDetail>),
    #[error("Checksum mismatch: file={}, block={}", .0.path, .0.block_id)]
    ChecksumMismatch(Box<ChecksumMismatchDetail>),
    #[error("Transaction error: {0}")]
    Transaction(Box<str>),
    #[error("Transaction {tx_id} timed out after {elapsed_ms}ms")]
    TransactionTimeout {
        tx_id: u64,
        elapsed_ms: u64,
    },
    #[error("Conflict: {0}")]
    Conflict(Box<str>),
    #[error("Invalid sequence number: {0}")]
    InvalidSequenceNumber(u64),
    #[error("Index error: {0}")]
    Index(Box<str>),
    #[error("Embedding dimension mismatch: expected {expected}, got {got}")]
    EmbeddingDimensionMismatch {
        expected: usize,
        got: usize,
    },
    #[deprecated(
        since = "0.1.0",
        note = "Indexspezifische Fehler gehören in das Crate contextra-vector"
    )]
    #[error("HNSW graph connectivity degraded: {deleted_ratio:.1}% deleted nodes")]
    HnswConnectivityDegraded {
        deleted_ratio: f64,
    },
    #[error("Text engine error: {0}")]
    Text(Box<str>),
    #[error("Memory budget exceeded: {used_mb}MB / {limit_mb}MB")]
    MemoryBudgetExceeded {
        used_mb: u64,
        limit_mb: u64,
    },
    #[error("Sandbox error: {0}")]
    Sandbox(Box<str>),
    #[error("Memory limit exceeded in sandbox: {0}")]
    MemoryLimitExceeded(Box<str>),
    #[error("Timeout exceeded in sandbox: {0}")]
    SandboxTimeout(Box<str>),
    #[error("Operation timed out: {} (limit: {}ms)", .0.operation, .0.timeout_ms)]
    Timeout(Box<TimeoutDetail>),
    #[error("Serialization error: {0}")]
    Serialization(Box<str>),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Crypto error: {0}")]
    Crypto(Box<str>),
    #[error("Checkpoint not found")]
    CheckpointNotFound,
    #[error("Cluster error: {0}")]
    Cluster(Box<str>),
    #[error("Parse error: {0}")]
    ParseError(Box<str>),
    #[error("Capability unsupported: {} - {}", .0.capability, .0.reason)]
    CapabilityUnsupported(Box<CapabilityUnsupportedDetail>),
    #[error("Snapshot unsupported for signal/strategy: {0}")]
    SnapshotUnsupportedForSignal(Box<str>),
    #[error("Stale read / OCC conflict: {0}")]
    StaleRead(Box<str>),
    #[error("Limit exceeded: {} (limit: {})", .0.context, .0.limit)]
    LimitExceeded(Box<LimitExceededDetail>),
    #[error("Model load error for {}: {}", .0.path, .0.reason)]
    ModelLoad(Box<ModelLoadDetail>),
    #[error("Orphaned vector reference: index_id={} -> doc_id={}", .0.index_id, .0.doc_id)]
    OrphanedVectorReference(Box<OrphanedVectorReferenceDetail>),
    #[error("Group commit timed out for transaction {tx_id}")]
    CommitTimeout {
        tx_id: u64,
    },
    #[error("KV delete mode configuration error: {0}")]
    KvDeleteModeConfig(&'static str),
    #[error("KV quantization error: {0}")]
    KvQuantization(Box<str>),
    #[error("Durability configuration error: {0}")]
    DurabilityConfig(Box<str>),
    #[error("Plugin error: {0}")]
    Plugin(Box<str>),
    #[deprecated(
        since = "0.1.0",
        note = "Indexspezifische Fehler gehören in das Crate contextra-vector"
    )]
    #[error("graph repair failed: {0}")]
    GraphRepairFailed(#[source] Box<HnswDeletionError>),
    #[error("WAL truncation attack detected: expected tail HMAC {:?}, actual tail HMAC {:?}", .0.expected_hmac, .0.actual_hmac)]
    WalTruncationDetected(Box<WalTruncationDetectedDetail>),
    #[error("Cross-device link failed: cannot hard link '{}' to '{}' across distinct filesystems/mounts", .0.source_path, .0.target_path)]
    CrossDeviceLink(Box<CrossDeviceLinkDetail>),
    #[error("Operation rejected: target is subject to erasure")]
    Erased,
    #[error("WAL handle poisoned ({cause:?}); requires explicit recovery or reload before further writes (E-FSYNC-1, INV-FSYNC-1)")]
    Poisoned {
        cause: PoisonCauseKind,
    },
    #[error("Durability outcome unknown: {reason}")]
    DurabilityOutcomeUnknown {
        reason: Box<str>,
    },
    #[error("Datenverzeichnis bereits in Benutzung: {path}")]
    AlreadyLocked {
        path: Box<str>,
    },
    #[error("Directory sync is unavailable on this platform: {path}")]
    DirSyncUnavailable {
        path: Box<str>,
    },
    #[error("Model mismatch in collection '{}': stored {}, offered {}", .0.collection, .0.stored, .0.offered)]
    ModelMismatch(Box<ModelMismatchDetail>),
    #[error("System overloaded; retry after {retry_after_ms} ms")]
    Overloaded {
        retry_after_ms: u32,
    },
    #[error("Store is in read-only degraded mode (ENOSPC); reads and erase remain available")]
    ReadOnlyDegraded,
    #[error("Unsupported filesystem class for data directory: {class:?}")]
    UnsupportedFilesystem {
        class: FsClass,
    },
    #[error(
        "Unsupported store format version '{found}'; re-ingest from source documents required"
    )]
    UnsupportedStoreVersion {
        found: Box<str>,
    },
    #[error("Ambiguous WAL tail in segment {} at offset {}: {}", .0.segment, .0.offset, .0.reason)]
    WalTailAmbiguous(Box<WalTailAmbiguousDetail>),
    #[error("WAL apply_batch invariant violation at CommitSeq({seq})")]
    WalApplyFailed {
        seq: u64,
    },
    #[error("Snapshot at CommitSeq({seq}) expired")]
    SnapshotExpired {
        seq: u64,
    },
    #[error("Corrupt segment '{}' at block {}: {}", .0.file, .0.block, .0.reason)]
    SegmentCorrupt(Box<SegmentCorruptDetail>),
    #[error("WAL replay memory budget exceeded: needed {needed} bytes, limit {limit} bytes")]
    ReplayBudgetExceeded {
        needed: u64,
        limit: u64,
    },
    #[error("Instance is closed; open it again")]
    Closed,
}
```

### L616 · enum · `ErrorClass` · pub
```rust
pub enum ErrorClass {
    Input,
    NotFound,
    Conflict,
    Overloaded,
    Degraded,
    Expired,
    Integrity,
    OutcomeUnknown,
    Internal,
}
```

### L637 · impl · `ErrorClass`
```rust
impl ErrorClass {
    pub const fn retryable(self) -> bool
}
```

### L646 · impl · `From<HnswDeletionError> for ContextraError`
```rust
impl From<HnswDeletionError> for ContextraError {
    fn from(err: HnswDeletionError) -> Self
}
```

### L652 · impl · `ContextraError`
```rust
impl ContextraError {
    pub fn class(&self) -> ErrorClass
    pub fn limit_exceeded(limit: usize, context: impl Into<String>) -> Self
    pub fn model_load(path: impl Into<String>, reason: impl Into<String>) -> Self
    pub fn orphaned_vector_reference( doc_id: impl Into<String>, index_id: impl Into<String>, ) -> Self
    pub fn capability_unsupported( capability: impl Into<String>, reason: impl Into<String>, ) -> Self
    pub fn invalid_input(msg: impl Into<String>) -> Self
    pub fn wal_corruption(offset: u64, reason: impl Into<String>) -> Self
    pub fn wal_corruption_at(segment: u32, offset: u64, reason: impl Into<String>) -> Self
    pub fn checksum_mismatch(path: impl Into<String>, block_id: u64) -> Self
    pub fn cross_device_link( source_path: impl Into<String>, target_path: impl Into<String>, ) -> Self
    pub fn wal_truncation_detected(expected_hmac: [u8; 32], actual_hmac: [u8; 32]) -> Self
    pub fn is_occ_conflict(&self) -> bool
}
```

### L821 · impl · `From<std::array::TryFromSliceError> for ContextraError`
```rust
impl From<std::array::TryFromSliceError> for ContextraError {
    fn from(e: std::array::TryFromSliceError) -> Self
}
```


## `crates/contextra-types/src/error_dto.rs`

### L32 · struct · `ContextraErrorDto` · pub
```rust
pub struct ContextraErrorDto {
    pub kind: String,
    pub message: String,
    pub details: Option<serde_json::Value>,
}
```

### L41 · impl · `ContextraErrorDto`
```rust
impl ContextraErrorDto {
    pub fn new(kind: impl Into<String>, message: impl Into<String>) -> Self
    pub fn with_details( kind: impl Into<String>, message: impl Into<String>, details: serde_json::Value, ) -> Self
}
```

### L67 · impl · `std::fmt::Display for ContextraErrorDto`
```rust
impl std::fmt::Display for ContextraErrorDto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L73 · impl · `std::error::Error for ContextraErrorDto`
```rust
impl std::error::Error for ContextraErrorDto {
}
```

### L75 · impl · `From<ContextraError> for ContextraErrorDto`
```rust
impl From<ContextraError> for ContextraErrorDto {
    fn from(err: ContextraError) -> Self
}
```

### L81 · impl · `From<String> for ContextraErrorDto`
```rust
impl From<String> for ContextraErrorDto {
    fn from(msg: String) -> Self
}
```

### L91 · impl · `From<&str> for ContextraErrorDto`
```rust
impl From<&str> for ContextraErrorDto {
    fn from(msg: &str) -> Self
}
```

### L106 · impl · `From<&ContextraError> for ContextraErrorDto`
```rust
impl From<&ContextraError> for ContextraErrorDto {
    fn from(err: &ContextraError) -> Self
}
```


## `crates/contextra-types/src/ids.rs`

### L16 · struct · `$name` · pub · Makro-Template
```rust
pub struct $name(Vec<u8>);
```

### L18 · impl · `$name`
```rust
impl $name {
    pub fn try_new(bytes: Vec<u8>) -> Result<Self>
    pub fn as_bytes(&self) -> &[u8]
    pub fn into_inner(self) -> Vec<u8>
}
```

### L43 · impl · `fmt::Debug for $name`
```rust
impl fmt::Debug for $name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L64 · struct · `DocRef` · pub
```rust
pub struct DocRef {
    pub subject: Option<SubjectRef>,
    pub key: DocKey,
}
```

### L73 · struct · `ErasureId` · pub
```rust
pub struct ErasureId(pub [u8; 16]);
```

### L75 · impl · `ErasureId`
```rust
impl ErasureId {
    pub const fn new(bytes: [u8; 16]) -> Self
    pub const fn from_u128(v: u128) -> Self
    pub const fn as_u128(&self) -> u128
    pub const fn as_bytes(&self) -> &[u8; 16]
}
```

### L97 · impl · `fmt::Display for ErasureId`
```rust
impl fmt::Display for ErasureId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L106 · impl · `fmt::Debug for ErasureId`
```rust
impl fmt::Debug for ErasureId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L118 · struct · `FileId` · pub
```rust
pub struct FileId(pub [u8; 16]);
```

### L120 · impl · `FileId`
```rust
impl FileId {
    pub const fn new(bytes: [u8; 16]) -> Self
    pub const fn as_bytes(&self) -> &[u8; 16]
}
```

### L132 · impl · `fmt::Debug for FileId`
```rust
impl fmt::Debug for FileId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L144 · struct · `StoreId` · pub
```rust
pub struct StoreId(pub [u8; 16]);
```

### L146 · impl · `StoreId`
```rust
impl StoreId {
    pub const fn new(bytes: [u8; 16]) -> Self
    pub const fn as_bytes(&self) -> &[u8; 16]
}
```

### L158 · impl · `fmt::Debug for StoreId`
```rust
impl fmt::Debug for StoreId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L170 · struct · `GateId` · pub
```rust
pub struct GateId(pub [u8; 16]);
```

### L172 · impl · `GateId`
```rust
impl GateId {
    pub const fn new(bytes: [u8; 16]) -> Self
    pub const fn as_bytes(&self) -> &[u8; 16]
}
```

### L184 · impl · `fmt::Debug for GateId`
```rust
impl fmt::Debug for GateId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L196 · struct · `Seq` · pub
```rust
pub struct Seq(pub u64);
```

### L198 · impl · `Seq`
```rust
impl Seq {
    pub const fn new(val: u64) -> Self
    pub const fn as_u64(&self) -> u64
}
```

### L212 · struct · `Timestamp` · pub
```rust
pub struct Timestamp(pub u64);
```

### L214 · impl · `Timestamp`
```rust
impl Timestamp {
    pub const fn new(val: u64) -> Self
    pub const fn from_micros(micros: u64) -> Self
    pub const fn as_micros(&self) -> u64
    pub const fn as_u64(&self) -> u64
}
```

### L242 · struct · `CommitSeq` · pub
```rust
pub struct CommitSeq(u64);
```

### L244 · impl · `CommitSeq`
```rust
impl CommitSeq {
    pub const fn from_wire(raw: u64) -> Self
    pub const fn as_u64(self) -> u64
    pub const fn next(self) -> Option<Self>
    pub const fn checked_add(self, delta: u64) -> Option<Self>
    pub const fn saturating_sub(self, delta: u64) -> Self
}
```

### L285 · impl · `fmt::Display for CommitSeq`
```rust
impl fmt::Display for CommitSeq {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L294 · struct · `ChunkSlot` · pub
```rust
pub struct ChunkSlot(pub u32);
```

### L296 · impl · `ChunkSlot`
```rust
impl ChunkSlot {
    pub const fn as_u32(self) -> u32
    pub const fn to_be_bytes(self) -> [u8; 4]
    pub const fn from_be_bytes(bytes: [u8; 4]) -> Self
    pub const fn next(self) -> Option<Self>
}
```

### L328 · impl · `fmt::Display for ChunkSlot`
```rust
impl fmt::Display for ChunkSlot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L337 · struct · `GenerationId` · pub
```rust
pub struct GenerationId(pub u64);
```

### L339 · impl · `GenerationId`
```rust
impl GenerationId {
    pub const fn as_u64(self) -> u64
    pub const fn next(self) -> Option<Self>
}
```

### L359 · impl · `fmt::Display for GenerationId`
```rust
impl fmt::Display for GenerationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L368 · struct · `CatalogColId` · pub
```rust
pub struct CatalogColId(pub u32);
```

### L370 · impl · `CatalogColId`
```rust
impl CatalogColId {
    pub const fn as_u32(self) -> u32
    pub const fn next(self) -> Option<Self>
}
```

### L387 · impl · `fmt::Display for CatalogColId`
```rust
impl fmt::Display for CatalogColId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```

### L399 · struct · `CollectionName` · pub
```rust
pub struct CollectionName(String);
```

### L401 · impl · `TryFrom<String> for CollectionName`
```rust
impl TryFrom<String> for CollectionName {
    type Error = ContextraError;
    fn try_from(name: String) -> Result<Self>
}
```

### L409 · impl · `CollectionName`
```rust
impl CollectionName {
    pub fn try_new(name: impl Into<String>) -> Result<Self>
    pub fn as_str(&self) -> &str
}
```

### L449 · impl · `fmt::Display for CollectionName`
```rust
impl fmt::Display for CollectionName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```


## `crates/contextra-types/src/model_fingerprint.rs`

### L33 · struct · `ModelFingerprint` · pub
```rust
pub struct ModelFingerprint {
    pub hash: [u8; 32],
    pub model_id: String,
    pub quantization: String,
}
```

### L42 · impl · `ModelFingerprint`
```rust
impl ModelFingerprint {
    pub fn new( hash: [u8; 32], model_id: impl Into<String>, quantization: impl Into<String>, ) -> Self
}
```


## `crates/contextra-types/src/narrow.rs`

- L9 · pub · `pub fn try_narrow<T, U: TryFrom<T>>(value: T) -> Option<U>`

## `crates/contextra-types/src/provenance.rs`

- L13 · privat · `fn map_is_empty<K, V>(map: &BTreeMap<K, V>) -> bool`
### L19 · struct · `ProvenanceRecord` · pub
```rust
pub struct ProvenanceRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vector_distance: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bm25_score: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graph_score: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rerank_score: Option<f32>,
    #[serde(default, skip_serializing_if = "map_is_empty")]
    pub signal_ranks: BTreeMap<String, u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_collection: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index_type: Option<String>,
    #[serde(default, skip_serializing_if = "map_is_empty")]
    pub signal_contributions: BTreeMap<String, SignalContribution>,
    #[serde(default)]
    pub coherence_bonus: f32,
}
```

### L59 · struct · `SignalContribution` · pub
```rust
pub struct SignalContribution {
    pub raw_score: f32,
    pub rank: u32,
    pub rrf_contribution: f32,
}
```

### L68 · impl · `ProvenanceRecord`
```rust
impl ProvenanceRecord {
    pub fn explain_human_readable(&self) -> String
}
```

### L76 · enum · `ProvenanceSignalKind` · privat
```rust
enum ProvenanceSignalKind {
    Vector,
    Text,
    Graph,
    EdgeReinforcement,
}
```

### L83 · impl · `ProvenanceSignalKind`
```rust
impl ProvenanceSignalKind {
    fn as_str(self) -> &'static str
    fn name_de(self) -> &'static str
}
```

- L104 · privat · `fn round_share_to_pct(share: f32) -> u32`
- L115 · privat · `fn format_provenance_human_readable_de(record: &ProvenanceRecord) -> String`

## `crates/contextra-types/src/retrieval_strategy.rs`

### L22 · enum · `RetrievalStrategy` · pub
```rust
pub enum RetrievalStrategy {
    Vector,
    Text,
    Graph,
    Hybrid,
    Global {
        max_community_nodes: Option<usize>,
        min_community_size: Option<usize>,
    },
}
```

### L41 · impl · `fmt::Display for RetrievalStrategy`
```rust
impl fmt::Display for RetrievalStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
}
```


## `crates/contextra-types/src/schema.rs`

### L19 · enum · `DocIdWidth` · pub
```rust
pub enum DocIdWidth {
    Bit64 = 64,
    Bit128 = 128,
}
```

### L26 · impl · `DocIdWidth`
```rust
impl DocIdWidth {
    pub fn current() -> Self
}
```

### L44 · enum · `ManifestSchemaVersion` · pub
```rust
pub enum ManifestSchemaVersion {
    #[default]
    V1 = 1,
    V2 = 2,
}
```

### L52 · impl · `ManifestSchemaVersion`
```rust
impl ManifestSchemaVersion {
    pub fn doc_id_width(self) -> DocIdWidth
    pub fn as_u8(self) -> u8
    pub fn from_u8(version_byte: u8) -> Result<Self>
    pub fn is_compatible_with_current_build(self) -> bool
}
```


## `crates/contextra-types/src/tenant_scope.rs`

### L20 · struct · `TenantScoped` · pub
```rust
pub struct TenantScoped<T> {
    tenant_id: TenantId,
    value: T,
}
```

### L25 · impl · `<T> TenantScoped<T>`
```rust
impl<T> TenantScoped<T> {
    pub fn new(tenant_id: TenantId, value: T) -> Self
    pub fn tenant_id(&self) -> &TenantId
    pub fn into_inner_checked(self, expected: &TenantId) -> Result<T, TenantScopeViolation>
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> TenantScoped<U>
}
```

### L79 · enum · `TenantScopeViolation` · pub
```rust
pub enum TenantScopeViolation {
    #[error("tenant scope mismatch: expected {expected:?}, got {actual:?}")]
    Mismatch {
        expected: TenantId,
        actual: TenantId,
    },
}
```


## `crates/contextra-types/src/tombstone.rs`

### L37 · trait · `TombstoneSemanticsCheck`
```rust
pub trait TombstoneSemanticsCheck {
    fn is_tombstone(seq: u64, flags: u8) -> bool;
    fn make_tombstone(seq: u64) -> Vec<u8>;
}
```

### L52 · struct · `SeqBitTombstone` · pub
```rust
pub struct SeqBitTombstone;
```

### L54 · impl · `TombstoneSemanticsCheck for SeqBitTombstone`
```rust
impl TombstoneSemanticsCheck for SeqBitTombstone {
    fn is_tombstone(seq: u64, flags: u8) -> bool
    fn make_tombstone(seq: u64) -> Vec<u8>
}
```


## `crates/contextra-types/src/types/budget.rs`

### L39 · enum · `BudgetStrategy` · pub
```rust
pub enum BudgetStrategy {
    Conservative,
    Aggressive,
    Exact(usize),
}
```

### L51 · struct · `TokenBudget` · pub
```rust
pub struct TokenBudget {
    pub limit: usize,
    pub strategy: BudgetStrategy,
    pub reserved: usize,
    consumed: AtomicUsize,
}
```

### L62 · impl · `Clone for TokenBudget`
```rust
impl Clone for TokenBudget {
    fn clone(&self) -> Self
}
```

### L73 · impl · `PartialEq for TokenBudget`
```rust
impl PartialEq for TokenBudget {
    fn eq(&self, other: &Self) -> bool
}
```

### L82 · impl · `Serialize for TokenBudget`
```rust
impl Serialize for TokenBudget {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> where S: serde::Serializer,
    struct TokenBudgetSer<'a> {
    limit: usize,
    strategy: &'a BudgetStrategy,
    reserved: usize,
    consumed: usize,
}
}
```

### L105 · impl · `<'de> Deserialize<'de> for TokenBudget`
```rust
impl<'de> Deserialize<'de> for TokenBudget {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error> where D: serde::Deserializer<'de>,
    struct TokenBudgetDe {
    limit: usize,
    strategy: BudgetStrategy,
    reserved: usize,
    consumed: usize,
}
}
```

### L131 · struct · `Reservation` · pub
```rust
pub struct Reservation<'a> {
    budget: &'a TokenBudget,
    amount: usize,
    settled: AtomicBool,
}
```

### L137 · impl · `TokenBudget`
```rust
impl TokenBudget {
    pub fn new(max_tokens: usize, reserve_tokens: usize) -> Self
    pub fn with_reserved(mut self, system_tokens: usize, answer_tokens: usize) -> Self
    pub fn with_strategy(mut self, strategy: BudgetStrategy) -> Self
    pub fn effective_limit(&self) -> usize
    pub fn available(&self) -> usize
    pub fn consume(&self, tokens: usize)
    pub fn reserve(&self, amount: usize) -> Result<Reservation<'_>>
    pub fn consumed(&self) -> usize
}
```

### L237 · impl · `<'a> Reservation<'a>`
```rust
impl<'a> Reservation<'a> {
    pub fn settle(self)
}
```

### L248 · impl · `<'a> Drop for Reservation<'a>`
```rust
impl<'a> Drop for Reservation<'a> {
    fn drop(&mut self)
}
```

### L269 · impl · `Default for TokenBudget`
```rust
impl Default for TokenBudget {
    fn default() -> Self
}
```

### L283 · struct · `ResourceBudget` · pub
```rust
pub struct ResourceBudget {
    pub memory_limit: u64,
}
```

### L288 · impl · `Default for ResourceBudget`
```rust
impl Default for ResourceBudget {
    fn default() -> Self
}
```

### L299 · struct · `ResourceTracker` · pub
```rust
pub struct ResourceTracker {
    budget: ResourceBudget,
    memory_used: std::sync::atomic::AtomicU64,
}
```

### L306 · impl · `Default for ResourceTracker`
```rust
impl Default for ResourceTracker {
    fn default() -> Self
}
```

### L312 · impl · `ResourceTracker`
```rust
impl ResourceTracker {
    pub fn new(budget: ResourceBudget) -> Self
    pub fn consume_memory(&self, bytes: u64) -> Result<()>
    pub fn release_memory(&self, bytes: u64)
    pub fn memory_used(&self) -> u64
    pub fn budget(&self) -> &ResourceBudget
    pub fn has_memory_capacity(&self) -> bool
}
```


## `crates/contextra-types/src/types/domain/document.rs`

### L20 · enum · `DistanceMetric` · pub
```rust
pub enum DistanceMetric {
    #[default]
    Cosine,
    Euclidean,
    DotProduct,
}
```

### L30 · impl · `DistanceMetric`
```rust
impl DistanceMetric {
    pub fn compute(&self, a: &[f32], b: &[f32]) -> Result<f32>
}
```

### L97 · struct · `Embedding` · pub
```rust
pub struct Embedding {
    pub data: Vec<f32>,
}
```

### L102 · impl · `Embedding`
```rust
impl Embedding {
    pub fn new(data: Vec<f32>) -> Self
    pub fn dim(&self) -> usize
    pub fn as_slice(&self) -> &[f32]
    pub fn l2_norm(&self) -> f32
    pub fn normalize(&self) -> Self
}
```

### L144 · struct · `ScoredDocument` · pub
```rust
pub struct ScoredDocument {
    pub doc_id: DocId,
    pub score: f32,
}
```

### L151 · impl · `ScoredDocument`
```rust
impl ScoredDocument {
    pub fn new(doc_id: DocId, score: f32) -> Self
}
```

### L161 · struct · `RerankResult` · pub
```rust
pub struct RerankResult {
    pub index: usize,
    pub original_index: usize,
    pub score: f32,
    pub calibrated_score: f32,
}
```


## `crates/contextra-types/src/types/domain/ids.rs`

### L37 · struct · `TenantId` · pub
```rust
pub struct TenantId(pub u64);
```

### L39 · impl · `TenantId`
```rust
impl TenantId {
    pub const fn new(id: u64) -> Self
    pub fn try_new(id: u64) -> Result<Self>
    pub const fn inner(self) -> u64
    pub const fn as_u64(self) -> u64
    pub fn is_system(self) -> bool
}
```

### L96 · impl · `TryFrom<u64> for TenantId`
```rust
impl TryFrom<u64> for TenantId {
    type Error = ContextraError;
    fn try_from(id: u64) -> Result<Self>
}
```

### L104 · impl · `std::fmt::Display for TenantId`
```rust
impl std::fmt::Display for TenantId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L114 · struct · `CollectionId` · pub
```rust
pub struct CollectionId(pub u64);
```

### L116 · impl · `CollectionId`
```rust
impl CollectionId {
    pub const fn new(id: u64) -> Self
    pub fn try_new(id: u64) -> Result<Self>
    pub const fn inner(self) -> u64
    pub const fn as_u64(self) -> u64
}
```

### L151 · impl · `From<u64> for CollectionId`
```rust
impl From<u64> for CollectionId {
    fn from(id: u64) -> Self
}
```

### L157 · impl · `std::fmt::Display for CollectionId`
```rust
impl std::fmt::Display for CollectionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L169 · struct · `DocId` · pub
```rust
pub struct DocId(pub u64);
```

### L171 · impl · `DocId`
```rust
impl DocId {
    pub const fn new(id: u64) -> Self
    pub const fn inner(self) -> u64
    pub const fn as_u64(self) -> u64
    pub fn from_key(key: &str) -> Result<Self>
}
```

### L221 · impl · `From<u64> for DocId`
```rust
impl From<u64> for DocId {
    fn from(id: u64) -> Self
}
```

### L227 · impl · `TryFrom<u128> for DocId`
```rust
impl TryFrom<u128> for DocId {
    type Error = ContextraError;
    fn try_from(id: u128) -> Result<Self>
}
```

### L237 · impl · `std::fmt::Display for DocId`
```rust
impl std::fmt::Display for DocId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L258 · struct · `EntityId` · pub
```rust
pub struct EntityId(pub u64);
```

### L260 · impl · `EntityId`
```rust
impl EntityId {
    pub const fn new(id: u64) -> Self
    pub const fn inner(self) -> u64
    pub const fn as_u64(self) -> u64
    pub fn as_bytes(&self) -> Vec<u8>
    pub fn from_doc_id(doc_id: DocId) -> Self
    pub fn from_key(key: &str) -> Result<Self>
}
```

### L303 · impl · `From<u64> for EntityId`
```rust
impl From<u64> for EntityId {
    fn from(id: u64) -> Self
}
```

- L310 · privat · `fn hash_key_u64(s: &str) -> u64`
### L317 · impl · `From<&str> for EntityId`
```rust
impl From<&str> for EntityId {
    fn from(s: &str) -> Self
}
```

### L329 · impl · `From<String> for EntityId`
```rust
impl From<String> for EntityId {
    fn from(s: String) -> Self
}
```

### L335 · impl · `std::fmt::Display for EntityId`
```rust
impl std::fmt::Display for EntityId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L345 · struct · `TxId` · pub
```rust
pub struct TxId(pub u64);
```

### L347 · impl · `TxId`
```rust
impl TxId {
    pub const fn new(id: u64) -> Self
    pub const fn inner(self) -> u64
    pub const fn as_u64(self) -> u64
    pub const fn internal() -> Self
    pub fn is_valid_origin(&self) -> bool
}
```

### L417 · impl · `std::fmt::Display for TxId`
```rust
impl std::fmt::Display for TxId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```


## `crates/contextra-types/src/types/domain/misc.rs`

- L19 · pub · `pub fn serialize<S>(bytes: &[u8; 32], serializer: S) -> Result<S::Ok, S::Error> where S: Serializer,`
- L33 · pub · `pub fn deserialize<'de, D>(deserializer: D) -> Result<[u8; 32], D::Error> where D: Deserializer<'de>,`
### L60 · struct · `WorkflowState` · pub
```rust
pub struct WorkflowState {
    pub tx: TxId,
    #[serde(with = "hex")]
    pub graph_hash: [u8; 32],
}
```

### L94 · enum · `LinkRelation` · pub
```rust
pub enum LinkRelation {
    Elaborates,
    Contradicts,
    Supersedes,
    References,
}
```

### L108 · struct · `MemoryLink` · pub
```rust
pub struct MemoryLink {
    pub target: DocId,
    pub relation: LinkRelation,
    pub created_at_tx: TxId,
}
```

### L120 · struct · `Entity` · pub
```rust
pub struct Entity {
    pub id: EntityId,
    pub name: Arc<str>,
    pub entity_type: Arc<str>,
    #[serde(default)]
    pub attributes: std::collections::BTreeMap<String, serde_json::Value>,
}
```

### L132 · impl · `Entity`
```rust
impl Entity {
    pub fn new(id: EntityId, name: impl Into<String>, entity_type: impl Into<String>) -> Self
    pub fn try_new( id: EntityId, name: impl Into<String>, entity_type: impl Into<String>, ) -> Result<Self>
}
```

### L183 · struct · `Edge` · pub
```rust
pub struct Edge {
    pub from: EntityId,
    pub to: EntityId,
    pub label: Arc<str>,
    pub weight: f32,
    #[serde(default, alias = "valid_from")]
    pub tx_valid_from: Option<TxId>,
    #[serde(default, alias = "valid_to")]
    pub tx_valid_to: Option<TxId>,
    #[serde(default)]
    pub business_valid_from: Option<i64>,
    #[serde(default)]
    pub business_valid_to: Option<i64>,
    #[serde(default)]
    pub source_doc_id: Option<DocId>,
}
```

### L209 · impl · `Edge`
```rust
impl Edge {
    pub fn new(from: EntityId, to: EntityId, label: impl Into<String>) -> Self
    pub fn with_source_doc_id(mut self, doc_id: DocId) -> Self
    pub fn try_new( from: EntityId, to: EntityId, label: impl Into<String>, weight: f32, ) -> Result<Self>
    pub fn with_weight(mut self, weight: f32) -> Self
    pub fn with_tx_validity(mut self, from: Option<TxId>, to: Option<TxId>) -> Self
    pub fn with_business_validity(mut self, from: Option<i64>, to: Option<i64>) -> Self
    pub fn with_validity(self, from: Option<TxId>, to: Option<TxId>) -> Self
}
```

### L306 · enum · `MemoryType` · pub
```rust
pub enum MemoryType {
    #[serde(alias = "Episodic")]
    Episodic,
    #[default]
    #[serde(alias = "Semantic")]
    Semantic,
    #[serde(alias = "Procedural")]
    Procedural,
    #[serde(alias = "Working")]
    Working,
}
```

### L333 · impl · `MemoryType`
```rust
impl MemoryType {
    pub fn default_decay(&self) -> crate::types::importance::DecayFunction
    pub fn default_ttl_tx(&self) -> Option<u64>
    pub fn as_metadata_key(&self) -> &'static str
}
```

### L384 · struct · `TlHfdParams` · pub
```rust
pub struct TlHfdParams {
    #[serde(default = "default_tl_hfd_sigma")]
    pub sigma: f32,
    #[serde(default = "default_tl_hfd_delta")]
    pub delta: f32,
    #[serde(default = "default_tl_hfd_gamma")]
    pub gamma: f32,
    #[serde(default = "default_tl_hfd_max_iterations")]
    pub max_iterations: u32,
    #[serde(default = "default_tl_hfd_max_top_k_expansion")]
    pub max_top_k_expansion: usize,
    #[serde(default = "default_tl_hfd_max_hyperedge_sort_size")]
    pub max_hyperedge_sort_size: usize,
}
```

- L405 · privat · `fn default_tl_hfd_sigma() -> f32`
- L408 · privat · `fn default_tl_hfd_delta() -> f32`
- L411 · privat · `fn default_tl_hfd_gamma() -> f32`
- L414 · privat · `fn default_tl_hfd_max_iterations() -> u32`
- L417 · privat · `fn default_tl_hfd_max_top_k_expansion() -> usize`
- L420 · privat · `fn default_tl_hfd_max_hyperedge_sort_size() -> usize`
### L424 · impl · `Default for TlHfdParams`
```rust
impl Default for TlHfdParams {
    fn default() -> Self
}
```

### L441 · enum · `PprAlgorithm` · pub
```rust
pub enum PprAlgorithm {
    #[default]
    Auto,
    DensePowerIteration,
    ForwardPush,
    ShadowMode,
    TlHfd(TlHfdParams),
    ShadowModeTlHfd(TlHfdParams),
}
```

### L462 · struct · `PprConfig` · pub
```rust
pub struct PprConfig {
    pub damping_factor: f32,
    pub max_iterations: u32,
    pub convergence_epsilon: f32,
    #[serde(default)]
    pub algorithm: PprAlgorithm,
    #[serde(default = "default_warn_on_non_convergence")]
    pub warn_on_non_convergence: bool,
}
```

- L480 · privat · `fn default_warn_on_non_convergence() -> bool`
### L484 · impl · `Default for PprConfig`
```rust
impl Default for PprConfig {
    fn default() -> Self
}
```

### L500 · enum · `AutoExtractionMode` · pub
```rust
pub enum AutoExtractionMode {
    Enabled,
    Disabled,
}
```

### L507 · impl · `Default for AutoExtractionMode`
```rust
impl Default for AutoExtractionMode {
    fn default() -> Self
}
```


## `crates/contextra-types/src/types/filter.rs`

### L33 · enum · `FilterExpr` · pub
```rust
pub enum FilterExpr {
    Eq {
        field: String,
        value: serde_json::Value,
    },
    Ne {
        field: String,
        value: serde_json::Value,
    },
    Gt {
        field: String,
        value: serde_json::Value,
    },
    Gte {
        field: String,
        value: serde_json::Value,
    },
    Lt {
        field: String,
        value: serde_json::Value,
    },
    Lte {
        field: String,
        value: serde_json::Value,
    },
    In {
        field: String,
        values: Vec<serde_json::Value>,
    },
    NotIn {
        field: String,
        values: Vec<serde_json::Value>,
    },
    Exists {
        field: String,
        exists: bool,
    },
    And(Box<FilterExpr>, Box<FilterExpr>),
    Or(Box<FilterExpr>, Box<FilterExpr>),
    Not(Box<FilterExpr>),
}
```

- L105 · privat · `fn compare_values(a: &serde_json::Value, b: &serde_json::Value) -> Option<std::cmp::Ordering>`
### L121 · impl · `FilterExpr`
```rust
impl FilterExpr {
    pub fn validate_bounds(&self) -> Result<()>
    fn walk(expr: &FilterExpr, depth: usize, nodes: &mut usize) -> Result<()>
    pub fn evaluate(&self, metadata: &serde_json::Value) -> bool
}
```


## `crates/contextra-types/src/types/importance.rs`

### L37 · struct · `ImportanceScore` · pub
```rust
pub struct ImportanceScore(f32);
```

### L39 · impl · `ImportanceScore`
```rust
impl ImportanceScore {
    pub fn new(raw: f32) -> Self
    pub fn value(&self) -> f32
}
```

### L58 · impl · `Default for ImportanceScore`
```rust
impl Default for ImportanceScore {
    fn default() -> Self
}
```

### L68 · enum · `DecayFunction` · pub
```rust
pub enum DecayFunction {
    #[default]
    None,
    Exponential {
        half_life_tx: u64,
    },
    StepFloor {
        access_count_floor: u32,
    },
    WallClockExponential {
        half_life_secs: u64,
    },
}
```

### L89 · impl · `DecayFunction`
```rust
impl DecayFunction {
    pub fn decay_factor(&self, created_at_tx: TxId, now_tx: TxId) -> f32
    pub fn decay_factor_wallclock( &self, created_at_epoch_secs: u64, now_epoch_secs: u64, created_at_tx: TxId, now_tx: TxId, ) -> f32
}
```

### L186 · struct · `MemoryImportance` · pub
```rust
pub struct MemoryImportance {
    pub base_score: ImportanceScore,
    pub decay: DecayFunction,
    pub created_at_tx: TxId,
}
```

### L195 · impl · `MemoryImportance`
```rust
impl MemoryImportance {
    pub fn new(base_score: ImportanceScore, decay: DecayFunction, created_at_tx: TxId) -> Self
    pub fn effective_score(&self, now_tx: TxId) -> f32
}
```


## `crates/contextra-types/src/types/saos.rs`

### L30 · enum · `FusionStrategy` · pub
```rust
pub enum FusionStrategy {
    #[default]
    Rrf,
    ScoreNormalized,
}
```

### L43 · struct · `SignalFusionStrategies` · pub
```rust
pub struct SignalFusionStrategies {
    pub vector: FusionStrategy,
    pub text: FusionStrategy,
    pub graph: FusionStrategy,
}
```

### L52 · impl · `Default for SignalFusionStrategies`
```rust
impl Default for SignalFusionStrategies {
    fn default() -> Self
}
```

### L62 · impl · `From<FusionStrategy> for SignalFusionStrategies`
```rust
impl From<FusionStrategy> for SignalFusionStrategies {
    fn from(s: FusionStrategy) -> Self
}
```

### L72 · impl · `SignalFusionStrategies`
```rust
impl SignalFusionStrategies {
    pub fn uniform(strategy: FusionStrategy) -> Self
}
```

### L79 · impl · `<'de> Deserialize<'de> for SignalFusionStrategies`
```rust
impl<'de> Deserialize<'de> for SignalFusionStrategies {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error> where D: serde::Deserializer<'de>,
    enum StrategyHelper {
    Single(FusionStrategy),
    PerSignal {
        #[serde(default)]
        vector: FusionStrategy,
        #[serde(default)]
        text: FusionStrategy,
        #[serde(default)]
        graph: FusionStrategy,
    },
}
}
```

### L116 · enum · `GraphTraversalStrategy` · pub
```rust
pub enum GraphTraversalStrategy {
    Hops {
        max_hops: usize,
    },
    PersonalizedPageRank(PprConfig),
}
```

### L126 · impl · `Default for GraphTraversalStrategy`
```rust
impl Default for GraphTraversalStrategy {
    fn default() -> Self
}
```

### L135 · struct · `FusionWeights` · pub
```rust
pub struct FusionWeights {
    vector: f32,
    text: f32,
    graph: f32,
    metadata: f32,
}
```

### L151 · impl · `Default for FusionWeights`
```rust
impl Default for FusionWeights {
    fn default() -> Self
}
```

### L163 · impl · `FusionWeights`
```rust
impl FusionWeights {
    pub fn new(vector: f32, text: f32, graph: f32) -> Result<Self>
    pub fn vector(&self) -> f32
    pub fn text(&self) -> f32
    pub fn graph(&self) -> f32
    pub fn metadata(&self) -> f32
}
```

### L221 · struct · `ContextChunk` · pub
```rust
pub struct ContextChunk {
    pub doc_id: DocId,
    pub content: String,
    pub relevance: f32,
    pub token_count: usize,
    pub metadata: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contextual_prefix: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<crate::types::domain::MemoryLink>,
}
```

### L241 · impl · `ContextChunk`
```rust
impl ContextChunk {
    pub fn combined_text_owned(&self) -> String
    pub fn combined_token_count(&self) -> usize
    pub fn has_context_prefix(&self) -> bool
}
```

### L280 · struct · `ContextWindow` · pub
```rust
pub struct ContextWindow {
    pub chunks: Vec<ContextChunk>,
    pub total_tokens: usize,
    pub truncated: bool,
}
```

### L289 · impl · `std::fmt::Display for ContextWindow`
```rust
impl std::fmt::Display for ContextWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L310 · enum · `Signal` · pub
```rust
pub enum Signal {
    Vector,
    Text,
    Graph,
}
```

### L319 · impl · `std::fmt::Display for Signal`
```rust
impl std::fmt::Display for Signal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L343 · enum · `OnSignalFailure` · pub
```rust
pub enum OnSignalFailure {
    #[default]
    Fail,
    Degrade,
}
```

### L354 · struct · `QueryRewriteOutput` · pub
```rust
pub struct QueryRewriteOutput {
    pub text_query: Option<String>,
    pub semantic_query: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anchor_entities: Vec<String>,
}
```

### L364 · impl · `QueryRewriteOutput`
```rust
impl QueryRewriteOutput {
    pub fn new( text_query: Option<String>, semantic_query: Option<String>, anchor_entities: Vec<String>, ) -> Self
    pub fn is_empty(&self) -> bool
}
```

### L392 · struct · `ScoredEntry` · pub
```rust
pub struct ScoredEntry {
    pub id: String,
    pub final_score: f32,
    pub metadata: Option<serde_json::Value>,
}
```

### L404 · struct · `HybridQuery` · pub
```rust
pub struct HybridQuery {
    pub text_query: Option<String>,
    pub vector_query: Option<Vec<f32>>,
    pub graph_start_node: Option<String>,
    #[serde(default)]
    pub graph_strategy: GraphTraversalStrategy,
    pub fusion_weights: FusionWeights,
    #[serde(default)]
    pub fusion_strategy: SignalFusionStrategies,
    pub filter: Option<FilterExpr>,
    pub same_community_as: Option<EntityId>,
    #[serde(default)]
    pub memory_type_filter: Option<Vec<MemoryType>>,
    #[serde(default)]
    pub include_superseded: bool,
    #[serde(default)]
    pub include_provenance: bool,
    #[serde(default)]
    pub rerank_pool_multiplier: Option<usize>,
    #[serde(default)]
    pub rerank_pool_max: Option<usize>,
    #[serde(default)]
    pub has_reranker: bool,
    #[serde(default)]
    pub on_signal_failure: OnSignalFailure,
    pub k: usize,
}
```

### L454 · type · `QueryOptions` · pub
```rust
pub type QueryOptions = HybridQuery;
```

### L456 · impl · `HybridQuery`
```rust
impl HybridQuery {
    pub fn builder() -> HybridQueryBuilder
    pub fn validate(&self) -> Result<()>
}
```

### L492 · struct · `HybridQueryBuilder` · pub
```rust
pub struct HybridQueryBuilder {
    text_query: Option<String>,
    vector_query: Option<Vec<f32>>,
    graph_start_node: Option<String>,
    graph_strategy: Option<GraphTraversalStrategy>,
    fusion_weights: Option<FusionWeights>,
    fusion_strategy: Option<SignalFusionStrategies>,
    filter: Option<FilterExpr>,
    same_community_as: Option<EntityId>,
    memory_type_filter: Option<Vec<MemoryType>>,
    include_superseded: bool,
    include_provenance: bool,
    rerank_pool_multiplier: Option<usize>,
    rerank_pool_max: Option<usize>,
    on_signal_failure: OnSignalFailure,
    k: Option<usize>,
}
```

### L511 · type · `QueryOptionsBuilder` · pub
```rust
pub type QueryOptionsBuilder = HybridQueryBuilder;
```

### L513 · impl · `HybridQueryBuilder`
```rust
impl HybridQueryBuilder {
    pub fn new() -> Self
    pub fn with_text_query(mut self, q: impl Into<String>) -> Self
    pub fn with_vector_query(mut self, v: Vec<f32>) -> Self
    pub fn with_graph_start_node(mut self, start: impl Into<String>) -> Self
    pub fn with_graph_strategy(mut self, strategy: GraphTraversalStrategy) -> Self
    pub fn with_fusion_weights(mut self, weights: FusionWeights) -> Self
    pub fn with_fusion_strategy(mut self, strategy: impl Into<SignalFusionStrategies>) -> Self
    pub fn with_filter(mut self, filter: FilterExpr) -> Self
    pub fn with_same_community_as(mut self, entity_id: EntityId) -> Self
    pub fn with_memory_type_filter(mut self, types: Vec<MemoryType>) -> Self
    pub fn with_include_superseded(mut self, include: bool) -> Self
    pub fn with_k(mut self, k: usize) -> Self
    pub fn build(self) -> Result<HybridQuery>
}
```


## `crates/contextra-types/src/witness.rs`

### L36 · enum · `ScanMethod` · pub
```rust
pub enum ScanMethod {
    Structural,
    NotMeasured(String),
    FeatureDisabled,
}
```

### L49 · struct · `RequestContext` · pub
```rust
pub struct RequestContext {
    pub tenant_id: crate::TenantId,
    pub tx_id: crate::TxId,
}
```

### L56 · impl · `RequestContext`
```rust
impl RequestContext {
    pub fn new(tenant_id: crate::TenantId, tx_id: crate::TxId) -> Self
}
```

### L72 · struct · `SagaRecord` · pub
```rust
pub struct SagaRecord {
    pub deleted_keys_hash: [u8; 32],
}
```

### L77 · impl · `SagaRecord`
```rust
impl SagaRecord {
    pub fn new(deleted_keys_hash: [u8; 32]) -> Self
}
```


