# Crate `contextra-cli`

- Ring: Ring 4 · Reife: alpha · Pfad: `crates/contextra-cli`
- Items: 85 (struct 19, enum 2, union 0, trait 0, type 0, impl 2, fn 62)

## `crates/contextra-cli/src/commands.rs`

- L19 · privat · `async fn open_db( data_dir: &Path, embed: Option<&EmbedderArgs>, env: &BTreeMap<String, String>, ) -> Result<Contextra, CliError>`
- L39 · privat · `async fn finish_db<T>(db: Contextra, result: Result<T, ContextraError>) -> Result<T, CliError>`
- L48 · privat · `fn collection_name(name: &str) -> Result<CollectionName, CliError>`
- L56 · pub · `pub async fn ingest( data_dir: &Path, args: IngestArgs, env: &BTreeMap<String, String>, ) -> Result<String, CliError>`
- L74 · pub · `pub async fn search( data_dir: &Path, args: SearchArgs, env: &BTreeMap<String, String>, ) -> Result<String, CliError>`
- L92 · pub · `pub async fn delete( data_dir: &Path, args: DeleteArgs, _env: &BTreeMap<String, String>, ) -> Result<String, CliError>`
- L142 · pub · `pub fn verify_erased(data_dir: &Path, args: VerifyErasedArgs) -> Result<(String, u8), CliError>`
- L164 · pub · `pub async fn doctor( data_dir: &Path, args: DoctorArgs, env: &BTreeMap<String, String>, ) -> Result<(String, u8), CliError>`
- L188 · pub · `pub fn wal_inspect(data_dir: &Path, args: &WalInspectArgs) -> Result<(String, u8), CliError>`
- L204 · pub · `pub fn wal_repair(_data_dir: &Path, args: &WalRepairArgs) -> Result<String, CliError>`
- L221 · pub · `pub fn reembed(_data_dir: &Path, _args: &ReembedArgs) -> Result<String, CliError>`

## `crates/contextra-cli/src/config.rs`

### L21 · enum · `Platform` · pub
```rust
pub enum Platform {
    Linux,
    MacOs,
    Windows,
}
```

### L27 · impl · `Platform`
```rust
impl Platform {
    pub fn current() -> Self
}
```

- L48 · pub · `pub fn resolve_data_dir( arg: Option<PathBuf>, env: &BTreeMap<String, String>, platform: Platform, cwd: &Path, ) -> Result<PathBuf, CliError>`
- L78 · privat · `fn default_data_dir( env: &BTreeMap<String, String>, platform: Platform, ) -> Result<PathBuf, CliError>`
- L109 · pub · `pub fn resolve_provider( embed: &EmbedderArgs, env: &BTreeMap<String, String>, ) -> Result<ProviderConfig, CliError>`
- L135 · pub · `pub fn ensure_data_dir(path: &Path) -> Result<(), CliError>`

## `crates/contextra-cli/src/error.rs`

### L11 · struct · `CliError` · pub
```rust
pub struct CliError {
    exit: u8,
    message: String,
    hint: String,
}
```

- L18 · pub · `pub const fn exit_code(class: ErrorClass) -> u8`
- L33 · privat · `const fn hint(class: ErrorClass) -> &'static str`
### L54 · impl · `CliError`
```rust
impl CliError {
    pub fn input(message: String, hint: String) -> Self
    pub fn internal(message: String, hint: String) -> Self
    pub fn finding(exit: u8, message: String, hint: String) -> Self
    pub fn from_contextra(error: &ContextraError) -> Self
    pub fn exit_code(&self) -> u8
    pub fn message(&self) -> &str
    pub fn hint(&self) -> &str
}
```


## `crates/contextra-cli/src/lib.rs`

### L41 · struct · `EmbedderArgs` · pub
```rust
pub struct EmbedderArgs {
    pub embedder: Option<String>,
    pub embed_url: Option<String>,
    pub embed_model: Option<String>,
}
```

### L52 · struct · `McpArgs` · pub
```rust
pub struct McpArgs {
    pub data_dir: Option<PathBuf>,
    pub allow_write: bool,
    pub allow_erase: bool,
    pub embed: EmbedderArgs,
}
```

### L65 · struct · `IngestArgs` · pub
```rust
pub struct IngestArgs {
    pub path: PathBuf,
    pub data_dir: Option<PathBuf>,
    pub collection: String,
    pub json: bool,
    pub embed: EmbedderArgs,
}
```

