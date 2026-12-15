# Crate `contextra-bench`

- Ring: Tooling · Reife: alpha · Pfad: `benchmarks/contextra-bench`
- Items: 139 (struct 35, enum 2, union 0, trait 2, type 4, impl 6, fn 90)

## `benchmarks/contextra-bench/src/adapters.rs`

### L16 · struct · `BenchmarkDocument` · pub
```rust
pub struct BenchmarkDocument {
    pub id: String,
    pub title: String,
    pub body: String,
    pub vector: Option<Vec<f32>>,
}
```

### L25 · struct · `EngineHit` · pub
```rust
pub struct EngineHit {
    pub doc_id: String,
    pub score: f32,
}
```

### L32 · struct · `QueryLatencyStats` · pub
```rust
pub struct QueryLatencyStats {
    pub elapsed: Duration,
    pub hits_returned: usize,
}
```

### L38 · trait · `FullTextEngineAdapter`
```rust
pub trait FullTextEngineAdapter: Send + Sync {
    type Error: std::fmt::Display;
    fn name(&self) -> &'static str;
    fn index_batch(&mut self, docs: &[BenchmarkDocument]) -> Result<Duration, Self::Error>;
    fn search(&self, query: &str, top_k: usize) -> Result<Vec<EngineHit>, Self::Error>;
    fn commit(&mut self) -> Result<(), Self::Error>;
}
```

### L56 · trait · `VectorEngineAdapter`
```rust
pub trait VectorEngineAdapter: Send + Sync {
    type Error: std::fmt::Display;
    fn name(&self) -> &'static str;
    fn dimension(&self) -> usize;
    fn insert_vectors(&mut self, docs: &[BenchmarkDocument]) -> Result<Duration, Self::Error>;
    fn search_knn(&self, query_vector: &[f32], top_k: usize) -> Result<Vec<EngineHit>, Self::Error>;
}
```


## `benchmarks/contextra-bench/src/ann_benchmarks.rs`

### L29 · struct · `AnnBenchResult` · pub
```rust
pub struct AnnBenchResult {
    pub dataset_name: String,
    pub n_vectors: usize,
    pub dimension: usize,
    pub k: usize,
    pub qps_at_recall_90: f64,
    pub qps_at_recall_95: f64,
    pub qps_at_recall_99: f64,
    pub max_recall_at_10: f64,
    pub p50_latency_ms: f64,
    pub p99_latency_ms: f64,
    pub per_ef: Vec<EfPoint>,
}
```

### L47 · struct · `EfPoint` · pub
```rust
pub struct EfPoint {
    pub ef_search: usize,
    pub recall_at_10: f64,
    pub qps: f64,
}
```

- L54 · pub · `pub fn generate_synthetic_vectors(n: usize, dim: usize, seed: u64) -> Vec<Vec<f32>>`
- L69 · privat · `fn euclidean_distance_sq(a: &[f32], b: &[f32]) -> f32`
- L79 · privat · `fn cosine_distance(a: &[f32], b: &[f32]) -> f32`
- L94 · privat · `fn dot_product_distance(a: &[f32], b: &[f32]) -> f32`
- L99 · pub · `pub fn compute_ground_truth( base: &[Vec<f32>], queries: &[Vec<f32>], k: usize, metric: DistanceMetric, ) -> Vec<Vec<usize>>`
- L131 · pub · `pub fn recall_at_k(retrieved: &[u64], ground_truth: &[usize], k: usize) -> f64`
- L155 · pub · `pub async fn run_ann_benchmark( base_vectors: Vec<Vec<f32>>, query_vectors: Vec<Vec<f32>>, ground_truth: Vec<Vec<usize>>, dataset_name: &str, m: usize, ef_construction: usize, ef_search_values: &[usize], ) -> Result<AnnBenchResult>`
- L291 · pub · `pub async fn run_ann_benchmark_synthetic_ci() -> Result<AnnBenchResult>`
- L308 · pub · `pub async fn run_ann_benchmark_synthetic() -> Result<AnnBenchResult>`

## `benchmarks/contextra-bench/src/beir_eval.rs`

### L24 · struct · `BeirDocument` · pub
```rust
pub struct BeirDocument {
    pub id: String,
    pub title: String,
    pub text: String,
}
```

### L31 · struct · `BeirQuery` · pub
```rust
pub struct BeirQuery {
    pub id: String,
    pub query: String,
    pub relevant_docs: Vec<String>,
}
```

