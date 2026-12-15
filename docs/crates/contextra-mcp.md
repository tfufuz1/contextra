# Crate `contextra-mcp`

- Ring: Ring 4 · Reife: beta · Pfad: `crates/contextra-mcp`
- Items: 244 (struct 23, enum 3, union 0, trait 1, type 1, impl 33, fn 183)

## `crates/contextra-mcp/src/bin/contextra-mcp-server.rs`

- L13 · privat · `fn main() -> Result<(), Box<dyn std::error::Error>>`
- L20 · privat · `async fn run() -> Result<(), Box<dyn std::error::Error>>`

## `crates/contextra-mcp/src/config.rs`

- L19 · pub · `pub fn available_compiled_providers() -> Vec<&'static str>`
- L27 · privat · `fn no_provider_error() -> ContextraError`
- L45 · privat · `fn uncompiled_provider_error(provider: &str) -> ContextraError`
- L61 · privat · `fn unknown_provider_error(provider: &str) -> ContextraError`
- L78 · pub · `pub fn verify_embedding_provider( provider: &dyn EmbeddingProvider, expected_dim: Option<usize>, ) -> Result<(), ContextraError>`
### L144 · struct · `ResolvedProviderSetting` · pub(crate)
```rust
pub(crate) struct ResolvedProviderSetting {
    pub value: String,
    pub used_unprefixed_fallback: bool,
}
```

- L150 · pub(crate) · `pub(crate) fn resolve_provider_setting( prefixed: Option<&str>, unprefixed: Option<&str>, ) -> ResolvedProviderSetting`
### L175 · struct · `EmbeddingConfig` · pub
```rust
pub struct EmbeddingConfig {
    pub provider: String,
    pub expected_dim: Option<usize>,
}
```

### L182 · impl · `EmbeddingConfig`
```rust
impl EmbeddingConfig {
    pub fn from_env() -> Self
    pub(crate) fn from_source(env: &dyn EnvSource) -> Self
    pub fn with_expected_dim(mut self, dim: usize) -> Self
    pub fn provider_opt(&self) -> Option<&str>
    pub fn build_provider(&self) -> Result<Arc<dyn EmbeddingProvider>, ContextraError>
}
```

- L231 · pub · `pub fn create_embedding_provider( provider_type: Option<&str>, ) -> Result<Arc<dyn EmbeddingProvider>, ContextraError>`
### L254 · struct · `LlmConfig` · pub
```rust
pub struct LlmConfig {
    pub provider: String,
}
```

### L259 · impl · `LlmConfig`
```rust
impl LlmConfig {
    pub fn from_env() -> Self
    pub(crate) fn from_source(env: &dyn EnvSource) -> Self
    pub fn provider_opt(&self) -> Option<&str>
    pub fn build_generator(&self) -> Result<Arc<dyn LlmTextGenerator>, ContextraError>
}
```

- L300 · pub · `pub fn create_llm_text_generator( provider_type: Option<&str>, ) -> Result<Arc<dyn LlmTextGenerator>, ContextraError>`
### L329 · struct · `MockEmbedder` · pub
```rust
pub struct MockEmbedder {
    dimension: usize,
    all_zero: bool,
}
```

### L335 · impl · `MockEmbedder`
```rust
impl MockEmbedder {
    pub fn new(dimension: usize) -> Self
    pub fn with_zero_vectors(dimension: usize) -> Self
}
```

