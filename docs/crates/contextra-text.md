# Crate `contextra-text`

- Ring: Ring 0 · Reife: beta · Pfad: `crates/contextra-text`
- Items: 491 (struct 60, enum 9, union 0, trait 9, type 15, impl 73, fn 325)

## `crates/contextra-text/src/analyzer.rs`

### L35 · enum · `Lang` · pub
```rust
pub enum Lang {
    #[default]
    De,
    En,
}
```

### L45 · struct · `DomainSet` · pub
```rust
pub struct DomainSet {
    pub legal: bool,
    pub medical: bool,
}
```

### L54 · struct · `AnalyzerLimits` · pub
```rust
pub struct AnalyzerLimits {
    pub max_input_bytes: usize,
    pub max_terms: usize,
}
```

### L61 · impl · `Default for AnalyzerLimits`
```rust
impl Default for AnalyzerLimits {
    fn default() -> Self
}
```

### L72 · struct · `AnalyzerConfig` · pub
```rust
pub struct AnalyzerConfig {
    pub lang: Lang,
    pub domains: DomainSet,
    pub limits: AnalyzerLimits,
}
```

### L83 · struct · `Term` · pub
```rust
pub struct Term(Box<str>);
```

### L85 · impl · `Term`
```rust
impl Term {
    pub(crate) fn from_stored(term: &str) -> Self
    pub fn as_str(&self) -> &str
}
```

### L100 · struct · `Analysis` · pub
```rust
pub struct Analysis {
    pub terms: Vec<Term>,
    pub doc_len: u32,
    pub splitter_limit_hits: u32,
}
```

### L109 · impl · `Analysis`
```rust
impl Analysis {
    fn push(&mut self, term: String, increment: u32, limit: usize) -> Result<()>
}
```

- L123 · privat · `fn stopwords(lang: Lang) -> &'static BTreeSet<String>`
- L133 · privat · `fn vocabularies(domains: DomainSet) -> Vec<&'static dyn DomainVocabulary>`
### L145 · struct · `Lexicon` · privat
```rust
struct Lexicon {
    splitter: GermanCompoundSplitter,
    protected: BTreeSet<String>,
}
```

- L150 · privat · `fn lexicon(domains: DomainSet) -> &'static Lexicon`
- L178 · pub · `pub fn analyze(text: &str, cfg: &AnalyzerConfig, out: &mut Analysis) -> Result<()>`
- L231 · pub · `pub fn analyze_query(text: &str, cfg: &AnalyzerConfig) -> Result<Vec<Term>>`
- L241 · pub · `pub fn analyzer_fingerprint(cfg: &AnalyzerConfig) -> [u8; 16]`
- L267 · privat · `fn push_word(word: &str, cfg: &AnalyzerConfig, out: &mut Analysis) -> Result<()>`
- L318 · privat · `fn light_stem(word: &str) -> Option<&str>`
- L338 · privat · `fn is_surrounding_punctuation(c: char) -> bool`
- L368 · privat · `fn is_identifier(chunk: &str) -> bool`
- L381 · privat · `fn is_iban_head(chunk: &str) -> bool`
- L395 · privat · `fn is_iban_group(chunk: &str) -> bool`
- L403 · privat · `fn paragraph_references(text: &str) -> Vec<String>`
- L435 · privat · `fn take_number(rest: &mut &str) -> Option<String>`
- L450 · privat · `fn take_while<'a>(rest: &mut &'a str, keep: impl Fn(char) -> bool) -> &'a str`

## `crates/contextra-text/src/bm25.rs`

### L39 · struct · `BM25` · pub
```rust
pub struct BM25 {
    pub k1: f32,
    pub b: f32,
}
```

### L44 · impl · `BM25`
```rust
impl BM25 {
    pub fn new(k1: f32, b: f32) -> Result<Self>
    pub fn score_term(&self, tf: u32, doc_len: u32, avg_doc_len: f32, df: u32, n: u32) -> f32
}
```

### L70 · impl · `Default for BM25`
```rust
impl Default for BM25 {
    fn default() -> Self
}
```

- L89 · pub · `pub fn score_term(tf: u32, doc_len: u32, avg_doc_len: f32, df: u32, n: u32) -> f32`
- L101 · pub · `pub fn score_term_with_params( tf: u32, doc_len: u32, avg_doc_len: f32, df: u32, n: u32, k1: f32, b: f32, ) -> f32`
### L138 · type · `FieldId` · pub
```rust
pub type FieldId = u32;
```

### L143 · struct · `FieldWeight` · pub
```rust
pub struct FieldWeight {
    pub field_id: FieldId,
    pub weight: f32,
    pub b: f32,
}
```

### L149 · impl · `FieldWeight`
```rust
impl FieldWeight {
    pub fn new(field_id: FieldId, weight: f32, b: f32) -> Result<Self>
}
```

### L174 · struct · `BM25F` · pub
```rust
pub struct BM25F {
    pub k1: f32,
    pub field_weights: Vec<FieldWeight>,
    cached_weights: Vec<(FieldId, f32, f32)>,
}
```

### L180 · impl · `BM25F`
```rust
impl BM25F {
    pub fn new(k1: f32, field_weights: Vec<FieldWeight>) -> Result<Self>
    pub fn score_term( &self, field_term_frequencies: &[(FieldId, u32, u32, f32)], df: u32, n: u32, ) -> f32
}
```

- L222 · pub · `pub fn score_term_bm25f( field_term_frequencies: &[(FieldId, u32, u32, f32)], field_weights: &[(FieldId, f32, f32)], k1: f32, df: u32, n: u32, ) -> f32`

## `crates/contextra-text/src/contract.rs`

### L3 · enum · `Error` · pub
```rust
pub enum Error {
    #[error("ungültige Eingabedaten: {0}")]
    InvalidInput(&'static str),
    #[error("Kapazitätsgrenze überschritten: gefordert {requested}, maximal {maximum}")]
    CapacityExceeded { requested: usize, maximum: usize },
    #[error("E/A-Fehler: {0}")]
    Io(#[from] std::io::Error),
    #[error("interner Zustandskonflikt: {0}")]
    StateConflict(&'static str),
    #[error("beschädigte Daten: {0}")]
    Corrupt(&'static str),
}
```

### L15 · type · `Result` · pub
```rust
pub type Result<T> = core::result::Result<T, Error>;
```

### L17 · struct · `DocKey` · pub
```rust
pub struct DocKey(pub u128);
```

### L19 · impl · `From<u64> for DocKey`
```rust
impl From<u64> for DocKey {
    fn from(val: u64) -> Self
}
```

### L26 · impl · `From<u128> for DocKey`
```rust
impl From<u128> for DocKey {
    fn from(val: u128) -> Self
}
```

### L33 · struct · `Epoch` · pub
```rust
pub struct Epoch(pub u64);
```


## `crates/contextra-text/src/domain/legal_de.rs`

- L18 · privat · `fn get_parsed_legal() -> &'static ParsedVocabulary`
### L24 · struct · `LegalDomainVocabulary` · pub
```rust
pub struct LegalDomainVocabulary;
```

### L26 · impl · `DomainVocabulary for LegalDomainVocabulary`
```rust
impl DomainVocabulary for LegalDomainVocabulary {
    fn compound_stems(&self) -> &'static [&'static str]
    fn protected_terms(&self) -> &'static [&'static str]
    fn domain_id(&self) -> &'static str
}
```