### L38 · struct · `BeirMetrics` · pub
```rust
pub struct BeirMetrics {
    pub dataset_name: String,
    pub num_docs: usize,
    pub num_queries: usize,
    pub ndcg_at_10: f64,
    pub recall_at_10: f64,
    pub map_at_100: f64,
    pub latency_p50_ms: f64,
    pub latency_p99_ms: f64,
}
```

- L50 · pub · `pub fn load_beir_corpus(path: &Path) -> Result<Vec<BeirDocument>>`
- L88 · pub · `pub fn load_beir_queries(queries_path: &Path, qrels_path: &Path) -> Result<Vec<BeirQuery>>`
- L192 · pub · `pub fn ndcg_at_k(ranked: &[String], relevant: &HashSet<String>, k: usize) -> f64`
- L221 · pub · `pub fn map_at_k(ranked: &[String], relevant: &HashSet<String>, k: usize) -> f64`
- L246 · pub · `pub fn recall_at_k(ranked: &[String], relevant: &HashSet<String>, k: usize) -> f64`
- L268 · pub · `pub async fn run_beir_eval( db_path: &Path, corpus: &[BeirDocument], queries: &[BeirQuery], dataset_name: &str, use_hybrid: bool, ) -> Result<BeirMetrics>`

## `benchmarks/contextra-bench/src/bin/compare_baseline.rs`

- L11 · privat · `fn print_usage()`
- L20 · privat · `fn main() -> ExitCode`

## `benchmarks/contextra-bench/src/bin/r1_measure.rs`

### L20 · type · `BoxErr` · privat
```rust
type BoxErr = Box<dyn std::error::Error>;
```

### L22 · struct · `Args` · privat
```rust
struct Args {
    docs: u64,
    dim: usize,
    seed: u64,
    queries: usize,
    data_dir: Option<PathBuf>,
    out: PathBuf,
    phase: String,
    r1_confirmed: bool,
    build_secs: f64,
}
```

- L42 · privat · `fn parse() -> Result<Option<Args>, String>`
- L82 · privat · `async fn build(a: &Args, dir: &std::path::Path) -> Result<f64, BoxErr>`
- L116 · privat · `async fn measure(a: &Args, dir: &std::path::Path) -> Result<R1Report, BoxErr>`
- L203 · privat · `fn write_report(r: &R1Report, out: &std::path::Path) -> Result<(), BoxErr>`
- L211 · privat · `async fn run() -> Result<(), BoxErr>`
- L260 · privat · `fn print_report(r: &R1Report)`
- L274 · privat · `fn main() -> Result<(), BoxErr>`

## `benchmarks/contextra-bench/src/bin/scale_100k.rs`

### L13 · struct · `IntervalResult` · pub
```rust
pub struct IntervalResult {
    pub docs_inserted: u64,
    pub insert_rate_docs_per_sec: f64,
    pub search_p50_ns: u64,
    pub search_p95_ns: u64,
    pub search_p99_ns: u64,
    #[serde(default)]
    pub hybrid_p50_ns: u64,
    #[serde(default)]
    pub hybrid_p99_ns: u64,
    pub rss_bytes: u64,
    #[serde(default)]
    pub settle_secs: f64,
    #[serde(default)]
    pub settled: bool,
    #[serde(default)]
    pub recall_at_10: f64,
}
```

- L36 · privat · `fn cosine_dist(a: &[f32], b: &[f32]) -> f64`
### L48 · struct · `ReopenResult` · pub
```rust
pub struct ReopenResult {
    pub open_ms: f64,
    pub first_query_ms: f64,
    pub hits: usize,
    pub recall_at_10: f64,
}
```

### L56 · struct · `ScaleBenchmarkOutput` · pub
```rust
pub struct ScaleBenchmarkOutput {
    pub disclaimer: String,
    pub total_docs_requested: u64,
    pub step_size: u64,
    pub dimension: usize,
    pub seed: u64,
    pub aborted_at_docs: Option<u64>,
    pub error: Option<String>,
    pub intervals: Vec<IntervalResult>,
    #[serde(default)]
    pub reopen: Option<ReopenResult>,
}
```

### L69 · struct · `SimplePrng` · privat
```rust
struct SimplePrng {
    state: u64,
}
```

### L73 · impl · `SimplePrng`
```rust
impl SimplePrng {
    fn new(seed: u64) -> Self
    fn next_u64(&mut self) -> u64
    fn next_f32(&mut self) -> f32
    fn next_vector(&mut self, dim: usize) -> Vec<f32>
}
```