### L352 · impl · `std::fmt::Display for MockEmbedder`
```rust
impl std::fmt::Display for MockEmbedder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L359 · impl · `EmbeddingProvider for MockEmbedder`
```rust
impl EmbeddingProvider for MockEmbedder {
    fn provider_name(&self) -> &str
    fn embed<'a>( &'a self, _text: &'a str, ) -> contextra_ports::BoxFuture<'a, Result<Vec<f32>, contextra_ports::EmbeddingError>>
    fn embedding_dim(&self) -> usize
}
```

### L389 · struct · `MockLlmGenerator` · pub
```rust
pub struct MockLlmGenerator;
```

### L392 · impl · `std::fmt::Display for MockLlmGenerator`
```rust
impl std::fmt::Display for MockLlmGenerator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L399 · impl · `LlmTextGenerator for MockLlmGenerator`
```rust
impl LlmTextGenerator for MockLlmGenerator {
    fn generate<'a>( &'a self, prompt: &'a str, ) -> contextra_ports::BoxFuture<'a, Result<String, ContextraError>>
}
```


## `crates/contextra-mcp/src/degraded.rs`

### L17 · struct · `NoEmbedder` · pub
```rust
pub struct NoEmbedder;
```

### L19 · impl · `NoEmbedder`
```rust
impl NoEmbedder {
    pub fn shared() -> Arc<dyn EmbeddingProvider>
}
```

### L26 · impl · `EmbeddingProvider for NoEmbedder`
```rust
impl EmbeddingProvider for NoEmbedder {
    fn provider_name(&self) -> &str
    fn embed<'a>(&'a self, _text: &'a str) -> BoxFuture<'a, Result<Vec<f32>, EmbeddingError>>
    fn embedding_dim(&self) -> usize
}
```

### L40 · impl · `McpServer`
```rust
impl McpServer {
    pub fn with_embedding_fingerprint(mut self, fingerprint: Vec<u8>) -> Self
    pub async fn check_fingerprints(&self) -> Result<(), ContextraError>
    pub(crate) fn has_embedder(&self) -> bool
    pub(crate) async fn try_embed(&self, text: &str) -> Option<Vec<f32>>
    pub(crate) async fn try_embed_batch(&self, texts: &[&str]) -> Option<Vec<Vec<f32>>>
    pub(crate) async fn bind_if_unbound( &self, col: CollectionHandle, ) -> Result<CollectionHandle, ContextraError>
    pub async fn backfill_pending(&self) -> Result<usize, ContextraError>
    async fn backfill_document( &self, col: &CollectionHandle, key: &DocKey, principal: &Principal, ) -> Result<usize, ContextraError>
}
```


## `crates/contextra-mcp/src/env_source.rs`

### L10 · trait · `EnvSource`
```rust
pub(crate) trait EnvSource {
    fn var(&self, key: &str) -> Option<String>;
}
```

### L15 · impl · `EnvSource for BTreeMap<String, String>`
```rust
impl EnvSource for BTreeMap<String, String> {
    fn var(&self, key: &str) -> Option<String>
}
```

- L26 · pub(crate) · `pub(crate) fn process_env_snapshot() -> BTreeMap<String, String>`

## `crates/contextra-mcp/src/explain.rs`

### L10 · struct · `ExplainRequest` · pub
```rust
pub struct ExplainRequest {
    pub id: String,
    #[serde(default = "default_collection")]
    pub collection: String,
}
```

- L18 · privat · `fn default_collection() -> String`
### L24 · struct · `ExplainResponse` · pub
```rust
pub struct ExplainResponse {
    pub id: String,
    pub collection: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<ProvenanceRecord>,
    pub explanation: String,
    pub content_provenance: String,
}
```

### L38 · impl · `McpServer`
```rust
impl McpServer {
    pub(crate) async fn handle_explain(&self, args: &Value) -> Result<Value, McpError>
}
```


## `crates/contextra-mcp/src/io.rs`

- L10 · pub · `pub async fn read_line_bounded<R: tokio::io::AsyncBufRead + Unpin>( reader: &mut R, buf: &mut String, max_bytes: usize, ) -> std::io::Result<usize>`

## `crates/contextra-mcp/src/prompt_injection/audit.rs`

### L9 · struct · `SecurityAuditRecord` · pub
```rust
pub struct SecurityAuditRecord {
    pub timestamp: String,
    pub event_type: String,
    pub doc_id: String,
    pub collection: String,
    pub pattern_matched: String,
    pub action_taken: String,
}
```

