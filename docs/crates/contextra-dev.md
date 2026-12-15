# Crate `contextra-dev`

- Ring: – · Reife: – · Pfad: `–`
- Items: 117 (struct 27, enum 1, union 0, trait 1, type 0, impl 11, fn 77)

## `tools/local-llm/contextra-dev/src/bench.rs`

### L21 · struct · `HardwareSnapshot` · pub
```rust
pub struct HardwareSnapshot {
    pub cpu_model: String,
    pub mem_total_mib: u64,
    pub mem_available_mib: u64,
    pub vram_total_mib: u64,
    pub vram_used_mib: u64,
    pub gtt_total_mib: u64,
    pub gtt_used_mib: u64,
    pub ollama_endpoint: String,
}
```

### L33 · struct · `EmbeddingBenchResult` · pub
```rust
pub struct EmbeddingBenchResult {
    pub model: String,
    pub dimension: usize,
    pub single_median_ms: f64,
    pub batch8_total_ms: f64,
    pub batch8_per_doc_ms: f64,
    pub docs_per_sec: f64,
    pub vram_residency_mib: u64,
}
```

### L44 · struct · `RetrievalModeMetrics` · pub
```rust
pub struct RetrievalModeMetrics {
    pub mode: String,
    pub recall_at_1: f64,
    pub recall_at_3: f64,
    pub recall_at_5: f64,
    pub mrr: f64,
    pub p50_search_us: f64,
    pub p95_search_us: f64,
}
```

### L55 · struct · `RetrievalModelEvaluation` · pub
```rust
pub struct RetrievalModelEvaluation {
    pub embed_model: String,
    pub dimension: usize,
    pub corpus_chunks: usize,
    pub queries: usize,
    pub index_build_ms: f64,
    pub bm25_only: RetrievalModeMetrics,
    pub vector_only: RetrievalModeMetrics,
    pub hybrid_rrf: RetrievalModeMetrics,
}
```

### L67 · struct · `ContextualPrefixBenchResult` · pub
```rust
pub struct ContextualPrefixBenchResult {
    pub prefix_llm_model: String,
    pub embed_model: String,
    pub ambiguous_docs: usize,
    pub queries: usize,
    pub prefix_generation_total_ms: f64,
    pub baseline_recall_at_1: f64,
    pub baseline_mrr: f64,
    pub contextual_recall_at_1: f64,
    pub contextual_mrr: f64,
    pub recall_at_1_gain_pct_points: f64,
}
```

### L81 · struct · `LlmProfileBenchResult` · pub
```rust
pub struct LlmProfileBenchResult {
    pub model: String,
    pub task_name: String,
    pub prompt_tokens: u64,
    pub prompt_tok_per_sec: f64,
    pub eval_tokens: u64,
    pub eval_tok_per_sec: f64,
    pub wall_ms: f64,
    pub vram_mib: u64,
    pub zero_panic_compliant: bool,
    pub output_excerpt: String,
}
```

### L95 · struct · `LocalLlmBenchmarkReport` · pub
```rust
pub struct LocalLlmBenchmarkReport {
    pub timestamp_utc: String,
    pub git_head: String,
    pub hardware: HardwareSnapshot,
    pub peak_temp_c: f64,
    pub thermal_cooldown_events: usize,
    pub embedding_benchmarks: Vec<EmbeddingBenchResult>,
    pub retrieval_evaluations: Vec<RetrievalModelEvaluation>,
    pub contextual_retrieval_llm_scenario: ContextualPrefixBenchResult,
    pub llm_profile_benchmarks: Vec<LlmProfileBenchResult>,
}
```

### L107 · struct · `CorpusItem` · privat
```rust
struct CorpusItem {
    doc_id: u64,
    key: &'static str,
    title: &'static str,
    text: &'static str,
}
```

### L114 · struct · `QueryItem` · privat
```rust
struct QueryItem {
    query: &'static str,
    expected_key: &'static str,
}
```

