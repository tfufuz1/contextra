# Crate `storebench`

- Ring: Tooling · Reife: – · Pfad: `tools/storebench`
- Items: 108 (struct 20, enum 2, union 0, trait 2, type 0, impl 7, fn 77)

## `tools/storebench/src/backend/contextra_backend.rs`

### L19 · struct · `ContextraBackend` · pub
```rust
pub struct ContextraBackend {
    rt: Runtime,
    db: Contextra,
    handle: CollectionHandle,
}
```

### L25 · impl · `Backend for ContextraBackend`
```rust
impl Backend for ContextraBackend {
    fn open(dir: &Path, dim: u32) -> Result<Self, ContextraError>
    fn insert_doc(&mut self, doc_key: &str, chunks: &[ChunkInput]) -> Result<(), ContextraError>
    fn search( &self, text: Option<&str>, vector: Option<&[f32]>, k: usize, ) -> Result<Vec<SearchHit>, ContextraError>
    fn delete_doc(&mut self, doc_key: &str) -> Result<(), ContextraError>
    fn close(self) -> Result<(), ContextraError>
}
```


## `tools/storebench/src/backend/mod.rs`

### L12 · enum · `BackendKind` · pub
```rust
pub enum BackendKind {
    Contextra,
    Sqlite,
}
```

### L19 · impl · `BackendKind`
```rust
impl BackendKind {
    pub fn as_str(self) -> &'static str
    pub fn parse(s: &str) -> Result<Self, ContextraError>
}
```

### L42 · struct · `ChunkInput` · pub
```rust
pub struct ChunkInput {
    pub text: String,
    pub vector: Option<Vec<f32>>,
}
```

### L51 · struct · `SearchHit` · pub
```rust
pub struct SearchHit {
    pub doc_key: String,
    pub chunk_index: u32,
    pub score: f64,
}
```

### L61 · trait · `Backend`
```rust
pub trait Backend: Send {
    fn open(dir: &Path, dim: u32) -> Result<Self, ContextraError> where Self: Sized;
    fn insert_doc(&mut self, doc_key: &str, chunks: &[ChunkInput]) -> Result<(), ContextraError>;
    fn search( &self, text: Option<&str>, vector: Option<&[f32]>, k: usize, ) -> Result<Vec<SearchHit>, ContextraError>;
    fn delete_doc(&mut self, doc_key: &str) -> Result<(), ContextraError>;
    fn close(self) -> Result<(), ContextraError>;
}
```


## `tools/storebench/src/backend/sqlite_backend.rs`

### L17 · struct · `SqliteBackend` · pub
```rust
pub struct SqliteBackend {
    db_path: PathBuf,
    writer: Mutex<Connection>,
    readers: Mutex<Vec<Connection>>,
    analyzer_cfg: AnalyzerConfig,
}
```

- L24 · privat · `fn map_sql_err(e: rusqlite::Error) -> ContextraError`
- L28 · privat · `fn configure_connection(conn: &Connection, read_only: bool) -> Result<(), ContextraError>`
- L42 · privat · `fn encode_vector(vec: &[f32]) -> Vec<u8>`
- L50 · privat · `fn decode_cosine(blob: &[u8], query: &[f32], query_norm: f64) -> Option<f64>`
- L74 · privat · `fn build_fts5_query(text: &str, cfg: &AnalyzerConfig) -> Result<Option<String>, ContextraError>`
### L88 · impl · `SqliteBackend`
```rust
impl SqliteBackend {
    fn acquire_reader(&self) -> Result<Connection, ContextraError>
    fn release_reader(&self, conn: Connection)
    fn search_fts( &self, conn: &Connection, fts_query: &str, k: usize, ) -> Result<Vec<SearchHit>, ContextraError>
    fn search_vector( &self, conn: &Connection, query: &[f32], k: usize, ) -> Result<Vec<SearchHit>, ContextraError>
}
```

### L194 · impl · `Backend for SqliteBackend`
```rust
impl Backend for SqliteBackend {
    fn open(dir: &Path, _dim: u32) -> Result<Self, ContextraError>
    fn insert_doc(&mut self, doc_key: &str, chunks: &[ChunkInput]) -> Result<(), ContextraError>
    fn search( &self, text: Option<&str>, vector: Option<&[f32]>, k: usize, ) -> Result<Vec<SearchHit>, ContextraError>
    fn delete_doc(&mut self, doc_key: &str) -> Result<(), ContextraError>
    fn close(self) -> Result<(), ContextraError>
}
```


## `tools/storebench/src/corpus.rs`