- L105 · privat · `fn read_rss_bytes() -> u64`
- L120 · privat · `fn num_value<T: std::str::FromStr>(args: &[String], i: usize, flag: &str) -> Result<T, String>`
### L129 · type · `CliArgs` · privat
```rust
type CliArgs = (u64, u64, usize, u64, usize, PathBuf);
```

- L131 · privat · `fn parse_cli_args() -> Result<Option<CliArgs>, String>`
- L196 · privat · `fn create_bench_tempdir() -> std::io::Result<TempDir>`
- L206 · privat · `fn write_output(output: &ScaleBenchmarkOutput, out_path: &PathBuf) -> std::io::Result<()>`
- L227 · privat · `async fn measure_recall( col: &BenchStore, all_vecs: &[Vec<f32>], dim: usize, seed: u64, ) -> Result<f64, Box<dyn std::error::Error>>`
- L259 · privat · `async fn run_benchmark() -> Result<(), Box<dyn std::error::Error>>`
- L482 · privat · `fn main() -> Result<(), Box<dyn std::error::Error>>`

## `benchmarks/contextra-bench/src/compare.rs`

### L11 · struct · `LongMemEvalMetricsSummary` · pub
```rust
pub struct LongMemEvalMetricsSummary {
    pub overall_accuracy: f64,
    pub total_cases: usize,
}
```

### L17 · struct · `LocomoMetricsSummary` · pub
```rust
pub struct LocomoMetricsSummary {
    pub overall_recall_at_5: f64,
    pub overall_mrr: f64,
    pub total_eval_cases: usize,
}
```

### L24 · struct · `CombinedMetrics` · pub
```rust
pub struct CombinedMetrics {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_mem_eval: Option<LongMemEvalMetricsSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locomo: Option<LocomoMetricsSummary>,
}
```

### L32 · struct · `MetricComparisonResult` · pub
```rust
pub struct MetricComparisonResult {
    pub has_regression: bool,
    pub errors: Vec<String>,
    pub info_hints: Vec<String>,
    pub pass_messages: Vec<String>,
}
```

- L41 · pub · `pub fn compare_metrics( current: &CombinedMetrics, baseline: &CombinedMetrics, threshold: f64, ) -> MetricComparisonResult`
- L109 · privat · `fn compare_single_metric( metric_name: &str, current_val: f64, baseline_val: f64, threshold: f64, has_regression: &mut bool, errors: &mut Vec<String>, info_hints: &mut Vec<String>, pass_messages: &mut Vec<String>, )`
- L195 · pub · `pub fn compare_metrics_files( current_path: &Path, baseline_path: &Path, threshold: f64, ) -> Result<MetricComparisonResult, String>`

## `benchmarks/contextra-bench/src/engine_harness.rs`

### L23 · struct · `BenchStore` · pub
```rust
pub struct BenchStore {
    engine: Engine,
    col: CollectionHandle,
}
```

### L28 · impl · `BenchStore`
```rust
impl BenchStore {
    pub async fn open(path: &Path, name: &str, dim: u32) -> Result<Self, ContextraError>
    pub async fn reopen(path: &Path, name: &str) -> Result<Self, ContextraError>
    pub async fn insert( &self, key: &str, vector: &[f32], text: String, ) -> Result<(), ContextraError>
    pub async fn search( &self, text: Option<&str>, vector: Option<&[f32]>, k: usize, ) -> Result<Vec<String>, ContextraError>
    pub async fn search_payload( &self, text: Option<&str>, vector: Option<&[f32]>, k: usize, ) -> Result<Vec<(String, usize)>, ContextraError>
    pub fn vector_index_idle(&self) -> bool
    pub async fn close(self) -> Result<(), ContextraError>
}
```


## `benchmarks/contextra-bench/src/main.rs`

### L18 · struct · `GroundTruthQuery` · pub
```rust
pub struct GroundTruthQuery {
    pub query_id: String,
    pub query_text: String,
    pub query_embedding: Vec<f32>,
    pub relevant_doc_ids: Vec<String>,
}
```

### L27 · struct · `SyntheticDocument` · pub
```rust
pub struct SyntheticDocument {
    pub id: String,
    pub title: String,
    pub raw_content: String,
    pub context_prefix: String,
    pub embedding: Vec<f32>,
}
```