### L20 · struct · `SecurityAuditLogger` · pub
```rust
pub struct SecurityAuditLogger {
    file_path: Option<PathBuf>,
    in_memory_records: Arc<Mutex<Vec<SecurityAuditRecord>>>,
}
```

### L25 · impl · `SecurityAuditLogger`
```rust
impl SecurityAuditLogger {
    pub fn new(file_path: Option<PathBuf>) -> Self
    pub fn log_event(&self, record: SecurityAuditRecord)
    pub fn get_recorded_events(&self) -> Vec<SecurityAuditRecord>
}
```


## `crates/contextra-mcp/src/prompt_injection/env_tests.rs`

- L8 · privat · `fn env_of(pairs: &[(&str, &str)]) -> BTreeMap<String, String>`

## `crates/contextra-mcp/src/prompt_injection/guard.rs`

### L11 · struct · `NormalizedPattern` · pub
```rust
pub struct NormalizedPattern {
    pub original: String,
    pub collapsed: String,
    pub no_ws: String,
}
```

### L34 · struct · `PromptInjectionGuard` · pub
```rust
pub struct PromptInjectionGuard {
    policy: QuarantinePolicy,
    pub redaction_placeholder: String,
    patterns: Vec<String>,
    normalized_patterns: Vec<NormalizedPattern>,
    audit_logger: SecurityAuditLogger,
    clock: Arc<dyn Clock>,
}
```

### L43 · impl · `std::fmt::Debug for PromptInjectionGuard`
```rust
impl std::fmt::Debug for PromptInjectionGuard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
}
```

### L55 · impl · `Default for PromptInjectionGuard`
```rust
impl Default for PromptInjectionGuard {
    fn default() -> Self
}
```

### L66 · impl · `PromptInjectionGuard`
```rust
impl PromptInjectionGuard {
    pub fn new( policy: QuarantinePolicy, redaction_placeholder: String, patterns: Vec<String>, audit_logger: SecurityAuditLogger, ) -> Self
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self
    pub fn clock(&self) -> &Arc<dyn Clock>
    fn get_timestamp(&self) -> String
    pub fn default_patterns() -> Vec<String>
    pub fn policy(&self) -> QuarantinePolicy
    pub fn patterns(&self) -> &[String]
    pub fn audit_logger(&self) -> &SecurityAuditLogger
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String>
    pub fn from_env() -> Self
    pub(crate) fn from_source(env: &dyn EnvSource) -> Self
    pub fn is_zero_width(c: char) -> bool
    pub fn skeletonize_char(c: char) -> char
    pub fn normalize_text(text: &str) -> String
    pub fn collapse_whitespace(s: &str) -> String
    pub fn strip_whitespace(s: &str) -> String
    pub fn decode_base64(input: &str) -> Option<Vec<u8>>
    pub fn extract_base64_candidates(text: &str) -> Vec<&str>
    pub fn detect_recursive(&self, text: &str, depth: usize) -> Option<String>
    pub fn detect(&self, text: &str) -> Option<String>
    pub fn process_result( &self, doc_id: &str, collection: &str, obj: &mut serde_json::Map<String, serde_json::Value>, ) -> bool
}
```


## `crates/contextra-mcp/src/prompt_injection/policy.rs`

### L17 · enum · `QuarantinePolicy` · pub
```rust
pub enum QuarantinePolicy {
    #[default]
    Strict,
    FlagOnly,
    Escalate,
}
```

### L33 · impl · `QuarantinePolicy`
```rust
impl QuarantinePolicy {
    pub fn from_env() -> Self
    pub(crate) fn from_source(env: &dyn EnvSource) -> Self
}
```

### L103 · struct · `PromptInjectionConfig` · pub
```rust
pub struct PromptInjectionConfig {
    #[serde(default)]
    pub policy: QuarantinePolicy,
    #[serde(default = "default_redaction_placeholder")]
    pub redaction_placeholder: String,
    #[serde(default)]
    pub audit_log_path: Option<String>,
    #[serde(default)]
    pub custom_patterns: Vec<String>,
}
```