- L42 · pub · `pub fn get_legal_compound_stems() -> &'static [&'static str]`
- L48 · pub · `pub fn get_legal_protected_terms() -> &'static [&'static str]`

## `crates/contextra-text/src/domain/medical_de.rs`

- L18 · privat · `fn get_parsed_medical() -> &'static ParsedVocabulary`
### L24 · struct · `MedicalDomainVocabulary` · pub
```rust
pub struct MedicalDomainVocabulary;
```

### L26 · impl · `DomainVocabulary for MedicalDomainVocabulary`
```rust
impl DomainVocabulary for MedicalDomainVocabulary {
    fn compound_stems(&self) -> &'static [&'static str]
    fn protected_terms(&self) -> &'static [&'static str]
    fn domain_id(&self) -> &'static str
}
```

- L42 · pub · `pub fn get_medical_compound_stems() -> &'static [&'static str]`
- L48 · pub · `pub fn get_medical_protected_terms() -> &'static [&'static str]`

## `crates/contextra-text/src/domain/mod.rs`

### L21 · trait · `DomainVocabulary`
```rust
pub trait DomainVocabulary: Send + Sync {
    fn compound_stems(&self) -> &'static [&'static str];
    fn protected_terms(&self) -> &'static [&'static str];
    fn domain_id(&self) -> &'static str;
}
```

### L31 · struct · `ParsedVocabulary` · pub(crate)
```rust
pub(crate) struct ParsedVocabulary {
    pub compound_stems: Vec<&'static str>,
    pub protected_terms: Vec<&'static str>,
}
```

- L36 · pub(crate) · `pub(crate) fn parse_domain_resource(raw: &'static str) -> ParsedVocabulary`

## `crates/contextra-text/src/erasure.rs`

### L17 · trait · `TextTxSource`
```rust
pub trait TextTxSource: Send + Sync {
    fn begin<'a>(&'a self) -> BoxFuture<'a, Result<TxId>>;
    fn rollback<'a>(&'a self, tx: TxId) -> BoxFuture<'a, Result<()>>;
    fn register_collapse<'a>( &'a self, keys: Vec<Vec<u8>>, seq: contextra_types::Seq, ) -> BoxFuture<'a, Result<()>>;
}
```

### L30 · struct · `TextErasureConfig` · pub
```rust
pub struct TextErasureConfig {
    pub terms_per_tx: usize,
    pub fallback_dictionary_scan: bool,
}
```

### L37 · impl · `Default for TextErasureConfig`
```rust
impl Default for TextErasureConfig {
    fn default() -> Self
}
```

### L47 · struct · `TextErasure` · pub
```rust
pub struct TextErasure<S: StorageEngine> {
    index: Arc<InvertedIndex<S>>,
    tx: Arc<dyn TextTxSource>,
    cfg: TextErasureConfig,
    gate: Arc<dyn ReadGate>,
    scanner: TextScanner<S>,
    erased_docs: RwLock<Arc<BTreeSet<DocId>>>,
}
```

### L56 · impl · `<S: StorageEngine> TextErasure<S>`
```rust
impl<S: StorageEngine> TextErasure<S> {
    pub fn new( index: Arc<InvertedIndex<S>>, tx: Arc<dyn TextTxSource>, cfg: TextErasureConfig, gate: Arc<dyn ReadGate>, ) -> Self
    fn docs_for(&self, scope: &ResolvedScope) -> BTreeSet<DocId>
    fn covers_index(&self, scope: &ResolvedScope) -> bool
    fn layer_error(kind: LayerErrorKind, detail: &'static str) -> LayerError
    async fn read_shared_key( &self, reader: &dyn PrivilegedRead, key: &[u8], ) -> std::result::Result<Option<Bytes>, ErasureError>
    async fn scan_shared_prefix( &self, reader: &dyn PrivilegedRead, prefix: &[u8], after: Option<&[u8]>, limit: usize, ) -> std::result::Result<Vec<(Bytes, Bytes)>, ErasureError>
    fn cursor( done: u64, hash: [u8; 8], phase: u8, stats_applied: bool, ) -> std::result::Result<Cursor, ErasureError>
}
```

### L173 · impl · `<S: StorageEngine> ErasureLayer for TextErasure<S>`
```rust
impl<S: StorageEngine> ErasureLayer for TextErasure<S> {
    fn layer(&self) -> WitnessLayer
    fn on_gate<'a>( &'a self, scope: &'a ResolvedScope, ) -> BoxFuture<'a, std::result::Result<(), LayerError>>
    fn purge<'a>( &'a self, scope: &'a ResolvedScope, cx: &'a PurgeCx<'a>, ) -> BoxFuture<'a, std::result::Result<PurgeOutcome, LayerError>>
    fn scanner(&self) -> &dyn LayerScanner
}
```


## `crates/contextra-text/src/error.rs`

### L8 · enum · `TextError` · pub
```rust
pub enum TextError {
    #[error("ungültige Eingabedaten: {0}")]
    InvalidInput(String),
    #[error("Textverarbeitungsfehler: {0}")]
    Text(String),
    #[error("Kapazitätsgrenze überschritten: gefordert {requested}, maximal {maximum}")]
    CapacityExceeded {
        requested: usize,
        maximum: usize,
    },
    #[error("Speicher- oder E/A-Fehler: {0}")]
    Storage(String),
    #[error("Serialisierungsfehler: {0}")]
    Serialization(String),
    #[error("E/A-Fehler aufgetreten: {0}")]
    Io(#[from] std::io::Error),
    #[error("interner Zustandskonflikt: {0}")]
    Internal(String),
    #[error("Slot {0} ist mit anderem Inhalt belegt")]
    StateConflict(u32),
    #[error("beschädigtes Textsegment: {0}")]
    Corrupt(&'static str),
}
```

### L52 · type · `Result` · pub
```rust
pub type Result<T> = core::result::Result<T, TextError>;
```

### L55 · impl · `From<TextError> for contextra_types::ContextraError`
```rust
impl From<TextError> for contextra_types::ContextraError {
    fn from(err: TextError) -> Self
}
```

### L85 · impl · `From<contextra_types::ContextraError> for TextError`
```rust
impl From<contextra_types::ContextraError> for TextError {
    fn from(err: contextra_types::ContextraError) -> Self
}
```


## `crates/contextra-text/src/format8.rs`

- L36 · privat · `fn crc32(bytes: &[u8]) -> u32`
- L44 · privat · `fn frame(kind: u8, payload: &[u8]) -> Vec<u8>`
- L54 · privat · `fn unframe(kind: u8, bytes: &[u8]) -> Result<&[u8]>`
- L73 · privat · `fn put_varint(out: &mut Vec<u8>, mut value: u64)`
- L83 · privat · `fn take_varint(input: &mut &[u8]) -> Result<u64>`
- L104 · pub · `pub fn encode_terms(terms: &[impl AsRef<str>]) -> Vec<u8>`
- L118 · pub · `pub fn decode_terms(bytes: &[u8]) -> Result<Vec<String>>`
- L137 · pub · `pub fn encode_metadata(meta: &TextIndexMetadata) -> Vec<u8>`
- L149 · pub · `pub fn decode_metadata(bytes: &[u8]) -> Result<TextIndexMetadata>`
- L166 · pub · `pub fn encode_postings(list: &PostingList) -> Result<Vec<u8>>`
- L177 · pub · `pub fn decode_postings(bytes: &[u8]) -> Result<PostingList>`