### L19 · struct · `CorpusChunk` · pub
```rust
pub struct CorpusChunk {
    pub doc_key: String,
    pub text: String,
    pub vector: Vec<f32>,
}
```

### L30 · struct · `GoldQuestion` · pub
```rust
pub struct GoldQuestion {
    pub id: usize,
    pub query: String,
    pub expected_doc_key: String,
}
```

- L139 · pub · `pub fn gold_chunk_index(g: usize, total_chunks: usize) -> usize`
- L147 · privat · `fn gold_triple(g: usize) -> (usize, usize, usize)`
- L154 · privat · `fn chunk_rng(seed: u64, idx: usize) -> StdRng`
- L163 · pub · `pub fn generate_chunk(seed: u64, idx: usize, total_chunks: usize, dim: usize) -> CorpusChunk`
- L229 · pub · `pub fn generate_gold_set(seed: u64, total_chunks: usize) -> Vec<GoldQuestion>`
### L260 · struct · `QualityMetrics` · pub
```rust
pub struct QualityMetrics {
    pub recall_at_10: f64,
    pub mrr: f64,
    pub queries: usize,
}
```

- L267 · pub · `pub fn brute_force_bm25_reference( seed: u64, num_chunks: usize, questions: &[GoldQuestion], ) -> Result<QualityMetrics, ContextraError>`

## `tools/storebench/src/main.rs`

### L19 · struct · `CliArgs` · privat
```rust
struct CliArgs {
    cmd: String,
    seed: u64,
    out: PathBuf,
    entscheidung: PathBuf,
    backend: Option<BackendKind>,
    dir: Option<PathBuf>,
    count: usize,
    dim: usize,
    repeats: usize,
    settle_secs: u64,
    crash_cycles: usize,
    write_docs: usize,
    rep: usize,
    start_seq: usize,
}
```

- L36 · privat · `fn parse_args() -> Result<CliArgs, ContextraError>`
- L120 · privat · `fn require_backend(cfg: &CliArgs) -> Result<BackendKind, ContextraError>`
- L125 · privat · `fn require_dir(cfg: &CliArgs) -> Result<&Path, ContextraError>`
- L131 · privat · `fn measure_backend(kind: BackendKind, cfg: &CliArgs) -> BackendResults`
- L358 · privat · `fn run(cfg: CliArgs) -> Result<(), ContextraError>`
- L477 · privat · `fn main() -> ExitCode`

## `tools/storebench/src/measure.rs`

### L30 · struct · `SummaryStats` · pub
```rust
pub struct SummaryStats {
    pub median: f64,
    pub min: f64,
    pub max: f64,
    pub samples: Vec<f64>,
}
```

### L37 · impl · `SummaryStats`
```rust
impl SummaryStats {
    pub fn from_samples(mut samples: Vec<f64>) -> Self
}
```

### L69 · struct · `RssSample` · pub
```rust
pub struct RssSample {
    pub vm_rss_bytes: u64,
    pub vm_hwm_bytes: u64,
}
```

### L76 · struct · `ColdStartSample` · pub
```rust
pub struct ColdStartSample {
    pub open_ms: f64,
    pub first_search_ms: f64,
    pub total_ms: f64,
    pub hits: usize,
}
```

### L85 · struct · `SearchSample` · pub
```rust
pub struct SearchSample {
    pub p50_1t_ms: f64,
    pub p95_1t_ms: f64,
    pub p99_1t_ms: f64,
    pub p50_8t_ms: f64,
    pub p95_8t_ms: f64,
    pub p99_8t_ms: f64,
    pub recall_at_10: f64,
    pub mrr: f64,
    pub queries: usize,
}
```

### L99 · struct · `WriteSample` · pub
```rust
pub struct WriteSample {
    pub docs: usize,
    pub elapsed_secs: f64,
    pub docs_per_sec: f64,
}
```

### L107 · struct · `ErasureSample` · pub
```rust
pub struct ErasureSample {
    pub hits: usize,
    pub files_scanned: usize,
    pub search_hits_after_restart: usize,
}
```

### L115 · struct · `CrashResult` · pub
```rust
pub struct CrashResult {
    pub cycles: usize,
    pub total_acked_writes: usize,
    pub lost_acked_writes: usize,
    pub partial_states: usize,
    pub open_failures: usize,
}
```

### L126 · enum · `Measured` · pub
```rust
pub enum Measured<T> {
    Ok { data: T },
    NichtGemessen { reason: String },
}
```