- L114 · pub · `pub fn default_redaction_placeholder() -> String`

## `crates/contextra-mcp/src/prompt_injection/tests.rs`

### L325 · struct · `FixedTestClock` · privat
```rust
struct FixedTestClock {
    unix_nanos: u64,
}
```

### L329 · impl · `contextra_ports::Clock for FixedTestClock`
```rust
impl contextra_ports::Clock for FixedTestClock {
    fn now_unix_nanos(&self) -> u64
    fn monotonic_nanos(&self) -> u64
}
```


## `crates/contextra-mcp/src/protocol.rs`

### L16 · enum · `McpError` · pub
```rust
pub enum McpError {
    #[error("{0}")]
    ParseError(String),
    #[error("{0}")]
    InvalidRequest(String),
    #[error("{0}")]
    MethodNotFound(String),
    #[error("{0}")]
    InvalidParams(String),
    #[error("{0}")]
    InternalError(String),
}
```

### L29 · impl · `McpError`
```rust
impl McpError {
    pub fn parse_error(msg: impl Into<String>) -> Self
    pub fn invalid_request(msg: impl Into<String>) -> Self
    pub fn method_not_found(msg: impl Into<String>) -> Self
    pub fn invalid_params(msg: impl Into<String>) -> Self
    pub fn internal_error(msg: impl Into<String>) -> Self
    pub fn code(&self) -> i32
}
```

### L61 · impl · `From<contextra_types::ContextraError> for McpError`
```rust
impl From<contextra_types::ContextraError> for McpError {
    fn from(err: contextra_types::ContextraError) -> Self
}
```

### L71 · impl · `From<String> for McpError`
```rust
impl From<String> for McpError {
    fn from(msg: String) -> Self
}
```

### L77 · impl · `From<&str> for McpError`
```rust
impl From<&str> for McpError {
    fn from(msg: &str) -> Self
}
```

### L84 · struct · `JsonRpcRequest` · pub
```rust
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    #[serde(default)]
    pub id: Option<Value>,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}
```

### L94 · struct · `JsonRpcError` · pub
```rust
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}
```

### L102 · struct · `JsonRpcResponse` · pub
```rust
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}
```

### L111 · impl · `JsonRpcResponse`
```rust
impl JsonRpcResponse {
    pub fn ok(id: Option<Value>, result: Value) -> Self
    pub fn err(id: Option<Value>, code: i32, message: impl Into<String>) -> Self
}
```

- L136 · pub · `pub fn measure_json_depth(val: &Value) -> usize`
- L137 · privat · `fn depth_recursive(val: &Value, current_depth: usize) -> usize`
- L160 · pub · `pub fn validate_json_depth(val: &Value, max_depth: usize) -> Result<(), McpError>`
- L171 · pub · `pub fn response_from_error(id: Option<Value>, err: McpError) -> JsonRpcResponse`

## `crates/contextra-mcp/src/sandbox.rs`

### L12 · type · `Result` · privat
```rust
type Result<T> = std::result::Result<T, ContextraError>;
```

### L17 · struct · `ToolDefinition` · pub
```rust
pub struct ToolDefinition {
    pub name: &'static str,
    pub category: ToolCategory,
    pub description: &'static str,
    pub input_schema: fn() -> Value,
}
```

### L220 · enum · `ToolCategory` · pub
```rust
pub enum ToolCategory {
    DatabaseRead,
    DatabaseWrite,
    DatabaseErase,
    CodeExecution,
    CloudEgress,
}
```

### L235 · struct · `SandboxPolicy` · pub
```rust
pub struct SandboxPolicy {
    pub allow_db_reads: bool,
    pub allow_db_writes: bool,
    pub allow_code_execution: bool,
    pub allow_cloud_egress: bool,
    pub max_execution_ms: u64,
}
```