## `crates/contextra-text/src/inverted/index_struct.rs`

### L13 · type · `ErasureGate` · pub(crate)
```rust
pub(crate) type ErasureGate = (Arc<dyn ReadGate>, TenantId, String);
```

### L23 · struct · `InvertedIndex` · pub
```rust
pub struct InvertedIndex<S: StorageEngine> {
    storage: Arc<S>,
    prefix: Vec<u8>,
    namespace: String,
    tokenizer: Arc<dyn Tokenizer>,
    pub(crate) total_docs: Arc<AtomicU64>,
    pub(crate) total_tokens: Arc<AtomicU64>,
    pub(crate) avg_doc_len_x1000: Arc<AtomicU64>,
    pub(crate) staged_stats: Arc<parking_lot::Mutex<BTreeMap<TxId, StagedStatsChange>>>,
    pub(crate) staged_terms: Arc<parking_lot::Mutex<BTreeMap<TxId, Vec<String>>>>,
    commit_lock: Arc<parking_lot::Mutex<()>>,
    pub(crate) resident_index: Arc<ResidentPostingIndex>,
    pub(crate) erased_docs: Arc<parking_lot::RwLock<Arc<std::collections::BTreeSet<DocId>>>>,
    pub(crate) erased_all: Arc<std::sync::atomic::AtomicBool>,
    pub(crate) erasure_gate: Arc<parking_lot::RwLock<Option<ErasureGate>>>,
}
```

### L40 · impl · `<S: StorageEngine> Clone for InvertedIndex<S>`
```rust
impl<S: StorageEngine> Clone for InvertedIndex<S> {
    fn clone(&self) -> Self
}
```

### L61 · impl · `<S: StorageEngine> InvertedIndex<S>`
```rust
impl<S: StorageEngine> InvertedIndex<S> {
    pub fn new_with_language(storage: Arc<S>, namespace: &str, language: Language) -> Self
    pub fn new(storage: Arc<S>, namespace: &str) -> Self
    pub fn with_tokenizer(mut self, tokenizer: Arc<dyn Tokenizer>) -> Self
    pub fn storage(&self) -> &Arc<S>
    pub fn prefix(&self) -> &[u8]
    pub(crate) fn namespace(&self) -> &str
    pub(crate) fn install_erasure_gate(&self, gate: Arc<dyn ReadGate>, tenant: TenantId)
    pub fn commit_lock(&self) -> &parking_lot::Mutex<()>
    pub async fn load_stats(&self) -> Result<()>
    pub(crate) fn key(&self, suffix: &str) -> Vec<u8>
    pub fn scope_keys_for(&self, doc_id: DocId) -> Vec<Vec<u8>>
    pub(crate) fn key_with_id(&self, type_prefix: &str, id: impl Into<u128>) -> Vec<u8>
    pub(crate) fn key_with_term_doc(&self, term: &str, doc_id: DocId) -> Vec<u8>
    pub(crate) fn key_term_prefix(&self, term: &str) -> Vec<u8>
    pub(crate) fn key_batch_posting_list(&self, term: &str) -> Vec<u8>
    pub(crate) fn drop_resident_terms(&self, terms: &[String])
    pub(crate) fn recompute_stats_after(&self, removed: &RemovedDocStats)
    pub(crate) async fn ensure_term_loaded( &self, term: &str, ) -> Result<Arc<crate::posting_list::PostingList>>
    pub(crate) fn key_tombstone(&self, doc_id: DocId, term: &str) -> Vec<u8>
    pub async fn upsert_document(&self, tx: TxId, doc_id: DocId, text: &str) -> Result<()>
    pub async fn resolve_tombstones(&self, tx: TxId) -> Result<u64>
    pub async fn delete_document(&self, tx: TxId, doc_id: DocId) -> Result<()>
    fn stage_stats_change(&self, tx: TxId, change: StagedStatsChange) -> Result<()>
    pub(crate) async fn commit_stats(&self, tx: TxId) -> Result<()>
    pub(crate) async fn rollback_stats(&self, tx: TxId) -> Result<()>
    pub async fn search_bm25( &self, query: &str, k: usize, max_seq: Option<u64>, ) -> Result<Vec<(DocId, f32)>>
    pub async fn search_bm25_at( &self, query: &str, k: usize, max_seq: Option<u64>, ) -> Result<Vec<(DocId, f32)>>
    pub async fn search(&self, query: &str, k: usize) -> Result<Vec<ScoredDocument>>
    pub async fn search_at( &self, query: &str, k: usize, seq_no: u64, ) -> Result<Vec<ScoredDocument>>
    pub async fn insert(&self, tx: TxId, id: DocId, text: &str) -> Result<()>
    pub async fn delete(&self, tx: TxId, id: DocId) -> Result<()>
    pub async fn commit(&self, tx: TxId) -> Result<()>
    pub async fn rollback(&self, tx: TxId) -> Result<()>
    pub async fn rollback_to_tx(&self, tx_id: TxId) -> Result<()>
    pub async fn last_tx_id(&self) -> Result<TxId>
    pub async fn len(&self) -> usize
    pub async fn stats(&self) -> Result<TextIndexStats>
    pub async fn is_empty(&self) -> bool
}
```

### L752 · impl · `<S: StorageEngine> InvertedIndex<S>`
```rust
impl<S: StorageEngine> InvertedIndex<S> {
    pub async fn search(&self, query: &str, k: usize) -> Result<Vec<ScoredDocument>>
    pub async fn search_at( &self, query: &str, k: usize, seq_no: u64, ) -> Result<Vec<ScoredDocument>>
    pub async fn insert(&self, tx: TxId, id: DocId, text: &str) -> Result<()>
    pub async fn delete(&self, tx: TxId, id: DocId) -> Result<()>
    pub async fn commit(&self, tx: TxId) -> Result<()>
    pub async fn rollback(&self, tx: TxId) -> Result<()>
    pub async fn rollback_to_tx(&self, tx_id: TxId) -> Result<()>
    pub async fn last_tx_id(&self) -> Result<TxId>
    pub async fn len(&self) -> usize
    pub async fn stats(&self) -> Result<TextIndexStats>
    pub async fn is_empty(&self) -> bool
}
```


## `crates/contextra-text/src/inverted/scanner.rs`

- L29 · privat · `fn block_on_async<F: std::future::Future + Send + 'static>(f: F) -> F::Output where F::Output: Send + 'static,`
### L37 · type · `ErasureScope` · privat
```rust
type ErasureScope = (BTreeSet<DocId>, BTreeSet<String>, bool);
```

- L39 · privat · `fn default_doc_hit(doc: DocId, targets: &BTreeSet<DocId>) -> bool`
### L45 · struct · `TextScanner` · pub
```rust
pub struct TextScanner<S: StorageEngine + 'static> {
    index: Arc<InvertedIndex<S>>,
    erasure_scope: Arc<parking_lot::RwLock<Option<ErasureScope>>>,
    doc_hit: fn(DocId, &BTreeSet<DocId>) -> bool,
}
```

