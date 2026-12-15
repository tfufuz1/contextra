# Crate `contextra-infer-http`

- Ring: Ring 2 · Reife: alpha · Pfad: `crates/contextra-infer-http`
- Items: 211 (struct 32, enum 5, union 0, trait 5, type 3, impl 25, fn 141)

## `crates/contextra-infer-http/src/client/circuit_breaker.rs`

### L10 · enum · `BreakerStatus` · pub
```rust
pub enum BreakerStatus {
    Closed,
    Open,
    HalfOpen,
}
```

### L21 · struct · `BreakerState` · privat
```rust
struct BreakerState {
    status: BreakerStatus,
    consecutive_failures: u32,
    open_until_nanos: u64,
}
```

### L29 · struct · `CircuitBreaker` · pub
```rust
pub struct CircuitBreaker {
    failure_threshold: u32,
    reset_timeout_nanos: u64,
    state: Mutex<BreakerState>,
}
```

### L35 · impl · `CircuitBreaker`
```rust
impl CircuitBreaker {
    pub fn new(failure_threshold: u32, reset_timeout: Duration) -> Self
    pub fn status(&self, clock: &dyn Clock) -> BreakerStatus
    pub fn check(&self, clock: &dyn Clock) -> Result<(), String>
    fn update_status_locked(&self, state: &mut BreakerState, clock: &dyn Clock)
    pub fn record_success(&self)
    pub fn record_failure(&self, clock: &dyn Clock)
}
```


## `crates/contextra-infer-http/src/client/config.rs`

### L5 · struct · `EndpointPolicy` · pub
```rust
pub struct EndpointPolicy {
    pub allow_remote: bool,
}
```

### L27 · enum · `Dialect` · pub
```rust
pub enum Dialect {
    #[default]
    Ollama,
    OpenAi,
}
```

### L37 · struct · `OllamaConfig` · pub
```rust
pub struct OllamaConfig {
    pub base_url: String,
    pub model: String,
    pub request_timeout: Duration,
    pub connect_timeout: Duration,
    pub read_timeout: Duration,
    pub max_response_bytes: usize,
    pub max_retries: u32,
    pub policy: EndpointPolicy,
    pub failure_threshold: u32,
    pub circuit_reset_timeout: Duration,
    #[serde(default)]
    pub dialect: Dialect,
}
```

### L63 · impl · `Default for OllamaConfig`
```rust
impl Default for OllamaConfig {
    fn default() -> Self
}
```


## `crates/contextra-infer-http/src/client/core.rs`

- L20 · pub · `pub async fn read_response_bytes(response: reqwest::Response, max_bytes: usize) -> Result<Vec<u8>>`
- L49 · pub · `pub async fn read_response_text(response: reqwest::Response, max_bytes: usize) -> Result<String>`
- L60 · pub(crate) · `pub(crate) fn retry_jitter(rng: &dyn Rng) -> Duration`
### L66 · struct · `OllamaClient` · pub
```rust
pub struct OllamaClient {
    pub(crate) config: OllamaConfig,
    pub(crate) client: reqwest::Client,
    pub(crate) client_build_error: Option<String>,
    pub(crate) rng: Arc<dyn Rng>,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) audit_sink: Arc<dyn EgressAuditSink>,
    pub(crate) payload_gate: Arc<dyn PayloadGate>,
    pub(crate) circuit_breaker: Arc<CircuitBreaker>,
}
```