### L37 · struct · `BenchmarkMetrics` · pub
```rust
pub struct BenchmarkMetrics {
    pub total_queries: usize,
    pub recall_at_1: f64,
    pub recall_at_3: f64,
    pub recall_at_5: f64,
    pub mrr: f64,
    pub error_rate_at_1: f64,
    pub error_rate_at_5: f64,
}
```

### L49 · struct · `ScenarioComparison` · pub
```rust
pub struct ScenarioComparison {
    pub scenario_name: String,
    #[serde(default)]
    pub status: Option<String>,
    pub baseline_metrics: BenchmarkMetrics,
    pub feature_metrics: BenchmarkMetrics,
    pub recall_at_1_delta_pct: f64,
    pub recall_at_5_delta_pct: f64,
    pub error_rate_reduction_pct: f64,
}
```

### L62 · struct · `BenchmarkReport` · pub
```rust
pub struct BenchmarkReport {
    pub timestamp: String,
    pub corpus_size_docs: usize,
    pub total_test_queries: usize,
    pub scenario_a_context_prefix: ScenarioComparison,
    pub scenario_b_reranking: ScenarioComparison,
}
```

- L70 · privat · `fn pad_vector(v: &[f32], target_dim: usize) -> Vec<f32>`
- L78 · privat · `fn build_evaluation_corpus() -> Vec<SyntheticDocument>`
- L444 · privat · `fn create_synthetic_corpus() -> ( Vec<SyntheticDocument>, Vec<GroundTruthQuery>, Vec<GroundTruthQuery>, )`
- L551 · privat · `fn calculate_metrics( queries: &[GroundTruthQuery], retrieved_results: &[Vec<String>], ) -> BenchmarkMetrics`
- L605 · privat · `async fn run_scenario_a( docs: &[SyntheticDocument], queries: &[GroundTruthQuery], ) -> Result<ScenarioComparison>`
- L690 · privat · `async fn run_scenario_b( _docs: &[SyntheticDocument], _queries: &[GroundTruthQuery], ) -> Result<ScenarioComparison>`
- L700 · privat · `fn generate_markdown_summary(report: &BenchmarkReport) -> String`
- L787 · privat · `fn recall_with_wilson(rate: f64, samples: usize) -> String`
- L808 · privat · `fn main() -> std::result::Result<(), Box<dyn std::error::Error>>`
- L815 · privat · `async fn run() -> std::result::Result<(), Box<dyn std::error::Error>>`
- L994 · privat · `fn current_utc_timestamp() -> String`

## `benchmarks/contextra-bench/src/matrix.rs`

### L22 · enum · `EvaluatedStrategy` · pub
```rust
pub enum EvaluatedStrategy {
    VectorOnly,
    Bm25Only,
    RrfVectorText,
    RrfVectorTextGraph,
    WeightedRrf,
    ScoreNormalizedLinear,
}
```

### L31 · impl · `EvaluatedStrategy`
```rust
impl EvaluatedStrategy {
    pub fn name(&self) -> &'static str
}
```

### L46 · struct · `StrategyMatrixRow` · pub
```rust
pub struct StrategyMatrixRow {
    pub strategy: EvaluatedStrategy,
    pub name: String,
    pub metrics: Option<AggregateMetrics>,
    pub status: String,
}
```

### L55 · struct · `ComparisonMatrixReport` · pub
```rust
pub struct ComparisonMatrixReport {
    pub date: String,
    pub dataset_name: String,
    pub total_queries: usize,
    pub total_documents: usize,
    pub rows: Vec<StrategyMatrixRow>,
}
```

- L64 · pub · `pub fn fuse_via_engine_weighted_rrf(signals: &[WeightedSignal<'_>], k: usize) -> Vec<FusedHit>`

## `benchmarks/contextra-bench/src/metrics.rs`

### L20 · struct · `RelevanceGrade` · pub
```rust
pub struct RelevanceGrade(pub f64);
```

### L24 · struct · `RankedResult` · pub
```rust
pub struct RankedResult {
    pub doc_id: String,
    pub score: f64,
}
```

### L31 · struct · `QueryEvaluation` · pub
```rust
pub struct QueryEvaluation {
    pub query_id: String,
    pub recall_at_10: f64,
    pub ndcg_at_10: f64,
    pub mrr_at_10: f64,
}
```