### L53 · impl · `<S: StorageEngine + 'static> TextScanner<S>`
```rust
impl<S: StorageEngine + 'static> TextScanner<S> {
    pub fn new(index: Arc<InvertedIndex<S>>) -> Self
    pub(crate) fn set_erasure_scope( &self, docs: BTreeSet<DocId>, terms: BTreeSet<String>, whole_collection: bool, )
    fn run_positive_control(&self, session: &mut ScanSession) -> Result<()>
    fn classify_entry( &self, key: &[u8], value: &[u8], terms_prefix: &[u8], legacy_prefix: &[u8], scope_docs: &BTreeSet<DocId>, whole_collection: bool, terms: &mut BTreeSet<String>, ) -> Result<Option<bool>>
}
```

### L167 · impl · `<S: StorageEngine + 'static> LayerScanner for TextScanner<S>`
```rust
impl<S: StorageEngine + 'static> LayerScanner for TextScanner<S> {
    fn layer(&self) -> WitnessLayer
    fn scan_units( &self, session: &mut ScanSession, _ctx: &RequestContext, scope: &ResolvedScope, ) -> Result<()>
}
```

- L275 · pub · `pub fn text_scanner<S: StorageEngine + 'static>( index: Arc<InvertedIndex<S>>, ) -> Arc<dyn LayerScanner>`

## `crates/contextra-text/src/inverted/types.rs`

### L10 · enum · `Language` · pub
```rust
pub enum Language {
    #[default]
    English,
    German,
    Custom,
}
```

### L20 · impl · `Language`
```rust
impl Language {
    pub fn from_iso(code: &str) -> Self
}
```

### L39 · struct · `TextIndexMetadata` · pub
```rust
pub struct TextIndexMetadata {
    pub total_docs: u64,
    pub total_tokens: u64,
    pub avg_doc_len_x1000: u64,
}
```

### L50 · struct · `RemovedDocStats` · pub(crate)
```rust
pub(crate) struct RemovedDocStats {
    pub(crate) docs: u64,
    pub(crate) tokens: u64,
}
```

### L58 · struct · `StagedStatsChange` · pub(crate)
```rust
pub(crate) struct StagedStatsChange {
    pub(crate) docs_delta: i64,
    pub(crate) tokens_delta: i64,
}
```


## `crates/contextra-text/src/lib.rs`

### L108 · struct · `Bm25Scorer` · pub
```rust
pub struct Bm25Scorer<S: contextra_ports::StorageEngine> {
    index: InvertedIndex<S>,
}
```

### L113 · impl · `<S: contextra_ports::StorageEngine> Bm25Scorer<S>`
```rust
impl<S: contextra_ports::StorageEngine> Bm25Scorer<S> {
    pub fn new(storage: std::sync::Arc<S>, namespace: &str) -> Self
    pub async fn search(&self, query: &str, k: usize) -> Result<Vec<ScoredDocument>>
    pub async fn search_at( &self, query: &str, k: usize, seq_no: u64, ) -> Result<Vec<ScoredDocument>>
    pub async fn insert(&self, tx: TxId, id: DocId, text: &str) -> Result<()>
    pub async fn delete(&self, tx: TxId, id: DocId) -> Result<()>
    pub async fn commit(&self, tx: TxId) -> Result<()>
    pub async fn rollback(&self, tx: TxId) -> Result<()>
    pub async fn rollback_to_tx(&self, tx_id: TxId) -> Result<()>
    pub async fn last_tx_id(&self) -> Result<TxId>
    pub async fn len(&self) -> usize
    pub async fn stats(&self) -> Result<TextIndexStats>
    pub async fn is_empty(&self) -> bool
}
```

### L132 · impl · `<S: contextra_ports::StorageEngine> Bm25Scorer<S>`
```rust
impl<S: contextra_ports::StorageEngine> Bm25Scorer<S> {
    pub async fn search(&self, query: &str, k: usize) -> Result<Vec<ScoredDocument>>
    pub async fn search_at( &self, query: &str, k: usize, seq_no: u64, ) -> Result<Vec<ScoredDocument>>
    pub async fn insert(&self, tx: TxId, id: DocId, text: &str) -> Result<()>
    pub async fn delete(&self, tx: TxId, id: DocId) -> Result<()>
    pub async fn commit(&self, tx: TxId) -> Result<()>
    pub async fn rollback(&self, tx: TxId) -> Result<()>
    pub async fn rollback_to_tx(&self, tx_id: TxId) -> Result<()>
    pub async fn last_tx_id(&self) -> Result<TxId>
    pub async fn len(&self) -> usize
    pub async fn stats(&self) -> Result<TextIndexStats>
    pub async fn is_empty(&self) -> bool
}
```


## `crates/contextra-text/src/memory_index.rs`

- L35 · privat · `fn raw_key(raw: DocIdRaw) -> DocKey`
### L41 · struct · `CompactStats` · pub
```rust
pub struct CompactStats {
    pub purged_docs: usize,
    pub active_docs: usize,
}
```

### L51 · struct · `KeyInspection` · pub
```rust
pub struct KeyInspection {
    pub in_doc_lengths: bool,
    pub is_tombstone: bool,
    pub posting_occurrences: usize,
}
```

### L62 · struct · `IndexSnapshot` · pub
```rust
pub struct IndexSnapshot {
    pub epoch: Epoch,
    pub postings: BTreeMap<String, Vec<Posting>>,
    pub doc_lengths: BTreeMap<DocKey, u32>,
    pub tombstones: BTreeSet<DocKey>,
    pub active_docs: usize,
    pub avg_doc_len: f32,
}
```

### L77 · impl · `IndexSnapshot`
```rust
impl IndexSnapshot {
    fn empty() -> Self
    pub fn search(&self, query_tokens: &[String], scorer: &BM25, limit: usize) -> Vec<TextHit>
}
```

### L164 · struct · `MemoryTextIndex` · pub
```rust
pub struct MemoryTextIndex {
    tokenizer: Arc<dyn Tokenizer>,
    scorer: BM25,
    snapshot: RwLock<Arc<IndexSnapshot>>,
}
```

### L170 · impl · `Default for MemoryTextIndex`
```rust
impl Default for MemoryTextIndex {
    fn default() -> Self
}
```

### L176 · impl · `MemoryTextIndex`
```rust
impl MemoryTextIndex {
    pub fn new() -> Self
    pub fn with_tokenizer(mut self, tokenizer: Arc<dyn Tokenizer>) -> Self
    pub fn snapshot(&self) -> Arc<IndexSnapshot>
    pub fn current_epoch(&self) -> Epoch
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn inspect_key(&self, key: &DocKey) -> KeyInspection
    pub fn inspect_postings(&self) -> BTreeMap<String, Vec<Posting>>
    pub fn inspect_doc_lengths(&self) -> BTreeMap<DocKey, u32>
}
```

### L246 · impl · `Index<DocKey, str> for MemoryTextIndex`
```rust
impl Index<DocKey, str> for MemoryTextIndex {
    type Hit = TextHit;
    fn insert(&mut self, id: DocKey, payload: &[u8]) -> Result<()>
    fn remove(&mut self, id: &DocKey) -> Result<bool>
    fn search(&self, query: &str, limit: usize) -> Result<Vec<Self::Hit>>
}
```