### L245 · impl · `Default for SandboxPolicy`
```rust
impl Default for SandboxPolicy {
    fn default() -> Self
}
```

### L258 · struct · `McpSandbox` · pub
```rust
pub struct McpSandbox {
    policy: SandboxPolicy,
}
```

### L262 · impl · `McpSandbox`
```rust
impl McpSandbox {
    pub fn new(policy: SandboxPolicy) -> Self
    pub fn policy(&self) -> &SandboxPolicy
    pub fn validate_tool_call(&self, method: &str, _params: &Value) -> Result<()>
    pub fn try_classify_method(method: &str) -> Result<ToolCategory>
    pub fn classify_method(method: &str) -> ToolCategory
    pub async fn execute_with_timeout<F, T, E>( &self, tool_name: &str, fut: F, ) -> std::result::Result<T, E> where F: std::future::Future<Output = std::result::Result<T, E>>, E: From<ContextraError>,
}
```


## `crates/contextra-mcp/src/server.rs`

### L13 · struct · `McpServer` · pub
```rust
pub struct McpServer {
    pub db: Arc<Contextra>,
    pub embedder: Arc<dyn EmbeddingProvider>,
    pub sandbox: Arc<McpSandbox>,
    pub injection_guard: Arc<PromptInjectionGuard>,
    pub tenant_id: Option<TenantId>,
    pub allow_erase: bool,
    pub(crate) fingerprint: Option<Vec<u8>>,
}
```

### L24 · impl · `McpServer`
```rust
impl McpServer {
    pub fn new( db: Arc<Contextra>, embedder: Arc<dyn EmbeddingProvider>, ) -> Result<Self, ContextraError>
    pub fn with_write_permission( db: Arc<Contextra>, embedder: Arc<dyn EmbeddingProvider>, allow_db_writes: bool, ) -> Result<Self, ContextraError>
    pub fn with_sandbox( db: Arc<Contextra>, embedder: Arc<dyn EmbeddingProvider>, sandbox: Arc<McpSandbox>, ) -> Self
    pub fn with_tenant_id(mut self, tenant_id: Option<TenantId>) -> Self
    pub fn with_erase_enabled(mut self, enabled: bool) -> Self
    pub fn with_injection_guard(mut self, injection_guard: Arc<PromptInjectionGuard>) -> Self
    pub async fn run_stdio( self: Arc<Self>, ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
    pub(crate) async fn run_io<R, W>( self: Arc<Self>, mut reader: R, mut stdout: W, ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> where R: tokio::io::AsyncBufRead + Unpin, W: tokio::io::AsyncWrite + Unpin,
}
```


## `crates/contextra-mcp/src/server_dispatch.rs`

- L7 · pub(crate) · `pub(crate) fn response_value(resp: JsonRpcResponse) -> Value`
### L22 · impl · `McpServer`
```rust
impl McpServer {
    pub async fn handle_value(&self, val: Value) -> Option<Value>
    pub async fn handle(&self, req: JsonRpcRequest) -> JsonRpcResponse
}
```


## `crates/contextra-mcp/src/server_tools.rs`

### L12 · impl · `McpServer`
```rust
impl McpServer {
    pub(crate) async fn call_tool(&self, name: &str, args: &Value) -> Result<Value, McpError>
}
```


## `crates/contextra-mcp/src/store_access.rs`