- L119 · pub · `pub async fn run_full_benchmark( ollama: &LocalOllamaClient, repo_root: &Path, output_dir: &Path, mut thermal: ThermalGuard, ) -> Result<LocalLlmBenchmarkReport>`
- L222 · privat · `async fn bench_embedding_model( ollama: &LocalOllamaClient, model: &str, ) -> Result<EmbeddingBenchResult>`
- L303 · privat · `fn build_realistic_corpus() -> (Vec<CorpusItem>, Vec<QueryItem>)`
- L474 · privat · `async fn bench_retrieval_quality( ollama: &LocalOllamaClient, embed_model: &str, ) -> Result<RetrievalModelEvaluation>`
- L576 · privat · `fn compute_retrieval_metrics( mode_name: &str, runs: &[(Vec<String>, &'static str, f64)], ) -> RetrievalModeMetrics`
- L619 · privat · `async fn bench_contextual_prefix_with_llm( ollama: &LocalOllamaClient, thermal: &mut ThermalGuard, ) -> Result<ContextualPrefixBenchResult>`
- L766 · privat · `async fn bench_llm_profiles( ollama: &LocalOllamaClient, thermal: &mut ThermalGuard, ) -> Result<Vec<LlmProfileBenchResult>>`
- L838 · privat · `fn render_markdown_report(r: &LocalLlmBenchmarkReport) -> String`
- L945 · privat · `fn collect_hardware_snapshot(endpoint: &str) -> HardwareSnapshot`
- L979 · privat · `fn parse_meminfo_kib(meminfo: &str, key: &str) -> u64`
- L988 · privat · `fn read_sysfs_bytes(path: &str) -> u64`
- L995 · privat · `fn read_git_head(repo_root: &Path) -> String`
- L1007 · privat · `fn current_iso_timestamp() -> String`

## `tools/local-llm/contextra-dev/src/engine.rs`

### L32 · struct · `StoredChunk` · pub
```rust
pub struct StoredChunk {
    pub doc_id: u64,
    pub rel_path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub kind: String,
    pub title: String,
    pub content: String,
}
```

### L43 · struct · `FileManifestEntry` · privat
```rust
struct FileManifestEntry {
    blake3_hex: String,
    doc_ids: Vec<u64>,
}
```

### L50 · struct · `HybridHit` · pub
```rust
pub struct HybridHit {
    pub chunk: StoredChunk,
    pub rrf_score: f32,
    pub bm25_rank: Option<usize>,
    pub bm25_score: Option<f32>,
    pub vector_rank: Option<usize>,
    pub vector_score: Option<f32>,
}
```

### L61 · struct · `IndexSummary` · pub
```rust
pub struct IndexSummary {
    pub scanned_files: usize,
    pub updated_files: usize,
    pub unchanged_files: usize,
    pub indexed_chunks: usize,
    pub total_active_chunks: usize,
    pub elapsed_ms: f64,
}
```

### L72 · struct · `EngineStatus` · pub
```rust
pub struct EngineStatus {
    pub db_path: String,
    pub dimension: usize,
    pub active_chunks: usize,
    pub tracked_files: usize,
    pub lsm_segments: usize,
    pub lsm_total_bytes: u64,
    pub lsm_memtable_bytes: u64,
    pub hnsw_vectors: usize,
}
```

### L84 · struct · `ContextraDevEngine` · pub
```rust
pub struct ContextraDevEngine {
    db_path: PathBuf,
    dimension: usize,
    storage: Arc<LsmStorage>,
    bm25: Bm25Scorer<LsmStorage>,
    vectors: RwLock<Vectors>,
    next_doc_id: AtomicU64,
    next_tx_id: AtomicU64,
}
```