### L406 · impl · `Index<DocId, str> for MemoryTextIndex`
```rust
impl Index<DocId, str> for MemoryTextIndex {
    type Hit = TextHit;
    fn insert(&mut self, id: DocId, payload: &[u8]) -> Result<()>
    fn remove(&mut self, id: &DocId) -> Result<bool>
    fn search(&self, query: &str, limit: usize) -> Result<Vec<Self::Hit>>
}
```

### L422 · impl · `Maintain for MemoryTextIndex`
```rust
impl Maintain for MemoryTextIndex {
    type Stats = CompactStats;
    fn compact(&mut self) -> Result<Self::Stats>
    fn vacuum(&mut self) -> Result<()>
}
```


## `crates/contextra-text/src/morphology/compound_splitter.rs`

- L19 · privat · `fn default_flat_trie() -> Arc<FlatTrie>`
### L48 · trait · `MorphologicalTokenizer`
```rust
pub trait MorphologicalTokenizer: Send + Sync {
    fn decompose<'a>(&self, token: &'a str) -> Vec<&'a str>;
    fn language(&self) -> &str;
}
```

### L66 · struct · `GermanCompoundSplitter` · pub
```rust
pub struct GermanCompoundSplitter {
    min_component_len: usize,
    max_depth: usize,
    trie: Arc<FlatTrie>,
}
```

### L75 · impl · `GermanCompoundSplitter`
```rust
impl GermanCompoundSplitter {
    pub fn new() -> Self
    pub fn with_min_length(min_len: usize) -> Self
    pub fn with_dictionary( min_len: usize, custom_words: impl IntoIterator<Item = impl AsRef<str>>, ) -> Self
    pub fn with_domains(min_len: usize, domains: &[&dyn DomainVocabulary]) -> Self
    pub fn new_with_all_domains() -> Self
    pub fn extend_vocabulary(&mut self, words: impl IntoIterator<Item = impl AsRef<str>>)
    pub fn min_component_len(&self) -> usize
    pub fn with_max_depth(mut self, max_depth: usize) -> Self
    pub fn max_depth(&self) -> usize
    pub(crate) fn decompose_with_limit<'a>(&self, token: &'a str) -> (Vec<&'a str>, bool)
}
```

### L346 · impl · `Default for GermanCompoundSplitter`
```rust
impl Default for GermanCompoundSplitter {
    fn default() -> Self
}
```

### L353 · struct · `PathNode` · privat
```rust
struct PathNode {
    prev: u16,
    segment_count: u16,
    min_segment_len: u16,
}
```

- L361 · privat · `fn to_u16(value: usize) -> u16`
- L367 · privat · `fn at(table: &[u16], idx: usize, default: u16) -> u16`
- L373 · privat · `fn put(table: &mut [u16], idx: usize, value: u16) -> Option<()>`
- L379 · privat · `fn try_update_dp( dp: &mut [Option<PathNode>], i_orig: usize, j_orig: usize, current_node: PathNode, sub_char_count: usize, )`
### L410 · struct · `NormMap` · privat
```rust
struct NormMap {
    buf: [u8; 256],
    len: usize,
    norm_to_orig: [u16; 257],
    orig_to_norm: [u16; 129],
    char_prefix: [u16; 129],
}
```

### L418 · impl · `NormMap`
```rust
impl NormMap {
    fn build(token: &str) -> Option<Self>
    fn bytes(&self) -> &[u8]
    fn chars_between(&self, from: usize, to: usize) -> usize
}
```

### L470 · impl · `MorphologicalTokenizer for GermanCompoundSplitter`
```rust
impl MorphologicalTokenizer for GermanCompoundSplitter {
    fn decompose<'a>(&self, token: &'a str) -> Vec<&'a str>
    fn language(&self) -> &str
}
```


## `crates/contextra-text/src/morphology/stopwords.rs`

- L13 · pub · `pub fn get_german_stopwords() -> &'static BTreeSet<String>`
- L46 · pub · `pub fn normalize_umlauts(input: &str) -> String`

## `crates/contextra-text/src/morphology/tests.rs`

### L230 · struct · `KmuTestCase` · privat
```rust
struct KmuTestCase {
    word: &'static str,
    expected: &'static [&'static str],
    interfix_type: &'static str,
}
```


## `crates/contextra-text/src/morphology/trie.rs`

### L5 · struct · `FlatTrieNode` · privat
```rust
struct FlatTrieNode {
    edges_start: u32,
    edges_len: u16,
    is_terminal: bool,
}
```

### L20 · struct · `FlatTrie` · pub
```rust
pub struct FlatTrie {
    nodes: Vec<FlatTrieNode>,
    edges: Vec<(u8, u32)>,
}
```

### L27 · struct · `BuilderNode` · privat
```rust
struct BuilderNode {
    is_terminal: bool,
    children: Vec<(u8, usize)>,
}
```

- L34 · privat · `fn to_u32(value: usize) -> u32`
### L38 · impl · `FlatTrie`
```rust
impl FlatTrie {
    pub fn empty() -> Self
    pub fn from_words<I, S>(words: I) -> Self where I: IntoIterator<Item = S>, S: AsRef<str>,
    pub fn extended_with<I, S>(&self, extra_words: I) -> Self where I: IntoIterator<Item = S>, S: AsRef<str>,
    fn insert_builder(builder: &mut Vec<BuilderNode>, bytes: &[u8])
    fn compile_builder(builder: &[BuilderNode]) -> Self
    pub const fn root(&self) -> u32
    pub fn is_terminal(&self, node: u32) -> bool
    pub fn step(&self, node: u32, byte: u8) -> Option<u32>
    pub fn contains(&self, word: &str) -> bool
    pub fn starts_with(&self, prefix: &str) -> bool
}
```


## `crates/contextra-text/src/posting_list.rs`

### L40 · type · `DocIdRaw` · pub
```rust
pub type DocIdRaw = u64;
```

### L46 · struct · `PostingBlockInfo` · pub
```rust
pub struct PostingBlockInfo {
    pub max_doc_id: DocIdRaw,
    pub max_tf: u32,
    pub min_doc_len: u32,
}
```

### L61 · struct · `Posting` · pub
```rust
pub struct Posting {
    pub doc_id: DocIdRaw,
    pub tf: u32,
    pub doc_len: u32,
}
```

### L70 · impl · `Posting`
```rust
impl Posting {
    pub fn new(doc_id: DocId, tf: u32, doc_len: u32) -> Self
    pub fn doc_id(&self) -> DocId
}
```

- L87 · privat · `fn compute_blocks(postings: &[Posting]) -> Vec<PostingBlockInfo>`
### L119 · struct · `PostingList` · pub
```rust
pub struct PostingList {
    postings: Vec<Posting>,
    blocks: Vec<PostingBlockInfo>,
}
```

### L124 · impl · `PostingList`
```rust
impl PostingList {
    pub fn new(mut postings: Vec<Posting>) -> Self
    pub fn empty() -> Self
    pub fn as_slice(&self) -> &[Posting]
    pub fn blocks(&self) -> &[PostingBlockInfo]
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn upsert(&self, posting: Posting) -> Self
    pub fn remove(&self, doc_id: DocId) -> Self
    pub fn encode_compact(&self) -> Result<Vec<u8>, ContextraError>
    pub fn decode_compact(bytes: &[u8]) -> Result<Self, ContextraError>
}
```