### L133 · struct · `BackendResults` · pub
```rust
pub struct BackendResults {
    pub backend: String,
    pub rss_10k_mib: Measured<SummaryStats>,
    pub hwm_10k_mib: Measured<SummaryStats>,
    pub rss_50k_mib: Measured<SummaryStats>,
    pub hwm_50k_mib: Measured<SummaryStats>,
    pub rss_100k_mib: Measured<SummaryStats>,
    pub hwm_100k_mib: Measured<SummaryStats>,
    pub cold_start_total_ms: Measured<SummaryStats>,
    pub cold_start_open_ms: Measured<SummaryStats>,
    pub search_1t_p50_ms: Measured<SummaryStats>,
    pub search_1t_p95_ms: Measured<SummaryStats>,
    pub search_1t_p99_ms: Measured<SummaryStats>,
    pub search_8t_p50_ms: Measured<SummaryStats>,
    pub search_8t_p95_ms: Measured<SummaryStats>,
    pub search_8t_p99_ms: Measured<SummaryStats>,
    pub recall_at_10: Measured<SummaryStats>,
    pub mrr: Measured<SummaryStats>,
    pub write_docs_per_sec: Measured<SummaryStats>,
    pub erasure_hits: Measured<SummaryStats>,
    pub erasure_files_scanned: Measured<SummaryStats>,
    pub crash: Measured<CrashResult>,
    pub loc_rust: usize,
    pub test_runtime_note: String,
}
```

- L160 · pub · `pub fn read_proc_self_memory() -> Result<RssSample, ContextraError>`
- L179 · pub · `pub fn bench_tempdir() -> Result<tempfile::TempDir, ContextraError>`
- L184 · privat · `fn parse_kib(s: &str) -> Option<u64>`
- L188 · privat · `fn percentile_ms(sorted_ns: &[u64], pct: f64) -> f64`
- L200 · privat · `fn open_backend_dyn( kind: BackendKind, dir: &Path, dim: u32, ) -> Result<Box<dyn DynBackend>, ContextraError>`
### L212 · trait · `DynBackend`
```rust
pub trait DynBackend: Send + Sync {
    fn insert_doc_dyn( &mut self, doc_key: &str, chunks: &[ChunkInput], ) -> Result<(), ContextraError>;
    fn search_dyn( &self, text: Option<&str>, vector: Option<&[f32]>, k: usize, ) -> Result<Vec<crate::backend::SearchHit>, ContextraError>;
    fn delete_doc_dyn(&mut self, doc_key: &str) -> Result<(), ContextraError>;
    fn close_dyn(self: Box<Self>) -> Result<(), ContextraError>;
}
```

### L228 · impl · `<T: Backend + Sync + 'static> DynBackend for T`
```rust
impl<T: Backend + Sync + 'static> DynBackend for T {
    fn insert_doc_dyn( &mut self, doc_key: &str, chunks: &[ChunkInput], ) -> Result<(), ContextraError>
    fn search_dyn( &self, text: Option<&str>, vector: Option<&[f32]>, k: usize, ) -> Result<Vec<crate::backend::SearchHit>, ContextraError>
    fn delete_doc_dyn(&mut self, doc_key: &str) -> Result<(), ContextraError>
    fn close_dyn(self: Box<Self>) -> Result<(), ContextraError>
}
```