- L22 · pub(crate) · `pub(crate) fn unsupported(capability: &str, reason: &str) -> ContextraError`
- L29 · pub(crate) · `pub(crate) fn collection_name(name: &str) -> Result<CollectionName, McpError>`
- L33 · pub(crate) · `pub(crate) fn doc_key(id: &str) -> Result<DocKey, McpError>`
- L38 · pub(crate) · `pub(crate) fn key_to_string(key: &DocKey) -> String`
- L43 · pub(crate) · `pub(crate) fn metadata_from_json(obj: &Map<String, Value>) -> BTreeMap<String, MetadataScalar>`
- L61 · pub(crate) · `pub(crate) fn metadata_to_json(meta: &BTreeMap<String, MetadataScalar>) -> Map<String, Value>`
- L76 · pub(crate) · `pub(crate) fn hit_to_json(hit: &HydratedHit) -> Map<String, Value>`
- L91 · pub(crate) · `pub(crate) fn document_to_json(doc: &LoadedDocument) -> Map<String, Value>`
- L115 · pub(crate) · `pub(crate) fn chunked_write( collection: CollectionName, key: DocKey, id: &str, text: String, sections: Vec<contextra::Section>, explicit_vector: Option<Vec<f32>>, chunk_vectors: Option<Vec<Vec<f32>>>, metadata: BTreeMap<String, MetadataScalar>, fingerprint: Vec<u8>, ) -> DocumentWrite`
### L187 · impl · `McpServer`
```rust
impl McpServer {
    pub(crate) fn principal(&self) -> Principal
    pub(crate) fn fingerprint_bytes(&self) -> Vec<u8>
    pub(crate) async fn find_collection( &self, name: &str, ) -> Result<Option<CollectionHandle>, McpError>
    pub(crate) async fn open_or_create_collection( &self, name: &str, ) -> Result<CollectionHandle, McpError>
}
```


## `crates/contextra-mcp/src/tests.rs`

### L18 · struct · `MockEmbedder` · privat
```rust
struct MockEmbedder {
    dimension: usize,
}
```

### L22 · impl · `contextra_ports::EmbeddingProvider for MockEmbedder`
```rust
impl contextra_ports::EmbeddingProvider for MockEmbedder {
    fn provider_name(&self) -> &str
    fn embed<'a>( &'a self, _text: &'a str, ) -> BoxFuture<'a, std::result::Result<Vec<f32>, contextra_ports::EmbeddingError>>
    fn embedding_dim(&self) -> usize
    fn embed_batch<'a>( &'a self, texts: &'a [&'a str], ) -> BoxFuture<'a, std::result::Result<Vec<Vec<f32>>, contextra_ports::EmbeddingError>>
}
```