- L325 · privat · `fn encode_varint(mut val: u64, buf: &mut Vec<u8>)`
- L334 · privat · `fn decode_varint(bytes: &[u8], offset: &mut usize) -> Result<u64, ContextraError>`
### L378 · struct · `ResidentPostingIndex` · pub
```rust
pub struct ResidentPostingIndex {
    index: RwLock<BTreeMap<String, Arc<PostingList>>>,
}
```

### L382 · impl · `ResidentPostingIndex`
```rust
impl ResidentPostingIndex {
    pub fn new() -> Self
    pub fn get(&self, term: &str) -> Option<Arc<PostingList>>
    pub fn terms(&self) -> Vec<String>
    pub fn insert_list(&self, term: String, list: PostingList)
    pub fn upsert_posting(&self, term: &str, posting: Posting)
    pub fn remove_posting_from_terms(&self, terms: &[String], doc_id: DocId)
    pub fn remove_terms(&self, terms: &[String])
    pub fn clear(&self)
}
```


## `crates/contextra-text/src/search.rs`

### L20 · struct · `Bm25Params` · pub
```rust
pub struct Bm25Params {
    pub k1: f64,
    pub b: f64,
}
```

### L27 · impl · `Default for Bm25Params`
```rust
impl Default for Bm25Params {
    fn default() -> Self
}
```

### L35 · struct · `CorpusStats` · pub
```rust
pub struct CorpusStats {
    pub n: u64,
    pub total_len: u64,
}
```

### L42 · impl · `CorpusStats`
```rust
impl CorpusStats {
    pub fn over(allowed: &RoaringBitmap, sources: &[&dyn PostingSource]) -> Self
    pub(crate) fn add(&mut self, len: u32)
}
```

### L63 · struct · `SlotHit` · pub
```rust
pub struct SlotHit {
    pub slot: ChunkSlot,
    pub score: f64,
}
```

### L72 · struct · `Ranked` · privat
```rust
struct Ranked(SlotHit);
```

### L74 · impl · `Ord for Ranked`
```rust
impl Ord for Ranked {
    fn cmp(&self, other: &Self) -> Ordering
}
```

### L82 · impl · `PartialOrd for Ranked`
```rust
impl PartialOrd for Ranked {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering>
}
```

### L87 · impl · `PartialEq for Ranked`
```rust
impl PartialEq for Ranked {
    fn eq(&self, other: &Self) -> bool
}
```

### L92 · impl · `Eq for Ranked`
```rust
impl Eq for Ranked {
}
```

### L95 · struct · `TermStream` · privat
```rust
struct TermStream<'a> {
    cursors: Vec<(usize, Peekable<PostingCursor<'a>>)>,
}
```

### L99 · impl · `<'a> TermStream<'a>`
```rust
impl<'a> TermStream<'a> {
    fn new(sources: &[&'a dyn PostingSource], term: &Term) -> Self
    fn head(&mut self, allowed: &RoaringBitmap) -> Option<ChunkSlot>
    fn take(&mut self, slot: ChunkSlot) -> Option<(usize, u32)>
}
```

- L139 · pub · `pub fn search( sources: &[&dyn PostingSource], query: &[Term], allowed: &RoaringBitmap, stats: &CorpusStats, params: &Bm25Params, k: usize, ) -> Result<Vec<SlotHit>>`
### L167 · struct · `TermPosting` · privat
```rust
struct TermPosting {
    slot: u32,
    source: usize,
    tf: u32,
}
```


## `crates/contextra-text/src/stream.rs`

### L42 · struct · `Bm25CandidateStream` · pub
```rust
pub struct Bm25CandidateStream<'a, S: StorageEngine> {
    index: &'a InvertedIndex<S>,
    query: String,
    max_seq: Option<u64>,
    batch_size: usize,
    buffer: VecDeque<(DocId, f32)>,
    seen: BTreeSet<DocId>,
    fetched_k: usize,
    yielded: usize,
    exhausted: bool,
}
```

### L54 · impl · `<'a, S: StorageEngine> Bm25CandidateStream<'a, S>`
```rust
impl<'a, S: StorageEngine> Bm25CandidateStream<'a, S> {
    pub fn new( index: &'a InvertedIndex<S>, query: impl Into<String>, max_seq: Option<u64>, ) -> Self
    pub fn with_batch_size(mut self, n: usize) -> Self
    pub async fn next_batch(&mut self) -> Result<Vec<(DocId, f32)>>
    pub async fn next_doc(&mut self) -> Result<Option<DocId>>
    pub fn yielded(&self) -> usize
    pub fn is_exhausted(&self) -> bool
    pub const fn max_depth() -> usize
    async fn refill(&mut self) -> Result<()>
}
```


## `crates/contextra-text/src/tail.rs`

### L14 · type · `Postings` · privat
```rust
type Postings = Vec<(u32, u32)>;
```

### L17 · type · `FrozenPostings` · pub
```rust
pub type FrozenPostings = Vec<(String, Vec<(ChunkSlot, u32)>)>;
```

### L21 · struct · `PostingCursor` · pub
```rust
pub struct PostingCursor<'a> {
    rest: &'a [(u32, u32)],
}
```

### L25 · impl · `Iterator for PostingCursor<'_>`
```rust
impl Iterator for PostingCursor<'_> {
    type Item = (ChunkSlot, u32);
    fn next(&mut self) -> Option<Self::Item>
}
```

### L36 · trait · `PostingSource`
```rust
pub trait PostingSource {
    fn postings(&self, term: &Term) -> Option<PostingCursor<'_>>;
    fn doc_len(&self, slot: ChunkSlot) -> Option<u32>;
}
```

### L45 · struct · `TextTailLimits` · pub
```rust
pub struct TextTailLimits {
    pub max_slots: u32,
    pub max_bytes: usize,
}
```

### L52 · impl · `Default for TextTailLimits`
```rust
impl Default for TextTailLimits {
    fn default() -> Self
}
```

### L63 · enum · `InsertOutcome` · pub
```rust
pub enum InsertOutcome {
    Inserted,
    Unchanged,
}
```

### L71 · struct · `DocEntry` · privat
```rust
struct DocEntry {
    len: u32,
    digest: [u8; 16],
}
```

### L79 · struct · `TextTail` · pub
```rust
pub struct TextTail {
    limits: TextTailLimits,
    postings: BTreeMap<Term, Postings>,
    docs: Vec<Option<DocEntry>>,
    stats: CorpusStats,
    bytes: usize,
}
```