### L80 · struct · `SearchArgs` · pub
```rust
pub struct SearchArgs {
    pub query: String,
    pub data_dir: Option<PathBuf>,
    pub collection: String,
    pub k: usize,
    pub json: bool,
    pub embed: EmbedderArgs,
}
```

### L97 · struct · `DeleteArgs` · pub
```rust
pub struct DeleteArgs {
    pub source: String,
    pub data_dir: Option<PathBuf>,
    pub collection: String,
    pub report: Option<PathBuf>,
    pub json: bool,
}
```

### L112 · struct · `VerifyErasedArgs` · pub
```rust
pub struct VerifyErasedArgs {
    pub target: String,
    pub data_dir: Option<PathBuf>,
    pub json: bool,
}
```

### L123 · struct · `DoctorArgs` · pub
```rust
pub struct DoctorArgs {
    pub data_dir: Option<PathBuf>,
    pub json: bool,
    pub embed: EmbedderArgs,
}
```

### L134 · struct · `WalInspectArgs` · pub
```rust
pub struct WalInspectArgs {
    pub data_dir: Option<PathBuf>,
    pub json: bool,
}
```

### L143 · struct · `WalRepairArgs` · pub
```rust
pub struct WalRepairArgs {
    pub data_dir: Option<PathBuf>,
    pub confirm: bool,
}
```

### L152 · struct · `ReembedArgs` · pub
```rust
pub struct ReembedArgs {
    pub data_dir: Option<PathBuf>,
    pub collection: String,
    pub embed: EmbedderArgs,
}
```

### L163 · enum · `Command` · pub
```rust
pub enum Command {
    Mcp(McpArgs),
    Ingest(IngestArgs),
    Search(SearchArgs),
    Delete(DeleteArgs),
    VerifyErased(VerifyErasedArgs),
    Doctor(DoctorArgs),
    WalInspect(WalInspectArgs),
    WalRepair(WalRepairArgs),
    Reembed(ReembedArgs),
    Help,
    Version,
}
```

- L192 · pub · `pub fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Command, &'static str>`
- L208 · privat · `fn parse_doctor(mut args: impl Iterator<Item = OsString>) -> Result<DoctorArgs, &'static str>`
- L228 · privat · `fn parse_wal(mut args: impl Iterator<Item = OsString>) -> Result<Command, &'static str>`
- L258 · privat · `fn parse_reembed(mut args: impl Iterator<Item = OsString>) -> Result<ReembedArgs, &'static str>`
- L278 · privat · `fn next_text(args: &mut impl Iterator<Item = OsString>) -> Result<String, &'static str>`
- L282 · privat · `fn try_parse_embedder_flag( flag: Option<&str>, args: &mut impl Iterator<Item = OsString>, embed: &mut EmbedderArgs, ) -> Result<bool, &'static str>`
- L304 · privat · `fn is_flag(arg: &OsString) -> bool`
- L308 · privat · `fn parse_mcp(mut args: impl Iterator<Item = OsString>) -> Result<McpArgs, &'static str>`
- L330 · privat · `fn parse_ingest(mut args: impl Iterator<Item = OsString>) -> Result<IngestArgs, &'static str>`
- L366 · privat · `fn parse_search(mut args: impl Iterator<Item = OsString>) -> Result<SearchArgs, &'static str>`
- L412 · privat · `fn parse_delete(mut args: impl Iterator<Item = OsString>) -> Result<DeleteArgs, &'static str>`
- L445 · privat · `fn parse_verify_erased( mut args: impl Iterator<Item = OsString>, ) -> Result<VerifyErasedArgs, &'static str>`

## `crates/contextra-cli/src/main.rs`

- L15 · privat · `fn environment() -> BTreeMap<String, String>`
- L26 · privat · `fn init_logging(env: &BTreeMap<String, String>)`
- L42 · privat · `fn build_runtime() -> Result<tokio::runtime::Runtime, CliError>`
- L55 · privat · `fn resolve_and_ensure_data_dir( arg: Option<PathBuf>, env: &BTreeMap<String, String>, ) -> Result<PathBuf, CliError>`
- L71 · privat · `fn resolve_existing_data_dir( arg: Option<PathBuf>, env: &BTreeMap<String, String>, ) -> Result<PathBuf, CliError>`
- L85 · privat · `fn finding_exit(code: u8, message: &str) -> Result<(), CliError>`
- L97 · privat · `fn run_command(cmd: Command, env: &BTreeMap<String, String>) -> Result<(), CliError>`
- L161 · privat · `fn report(e: &CliError) -> ExitCode`
- L166 · privat · `fn main() -> ExitCode`