### L94 · impl · `ContextraDevEngine`
```rust
impl ContextraDevEngine {
    pub async fn open(db_path: impl AsRef<Path>, dimension: usize) -> Result<Self>
    fn alloc_tx(&self) -> TxId
    fn alloc_doc_id(&self) -> u64
    pub async fn insert_embedded_chunks( &self, chunks: &[(StoredChunk, Vec<f32>, Option<String>)], ) -> Result<()>
    pub async fn index_workspace( &self, repo_root: &Path, embedder: &dyn EmbeddingProvider, ) -> Result<IndexSummary>
    pub async fn search_bm25_only(&self, query: &str, k: usize) -> Result<Vec<HybridHit>>
    pub async fn search_vector_only( &self, query_embedding: &[f32], k: usize, ) -> Result<Vec<HybridHit>>
    pub async fn search_hybrid( &self, query: &str, embedder: &dyn EmbeddingProvider, k: usize, ) -> Result<Vec<HybridHit>>
    pub async fn search_hybrid_with_embedding( &self, query: &str, query_vec: &[f32], k: usize, ) -> Result<Vec<HybridHit>>
    fn search_vectors(&self, query: &[f32], k: usize) -> Result<Vec<(u64, f32)>>
    pub async fn load_chunk(&self, doc_id: u64) -> Result<Option<StoredChunk>>
    pub async fn status(&self) -> Result<EngineStatus>
}
```

### L595 · struct · `Vectors` · privat
```rust
struct Vectors {
    index: VectorIndex,
    live: RoaringBitmap,
}
```

### L600 · impl · `Vectors`
```rust
impl Vectors {
    fn new() -> Self
    fn insert(&mut self, doc_id: u64, vector: &[f32]) -> Result<()>
    fn delete(&mut self, doc_id: u64) -> Result<()>
    fn search(&self, query: &[f32], k: usize) -> Result<Vec<(u64, f32)>>
    fn live_count(&self) -> usize
}
```

- L643 · privat · `async fn read_u64_meta(storage: &LsmStorage, key: &[u8]) -> Result<Option<u64>>`
- L656 · privat · `fn format_u64_key(prefix: &str, id: u64) -> String`
- L660 · privat · `fn parse_prefixed_u64(key: &[u8], prefix: &str) -> Option<u64>`
- L666 · privat · `fn encode_f32_vec(vec: &[f32]) -> Vec<u8>`
- L674 · privat · `fn decode_f32_vec(bytes: &[u8], expected_dim: usize) -> Option<Vec<f32>>`
- L691 · privat · `fn collect_workspace_files(repo_root: &Path) -> Result<Vec<PathBuf>>`
- L712 · privat · `fn walk_selected(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()>`
- L779 · privat · `fn chunk_source_file(rel_path: &str, text: &str) -> Vec<(usize, usize, String, String, String)>`

## `tools/local-llm/contextra-dev/src/main.rs`

### L27 · struct · `Cli` · privat
```rust
struct Cli {
    #[arg(long, default_value = "/home/freddy/Projekte/contextra")]
    repo: PathBuf,
    #[arg(
        long,
        default_value = "/home/freddy/Projekte/contextra/target/local-llm/contextra-repo-db"
    )]
    db: PathBuf,
    #[arg(long)]
    ollama_url: Option<String>,
    #[arg(long, default_value = "nomic-embed-text:latest")]
    embed_model: String,
    #[command(subcommand)]
    command: Commands,
}
```

### L52 · enum · `Commands` · privat
```rust
enum Commands {
    Index,
    Search {
        query: String,
        #[arg(short, long, default_value_t = 6)]
        k: usize,
    },
    Ask {
        question: String,
        #[arg(short, long, default_value = "contextra-coder")]
        model: String,
        #[arg(short, long, default_value_t = 6)]
        k: usize,
        #[arg(long)]
        rewrite: bool,
    },
    Status,
    Mcp {
        #[arg(long, default_value = "contextra-coder")]
        model: String,
    },
    Bench {
        #[arg(
            long,
            default_value = "/home/freddy/Projekte/contextra/benchmarks/results"
        )]
        output_dir: PathBuf,
        #[arg(long, default_value_t = 86.0)]
        soft_temp_c: f64,
        #[arg(long, default_value_t = 78.0)]
        resume_temp_c: f64,
        #[arg(long, default_value_t = 94.0)]
        abort_temp_c: f64,
    },
}
```