### L87 · impl · `TextTail`
```rust
impl TextTail {
    pub fn new(limits: TextTailLimits) -> Self
    pub fn insert(&mut self, slot: ChunkSlot, analysis: &Analysis) -> Result<InsertOutcome>
    pub fn from_frozen<'a>( limits: TextTailLimits, segments: impl IntoIterator<Item = (&'a [(ChunkSlot, u32)], &'a FrozenPostings)>, include: impl Fn(ChunkSlot) -> bool, ) -> Result<Self>
    fn insert_counts( &mut self, slot: ChunkSlot, len: u32, tf: BTreeMap<&Term, u32>, ) -> Result<InsertOutcome>
    pub fn remove(&mut self, slots: &RoaringBitmap)
    pub fn remap(&self, slots: &BTreeMap<u32, u32>) -> Result<Self>
    pub fn totals(&self) -> CorpusStats
    pub fn approx_bytes(&self) -> usize
    pub fn freeze( &self, in_view: impl Fn(ChunkSlot) -> bool, ) -> (FrozenPostings, Vec<(ChunkSlot, u32)>)
}
```

- L343 · privat · `fn digest(len: u32, tf: &BTreeMap<&Term, u32>) -> [u8; 16]`
### L356 · impl · `PostingSource for TextTail`
```rust
impl PostingSource for TextTail {
    fn postings(&self, term: &Term) -> Option<PostingCursor<'_>>
    fn doc_len(&self, slot: ChunkSlot) -> Option<u32>
}
```

### L372 · impl · `contextra_ports::SyncTextIndex for TextTail`
```rust
impl contextra_ports::SyncTextIndex for TextTail {
    fn search_slots( &self, query: &str, k: usize, allowed: &dyn Fn(ChunkSlot) -> bool, ) -> contextra_types::Result<Vec<(ChunkSlot, f64)>>
    fn stats(&self) -> contextra_ports::TextIndexStats
}
```

### L417 · type · `FrozenTextParts` · pub
```rust
pub type FrozenTextParts = (Vec<(String, Vec<(ChunkSlot, u32)>)>, Vec<(ChunkSlot, u32)>);
```

### L421 · struct · `SegmentPostings` · pub
```rust
pub struct SegmentPostings {
    postings: BTreeMap<Term, Postings>,
    lengths: Vec<(u32, u32)>,
    stats: CorpusStats,
}
```

### L427 · impl · `SegmentPostings`
```rust
impl SegmentPostings {
    pub fn from_decoded( doc_lengths: &[(ChunkSlot, u32)], postings: &[(String, Vec<(ChunkSlot, u32)>)], ) -> Result<Self>
    pub fn totals(&self) -> CorpusStats
    pub fn remove(&mut self, slots: &roaring::RoaringBitmap)
    pub fn freeze(&self, keep: impl Fn(ChunkSlot) -> bool) -> crate::tail::FrozenTextParts
}
```

- L518 · privat · `fn strictly_ascending(list: &[(u32, u32)]) -> bool`
### L522 · impl · `PostingSource for SegmentPostings`
```rust
impl PostingSource for SegmentPostings {
    fn postings(&self, term: &Term) -> Option<PostingCursor<'_>>
    fn doc_len(&self, slot: ChunkSlot) -> Option<u32>
}
```


## `crates/contextra-text/src/tokenizer.rs`

- L37 · pub · `pub fn compile_protected_regex(pattern: &str) -> Result<Regex>`
- L45 · pub · `pub fn get_protected_regex() -> Result<&'static Regex>`
- L58 · privat · `fn get_shared_splitter() -> Arc<crate::morphology::GermanCompoundSplitter>`
- L64 · privat · `fn clean_protected_match(m: &str) -> &str`
### L77 · enum · `TextSegment` · privat
```rust
enum TextSegment<'a> {
    Regular(&'a str),
    Protected(String),
}
```

- L82 · privat · `fn segment_text<'a>(text: &'a str) -> Vec<TextSegment<'a>>`
- L120 · privat · `fn get_stopwords() -> &'static BTreeSet<String>`
### L137 · trait · `Tokenizer`
```rust
pub trait Tokenizer: Send + Sync {
    fn tokenize(&self, text: &str) -> Vec<String>;
}
```

### L144 · struct · `DefaultTokenizer` · pub
```rust
pub struct DefaultTokenizer;
```

### L146 · impl · `DefaultTokenizer`
```rust
impl DefaultTokenizer {
    pub fn try_new() -> Result<Self>
}
```

### L156 · impl · `Default for DefaultTokenizer`
```rust
impl Default for DefaultTokenizer {
    fn default() -> Self
}
```

### L162 · impl · `Tokenizer for DefaultTokenizer`
```rust
impl Tokenizer for DefaultTokenizer {
    fn tokenize(&self, text: &str) -> Vec<String>
}
```

### L194 · struct · `GermanMorphTokenizer` · pub
```rust
pub struct GermanMorphTokenizer {
    splitter: Arc<crate::morphology::GermanCompoundSplitter>,
}
```

### L198 · impl · `GermanMorphTokenizer`
```rust
impl GermanMorphTokenizer {
    pub fn try_new() -> Result<Self>
}
```

### L209 · impl · `Default for GermanMorphTokenizer`
```rust
impl Default for GermanMorphTokenizer {
    fn default() -> Self
}
```

### L217 · impl · `Tokenizer for GermanMorphTokenizer`
```rust
impl Tokenizer for GermanMorphTokenizer {
    fn tokenize(&self, text: &str) -> Vec<String>
}
```

- L281 · pub · `pub fn tokenize(text: &str) -> Vec<String>`
### L292 · struct · `Token` · pub
```rust
pub struct Token {
    pub term: String,
    pub start_offset: usize,
    pub end_offset: usize,
    pub position_increment: usize,
}
```

### L303 · impl · `Token`
```rust
impl Token {
    pub fn new( term: impl Into<String>, start_offset: usize, end_offset: usize, position_increment: usize, ) -> Self
}
```

### L323 · enum · `OverflowPolicy` · pub
```rust
pub enum OverflowPolicy {
    #[default]
    Truncate,
    Error,
}
```

### L334 · struct · `PipelineLimits` · pub
```rust
pub struct PipelineLimits {
    pub max_input_length: usize,
    pub max_token_length: usize,
    pub max_tokens_per_doc: usize,
    pub overflow_policy: OverflowPolicy,
}
```

### L345 · impl · `Default for PipelineLimits`
```rust
impl Default for PipelineLimits {
    fn default() -> Self
}
```

### L359 · enum · `NormalizationPolicy` · pub
```rust
pub enum NormalizationPolicy {
    #[default]
    Lowercase,
    Nfkc,
    GermanUmlauts,
    Complete,
}
```

### L371 · impl · `NormalizationPolicy`
```rust
impl NormalizationPolicy {
    pub fn normalize(&self, text: &str) -> String
}
```

### L412 · trait · `TokenFilter`
```rust
pub trait TokenFilter: Send + Sync {
    fn filter(&self, tokens: Vec<Token>) -> Vec<Token>;
    fn filter_id(&self) -> &str;
}
```

### L423 · trait · `Analyzer`
```rust
pub trait Analyzer: Send + Sync {
    fn analyze(&self, text: &str) -> Result<Vec<Token>>;
    fn fingerprint(&self) -> String;
}
```

### L434 · struct · `AnalyzerPipeline` · pub
```rust
pub struct AnalyzerPipeline {
    name: String,
    version: u32,
    limits: PipelineLimits,
    normalization: NormalizationPolicy,
    stopwords: Option<BTreeSet<String>>,
    filters: Vec<Arc<dyn TokenFilter>>,
    german_splitter: Option<Arc<crate::morphology::GermanCompoundSplitter>>,
}
```