- L46 · privat · `async fn create_mock_server() -> (Arc<McpServer>, TempDir)`
- L50 · privat · `async fn create_mock_server_with_write(allow_db_writes: bool) -> (Arc<McpServer>, TempDir)`
- L54 · privat · `async fn create_mock_server_with_write_and_egress( allow_db_writes: bool, allow_cloud_egress: bool, ) -> (Arc<McpServer>, TempDir)`
- L76 · privat · `fn make_request(method: &str, params: Value) -> JsonRpcRequest`
- L86 · privat · `async fn test_tools_list_returns_all_tools()`
- L127 · privat · `async fn test_unknown_method_rejected_via_code_execution_fail_closed_path()`
- L171 · privat · `async fn test_inv_mcp_classify_1_tools_list_classification_completeness_and_mapping()`
- L242 · privat · `async fn test_contextra_forget_removed_and_rejected()`
- L278 · privat · `async fn test_malformed_json_returns_parse_error()`
- L287 · privat · `async fn test_invalid_rpc_request_returns_invalid_request_code()`
- L301 · privat · `async fn test_request_id_echo_roundtrip()`
- L328 · privat · `async fn test_unknown_method_returns_method_not_found()`
- L339 · privat · `async fn test_missing_required_param_returns_invalid_params_32602()`
- L361 · privat · `async fn test_internal_error_returns_32603()`
- L373 · privat · `async fn test_notification_expects_no_response()`
- L387 · privat · `async fn test_read_line_bounded_enforces_limit()`
- L420 · privat · `async fn test_read_line_bounded_idle_timeout_soft_reset()`
- L462 · privat · `async fn test_stdout_not_polluted_by_logs()`
- L486 · privat · `async fn test_search_validates_empty_or_oversized_query()`
- L506 · privat · `async fn test_contextra_delete_single_doc_fields()`
- L546 · privat · `async fn test_inv_no_forbidden_phrases()`
- L599 · privat · `async fn test_create_collection_with_auto_extraction_param()`
- L662 · privat · `async fn test_insert_validates_vector_nan_inf_and_empty()`
- L693 · privat · `async fn test_insert_validates_oversized_id()`
- L711 · privat · `async fn test_get_validates_oversized_id()`
- L731 · privat · `async fn test_whitespace_collection_name_fallback_or_rejection()`
- L747 · privat · `async fn test_write_tool_rejected_when_read_only()`
- L781 · privat · `async fn test_write_tool_allowed_when_explicitly_enabled()`
- L802 · privat · `async fn test_read_tools_always_allowed_regardless_of_flag()`
- L824 · privat · `async fn test_contextra_search_executes_query_builder_successfully()`
- L861 · privat · `async fn test_protocol_request_deserialization_no_panic()`
- L881 · privat · `async fn test_protocol_response_serialization_no_panic()`
- L897 · privat · `async fn test_batch_request_handling()`
- L954 · privat · `async fn test_unregistered_tools_rejected_fail_closed()`
- L981 · privat · `async fn idle_does_not_terminate()`
- L1013 · privat · `async fn mcp_insert_chunks_twenty_paragraphs_and_searches_matching_section()`
- L1062 · privat · `async fn contextra_recall_liefert_gerahmten_untrusted_kontext()`
- L1087 · privat · `async fn contextra_recall_validiert_eingaben_ohne_klartext()`
- L1102 · privat · `async fn contextra_recall_unbekannte_collection_ist_leer()`
- L1116 · privat · `async fn contextra_compact_braucht_schreibfreigabe()`

## `crates/contextra-mcp/src/tools_crud.rs`

### L8 · impl · `McpServer`
```rust
impl McpServer {
    pub(crate) async fn handle_create_collection(&self, args: &Value) -> Result<Value, McpError>
    pub(crate) async fn handle_drop_collection(&self, args: &Value) -> Result<Value, McpError>
    pub(crate) async fn handle_delete(&self, args: &Value) -> Result<Value, McpError>
}
```


## `crates/contextra-mcp/src/tools_erase.rs`

### L14 · struct · `DocumentErase` · privat
```rust
struct DocumentErase<'a> {
    collection: &'a str,
    id: &'a str,
}
```

- L19 · privat · `fn target(args: &Value) -> Result<DocumentErase<'_>, McpError>`
- L63 · privat · `fn stage_label(stage: EraseStage) -> &'static str`
### L72 · impl · `McpServer`
```rust
impl McpServer {
    pub(crate) async fn handle_erase(&self, args: &Value) -> Result<Value, McpError>
    pub(crate) async fn handle_erase_status(&self, _args: &Value) -> Result<Value, McpError>
    pub(crate) async fn handle_erase_dry_run(&self, args: &Value) -> Result<Value, McpError>
}
```


## `crates/contextra-mcp/src/tools_recall.rs`

- L18 · privat · `fn collection_arg(args: &Value) -> Result<&str, McpError>`
- L36 · privat · `fn capped_usize_arg(args: &Value, key: &str, default: usize, max: u64) -> Result<usize, McpError>`
### L51 · impl · `McpServer`
```rust
impl McpServer {
    pub(crate) async fn handle_recall(&self, args: &Value) -> Result<Value, McpError>
    pub(crate) async fn handle_compact(&self, args: &Value) -> Result<Value, McpError>
}
```


## `crates/contextra-mcp/src/validation.rs`

- L5 · pub · `pub fn is_write_allowed_by_env() -> bool`
- L10 · pub(crate) · `pub(crate) fn write_allowed_from_source(env: &dyn EnvSource) -> bool`
- L22 · pub · `pub fn validate_collection_name(name: &str) -> Result<(), McpError>`