## `crates/contextra-cli/src/mcp.rs`

- L20 · pub · `pub async fn serve( data_dir: &std::path::Path, args: McpArgs, env: BTreeMap<String, String>, ) -> Result<(), CliError>`

## `crates/contextra-cli/src/output.rs`

### L12 · struct · `SearchJson` · privat
```rust
struct SearchJson<'a> {
    results: &'a [SearchHitJson<'a>],
    degraded: Vec<&'static str>,
}
```

### L18 · struct · `SearchHitJson` · privat
```rust
struct SearchHitJson<'a> {
    source: &'a str,
    text: &'a str,
    score: f64,
    chunk_index: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    page: Option<u32>,
}
```

### L28 · struct · `IngestJson` · privat
```rust
struct IngestJson<'a> {
    added: u32,
    updated: u32,
    unchanged: u32,
    removed: u32,
    skipped: Vec<SkippedJson<'a>>,
}
```

### L37 · struct · `SkippedJson` · privat
```rust
struct SkippedJson<'a> {
    path: &'a str,
    reason: &'a str,
}
```

### L43 · struct · `DeleteJson` · privat
```rust
struct DeleteJson {
    stage: String,
    chunks: usize,
    files_scanned: usize,
    occurrences: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    disk_check: Option<&'static str>,
}
```

### L53 · struct · `DeleteReportJson` · privat
```rust
struct DeleteReportJson<'a> {
    source_hash: &'a str,
    stage: &'static str,
    chunks: usize,
    files_scanned: usize,
    bytes_scanned: u64,
    hits: usize,
    timestamp: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    disk_check: Option<&'static str>,
}
```

### L66 · struct · `VerifyErasedJson` · privat
```rust
struct VerifyErasedJson {
    stage: &'static str,
    files_scanned: usize,
    bytes_scanned: u64,
    hits: usize,
    timestamp: u64,
    disk_check: &'static str,
}
```

- L75 · privat · `fn disk_check_label(check: DiskCheck) -> &'static str`
- L84 · privat · `fn stage_label(stage: EraseStage) -> &'static str`
- L93 · privat · `fn to_json<T: Serialize>(value: &T) -> Result<String, CliError>`
- L106 · pub · `pub fn format_search(response: &SearchResponse, json: bool) -> Result<String, CliError>`
- L121 · privat · `fn format_search_hits( hits: &[SearchHitJson<'_>], degraded: bool, json: bool, ) -> Result<String, CliError>`
- L147 · privat · `fn format_hit_text(out: &mut String, rank: usize, hit: &SearchHitJson<'_>)`
- L161 · pub · `pub fn format_ingest(report: &IngestReport, json: bool) -> Result<String, CliError>`
- L201 · pub · `pub fn format_delete(report: &EraseReport, json: bool) -> Result<String, CliError>`
- L225 · pub · `pub fn format_delete_report( source_hash: &str, report: &EraseReport, timestamp: u64, ) -> Result<String, CliError>`
- L252 · pub · `pub fn format_verify_erased(report: &VerifyReport, json: bool) -> Result<String, CliError>`
### L274 · struct · `WalSegmentJson` · privat
```rust
struct WalSegmentJson<'a> {
    seg_id: u32,
    path: String,
    encrypted: bool,
    frames_ok: u64,
    tail_issue: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<&'a str>,
}
```

- L284 · privat · `fn wal_json(segments: &[WalSegment]) -> Vec<WalSegmentJson<'_>>`
- L298 · privat · `fn wal_line(s: &WalSegment) -> String`
- L310 · pub · `pub fn wal_has_findings(segments: &[WalSegment]) -> bool`
- L318 · pub · `pub fn format_wal_inspect(segments: &[WalSegment], json: bool) -> Result<String, CliError>`
- L336 · pub · `pub fn format_doctor(report: &DoctorReport, json: bool) -> Result<String, CliError>`