### L444 · impl · `AnalyzerPipeline`
```rust
impl AnalyzerPipeline {
    pub fn new(name: impl Into<String>, version: u32) -> Self
    pub fn with_limits(mut self, limits: PipelineLimits) -> Self
    pub fn with_normalization(mut self, norm: NormalizationPolicy) -> Self
    pub fn with_stopwords(mut self, stopwords: BTreeSet<String>) -> Self
    pub fn with_filter(mut self, filter: Arc<dyn TokenFilter>) -> Self
    pub fn with_german_morphology( mut self, splitter: Arc<crate::morphology::GermanCompoundSplitter>, ) -> Self
    pub fn default_english() -> Self
    pub fn default_german() -> Self
}
```

### L510 · impl · `Analyzer for AnalyzerPipeline`
```rust
impl Analyzer for AnalyzerPipeline {
    fn analyze(&self, text: &str) -> Result<Vec<Token>>
    fn fingerprint(&self) -> String
}
```


## `crates/contextra-text/src/traits.rs`

### L6 · trait · `Index`
```rust
pub trait Index<Id, Query: ?Sized> {
    type Hit;
    fn insert(&mut self, id: Id, payload: &[u8]) -> Result<()>;
    fn remove(&mut self, id: &Id) -> Result<bool>;
    fn search(&self, query: &Query, limit: usize) -> Result<Vec<Self::Hit>>;
}
```

### L23 · trait · `Maintain`
```rust
pub trait Maintain {
    type Stats;
    fn compact(&mut self) -> Result<Self::Stats>;
    fn vacuum(&mut self) -> Result<()>;
}
```


## `crates/contextra-text/src/types.rs`

### L9 · struct · `TextHit` · pub
```rust
pub struct TextHit {
    pub doc_id: DocId,
    pub score: f32,
}
```

### L17 · impl · `From<TextHit> for contextra_types::ScoredDocument`
```rust
impl From<TextHit> for contextra_types::ScoredDocument {
    fn from(hit: TextHit) -> Self
}
```

### L27 · impl · `From<contextra_types::ScoredDocument> for TextHit`
```rust
impl From<contextra_types::ScoredDocument> for TextHit {
    fn from(doc: contextra_types::ScoredDocument) -> Self
}
```


## `crates/contextra-text/src/wand.rs`

### L25 · struct · `Bm25Candidate` · privat
```rust
struct Bm25Candidate {
    doc_id: DocId,
    score: f32,
}
```

### L30 · impl · `PartialEq for Bm25Candidate`
```rust
impl PartialEq for Bm25Candidate {
    fn eq(&self, other: &Self) -> bool
}
```

### L36 · impl · `Eq for Bm25Candidate`
```rust
impl Eq for Bm25Candidate {
}
```

### L38 · impl · `Ord for Bm25Candidate`
```rust
impl Ord for Bm25Candidate {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering
}
```

### L49 · impl · `PartialOrd for Bm25Candidate`
```rust
impl PartialOrd for Bm25Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering>
}
```

- L56 · privat · `fn widen(raw: crate::posting_list::DocIdRaw) -> u128`
### L62 · struct · `BoundedTopK` · pub
```rust
pub struct BoundedTopK {
    heap: BinaryHeap<Bm25Candidate>,
    capacity: usize,
}
```

### L67 · impl · `BoundedTopK`
```rust
impl BoundedTopK {
    pub fn new(capacity: usize) -> Self
    pub fn push(&mut self, doc_id: DocId, score: f32)
    pub fn min_threshold(&self) -> f32
    pub fn into_sorted_vec(self) -> Vec<(DocId, f32)>
}
```

### L117 · struct · `TermCursor` · privat
```rust
struct TermCursor {
    term: String,
    posting_list: Arc<PostingList>,
    df: u32,
    cursor: usize,
    term_max_score: f32,
    block_max_scores: Vec<f32>,
}
```

### L128 · impl · `TermCursor`
```rust
impl TermCursor {
    fn new( term: String, posting_list: Arc<PostingList>, df: u32, total_docs: u32, avg_doc_len: f32, ) -> Self
    fn current_posting(&self) -> Option<&Posting>
    fn current_doc_id(&self) -> Option<DocIdRaw>
    fn block_max_score_at_doc_id(&self, doc_id: DocIdRaw) -> f32
    fn advance_to(&mut self, target_doc_id: DocIdRaw)
}
```

### L247 · struct · `WandSearchResult` · pub
```rust
pub struct WandSearchResult {
    pub results: Vec<(DocId, f32)>,
    pub evaluated_docs_count: usize,
}
```

- L267 · pub · `pub async fn block_max_wand_search<S: StorageEngine>( storage: &S, terms: &[String], resident_index: &crate::posting_list::ResidentPostingIndex, prefix_helper: impl Fn(&str) -> Vec<u8>, tombstone_key_helper: impl Fn(DocId, &str) -> Vec<u8>, doc_len_key_helper: impl Fn(u128) -> Vec<u8>, candidate_blocked: impl Fn(DocId) -> bool, k: usize, max_seq: Option<u64>, total_docs: u64, avg_doc_len: f32, ) -> Result<WandSearchResult>`

## `crates/contextra-text/src/wire.rs`

### L13 · enum · `WireError` · pub(crate)
```rust
pub(crate) enum WireError {
    #[error("Daten abgeschnitten")]
    Truncated,
    #[error("überzählige Bytes")]
    Trailing,
    #[cfg(feature = "types-compat")]
    #[error("ungültiges UTF-8")]
    Utf8,
}
```

### L26 · struct · `Reader` · privat
```rust
struct Reader<'a>(&'a [u8]);
```

### L28 · impl · `<'a> Reader<'a>`
```rust
impl<'a> Reader<'a> {
    fn array<const N: usize>(&mut self) -> Result<[u8; N], WireError>
    fn u32(&mut self) -> Result<u32, WireError>
    fn u64(&mut self) -> Result<u64, WireError>
    fn bytes(&mut self) -> Result<&'a [u8], WireError>
    fn list<T>( &mut self, mut item: impl FnMut(&mut Self) -> Result<T, WireError>, ) -> Result<Vec<T>, WireError>
    fn finish<T>(self, value: T) -> Result<T, WireError>
}
```

- L77 · privat · `fn put_len(out: &mut Vec<u8>, len: usize)`
- L83 · pub(crate) · `pub(crate) fn encode_terms(terms: &[impl AsRef<str>]) -> Vec<u8>`
- L94 · pub(crate) · `pub(crate) fn decode_terms(bytes: &[u8]) -> Result<Vec<String>, WireError>`
- L106 · pub(crate) · `pub(crate) fn encode_metadata(meta: &TextIndexMetadata) -> Vec<u8>`
- L114 · pub(crate) · `pub(crate) fn decode_metadata(bytes: &[u8]) -> Result<TextIndexMetadata, WireError>`
- L125 · pub(crate) · `pub(crate) fn decode_posting_list_v1( bytes: &[u8], ) -> Result<(Vec<Posting>, Vec<PostingBlockInfo>), WireError>`
- L150 · privat · `fn le(values: &[u64]) -> Vec<u8>`
- L155 · privat · `fn golden_terms() -> Vec<u8>`
- L163 · privat · `fn golden_posting_list() -> Vec<u8>`