- L106 · privat · `async fn main() -> Result<()>`

## `tools/local-llm/contextra-dev/src/mcp.rs`

### L16 · struct · `DevMcpServer` · pub
```rust
pub struct DevMcpServer {
    repo_root: PathBuf,
    engine: ContextraDevEngine,
    ollama: LocalOllamaClient,
    embedder: LocalOllamaEmbedder,
    default_chat_model: String,
    rewriter_model: String,
}
```

### L25 · impl · `DevMcpServer`
```rust
impl DevMcpServer {
    pub fn new( repo_root: PathBuf, engine: ContextraDevEngine, ollama: LocalOllamaClient, embedder: LocalOllamaEmbedder, default_chat_model: String, rewriter_model: String, ) -> Self
    pub async fn run_stdio(&self) -> Result<()>
    async fn dispatch(&self, req: Value) -> Option<Value>
    async fn call_tool(&self, name: &str, args: Value) -> Result<String>
}
```

### L239 · struct · `RagQueryOptions` · pub
```rust
pub struct RagQueryOptions<'a> {
    pub question: &'a str,
    pub chat_model: &'a str,
    pub rewriter_model: &'a str,
    pub k: usize,
    pub use_rewrite: bool,
}
```

- L247 · pub · `pub async fn answer_with_contextra_rag( engine: &ContextraDevEngine, ollama: &LocalOllamaClient, embedder: &LocalOllamaEmbedder, opts: RagQueryOptions<'_>, ) -> Result<String>`
- L327 · pub · `pub fn format_hits_markdown(query: &str, hits: &[HybridHit]) -> String`
- L349 · privat · `fn tool_definitions() -> Value`
- L396 · privat · `fn rpc_ok(id: Value, result: Value) -> Value`
- L404 · privat · `fn rpc_error(id: Value, code: i32, message: &str) -> Value`
- L415 · privat · `async fn write_json_line(stdout: &mut tokio::io::Stdout, val: &Value) -> Result<()>`

## `tools/local-llm/contextra-dev/src/ollama.rs`

### L29 · struct · `GenerationMetrics` · pub
```rust
pub struct GenerationMetrics {
    pub model: String,
    pub response: String,
    pub prompt_tokens: u64,
    pub prompt_eval_ms: f64,
    pub prompt_tok_per_sec: f64,
    pub eval_tokens: u64,
    pub eval_ms: f64,
    pub eval_tok_per_sec: f64,
    pub wall_ms: f64,
}
```

### L43 · struct · `InstalledModel` · pub
```rust
pub struct InstalledModel {
    pub name: String,
    pub size_bytes: u64,
    pub parameter_size: Option<String>,
    pub quantization_level: Option<String>,
}
```

### L52 · struct · `RunningModel` · pub
```rust
pub struct RunningModel {
    pub name: String,
    pub size_bytes: u64,
    pub size_vram_bytes: u64,
}
```

### L60 · struct · `LocalOllamaClient` · pub
```rust
pub struct LocalOllamaClient {
    host_header: String,
    port: u16,
    base_url: String,
    timeout: Duration,
}
```

### L67 · impl · `LocalOllamaClient`
```rust
impl LocalOllamaClient {
    pub fn new(base_url: &str) -> Result<Self>
    pub async fn auto_detect(explicit_url: Option<&str>) -> Result<Self>
    pub fn base_url(&self) -> &str
    pub async fn ping(&self) -> bool
    async fn request_json(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value>
    pub async fn list_models(&self) -> Result<Vec<InstalledModel>>
    pub async fn list_running(&self) -> Result<Vec<RunningModel>>
    pub async fn unload_model(&self, model: &str)
    pub async fn embed_texts(&self, model: &str, texts: &[&str]) -> Result<Vec<Vec<f32>>>
    pub async fn chat_with_metrics( &self, model: &str, system: Option<&str>, user_prompt: &str, max_tokens: u32, temperature: f32, enable_thinking: bool, ) -> Result<GenerationMetrics>
}
```