### L40 · struct · `AggregateMetrics` · pub
```rust
pub struct AggregateMetrics {
    pub total_queries: usize,
    pub recall_at_10: f64,
    pub ndcg_at_10: f64,
    pub mrr_at_10: f64,
    pub latency_p50_us: u64,
    pub latency_p95_us: u64,
    pub latency_p99_us: u64,
    pub peak_rss_bytes: u64,
    pub index_build_duration_ms: u64,
}
```

- L56 · pub · `pub fn calculate_recall_at_k( retrieved: &[RankedResult], ground_truth: &BTreeMap<String, f64>, k: usize, relevance_threshold: f64, ) -> f64`
- L92 · pub · `pub fn calculate_mrr_at_k( retrieved: &[RankedResult], ground_truth: &BTreeMap<String, f64>, k: usize, relevance_threshold: f64, ) -> f64`
- L112 · pub · `pub fn calculate_ndcg_at_k( retrieved: &[RankedResult], ground_truth: &BTreeMap<String, f64>, k: usize, ) -> f64`
- L153 · pub · `pub fn calculate_latency_percentiles(mut latencies: Vec<Duration>) -> (u64, u64, u64)`
- L176 · pub · `pub fn read_process_rss_bytes() -> u64`

## `benchmarks/contextra-bench/src/r1.rs`

### L95 · struct · `SplitMix` · pub
```rust
pub struct SplitMix(u64);
```

### L97 · impl · `SplitMix`
```rust
impl SplitMix {
    pub fn new(seed: u64) -> Self
    pub fn next_u64(&mut self) -> u64
    pub fn next_vector(&mut self, dim: usize) -> Vec<f32>
}
```

### L128 · struct · `Question` · pub
```rust
pub struct Question {
    pub text: String,
    pub expected_key: String,
    pub compound: String,
}
```

- L135 · pub · `pub fn doc_key(n: u64) -> String`
- L139 · privat · `fn compound(i: usize) -> String`
- L153 · pub · `pub fn questions(total_docs: u64) -> Result<Vec<Question>, String>`
- L175 · pub · `pub fn doc_text(n: u64, seed: u64, compound: Option<&str>) -> String`
- L191 · pub · `pub fn percentile(sorted: &[u64], permille: usize) -> u64`
- L200 · pub · `pub fn median(values: &[u64]) -> u64`
### L208 · struct · `HostInfo` · pub
```rust
pub struct HostInfo {
    pub logical_cpus: usize,
    pub mem_total_kib: u64,
    pub data_fs_type: Option<String>,
}
```

- L214 · pub · `pub fn parse_cpu_count(cpuinfo: &str) -> usize`
- L226 · pub · `pub fn parse_mem_total_kib(meminfo: &str) -> Result<u64, String>`
- L236 · pub · `pub fn fs_type_for(mounts: &str, path: &str) -> Option<String>`
### L249 · impl · `HostInfo`
```rust
impl HostInfo {
    pub fn detect(data_dir: &str) -> Result<Self, String>
    pub fn is_r1(&self) -> bool
}
```

- L278 · pub · `pub fn proc_status_bytes(key: &str) -> Result<u64, String>`
### L292 · enum · `Direction` · pub
```rust
pub enum Direction {
    LowerIsBetter,
    HigherIsBetter,
}
```

### L299 · struct · `Metric` · pub
```rust
pub struct Metric {
    pub name: String,
    pub unit: String,
    pub value: f64,
    pub pflicht: f64,
    pub ziel: f64,
    pub status: String,
}
```

### L308 · impl · `Metric`
```rust
impl Metric {
    pub fn new( name: &str, unit: &str, value: f64, pflicht: f64, ziel: f64, dir: Direction, r1_confirmed: bool, ) -> Self
}
```

### L345 · struct · `R1Report` · pub
```rust
pub struct R1Report {
    pub disclaimer: String,
    pub r1_confirmed: bool,
    pub host: HostInfo,
    pub docs: u64,
    pub dim: usize,
    pub seed: u64,
    pub questions: usize,
    pub build_secs: f64,
    pub page_cache_dropped: bool,
    pub metrics: Vec<Metric>,
}
```


## `benchmarks/contextra-bench/src/regression_gate.rs`

### L18 · struct · `RegressionGateResult` · pub
```rust
pub struct RegressionGateResult {
    pub passed: bool,
    pub updated: bool,
    pub message: String,
}
```

- L26 · pub · `pub fn run_regression_gate( results_path: &Path, baseline_path: &Path, threshold: f64, update_baseline: bool, ) -> Result<RegressionGateResult, String>`

