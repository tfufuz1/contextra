# Crate `contextra`

- Ring: Ring 4 · Reife: beta · Pfad: `crates/contextra`
- Items: 71 (struct 10, enum 3, union 0, trait 0, type 0, impl 6, fn 52)

## `crates/contextra/src/builder.rs`

### L24 · struct · `ContextraBuilder` · pub
```rust
pub struct ContextraBuilder {
    path: PathBuf,
    passphrase: Option<Zeroizing<String>>,
    durability: Option<DurabilityMode>,
    erasure: ErasureConfig,
    erase_reserve: bool,
    tenant: TenantId,
    #[cfg(feature = "http-embeddings")]
    provider: Option<ProviderConfig>,
}
```

### L35 · impl · `std::fmt::Debug for ContextraBuilder`
```rust
impl std::fmt::Debug for ContextraBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L46 · impl · `ContextraBuilder`
```rust
impl ContextraBuilder {
    pub fn new(path: impl Into<PathBuf>) -> Self
    pub fn with_encryption_passphrase(mut self, passphrase: impl Into<String>) -> Self
    pub fn with_durability(mut self, mode: DurabilityMode) -> Self
    pub fn with_erase_reserve(mut self, enabled: bool) -> Self
    pub fn with_erasure_config(mut self, config: ErasureConfig) -> Self
    pub fn with_tenant(mut self, tenant: TenantId) -> Self
    pub fn with_provider(mut self, config: ProviderConfig) -> Self
    pub async fn build(self) -> Result<Contextra, ContextraError>
}
```


## `crates/contextra/src/erase.rs`

### L28 · enum · `NotCheckable` · pub
```rust
pub enum NotCheckable {
    TextTooShort,
    Encrypted,
}
```

### L37 · enum · `DiskCheck` · pub
```rust
pub enum DiskCheck {
    NotPossible(NotCheckable),
    Clean { files: usize, marks: NonZeroUsize },
    Residue { occurrences: NonZeroUsize },
}
```

### L49 · struct · `EraseReport` · pub
```rust
pub struct EraseReport {
    pub stage: EraseStage,
    pub chunks: usize,
    pub files_scanned: usize,
    pub bytes_scanned: u64,
    pub occurrences: usize,
    pub disk_check: Option<DiskCheck>,
}
```

### L66 · struct · `VerifyReport` · pub
```rust
pub struct VerifyReport {
    pub stage: EraseStage,
    pub files_scanned: usize,
    pub bytes_scanned: u64,
    pub hits: usize,
    pub timestamp: u64,
    pub disk_check: DiskCheck,
}
```

- L82 · pub · `pub fn source_hash(source: &str) -> String`
- L87 · pub · `pub fn unix_timestamp_s() -> u64`
- L91 · privat · `fn is_encrypted_dir(data_dir: &Path) -> bool`
- L95 · privat · `fn evaluate_disk_check( encrypted: bool, marks_count: usize, files_scanned: usize, occurrences: usize, ) -> DiskCheck`
- L120 · pub · `pub fn verify_erased(data_dir: &Path, target: &str) -> Result<VerifyReport, ContextraError>`
- L177 · pub(crate) · `pub(crate) async fn delete_source( col: &CollectionHandle, data_dir: &Path, encrypted: bool, source: &str, soft: bool, ) -> Result<EraseReport, ContextraError>`
- L218 · pub(crate) · `pub(crate) async fn purge( collections: Vec<CollectionHandle>, data_dir: &Path, encrypted: bool, ) -> Result<EraseReport, ContextraError>`
- L238 · privat · `async fn resolve(col: &CollectionHandle, source: &str) -> Result<DocKey, ContextraError>`
- L255 · privat · `fn read_tail_bytes(path: &Path, max_bytes: usize) -> Result<Vec<u8>, ContextraError>`
- L265 · privat · `async fn verify( data_dir: &Path, encrypted: bool, stage: EraseStage, chunks: usize, marks: ErasureMarks, ) -> Result<EraseReport, ContextraError>`
- L309 · privat · `fn scan_needles( root: &Path, needles: &BTreeSet<Vec<u8>>, ) -> Result<(usize, u64, usize), ContextraError>`
- L337 · privat · `fn scan_file_needles( path: &Path, lower_needles: &[Vec<u8>], max_len: usize, ) -> Result<(usize, u64), ContextraError>`

## `crates/contextra/src/ingest.rs`

- L33 · pub · `pub fn chunk_text(text: &str) -> Vec<Section>`
### L44 · struct · `IngestReport` · pub
```rust
pub struct IngestReport {
    pub added: u32,
    pub updated: u32,
    pub unchanged: u32,
    pub removed: u32,
    pub skipped: Vec<SkippedFile>,
}
```

### L59 · struct · `SkippedFile` · pub
```rust
pub struct SkippedFile {
    pub path: String,
    pub reason: String,
}
```

### L65 · struct · `Listing` · privat
```rust
struct Listing {
    root: PathBuf,
    files: Vec<PathBuf>,
    unreadable: Vec<SkippedFile>,
}
```

### L72 · struct · `Extracted` · privat
```rust
struct Extracted {
    sections: Vec<Section>,
    mime: &'static str,
}
```

- L77 · pub(crate) · `pub(crate) async fn run( col: &CollectionHandle, provider: &ProviderStatus, data_dir: &Path, root: &Path, ) -> Result<IngestReport, ContextraError>`
- L181 · pub(crate) · `pub(crate) async fn blocking<T: Send + 'static>( job: impl FnOnce() -> T + Send + 'static, ) -> Result<T, ContextraError>`
- L189 · privat · `fn skipped(path: &Path, reason: &str) -> SkippedFile`
- L197 · privat · `fn list(root: &Path, data_dir: &Path) -> Result<Listing, ContextraError>`
- L242 · privat · `fn read_limited(path: &Path) -> Result<Vec<u8>, String>`
- L256 · privat · `fn extract(registry: &ExtractorRegistry, path: &Path, bytes: &[u8]) -> Result<Extracted, String>`
- L293 · pub(crate) · `pub(crate) fn doc_key(uri: &str) -> Result<DocKey, ContextraError>`
- L301 · privat · `async fn stored_hash( col: &CollectionHandle, key: &DocKey, principal: &Principal, ) -> Result<Option<String>, ContextraError>`
- L320 · privat · `async fn document( col: &CollectionHandle, provider: &ProviderStatus, doc_key: DocKey, uri: String, extracted: Extracted, hash: &str, ) -> Result<DocumentWrite, String>`

## `crates/contextra/src/lib.rs`

### L61 · struct · `DoctorReport` · pub
```rust
pub struct DoctorReport {
    pub collections: usize,
    pub provider_ready: bool,
    pub provider_unreachable: bool,
    pub wal: Vec<WalSegment>,
}
```

### L73 · impl · `DoctorReport`
```rust
impl DoctorReport {
    pub fn healthy(&self) -> bool
}
```

### L82 · struct · `Contextra` · pub
```rust
pub struct Contextra {
    engine: Engine,
    tenant: TenantId,
    provider: ProviderStatus,
    data_dir: PathBuf,
    encrypted: bool,
}
```

### L90 · impl · `Contextra`
```rust
impl Contextra {
    pub fn tenant(&self) -> TenantId
    pub fn provider(&self) -> &ProviderStatus
    pub async fn create_collection( &self, name: CollectionName, dim: u32, fingerprint: &[u8], ) -> Result<CollectionHandle, ContextraError>
    pub async fn collection( &self, name: &CollectionName, ) -> Result<CollectionHandle, ContextraError>
    pub async fn collections(&self) -> Result<Vec<CollectionName>, ContextraError>
    pub async fn ingest_path( &self, collection: &CollectionName, root: impl AsRef<Path>, ) -> Result<IngestReport, ContextraError>
    pub async fn search_text( &self, collection: &CollectionName, query: &str, k: usize, ) -> Result<SearchResponse, ContextraError>
    async fn build_query( &self, handle: &CollectionHandle, query: &str, k: usize, ) -> (SearchQuery, bool)
    pub async fn recall( &self, collection: &CollectionName, query: &str, opts: RecallOptions, ) -> Result<RecallContext, ContextraError>
    pub async fn compact(&self, collection: &CollectionName) -> Result<bool, ContextraError>
    pub async fn delete_source( &self, collection: &CollectionName, source: &str, soft: bool, ) -> Result<EraseReport, ContextraError>
    pub async fn purge(&self) -> Result<EraseReport, ContextraError>
    pub async fn doctor(&self) -> Result<DoctorReport, ContextraError>
    pub async fn close(self) -> Result<(), ContextraError>
}
```

- L269 · pub · `pub fn builder(path: impl Into<PathBuf>) -> ContextraBuilder`
- L274 · pub · `pub async fn open(path: impl Into<PathBuf>) -> Result<Contextra, ContextraError>`

## `crates/contextra/src/provider.rs`

### L18 · enum · `ProviderStatus` · pub
```rust
pub enum ProviderStatus {
    Disabled,
    Ready {
        embedder: Arc<dyn EmbeddingProvider>,
        fingerprint: Vec<u8>,
        dim: usize,
    },
    Unreachable(String),
}
```

### L38 · impl · `ProviderStatus`
```rust
impl ProviderStatus {
    pub fn ready(&self) -> Option<(&Arc<dyn EmbeddingProvider>, &[u8])>
}
```

### L52 · impl · `std::fmt::Debug for ProviderStatus`
```rust
impl std::fmt::Debug for ProviderStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

- L71 · pub(crate) · `pub(crate) async fn connect( config: Option<&ProviderConfig>, ) -> Result<ProviderStatus, contextra_types::ContextraError>`

## `crates/contextra/src/wal.rs`

### L14 · struct · `WalSegment` · pub
```rust
pub struct WalSegment {
    pub seg_id: u32,
    pub path: PathBuf,
    pub encrypted: bool,
    pub frames_ok: u64,
    pub tail_issue: bool,
    pub error: Option<String>,
}
```

- L33 · pub · `pub fn wal_inspect(data_dir: &Path) -> Result<Vec<WalSegment>, ContextraError>`