### L77 · impl · `std::fmt::Debug for OllamaClient`
```rust
impl std::fmt::Debug for OllamaClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L92 · impl · `OllamaClient`
```rust
impl OllamaClient {
    pub fn new(base_url: impl Into<String>) -> Self
    pub fn with_config(config: OllamaConfig) -> Self
    pub fn try_with_config( config: OllamaConfig, audit_sink: Arc<dyn EgressAuditSink>, ) -> Result<Self>
    pub fn with_rng(mut self, rng: Arc<dyn Rng>) -> Self
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self
    pub fn with_audit_sink(mut self, audit_sink: Arc<dyn EgressAuditSink>) -> Self
    pub fn with_payload_gate(mut self, payload_gate: Arc<dyn PayloadGate>) -> Self
    fn prepare_request(&self) -> Result<()>
    pub async fn is_available(&self) -> bool
    pub async fn check_availability(&self) -> Result<()>
    pub fn with_defaults() -> Self
    pub fn base_url(&self) -> &str
    pub fn config(&self) -> &OllamaConfig
    pub async fn embed_batch(&self, model: &str, texts: &[&str]) -> Result<Vec<Vec<f32>>>
    pub async fn try_embed_batch(&self, model: &str, texts: &[&str]) -> Result<Vec<Vec<f32>>>
    pub async fn list_models(&self) -> Result<Vec<String>>
    struct TagsResponse {
    models: Vec<ModelTagInfo>,
}
    struct ModelTagInfo {
    name: String,
}
    pub async fn is_model_available(&self, model: &str) -> bool
    pub async fn generate_text(&self, model: &str, prompt: &str) -> Result<String>
    pub async fn generate_text_stream<F, Fut>( &self, model: &str, prompt: &str, mut on_token: F, ) -> Result<String> where F: FnMut(String) -> Fut + Send, Fut: std::future::Future<Output = bool> + Send,
    pub async fn try_generate_text(&self, model: &str, prompt: &str) -> Result<String>
    pub async fn generate(&self, model: &str, prompt: &str) -> Result<String>
    pub async fn try_generate(&self, model: &str, prompt: &str) -> Result<String>
    pub async fn ensure_model_available(&self, model: &str) -> Result<()>
    pub async fn embed(&self, model: &str, text: &str) -> Result<Vec<f32>>
    pub async fn try_embed(&self, model: &str, text: &str) -> Result<Vec<f32>>
    fn openai_url(&self, path: &str) -> String
    async fn openai_embed(&self, model: &str, texts: &[&str]) -> Result<Vec<Vec<f32>>>
    pub async fn chat_with_rag_streaming( &self, model: &str, user_query: &str, context: &str, mut on_token: impl FnMut(String) + Send, ) -> Result<String>
}
```


## `crates/contextra-infer-http/src/client/errors.rs`

- L4 · pub · `pub fn is_transient_network_error(err: &reqwest::Error) -> bool`
- L9 · pub · `pub fn classify_reqwest_error(e: reqwest::Error, base_url: &str, context: &str) -> OllamaError`
- L22 · pub · `pub fn is_transient_error(e: &OllamaError) -> bool`

## `crates/contextra-infer-http/src/client/policy.rs`

### L9 · trait · `EgressAuditSink`
```rust
pub trait EgressAuditSink: Send + Sync + std::fmt::Debug {
    fn audit_egress(&self, endpoint: &str, allowed: bool, reason: &str);
    fn is_noop(&self) -> bool
}
```

### L20 · trait · `PayloadGate`
```rust
pub trait PayloadGate: Send + Sync + std::fmt::Debug {
    fn check_payload(&self, payload: &str) -> Result<()>;
}
```

### L27 · struct · `PermissivePayloadGate` · pub
```rust
pub struct PermissivePayloadGate;
```

### L29 · impl · `PayloadGate for PermissivePayloadGate`
```rust
impl PayloadGate for PermissivePayloadGate {
    fn check_payload(&self, _payload: &str) -> Result<()>
}
```

### L37 · struct · `NoopEgressAuditSink` · pub
```rust
pub struct NoopEgressAuditSink;
```

### L39 · impl · `EgressAuditSink for NoopEgressAuditSink`
```rust
impl EgressAuditSink for NoopEgressAuditSink {
    fn audit_egress(&self, _endpoint: &str, _allowed: bool, _reason: &str)
    fn is_noop(&self) -> bool
}
```

### L49 · struct · `EndpointPolicy` · pub
```rust
pub struct EndpointPolicy {
    pub allow_remote: bool,
    pub allowed_remote_hosts: Vec<String>,
    pub allowed_unix_sockets: Vec<PathBuf>,
}
```

### L58 · impl · `EndpointPolicy`
```rust
impl EndpointPolicy {
    pub fn loopback_only() -> Self
    pub fn check_endpoint(&self, endpoint: &str, audit_sink: &dyn EgressAuditSink) -> Result<()>
}
```


## `crates/contextra-infer-http/src/client/tests.rs`

- L17 · privat · `async fn test_generate_text_returns_string()`
- L25 · privat · `async fn test_segment_synthesizer_implementation()`
- L62 · privat · `async fn test_generate_text_mock_success()`
- L97 · privat · `async fn test_generate_text_empty_prompt_error()`
- L104 · privat · `async fn test_is_available()`
- L132 · privat · `async fn test_embed_retry_on_transient_error()`
- L222 · privat · `fn verify_xml_structure(sys: &str, rag: &str, query: &str)`
- L273 · privat · `async fn test_chat_with_rag_streaming_arbitrary_chunk_splits()`
- L341 · privat · `async fn test_chat_with_rag_streaming_split_chunks()`
- L509 · privat · `async fn test_embed_batch_empty()`
- L520 · privat · `async fn test_chat_with_rag_streaming_http_error()`
- L549 · privat · `async fn test_chat_with_rag_streaming_invalid_json_returns_error()`
- L585 · privat · `async fn test_chat_with_rag_streaming_success()`
- L654 · privat · `async fn test_embed_single_text_success()`
- L683 · privat · `async fn test_batch_embed_count_mismatch_is_error()`
- L715 · privat · `async fn test_batch_embed_success()`
- L752 · privat · `async fn test_embed_batch_chunks_oversized_input()`
- L803 · privat · `async fn test_retry_on_503()`
- L844 · privat · `async fn test_no_retry_on_4xx_codes()`
- L895 · privat · `async fn test_retry_on_500_and_503_with_backoff_timing()`
- L957 · privat · `async fn test_no_retry_on_400()`
- L989 · privat · `async fn test_model_not_found_error_message()`
- L1024 · privat · `async fn test_is_transient_network_error()`
- L1036 · privat · `async fn test_offline_ollama_connection_refused_message()`
- L1046 · privat · `async fn test_check_availability_offline_returns_io_error()`
- L1063 · privat · `async fn test_chat_with_rag_streaming_offline_returns_io_error()`
- L1081 · privat · `async fn test_max_retries_exhaustion()`
- L1112 · privat · `async fn test_embed_batch_fallback_preserves_order()`
- L1173 · privat · `async fn test_mock_server_latency_timeout_resilience()`
- L1223 · privat · `async fn test_mock_server_connection_refused_error_classification()`
- L1233 · privat · `async fn test_ensure_model_available()`
- L1275 · privat · `async fn test_list_models_http_error_and_invalid_json()`
- L1322 · privat · `async fn test_try_generate_mock_success_and_errors()`
- L1440 · privat · `async fn test_system_instruction_contains_grounding_guard( ) -> std::result::Result<(), Box<dyn std::error::Error>>`
- L1485 · privat · `async fn test_system_instruction_preserves_injection_guard( ) -> std::result::Result<(), Box<dyn std::error::Error>>`
- L1530 · privat · `async fn test_llm_text_generator_streaming_ollama_mock()`
- L1665 · privat · `async fn test_client_build_error_fails_closed()`
### L1676 · struct · `TestAuditSink` · privat
```rust
struct TestAuditSink {
    events: std::sync::Arc<parking_lot::Mutex<Vec<(String, bool, String)>>>,
}
```

### L1680 · impl · `EgressAuditSink for TestAuditSink`
```rust
impl EgressAuditSink for TestAuditSink {
    fn audit_egress(&self, endpoint: &str, allowed: bool, reason: &str)
}
```

- L1689 · privat · `async fn test_remote_egress_requires_explicit_audit_sink()`
- L1723 · privat · `async fn test_loopback_allowed_with_noop_audit_sink()`
- L1738 · privat · `async fn test_try_with_config_constructor()`

## `crates/contextra-infer-http/src/client/trait_impls.rs`

### L4 · impl · `contextra_ports::LlmTextGenerator for OllamaClient`
```rust
impl contextra_ports::LlmTextGenerator for OllamaClient {
    fn generate<'a>( &'a self, prompt: &'a str, ) -> contextra_ports::BoxFuture<'a, contextra_types::Result<String>>
}
```

### L17 · impl · `contextra_ports::LlmTextGeneratorStreaming for OllamaClient`
```rust
impl contextra_ports::LlmTextGeneratorStreaming for OllamaClient {
    fn generate_stream<'a>( &'a self, prompt: &'a str, ) -> contextra_ports::BoxStream<'a, contextra_types::Result<String>>
}
```

### L49 · impl · `contextra_ports::SegmentSynthesizer for OllamaClient`
```rust
impl contextra_ports::SegmentSynthesizer for OllamaClient {
    fn synthesize_segment<'a>( &'a self, segment_texts: &'a [&'a str], ) -> contextra_ports::BoxFuture<'a, contextra_types::Result<String>>
    fn model_id(&self) -> &str
}
```


## `crates/contextra-infer-http/src/client/validation.rs`

- L5 · pub · `pub fn xml_escape(input: &str) -> String`
- L19 · pub · `pub fn build_rag_prompt(system_context: &str, rag_context: &str, user_query: &str) -> String`
- L29 · pub · `pub fn validate_text_length(text: &str, field_name: &str) -> Result<()>`
- L40 · pub · `pub fn validate_batch_size(count: usize) -> Result<()>`
- L50 · pub · `pub fn validate_model_name(name: &str) -> Result<()>`

## `crates/contextra-infer-http/src/client/wire.rs`

### L4 · struct · `ChatRequest` · pub(super)
```rust
pub(super) struct ChatRequest {
    pub(super) model: String,
    pub(super) messages: Vec<ChatMessage>,
    pub(super) stream: bool,
}
```

### L11 · struct · `ChatMessage` · pub(super)
```rust
pub(super) struct ChatMessage {
    pub(super) role: String,
    pub(super) content: String,
}
```

### L17 · struct · `ChatStreamChunk` · pub(super)
```rust
pub(super) struct ChatStreamChunk {
    pub(super) message: Option<ChatMessageResponse>,
    #[serde(default)]
    pub(super) done: bool,
}
```

### L24 · struct · `ChatMessageResponse` · pub(super)
```rust
pub(super) struct ChatMessageResponse {
    pub(super) content: String,
}
```

### L29 · struct · `GenerateRequest` · pub(super)
```rust
pub(super) struct GenerateRequest<'a> {
    pub(super) model: &'a str,
    pub(super) prompt: &'a str,
    pub(super) stream: bool,
}
```

### L36 · struct · `GenerateResponse` · pub(super)
```rust
pub(super) struct GenerateResponse {
    pub(super) response: String,
}
```

### L41 · struct · `EmbedRequest` · pub(super)
```rust
pub(super) struct EmbedRequest<'a> {
    pub(super) model: &'a str,
    pub(super) prompt: &'a str,
}
```

### L47 · struct · `EmbedResponse` · pub(super)
```rust
pub(super) struct EmbedResponse {
    pub(super) embedding: Vec<f32>,
}
```

### L53 · struct · `BatchEmbedRequest` · pub(super)
```rust
pub(super) struct BatchEmbedRequest<'a> {
    pub(super) model: &'a str,
    pub(super) input: Vec<&'a str>,
}
```

### L60 · struct · `BatchEmbedResponse` · pub(super)
```rust
pub(super) struct BatchEmbedResponse {
    pub(super) embeddings: Vec<Vec<f32>>,
}
```

### L66 · struct · `OpenAiEmbedResponse` · pub(super)
```rust
pub(super) struct OpenAiEmbedResponse {
    pub(super) data: Vec<OpenAiEmbedding>,
}
```

### L71 · struct · `OpenAiEmbedding` · pub(super)
```rust
pub(super) struct OpenAiEmbedding {
    pub(super) index: usize,
    pub(super) embedding: Vec<f32>,
}
```


## `crates/contextra-infer-http/src/embedding.rs`

### L21 · struct · `OllamaEmbedder` · pub
```rust
pub struct OllamaEmbedder {
    client: OllamaClient,
    model: String,
    concurrency: usize,
    expected_dimension: Option<usize>,
    observed_dimension: Arc<Mutex<Option<usize>>>,
}
```

### L29 · impl · `OllamaEmbedder`
```rust
impl OllamaEmbedder {
    pub fn new(base_url: impl Into<String>, model: impl Into<String>) -> Self
    pub fn with_config(config: OllamaConfig) -> Self
    pub fn from_client(client: OllamaClient, model: impl Into<String>) -> Self
    pub fn with_defaults() -> Self
    pub fn config(&self) -> &OllamaConfig
    pub fn with_concurrency(mut self, concurrency: usize) -> Self
    pub fn with_expected_dimension(mut self, dim: usize) -> Self
    pub fn model(&self) -> &str
    fn check_and_lock_dimension(&self, dim: usize) -> Result<()>
}
```

### L127 · impl · `Embedder for OllamaEmbedder`
```rust
impl Embedder for OllamaEmbedder {
    fn provider_name(&self) -> &str
    fn embed<'a>(&'a self, text: &'a str) -> LocalBoxFuture<'a, Result<Vec<f32>>>
    fn embedding_dim(&self) -> usize
    fn embed_batch<'a>( &'a self, texts: &'a [&'a str], ) -> LocalBoxFuture<'a, Result<Vec<Vec<f32>>>>
}
```

### L167 · impl · `EmbeddingProvider for OllamaEmbedder`
```rust
impl EmbeddingProvider for OllamaEmbedder {
    fn provider_name(&self) -> &str
    fn embed<'a>( &'a self, text: &'a str, ) -> PortsBoxFuture<'a, std::result::Result<Vec<f32>, PortsEmbeddingError>>
    fn embedding_dim(&self) -> usize
    fn embed_batch<'a>( &'a self, texts: &'a [&'a str], ) -> PortsBoxFuture<'a, std::result::Result<Vec<Vec<f32>>, PortsEmbeddingError>>
}
```


## `crates/contextra-infer-http/src/error.rs`

### L8 · enum · `OllamaError` · pub
```rust
pub enum OllamaError {
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("model not found: {0}")]
    ModelNotFound(String),
    #[error("network error: {0}")]
    Network(String),
    #[error("timeout: {0}")]
    Timeout(String),
    #[error("server error: {0}")]
    Server(String),
    #[error("deserialization error: {0}")]
    Deserialization(String),
    #[error("egress policy violation: {0}")]
    EgressViolation(String),
    #[error("circuit breaker open: requests throttled")]
    CircuitBreakerOpen,
    #[error("internal error: {0}")]
    Internal(String),
}
```

### L47 · type · `Result` · pub
```rust
pub type Result<T> = core::result::Result<T, OllamaError>;
```

### L50 · impl · `From<OllamaError> for contextra_types::ContextraError`
```rust
impl From<OllamaError> for contextra_types::ContextraError {
    fn from(err: OllamaError) -> Self
}
```

### L83 · impl · `From<contextra_types::ContextraError> for OllamaError`
```rust
impl From<contextra_types::ContextraError> for OllamaError {
    fn from(err: contextra_types::ContextraError) -> Self
}
```

### L110 · impl · `From<OllamaError> for contextra_ports::EmbeddingError`
```rust
impl From<OllamaError> for contextra_ports::EmbeddingError {
    fn from(err: OllamaError) -> Self
}
```


## `crates/contextra-infer-http/src/factory.rs`

### L26 · enum · `ProviderKind` · pub
```rust
pub enum ProviderKind {
    Ollama,
    OpenAi,
    None,
}
```

### L35 · impl · `FromStr for ProviderKind`
```rust
impl FromStr for ProviderKind {
    type Err = FactoryError;
    fn from_str(s: &str) -> Result<Self, Self::Err>
}
```

### L50 · struct · `ProviderConfig` · pub
```rust
pub struct ProviderConfig {
    pub kind: ProviderKind,
    pub base_url: Option<String>,
    pub model: Option<String>,
    pub allow_remote_endpoint: bool,
    pub request_timeout: Duration,
    pub max_retries: u32,
}
```

### L65 · impl · `ProviderConfig`
```rust
impl ProviderConfig {
    pub fn new(kind: ProviderKind) -> Self
    pub fn from_env(env: &BTreeMap<String, String>) -> Result<Self, FactoryError>
}
```

### L113 · enum · `FactoryError` · pub
```rust
pub enum FactoryError {
    #[error("Unbekannter Embedding-Provider '{0}' (erlaubt: ollama, openai, none)")]
    UnknownProvider(String),
    #[error("Embedding-Endpunkt nicht erlaubt: {0}")]
    EgressDenied(String),
    #[error("Embedding-Provider nicht erreichbar: {0}")]
    Unreachable(String),
    #[error("Embedding-Provider liefert unbrauchbare Antwort: {0}")]
    InvalidProbe(String),
}
```

### L128 · impl · `FactoryError`
```rust
impl FactoryError {
    pub fn is_retryable(&self) -> bool
}
```

### L136 · impl · `From<OllamaError> for FactoryError`
```rust
impl From<OllamaError> for FactoryError {
    fn from(err: OllamaError) -> Self
}
```

### L154 · struct · `ProviderFingerprint` · pub
```rust
pub struct ProviderFingerprint {
    pub provider: &'static str,
    pub model: String,
    pub dim: usize,
    pub normalize: bool,
    pub digest: [u8; 32],
}
```

### L167 · impl · `ProviderFingerprint`
```rust
impl ProviderFingerprint {
    fn new(provider: &'static str, model: String, dim: usize, normalize: bool) -> Self
}
```

### L189 · struct · `BuiltProvider` · pub
```rust
pub struct BuiltProvider {
    pub embedder: Arc<dyn EmbeddingProvider>,
    pub fingerprint: ProviderFingerprint,
}
```

### L196 · impl · `std::fmt::Debug for BuiltProvider`
```rust
impl std::fmt::Debug for BuiltProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L206 · struct · `TracingAuditSink` · privat
```rust
struct TracingAuditSink;
```

### L208 · impl · `EgressAuditSink for TracingAuditSink`
```rust
impl EgressAuditSink for TracingAuditSink {
    fn audit_egress(&self, endpoint: &str, allowed: bool, reason: &str)
}
```

- L219 · privat · `fn host_of(url: &str) -> Result<String, FactoryError>`
- L239 · pub · `pub async fn build(config: &ProviderConfig) -> Result<Option<BuiltProvider>, FactoryError>`

## `crates/contextra-infer-http/src/model_info.rs`

### L17 · struct · `ModelInfo` · pub
```rust
pub struct ModelInfo {
    pub modelfile: Option<String>,
    pub parameter_size: Option<String>,
    pub quantization_level: Option<String>,
}
```

### L24 · impl · `OllamaClient`
```rust
impl OllamaClient {
    pub async fn validate_model_available(&self, model: &str) -> Result<()>
    pub async fn show_model(&self, model: &str) -> Result<ModelInfo>
    struct ShowRequest<'a> {
    name: &'a str,
}
    struct ShowResponse {
    modelfile: Option<String>,
    details: Option<ModelDetails>,
}
    struct ModelDetails {
    parameter_size: Option<String>,
    quantization_level: Option<String>,
}
}
```

- L107 · pub · `pub fn known_dimension(model: &str) -> Option<usize>`

## `crates/contextra-infer-http/src/traits.rs`

### L8 · type · `BoxFuture` · pub
```rust
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
```

### L11 · trait · `Embedder`
```rust
pub trait Embedder: Send + Sync {
    fn provider_name(&self) -> &str;
    fn embed<'a>(&'a self, text: &'a str) -> BoxFuture<'a, Result<Vec<f32>>>;
    fn embedding_dim(&self) -> usize;
    fn embed_batch<'a>(&'a self, texts: &'a [&'a str]) -> BoxFuture<'a, Result<Vec<Vec<f32>>>>;
}
```

### L26 · trait · `AsyncEmbedder`
```rust
pub trait AsyncEmbedder: Send + Sync {
    fn model_name(&self) -> &str;
    fn embed_async<'a>(&'a self, text: &'a str) -> BoxFuture<'a, Result<Vec<f32>>>;
    fn embed_batch_async<'a>( &'a self, texts: &'a [&'a str], ) -> BoxFuture<'a, Result<Vec<Vec<f32>>>>;
}
```

### L41 · trait · `TextGenerator`
```rust
pub trait TextGenerator: Send + Sync {
    fn generate<'a>(&'a self, prompt: &'a str) -> BoxFuture<'a, Result<String>>;
}
```