- L255 · privat · `fn populate_corpus( be: &mut dyn DynBackend, seed: u64, count: usize, dim: usize, ) -> Result<(), ContextraError>`
- L274 · pub · `pub fn worker_rss( kind: BackendKind, dir: &Path, count: usize, seed: u64, dim: usize, settle_secs: u64, ) -> Result<RssSample, ContextraError>`
- L294 · pub · `pub fn worker_coldstart( kind: BackendKind, dir: &Path, dim: usize, ) -> Result<ColdStartSample, ContextraError>`
- L317 · pub · `pub fn worker_search( kind: BackendKind, dir: &Path, dim: usize, seed: u64, total_chunks: usize, ) -> Result<SearchSample, ContextraError>`
- L405 · pub · `pub fn worker_write( kind: BackendKind, dir: &Path, dim: usize, seed: u64, count: usize, ) -> Result<WriteSample, ContextraError>`
- L426 · pub · `pub fn worker_erasure( kind: BackendKind, dir: &Path, dim: usize, seed: u64, rep: usize, ) -> Result<ErasureSample, ContextraError>`
- L475 · privat · `fn scan_directory_for_bytes(dir: &Path, needle: &[u8]) -> Result<(usize, usize), ContextraError>`
- L500 · pub · `pub fn worker_crash_writer( kind: BackendKind, dir: &Path, dim: usize, seed: u64, start_seq: usize, ) -> Result<(), ContextraError>`
- L529 · pub · `pub fn worker_crash_verify( kind: BackendKind, dir: &Path, dim: usize, seed: u64, acked: &[usize], ) -> Result<(usize, usize), ContextraError>`
- L555 · privat · `fn spawn_worker_json<T: for<'de> Deserialize<'de>>(args: &[String]) -> Result<T, ContextraError>`
- L577 · pub · `pub fn run_prepare_db( kind: BackendKind, dir: &Path, count: usize, seed: u64, dim: usize, ) -> Result<(), ContextraError>`
- L602 · pub · `pub fn measure_rss_scale( kind: BackendKind, count: usize, seed: u64, dim: usize, repeats: usize, settle_secs: u64, ) -> Result<(SummaryStats, SummaryStats), ContextraError>`
- L639 · pub · `pub fn measure_coldstart( kind: BackendKind, db_dir: &Path, dim: usize, repeats: usize, ) -> Result<(SummaryStats, SummaryStats), ContextraError>`
### L666 · struct · `SearchStatsBundle` · pub
```rust
pub struct SearchStatsBundle {
    pub p50_1t: SummaryStats,
    pub p95_1t: SummaryStats,
    pub p99_1t: SummaryStats,
    pub p50_8t: SummaryStats,
    pub p95_8t: SummaryStats,
    pub p99_8t: SummaryStats,
    pub recall_at_10: SummaryStats,
    pub mrr: SummaryStats,
}
```

- L677 · pub · `pub fn measure_search( kind: BackendKind, db_dir: &Path, dim: usize, seed: u64, total_chunks: usize, repeats: usize, ) -> Result<SearchStatsBundle, ContextraError>`
- L730 · pub · `pub fn measure_write_throughput( kind: BackendKind, dim: usize, seed: u64, write_docs: usize, repeats: usize, ) -> Result<SummaryStats, ContextraError>`
- L758 · pub · `pub fn measure_erasure( kind: BackendKind, dim: usize, seed: u64, repeats: usize, ) -> Result<(SummaryStats, SummaryStats), ContextraError>`
- L790 · pub · `pub fn measure_crash( kind: BackendKind, dim: usize, seed: u64, cycles: usize, ) -> Result<CrashResult, ContextraError>`
- L897 · pub · `pub fn count_rust_lines(path: &Path) -> usize`
- L924 · pub · `pub fn run_recall_validation(seed: u64) -> Result<QualityMetrics, ContextraError>`
- L929 · pub · `pub fn default_dim() -> usize`

## `tools/storebench/src/report.rs`

### L15 · struct · `EnvironmentInfo` · pub
```rust
pub struct EnvironmentInfo {
    pub kernel: String,
    pub cpu_model: String,
    pub cpu_cores: usize,
    pub ram_total_mib: u64,
    pub filesystem: String,
    pub rust_version: String,
}
```

### L24 · impl · `EnvironmentInfo`
```rust
impl EnvironmentInfo {
    pub fn collect(work_dir: &Path) -> Self
}
```

### L89 · struct · `RuleEvaluation` · pub
```rust
pub struct RuleEvaluation {
    pub no_crash_loss: bool,
    pub criterion_a_rss: bool,
    pub criterion_b_coldstart: bool,
    pub criterion_c_erasure: bool,
    pub criterion_d_recall: bool,
    pub criteria_won: usize,
    pub recommendation: String,
    pub details: Vec<String>,
}
```

- L100 · privat · `fn median_of(m: &Measured<SummaryStats>) -> Option<f64>`
- L108 · pub · `pub fn evaluate_rule(ctx: &BackendResults, sql: &BackendResults) -> RuleEvaluation`
### L229 · struct · `FullReport` · pub
```rust
pub struct FullReport {
    pub environment: EnvironmentInfo,
    pub seed: u64,
    pub corpus_chunks: usize,
    pub vector_dim: usize,
    pub gold_set_size: usize,
    pub repeats: usize,
    pub brute_force_validation_10k: QualityMetrics,
    pub contextra: BackendResults,
    pub sqlite: BackendResults,
    pub rule_evaluation: RuleEvaluation,
}
```

- L242 · privat · `fn fmt_stat(m: &Measured<SummaryStats>, unit: &str, prec: usize) -> String`
- L253 · pub · `pub fn write_entscheidung_md(path: &Path, report: &FullReport) -> Result<(), ContextraError>`