- L408 · privat · `async fn read_chunked_body<R: AsyncBufReadExt + Unpin>(reader: &mut R) -> Result<Vec<u8>>`
- L437 · pub · `pub fn known_embedding_dim(model: &str) -> usize`
### L454 · struct · `LocalOllamaEmbedder` · pub
```rust
pub struct LocalOllamaEmbedder {
    client: LocalOllamaClient,
    model: String,
    dimension: usize,
}
```

### L460 · impl · `LocalOllamaEmbedder`
```rust
impl LocalOllamaEmbedder {
    pub fn new(client: LocalOllamaClient, model: impl Into<String>, dimension: usize) -> Self
    pub fn model(&self) -> &str
}
```

### L474 · impl · `EmbeddingProvider for LocalOllamaEmbedder`
```rust
impl EmbeddingProvider for LocalOllamaEmbedder {
    fn provider_name(&self) -> &str
    fn embedding_dim(&self) -> usize
    fn embed<'a>( &'a self, text: &'a str, ) -> BoxFuture<'a, std::result::Result<Vec<f32>, EmbeddingError>>
    fn embed_batch<'a>( &'a self, texts: &'a [&'a str], ) -> BoxFuture<'a, std::result::Result<Vec<Vec<f32>>, EmbeddingError>>
}
```

### L535 · struct · `LocalOllamaGenerator` · pub
```rust
pub struct LocalOllamaGenerator {
    client: LocalOllamaClient,
    model: String,
    max_tokens: u32,
    temperature: f32,
}
```

### L542 · impl · `LocalOllamaGenerator`
```rust
impl LocalOllamaGenerator {
    pub fn new(client: LocalOllamaClient, model: impl Into<String>) -> Self
    pub fn with_max_tokens(mut self, max_tokens: u32) -> Self
}
```

- L559 · privat · `fn read_ollama_env_url() -> Option<String>`
### L567 · impl · `LlmTextGenerator for LocalOllamaGenerator`
```rust
impl LlmTextGenerator for LocalOllamaGenerator {
    fn generate<'a>(&'a self, prompt: &'a str) -> BoxFuture<'a, contextra_types::Result<String>>
}
```

### L589 · trait · `QueryRewriter`
```rust
pub trait QueryRewriter: Send + Sync {
    fn rewrite<'a>( &'a self, original_query: &'a str, current_results: &'a [ScoredEntry], ) -> BoxFuture<'a, contextra_types::Result<Vec<String>>>;
}
```

### L598 · impl · `QueryRewriter for LocalOllamaGenerator`
```rust
impl QueryRewriter for LocalOllamaGenerator {
    fn rewrite<'a>( &'a self, original_query: &'a str, current_results: &'a [ScoredEntry], ) -> BoxFuture<'a, contextra_types::Result<Vec<String>>>
}
```


## `tools/local-llm/contextra-dev/src/thermal.rs`

### L18 · struct · `ThermalReading` · pub
```rust
pub struct ThermalReading {
    pub acpitz_c: Option<f64>,
    pub k10temp_c: Option<f64>,
    pub amdgpu_c: Option<f64>,
    pub max_c: f64,
}
```

### L27 · struct · `ThermalGuard` · pub
```rust
pub struct ThermalGuard {
    pub soft_limit_c: f64,
    pub resume_temp_c: f64,
    pub hard_abort_c: f64,
    pub max_cooldown_secs: u64,
    pub peak_observed_c: f64,
    pub cooldown_events: usize,
}
```

### L42 · impl · `Default for ThermalGuard`
```rust
impl Default for ThermalGuard {
    fn default() -> Self
}
```

### L55 · impl · `ThermalGuard`
```rust
impl ThermalGuard {
    pub fn read_sensors() -> ThermalReading
    pub async fn ensure_safe(&mut self, stage: &str) -> Result<ThermalReading>
}
```

- L156 · privat · `fn read_millideg_file(path: &Path) -> Option<f64>`

