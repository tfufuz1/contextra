# Crate `contextra-ingest`

- Ring: Ring 2 · Reife: alpha · Pfad: `crates/contextra-ingest`
- Items: 364 (struct 62, enum 13, union 0, trait 2, type 0, impl 34, fn 253)

## `crates/contextra-ingest/src/canonical.rs`

### L25 · struct · `CanonicalText` · pub
```rust
pub struct CanonicalText {
    pub text: String,
    pub block_spans: Vec<Range<usize>>,
}
```

- L34 · pub · `pub fn sanitize_text(input: &str) -> (String, u32)`
### L79 · impl · `DocumentIr`
```rust
impl DocumentIr {
    pub fn canonical(&self) -> CanonicalText
    pub fn canonical_hash(&self) -> String
}
```

- L110 · privat · `fn render_block(kind: &BlockKind, out: &mut String)`

## `crates/contextra-ingest/src/chunking/common.rs`

- L26 · pub · `pub fn token_count(text: &str) -> usize`
- L32 · pub · `pub fn estimate_tokens(text: &str) -> usize`
- L100 · pub · `pub fn window_split(text: &str, window_chars: usize, overlap_chars: usize) -> Vec<Range<usize>>`
- L120 · pub · `pub fn chunk_text_with_overlap(text: &str, window_chars: usize, overlap_chars: usize) -> Vec<&str>`
- L165 · pub · `pub fn finalize( drafts: Vec<ChunkDraft>, ir: &DocumentIr, _canon: &CanonicalText, cfg: &ChunkingConfig, doc_id: DocId, limits: &IngestLimits, ) -> Result<Vec<ContextChunk>, IngestError>`

## `crates/contextra-ingest/src/chunking/config.rs`

### L22 · struct · `ChunkingConfig` · pub
```rust
pub struct ChunkingConfig {
    pub strategy: Option<ChunkStrategy>,
    pub max_tokens: usize,
    pub min_tokens: usize,
    pub hard_limit_pct: u32,
    pub overlap_pct: u32,
    pub include_breadcrumbs: bool,
    pub split_levels: Vec<u8>,
    pub prose: ProseOptions,
    pub paged: PagedOptions,
    pub email: EmailOptions,
}
```

### L40 · struct · `ProseOptions` · pub
```rust
pub struct ProseOptions {
    pub sentence_aware_windows: bool,
    pub footnotes_with_section: bool,
    pub keep_lists_together: bool,
}
```

### L46 · impl · `Default for ProseOptions`
```rust
impl Default for ProseOptions {
    fn default() -> Self
}
```

### L60 · struct · `PagedOptions` · pub
```rust
pub struct PagedOptions {
    pub merge_small_pages: bool,
    pub join_cross_page_paragraphs: bool,
    pub notes_with_slide: bool,
}
```

### L66 · impl · `Default for PagedOptions`
```rust
impl Default for PagedOptions {
    fn default() -> Self
}
```

### L80 · struct · `EmailOptions` · pub
```rust
pub struct EmailOptions {
    pub include_quoted: bool,
    pub header_context: bool,
}
```

### L85 · impl · `Default for EmailOptions`
```rust
impl Default for EmailOptions {
    fn default() -> Self
}
```

### L94 · impl · `Default for ChunkingConfig`
```rust
impl Default for ChunkingConfig {
    fn default() -> Self
}
```

### L111 · impl · `ChunkingConfig`
```rust
impl ChunkingConfig {
    pub fn fingerprint(&self) -> Result<String, crate::error::IngestError>
}
```


## `crates/contextra-ingest/src/chunking/email/mod.rs`

### L28 · struct · `EmailChunker` · pub
```rust
pub struct EmailChunker;
```

### L30 · impl · `IrChunker for EmailChunker`
```rust
impl IrChunker for EmailChunker {
    fn strategy(&self) -> ChunkStrategy
    fn draft( &self, ir: &DocumentIr, canon: &CanonicalText, cfg: &ChunkingConfig, ) -> Result<Vec<ChunkDraft>, IngestError>
}
```

### L147 · struct · `EmailBlockItem` · privat
```rust
struct EmailBlockItem<'a> {
    kind: &'a BlockKind,
    span: Range<usize>,
    locator: Locator,
    tokens: usize,
}
```

### L155 · struct · `AttachmentSection` · privat
```rust
struct AttachmentSection {
    name: String,
    mime: Option<String>,
    block_range: Range<usize>,
}
```

### L162 · struct · `MessageData` · privat
```rust
struct MessageData<'a> {
    message_index: u32,
    header: MessageHeader,
    header_span: Range<usize>,
    header_locator: Locator,
    body_blocks: Vec<EmailBlockItem<'a>>,
    attachment_ranges: Vec<AttachmentSection>,
}
```

### L172 · struct · `BodyEmitContext` · privat
```rust
struct BodyEmitContext<'a> {
    msg_idx: u32,
    subject: &'a str,
    short_header: &'a str,
    header_context: bool,
    skipped_quotes_cnt: usize,
    hard_limit: usize,
}
```

- L181 · privat · `fn parse_email_messages<'a>(ir: &'a DocumentIr, canon: &CanonicalText) -> Vec<MessageData<'a>>`
- L295 · privat · `fn emit_body_chunks( items: &[EmailBlockItem<'_>], ctx: &BodyEmitContext<'_>, canon: &CanonicalText, out: &mut Vec<ChunkDraft>, ) -> Result<(), IngestError>`
- L328 · privat · `fn finalize_body_batch( batch: &[&EmailBlockItem<'_>], ctx: &BodyEmitContext<'_>, canon: &CanonicalText, out: &mut Vec<ChunkDraft>, ) -> Result<(), IngestError>`
- L378 · privat · `fn emit_oversize_body_windows( item: &EmailBlockItem<'_>, ctx: &BodyEmitContext<'_>, canon: &CanonicalText, out: &mut Vec<ChunkDraft>, ) -> Result<(), IngestError>`
- L427 · privat · `fn build_short_header(header: &MessageHeader) -> String`
- L449 · privat · `fn determine_attachment_strategy(filename: &str, mime: Option<&str>) -> ChunkStrategy`

## `crates/contextra-ingest/src/chunking/meta.rs`

- L22 · pub · `pub fn build_chunk_metadata( canonical_hash: &str, cfg_fingerprint: &str, strategy: ChunkStrategy, draft: &ChunkDraft, chunk_index: u32, chunk_total: u32, ir: &DocumentIr, ) -> Value`
- L117 · pub · `pub fn encode(bytes: &[u8]) -> String`

## `crates/contextra-ingest/src/chunking/mod.rs`

### L30 · struct · `ChunkDraft` · pub
```rust
pub struct ChunkDraft {
    pub text: String,
    pub span: Range<usize>,
    pub locator: Locator,
    pub breadcrumb: Option<String>,
    pub heading_level: Option<u8>,
    pub extra: Map<String, Value>,
}
```

### L42 · trait · `IrChunker`
```rust
pub trait IrChunker: Send + Sync {
    fn strategy(&self) -> ChunkStrategy;
    fn draft( &self, ir: &DocumentIr, canon: &CanonicalText, cfg: &ChunkingConfig, ) -> Result<Vec<ChunkDraft>, IngestError>;
}
```

- L55 · pub · `pub fn draft_document( ir: &DocumentIr, canon: &CanonicalText, cfg: &ChunkingConfig, ) -> Result<Vec<ChunkDraft>, IngestError>`
- L74 · pub · `pub fn draft_block_range( ir: &DocumentIr, canon: &CanonicalText, blocks_range: Range<usize>, strategy: ChunkStrategy, cfg: &ChunkingConfig, ) -> Result<Vec<ChunkDraft>, IngestError>`

## `crates/contextra-ingest/src/chunking/paged/mod.rs`

### L26 · struct · `PagedChunker` · pub
```rust
pub struct PagedChunker;
```

### L28 · impl · `IrChunker for PagedChunker`
```rust
impl IrChunker for PagedChunker {
    fn strategy(&self) -> ChunkStrategy
    fn draft( &self, ir: &DocumentIr, canon: &CanonicalText, cfg: &ChunkingConfig, ) -> Result<Vec<ChunkDraft>, IngestError>
}
```

- L46 · pub · `pub fn draft_paged( ir: &DocumentIr, canon: &CanonicalText, cfg: &ChunkingConfig, ) -> Result<Vec<ChunkDraft>, IngestError>`

## `crates/contextra-ingest/src/chunking/paged/page.rs`

### L23 · struct · `PageGroup` · privat
```rust
struct PageGroup {
    is_slide: bool,
    start_number: u32,
    end_number: u32,
    header: Option<String>,
    footer: Option<String>,
    body_block_indices: Vec<usize>,
    speaker_note_indices: Vec<usize>,
    breadcrumb: Option<String>,
    heading_level: Option<u8>,
    cross_page_join: bool,
}
```

- L39 · pub · `pub fn process_paged_document( ir: &DocumentIr, canon: &CanonicalText, cfg: &ChunkingConfig, ) -> Result<Vec<ChunkDraft>, IngestError>`
- L88 · privat · `fn collect_initial_groups( ir: &DocumentIr, cfg: &ChunkingConfig, is_presentation: bool, ) -> Vec<PageGroup>`
- L209 · privat · `fn build_breadcrumb( is_slide: bool, number: u32, title: Option<&str>, heading_stack: &[(u8, String)], include_breadcrumbs: bool, ) -> Option<String>`
- L238 · privat · `fn apply_cross_page_join( groups: Vec<PageGroup>, ir: &DocumentIr, canon: &CanonicalText, ) -> Vec<PageGroup>`
- L285 · privat · `fn should_join_pages( g1: &PageGroup, g2: &PageGroup, ir: &DocumentIr, canon: &CanonicalText, ) -> bool`
- L344 · privat · `fn is_sentence_terminal(c: char) -> bool`
- L348 · privat · `fn get_block_text<'a>( kind: &'a BlockKind, idx: usize, canon: &'a CanonicalText, ) -> Option<&'a str>`
- L364 · privat · `fn is_group_empty(group: &PageGroup, canon: &CanonicalText) -> bool`
- L380 · privat · `fn apply_merge_small_pages( groups: Vec<PageGroup>, canon: &CanonicalText, _min_tokens: usize, hard_limit: usize, ) -> Vec<PageGroup>`
- L436 · privat · `fn calc_group_tokens(group: &PageGroup, canon: &CanonicalText) -> usize`
- L448 · privat · `fn generate_drafts_for_group( group: PageGroup, ir: &DocumentIr, canon: &CanonicalText, cfg: &ChunkingConfig, hard_limit: usize, drafts: &mut Vec<ChunkDraft>, )`
- L528 · privat · `fn make_locator(is_slide: bool, start: u32, end: u32) -> crate::ir::Locator`
- L540 · privat · `fn get_span_and_text(indices: &[usize], canon: &CanonicalText) -> Option<(Range<usize>, String)>`
- L552 · privat · `fn split_large_group( group: &PageGroup, ir: &DocumentIr, canon: &CanonicalText, cfg: &ChunkingConfig, hard_limit: usize, drafts: &mut Vec<ChunkDraft>, )`
- L655 · privat · `fn split_table_block( table: &crate::ir::Table, block_span: Range<usize>, canon: &CanonicalText, hard_limit: usize, out: &mut Vec<(Range<usize>, String)>, )`
- L754 · privat · `fn split_paragraph_block( text: &str, block_span: Range<usize>, cfg: &ChunkingConfig, hard_limit: usize, out: &mut Vec<(Range<usize>, String)>, )`
- L791 · privat · `fn find_sub_span(canon: &CanonicalText, parent_span: Range<usize>, sub: &str) -> Range<usize>`

## `crates/contextra-ingest/src/chunking/prose/markdown_parse.rs`

### L20 · enum · `ParsedBlockKind` · pub
```rust
pub enum ParsedBlockKind {
    YamlFrontMatter,
    Heading {
        level: u8,
        text: String,
    },
    FencedCode {
        fence_char: char,
        fence_len: usize,
        lang: Option<String>,
        body: String,
    },
    IndentedCode {
        body: String,
    },
    Table {
        header_lines: Vec<String>,
        body_lines: Vec<String>,
    },
    List {
        items: Vec<ParsedListItem>,
    },
    Blockquote {
        text: String,
    },
    HtmlBlock {
        text: String,
    },
    Note {
        label: String,
        text: String,
    },
    ThematicBreak,
    Paragraph {
        text: String,
    },
}
```

### L61 · struct · `ParsedListItem` · pub
```rust
pub struct ParsedListItem {
    pub depth: u8,
    pub ordered: bool,
    pub text: String,
    pub span: Range<usize>,
}
```

### L71 · struct · `ParsedMarkdownBlock` · pub
```rust
pub struct ParsedMarkdownBlock {
    pub kind: ParsedBlockKind,
    pub text: String,
    pub span: Range<usize>,
    pub locator: Locator,
}
```

### L79 · struct · `LineInfo` · privat
```rust
struct LineInfo<'a> {
    content: &'a str,
    start: usize,
    end: usize,
}
```

- L88 · pub · `pub fn parse_markdown_blocks(full_text: &str, base_offset: usize) -> Vec<ParsedMarkdownBlock>`
- L203 · privat · `fn collect_lines(text: &str) -> Vec<LineInfo<'_>>`
- L231 · privat · `fn try_parse_yaml_front_matter<'a>( lines: &[LineInfo<'a>], full_text: &'a str, base_offset: usize, ) -> Option<(ParsedMarkdownBlock, usize)>`
- L265 · privat · `fn try_parse_fenced_code<'a>( lines: &[LineInfo<'a>], start_idx: usize, full_text: &'a str, base_offset: usize, ) -> Option<(ParsedMarkdownBlock, usize)>`
- L347 · privat · `fn parse_atx_heading( line: LineInfo<'_>, full_text: &str, base_offset: usize, ) -> Option<ParsedMarkdownBlock>`
- L382 · privat · `fn try_parse_setext_heading<'a>( lines: &[LineInfo<'a>], start_idx: usize, full_text: &'a str, base_offset: usize, ) -> Option<(ParsedMarkdownBlock, usize)>`
- L424 · privat · `fn try_parse_table<'a>( lines: &[LineInfo<'a>], start_idx: usize, full_text: &'a str, base_offset: usize, ) -> Option<(ParsedMarkdownBlock, usize)>`
- L478 · privat · `fn is_table_row(line: &str) -> bool`
- L486 · privat · `fn is_table_delimiter_row(line: &str) -> bool`
- L491 · privat · `fn try_parse_note<'a>( lines: &[LineInfo<'a>], start_idx: usize, full_text: &'a str, base_offset: usize, ) -> Option<(ParsedMarkdownBlock, usize)>`
- L537 · privat · `fn is_thematic_break(line: &str) -> bool`
- L550 · privat · `fn parse_blockquote<'a>( lines: &[LineInfo<'a>], start_idx: usize, full_text: &'a str, base_offset: usize, ) -> (ParsedMarkdownBlock, usize)`
- L596 · privat · `fn is_list_item_start(line: &str) -> bool`
- L610 · privat · `fn parse_list<'a>( lines: &[LineInfo<'a>], start_idx: usize, full_text: &'a str, base_offset: usize, ) -> (ParsedMarkdownBlock, usize)`
- L680 · privat · `fn is_indented_code(line: &str) -> bool`
- L684 · privat · `fn parse_indented_code<'a>( lines: &[LineInfo<'a>], start_idx: usize, full_text: &'a str, base_offset: usize, ) -> (ParsedMarkdownBlock, usize)`
- L728 · privat · `fn parse_html_block<'a>( lines: &[LineInfo<'a>], start_idx: usize, full_text: &'a str, base_offset: usize, ) -> (ParsedMarkdownBlock, usize)`
- L769 · privat · `fn parse_paragraph<'a>( lines: &[LineInfo<'a>], start_idx: usize, full_text: &'a str, base_offset: usize, ) -> (ParsedMarkdownBlock, usize)`

## `crates/contextra-ingest/src/chunking/prose/merge.rs`

- L21 · pub · `pub fn merge_small_chunks( drafts: Vec<ChunkDraft>, hard_limit: usize, cfg: &ChunkingConfig, ) -> Vec<ChunkDraft>`
- L87 · privat · `fn attach_headings(drafts: Vec<ChunkDraft>, hard_limit: usize) -> Vec<ChunkDraft>`
- L148 · privat · `fn is_heading_only(text: &str) -> bool`
- L153 · privat · `fn is_same_main_section(bc1: Option<&str>, bc2: Option<&str>) -> bool`

## `crates/contextra-ingest/src/chunking/prose/mod.rs`

### L37 · struct · `ProseChunker` · pub
```rust
pub struct ProseChunker;
```

### L39 · impl · `IrChunker for ProseChunker`
```rust
impl IrChunker for ProseChunker {
    fn strategy(&self) -> ChunkStrategy
    fn draft( &self, ir: &DocumentIr, canon: &CanonicalText, cfg: &ChunkingConfig, ) -> Result<Vec<ChunkDraft>, IngestError>
}
```

### L56 · struct · `IntermediateBlock` · privat
```rust
struct IntermediateBlock {
    text: String,
    span: Range<usize>,
    locator: Locator,
    kind: InterKind,
}
```

### L64 · enum · `InterKind` · privat
```rust
enum InterKind {
    YamlFrontMatter,
    Heading {
        level: u8,
        text: String,
    },
    Paragraph,
    List {
        items: Vec<ParsedListItem>,
    },
    Code {
        fence_head: String,
        fence_tail: String,
        body_lines: Vec<String>,
    },
    Table {
        header_lines: Vec<String>,
        body_lines: Vec<String>,
    },
    Note {
        kind_tag: String,
    },
    Other,
}
```

- L91 · pub · `pub fn draft_prose( ir: &DocumentIr, canon: &CanonicalText, cfg: &ChunkingConfig, ) -> Result<Vec<ChunkDraft>, IngestError>`
- L347 · privat · `fn collect_intermediate_blocks(ir: &DocumentIr, canon: &CanonicalText) -> Vec<IntermediateBlock>`

## `crates/contextra-ingest/src/chunking/prose/sentence.rs`

### L27 · struct · `SentenceSpan` · pub
```rust
pub struct SentenceSpan {
    pub text: String,
    pub span: Range<usize>,
}
```

- L35 · pub · `pub fn split_sentences(text: &str, base_offset: usize) -> Vec<SentenceSpan>`
- L90 · privat · `fn ends_with_abbreviation(text: &str) -> bool`

## `crates/contextra-ingest/src/chunking/prose/split.rs`

### L26 · struct · `SplitContext` · pub
```rust
pub struct SplitContext<'a> {
    pub span: Range<usize>,
    pub locator: Locator,
    pub breadcrumb: Option<String>,
    pub heading_level: Option<u8>,
    pub hard_limit: usize,
    pub cfg: &'a ChunkingConfig,
}
```

- L38 · pub · `pub fn split_oversized_code( fence_head: &str, fence_tail: &str, body_lines: &[&str], sctx: &SplitContext<'_>, ) -> Vec<ChunkDraft>`
- L125 · pub · `pub fn split_oversized_table( header_lines: &[String], body_lines: &[String], sctx: &SplitContext<'_>, ) -> Vec<ChunkDraft>`
- L221 · pub · `pub fn split_oversized_list(items: &[ParsedListItem], sctx: &SplitContext<'_>) -> Vec<ChunkDraft>`
- L292 · pub · `pub fn split_oversized_paragraph(para_text: &str, sctx: &SplitContext<'_>) -> Vec<ChunkDraft>`
- L411 · privat · `fn calculate_sentence_overlap(sentences: &[SentenceSpan], overlap_pct: u32) -> usize`

## `crates/contextra-ingest/src/chunking/types.rs`

### L18 · struct · `ContextChunkLink` · pub
```rust
pub struct ContextChunkLink {
    pub kind: String,
    pub target: String,
}
```

### L27 · struct · `ContextChunk` · pub
```rust
pub struct ContextChunk {
    pub doc_id: DocId,
    pub content: String,
    pub relevance: f32,
    pub token_count: usize,
    pub metadata: Option<serde_json::Value>,
    pub contextual_prefix: Option<String>,
    pub links: Vec<ContextChunkLink>,
}
```


## `crates/contextra-ingest/src/detect/mod.rs`

### L26 · enum · `Confidence` · pub
```rust
pub enum Confidence {
    Low,
    Medium,
    High,
}
```

### L34 · struct · `DetectHints` · pub
```rust
pub struct DetectHints<'a> {
    pub filename: Option<&'a str>,
    pub mime: Option<&'a str>,
}
```

### L41 · struct · `Detection` · pub
```rust
pub struct Detection {
    pub format: FormatId,
    pub confidence: Confidence,
    pub reason: &'static str,
}
```

### L49 · struct · `ContentMatch` · privat
```rust
struct ContentMatch {
    format: FormatId,
    reason: &'static str,
}
```

- L57 · pub · `pub fn detect_reader<R: std::io::Read>( reader: R, hints: &DetectHints<'_>, ) -> Result<Detection, IngestError>`
- L76 · pub · `pub fn detect(bytes: &[u8], hints: &DetectHints<'_>) -> Result<Detection, IngestError>`
- L144 · privat · `fn resolve_hint_format(hints: &DetectHints<'_>) -> (Option<FormatId>, bool)`
- L168 · privat · `fn detect_content_format(data: &[u8], hint_fmt: Option<FormatId>) -> Option<ContentMatch>`
- L232 · privat · `fn is_pdf(data: &[u8]) -> bool`
- L244 · privat · `fn is_rtf(data: &[u8]) -> bool`
- L248 · privat · `fn is_zip_container(data: &[u8]) -> bool`
- L252 · privat · `fn is_ole_container(data: &[u8]) -> bool`
- L256 · privat · `fn is_gzip(data: &[u8]) -> bool`
- L261 · privat · `fn byte_at(slice: &[u8], idx: usize) -> u8`
- L269 · privat · `fn inspect_zip_container(data: &[u8]) -> Option<(FormatId, &'static str)>`
- L365 · privat · `fn inspect_ole_container(data: &[u8]) -> Option<(FormatId, &'static str)>`
- L403 · privat · `fn contains_slice(haystack: &[u8], needle: &[u8]) -> bool`
- L411 · privat · `fn detect_text_heuristics(data: &[u8]) -> Option<ContentMatch>`
- L549 · privat · `fn decode_utf16_le(bytes: &[u8]) -> String`
- L567 · privat · `fn decode_utf16_be(bytes: &[u8]) -> String`
- L585 · privat · `fn is_markdown(text: &str) -> bool`
- L611 · privat · `fn is_eml_header(text: &str) -> bool`
- L633 · privat · `fn is_text_format(fmt: FormatId) -> bool`
- L653 · privat · `fn is_ole_format(fmt: FormatId) -> bool`

## `crates/contextra-ingest/src/error.rs`

### L23 · enum · `LimitKind` · pub
```rust
pub enum LimitKind {
    DocumentBytes,
    DecompressedBytes,
    CompressionRatio,
    ArchiveEntries,
    NestingDepth,
    XmlDepth,
    XmlEvents,
    TextBytes,
    Pages,
    TableCells,
    Chunks,
    PathLength,
}
```

### L53 · enum · `IngestError` · pub
```rust
pub enum IngestError {
    #[error("Nicht unterstütztes Dokumentformat {format:?}: {reason}")]
    UnsupportedFormat {
        format: Option<FormatId>,
        reason: String,
    },
    #[error("Dokument ist verschlüsselt oder passwortgeschützt ({format:?})")]
    Encrypted { format: Option<FormatId> },
    #[error("Dokument ist beschädigt oder ungültig ({format:?}): {detail}")]
    Corrupt {
        format: Option<FormatId>,
        detail: String,
    },
    #[error("Ressourcenlimit überschritten ({kind:?}): beobachtet {observed}, Limit ist {limit}")]
    LimitExceeded {
        kind: LimitKind,
        limit: u64,
        observed: u64,
    },
    #[error("Kein extrahierbarer Text im Dokument ({format:?}) gefunden")]
    NoExtractableText { format: FormatId },
    #[error("Unerwarteter Parser-Fehler/Panik bei Format {format:?}")]
    ParserPanic { format: FormatId },
    #[error("Fehler bei der Textzerlegung (Chunking): {detail}")]
    Chunking { detail: String },
}
```


## `crates/contextra-ingest/src/extractor.rs`

### L24 · trait · `DocumentExtractor`
```rust
pub trait DocumentExtractor: Send + Sync {
    fn formats(&self) -> &'static [FormatId];
    fn extract( &self, format: FormatId, input: &[u8], ctx: &ExtractContext<'_>, ) -> Result<DocumentIr, IngestError>;
}
```

### L39 · struct · `ResourceBudget` · pub
```rust
pub struct ResourceBudget {
    pub limits: IngestLimits,
    decompressed_bytes: AtomicU64,
    xml_events: AtomicU64,
    text_bytes: AtomicU64,
    cells: AtomicU64,
    pages: AtomicU64,
    nesting_depth: AtomicU64,
}
```

### L49 · impl · `ResourceBudget`
```rust
impl ResourceBudget {
    pub fn new(limits: IngestLimits) -> Self
    pub fn charge_decompressed(&self, n: u64) -> Result<(), IngestError>
    pub fn charge_xml_events(&self, n: u64) -> Result<(), IngestError>
    pub fn charge_text(&self, n: u64) -> Result<(), IngestError>
    pub fn charge_cells(&self, n: u64) -> Result<(), IngestError>
    pub fn charge_pages(&self, n: u64) -> Result<(), IngestError>
    pub fn enter_nested(&self) -> Result<NestGuard<'_>, IngestError>
}
```

### L156 · struct · `NestGuard` · pub
```rust
pub struct NestGuard<'a> {
    budget: &'a ResourceBudget,
}
```

### L160 · impl · `Drop for NestGuard<'_>`
```rust
impl Drop for NestGuard<'_> {
    fn drop(&mut self)
}
```

### L167 · struct · `ExtractContext` · pub
```rust
pub struct ExtractContext<'a> {
    pub limits: &'a IngestLimits,
    pub policy: &'a ExtractPolicy,
    pub budget: &'a ResourceBudget,
    pub registry: &'a crate::registry::ExtractorRegistry,
    pub filename: Option<&'a str>,
}
```

### L175 · impl · `ExtractContext<'_>`
```rust
impl ExtractContext<'_> {
    pub fn extract_nested( &self, name: &str, mime: Option<&str>, bytes: &[u8], ) -> Result<DocumentIr, IngestError>
}
```


## `crates/contextra-ingest/src/format.rs`

### L22 · enum · `FormatId` · pub
```rust
pub enum FormatId {
    Txt,
    Markdown,
    Rst,
    AsciiDoc,
    Tex,
    Rtf,
    Html,
    Xhtml,
    Epub,
    Docx,
    Pptx,
    Xlsx,
    Xls,
    Xlsb,
    Ods,
    Csv,
    Tsv,
    Odt,
    Odp,
    Pdf,
    Doc,
    Ppt,
    Msg,
    Eml,
    Mbox,
    Json,
    Jsonl,
    Xml,
    Yaml,
    Toml,
}
```

### L58 · enum · `ChunkStrategy` · pub
```rust
pub enum ChunkStrategy {
    Prose,
    Paged,
    Email,
}
```

### L64 · impl · `FormatId`
```rust
impl FormatId {
    pub fn name(self) -> &'static str
    pub fn extensions(self) -> &'static [&'static str]
    pub fn mime(self) -> &'static str
    pub fn from_extension(ext: &str) -> Option<Self>
    pub fn default_strategy(self) -> ChunkStrategy
}
```


## `crates/contextra-ingest/src/formats/docx/document.rs`

### L27 · struct · `DocumentParseResult` · pub
```rust
pub struct DocumentParseResult {
    pub hidden_content_skipped: bool,
    pub embedded_object_count: u32,
}
```

### L33 · enum · `VMerge` · privat
```rust
enum VMerge {
    Restart,
    Continue,
}
```

### L39 · struct · `RawCell` · privat
```rust
struct RawCell {
    text: String,
    grid_span: usize,
    v_merge: Option<VMerge>,
}
```

### L46 · struct · `RawRow` · privat
```rust
struct RawRow {
    is_header: bool,
    cells: Vec<RawCell>,
}
```

- L52 · pub · `pub fn parse_document_xml( bytes: &[u8], styles: &StyleMap, numbering: &NumMap, ir: &mut DocumentIr, ctx: &ExtractContext<'_>, ) -> Result<DocumentParseResult, IngestError>`
- L416 · privat · `fn append_run_text( txt: &str, is_hidden: bool, is_deleted: bool, p_text: &mut String, cell_stack: &mut [RawCell], result: &mut DocumentParseResult, ctx: &ExtractContext<'_>, ) -> Result<(), IngestError>`
- L447 · privat · `fn emit_paragraph( text: &str, style_id: Option<&str>, outline_lvl: Option<u8>, num_id: Option<&str>, ilvl: Option<u8>, styles: &StyleMap, numbering: &NumMap, ir: &mut DocumentIr, )`
- L504 · privat · `fn emit_table(raw_rows: Vec<RawRow>, ir: &mut DocumentIr)`

## `crates/contextra-ingest/src/formats/docx/mod.rs`

### L31 · struct · `DocxExtractor` · pub
```rust
pub struct DocxExtractor;
```

### L33 · impl · `DocxExtractor`
```rust
impl DocxExtractor {
    pub fn new() -> Self
}
```

### L41 · impl · `DocumentExtractor for DocxExtractor`
```rust
impl DocumentExtractor for DocxExtractor {
    fn formats(&self) -> &'static [FormatId]
    fn extract( &self, format: FormatId, input: &[u8], ctx: &ExtractContext<'_>, ) -> Result<DocumentIr, IngestError>
}
```

- L263 · privat · `fn parse_core_properties(bytes: &[u8], ctx: &ExtractContext<'_>) -> Result<DocMeta, IngestError>`
- L305 · privat · `fn get_parent_dir(path: &str) -> &str`
- L312 · privat · `fn get_filename(path: &str) -> &str`

## `crates/contextra-ingest/src/formats/docx/notes.rs`

### L25 · struct · `ExtractedNote` · pub
```rust
pub struct ExtractedNote {
    pub kind: NoteKind,
    pub text: String,
}
```

- L31 · pub · `pub fn parse_footnotes_or_endnotes( bytes: &[u8], is_endnote: bool, max_xml_depth: u32, budget: &ResourceBudget, ) -> Result<Vec<ExtractedNote>, IngestError>`
- L112 · pub · `pub fn parse_comments( bytes: &[u8], ctx: &ExtractContext<'_>, ) -> Result<Vec<ExtractedNote>, IngestError>`
- L166 · pub · `pub fn parse_header_footer( bytes: &[u8], is_footer: bool, ctx: &ExtractContext<'_>, ) -> Result<Option<ExtractedNote>, IngestError>`

## `crates/contextra-ingest/src/formats/docx/numbering.rs`

### L26 · struct · `NumMap` · pub
```rust
pub struct NumMap {
    num_to_abstract: BTreeMap<String, String>,
    fmt_map: BTreeMap<(String, u8), String>,
}
```

### L33 · impl · `NumMap`
```rust
impl NumMap {
    pub fn parse( bytes: &[u8], max_xml_depth: u32, budget: &ResourceBudget, ) -> Result<Self, IngestError>
    pub fn is_ordered(&self, num_id: &str, ilvl: u8) -> bool
}
```


## `crates/contextra-ingest/src/formats/docx/styles.rs`

### L26 · struct · `StyleInfo` · pub
```rust
pub struct StyleInfo {
    pub style_id: String,
    pub name: String,
    pub based_on: Option<String>,
    pub outline_lvl: Option<u8>,
}
```

### L36 · struct · `StyleMap` · pub
```rust
pub struct StyleMap {
    styles: BTreeMap<String, StyleInfo>,
}
```

### L40 · impl · `StyleMap`
```rust
impl StyleMap {
    pub fn parse( bytes: &[u8], max_xml_depth: u32, budget: &ResourceBudget, ) -> Result<Self, IngestError>
    pub fn heading_level(&self, style_id: &str) -> Option<u8>
}
```

- L192 · pub · `pub fn match_heading_string(s: &str) -> Option<u8>`

## `crates/contextra-ingest/src/formats/email/eml.rs`

- L30 · pub · `pub fn extract_eml( input: &[u8], ctx: &ExtractContext<'_>, message_number: Option<u32>, ) -> Result<DocumentIr, IngestError>`
- L80 · privat · `fn extract_message_headers(msg: &Message<'_>) -> MessageHeader`
- L113 · privat · `fn extract_addrs(addr: Option<&Address<'_>>) -> Vec<String>`
- L134 · privat · `fn push_addr(out: &mut Vec<String>, addr: &Addr<'_>)`
- L150 · privat · `fn sanitize_header_str(input: &str) -> String`
- L156 · privat · `fn extract_body(msg: &Message<'_>, doc: &mut DocumentIr, locator: &Locator)`
- L188 · privat · `fn extract_part_text(part: &MessagePart<'_>, doc: &mut DocumentIr, is_html: &mut bool) -> String`
- L227 · privat · `fn process_body_lines(text: &str) -> Vec<String>`
- L242 · privat · `fn build_body_blocks(lines: Vec<String>, doc: &mut DocumentIr, locator: &Locator)`
- L277 · privat · `fn strip_quote_prefix(line: &str) -> String`
- L286 · privat · `fn flush_paragraph(para: &mut Vec<String>, doc: &mut DocumentIr, locator: &Locator)`
- L301 · privat · `fn flush_quote(quote: &mut Vec<String>, doc: &mut DocumentIr, locator: &Locator)`
- L316 · privat · `fn extract_attachments( msg: &Message<'_>, doc: &mut DocumentIr, ctx: &ExtractContext<'_>, locator: &Locator, ) -> Result<(), IngestError>`
- L383 · privat · `fn is_inline_image(part: &MessagePart<'_>) -> bool`

## `crates/contextra-ingest/src/formats/email/html.rs`

- L23 · pub · `pub fn strip_html(html: &str) -> String`
- L68 · privat · `fn match_tag_start(bytes: &[u8], pos: usize, name: &[u8]) -> bool`
- L90 · privat · `fn match_block_tag(bytes: &[u8], pos: usize) -> bool`
- L113 · privat · `fn skip_tag(bytes: &[u8], start: usize) -> usize`
- L124 · privat · `fn skip_until_end_tag(bytes: &[u8], start: usize, tag: &[u8]) -> usize`
- L157 · privat · `fn decode_entity(html: &str, pos: usize) -> (&'static str, usize)`
- L190 · privat · `fn utf8_char_len(b: u8) -> usize`

## `crates/contextra-ingest/src/formats/email/mbox.rs`

- L24 · pub · `pub fn extract_mbox(input: &[u8], ctx: &ExtractContext<'_>) -> Result<DocumentIr, IngestError>`
- L101 · privat · `fn split_mbox_messages(input: &[u8]) -> Vec<Vec<u8>>`
- L145 · privat · `fn starts_with_from(input: &[u8], pos: usize) -> bool`
- L149 · privat · `fn unescape_mbox_from(msg: &[u8]) -> Vec<u8>`

## `crates/contextra-ingest/src/formats/email/mod.rs`

### L27 · struct · `EmailExtractor` · pub
```rust
pub struct EmailExtractor;
```

### L29 · impl · `EmailExtractor`
```rust
impl EmailExtractor {
    pub fn new() -> Self
}
```

### L37 · impl · `DocumentExtractor for EmailExtractor`
```rust
impl DocumentExtractor for EmailExtractor {
    fn formats(&self) -> &'static [FormatId]
    fn extract( &self, format: FormatId, _input: &[u8], _ctx: &ExtractContext<'_>, ) -> Result<DocumentIr, IngestError>
}
```


## `crates/contextra-ingest/src/formats/pdf/mod.rs`

### L39 · struct · `PdfExtractor` · pub
```rust
pub struct PdfExtractor;
```

### L41 · impl · `PdfExtractor`
```rust
impl PdfExtractor {
    pub fn new() -> Self
}
```

### L50 · impl · `DocumentExtractor for PdfExtractor`
```rust
impl DocumentExtractor for PdfExtractor {
    fn formats(&self) -> &'static [FormatId]
    fn extract( &self, format: FormatId, input: &[u8], ctx: &ExtractContext<'_>, ) -> Result<DocumentIr, IngestError>
}
```

- L291 · privat · `fn extract_metadata(doc: &lopdf::Document, ctx: &ExtractContext<'_>, meta: &mut DocMeta)`
- L317 · privat · `fn extract_outlines(doc: &lopdf::Document) -> BTreeMap<u32, Vec<(u8, String)>>`

## `crates/contextra-ingest/src/formats/pdf/text_processing.rs`

- L20 · pub · `pub fn clean_page_text(text: &str) -> String`
- L41 · pub · `pub fn join_end_of_line_hyphens(text: &str) -> String`
- L99 · pub · `pub fn reconstruct_paragraphs(text: &str) -> Vec<String>`
- L138 · pub · `pub fn normalize_line_digits(line: &str) -> String`
### L152 · struct · `HeaderFooterAnalysis` · pub
```rust
pub struct HeaderFooterAnalysis {
    pub detected_headers: Vec<String>,
    pub detected_footers: Vec<String>,
}
```

- L159 · pub · `pub fn analyze_headers_footers(page_lines: &[Vec<String>]) -> HeaderFooterAnalysis`

## `crates/contextra-ingest/src/formats/text/asciidoc.rs`

- L21 · pub · `pub fn parse_asciidoc(text: &str) -> DocumentIr`
- L185 · privat · `fn strip_admonition(line: &str) -> Option<&str>`

## `crates/contextra-ingest/src/formats/text/encoding.rs`

- L22 · pub · `pub fn decode_text(input: &[u8]) -> (String, Vec<ExtractWarning>)`
- L44 · privat · `fn decode_raw_bytes(input: &[u8]) -> (String, bool)`
- L111 · privat · `fn decode_utf16_le(bytes: &[u8]) -> String`
- L122 · privat · `fn decode_utf16_be(bytes: &[u8]) -> String`
- L133 · privat · `fn decode_utf32_le(bytes: &[u8]) -> String`
- L143 · privat · `fn decode_utf32_be(bytes: &[u8]) -> String`

## `crates/contextra-ingest/src/formats/text/markdown.rs`

- L21 · pub · `pub fn parse_markdown(text: &str) -> DocumentIr`
- L36 · privat · `fn extract_title(text: &str) -> Option<String>`

## `crates/contextra-ingest/src/formats/text/mod.rs`

### L31 · struct · `TextExtractor` · pub
```rust
pub struct TextExtractor;
```

### L33 · impl · `TextExtractor`
```rust
impl TextExtractor {
    pub fn new() -> Self
}
```

### L48 · impl · `DocumentExtractor for TextExtractor`
```rust
impl DocumentExtractor for TextExtractor {
    fn formats(&self) -> &'static [FormatId]
    fn extract( &self, format: FormatId, input: &[u8], ctx: &ExtractContext<'_>, ) -> Result<DocumentIr, IngestError>
}
```


## `crates/contextra-ingest/src/formats/text/rst.rs`

- L22 · pub · `pub fn parse_rst(text: &str) -> DocumentIr`
- L173 · privat · `fn is_adornment_line(line: &str) -> bool`
- L187 · privat · `fn strip_ordered_prefix(s: &str) -> Option<&str>`
- L203 · privat · `fn parse_rst_indented_block(lines: &[&str], start_idx: usize) -> (String, usize)`
- L230 · privat · `fn parse_rst_table(lines: &[&str], start_idx: usize) -> (Option<Table>, usize)`

## `crates/contextra-ingest/src/formats/text/rtf.rs`

### L24 · struct · `RtfGroupState` · privat
```rust
struct RtfGroupState {
    skip_group: bool,
    is_info: bool,
    is_title: bool,
    is_hidden: bool,
    uc_count: usize,
}
```

### L32 · impl · `Default for RtfGroupState`
```rust
impl Default for RtfGroupState {
    fn default() -> Self
}
```

- L46 · pub · `pub fn parse_rtf(input: &[u8], ctx: &ExtractContext<'_>) -> Result<DocumentIr, IngestError>`
- L352 · privat · `fn push_char( current_text: &mut String, current_cell: &mut String, title_text: &mut String, state: &RtfGroupState, ctx: &ExtractContext<'_>, ch: char, )`
- L371 · privat · `fn decode_cp1252(byte: u8, _cpg: u16) -> char`

## `crates/contextra-ingest/src/formats/text/tex.rs`

- L30 · pub · `pub fn parse_tex(text: &str) -> DocumentIr`
- L122 · privat · `fn strip_tex_comments(input: &str) -> String`
- L148 · privat · `fn parse_tex_heading(line: &str) -> Option<(u8, String)>`
- L171 · privat · `fn clean_tex_line(input: &str) -> String`
- L240 · privat · `fn parse_tex_tabular(lines: &[&str], start_idx: usize) -> (Option<Table>, usize)`

## `crates/contextra-ingest/src/formats/text/txt.rs`

- L21 · pub · `pub fn parse_txt(text: &str) -> DocumentIr`

## `crates/contextra-ingest/src/fuzz_support.rs`

- L24 · pub · `pub fn run(format: FormatId, data: &[u8])`

## `crates/contextra-ingest/src/ir.rs`

### L24 · struct · `DocumentIr` · pub
```rust
pub struct DocumentIr {
    pub format: FormatId,
    pub meta: DocMeta,
    pub blocks: Vec<Block>,
    pub warnings: Vec<ExtractWarning>,
}
```

### L34 · struct · `DocMeta` · pub
```rust
pub struct DocMeta {
    pub title: Option<String>,
    pub language: Option<String>,
    pub authors: Vec<String>,
    pub created: Option<String>,
    pub modified: Option<String>,
    pub page_count: Option<u32>,
    pub extra: BTreeMap<String, String>,
}
```

### L47 · struct · `Block` · pub
```rust
pub struct Block {
    pub kind: BlockKind,
    pub locator: Locator,
}
```

### L55 · enum · `BlockKind` · pub
```rust
pub enum BlockKind {
    Heading {
        level: u8,
        text: String,
    },
    Paragraph {
        text: String,
    },
    ListItem {
        depth: u8,
        ordered: bool,
        text: String,
    },
    Table(Table),
    Code {
        lang: Option<String>,
        text: String,
    },
    Quote {
        text: String,
    },
    Caption {
        text: String,
    },
    Note {
        kind: NoteKind,
        text: String,
    },
    Boundary(Boundary),
    Record {
        path: String,
        value: String,
    },
    Message(MessageHeader),
    Raw {
        text: String,
    },
}
```

### L97 · struct · `Table` · pub
```rust
pub struct Table {
    pub caption: Option<String>,
    pub header_rows: u8,
    pub rows: Vec<Vec<String>>,
    pub origin: (u32, u32),
}
```

### L107 · enum · `NoteKind` · pub
```rust
pub enum NoteKind {
    Footnote,
    Endnote,
    Comment,
    SpeakerNotes,
    Header,
    Footer,
}
```

### L119 · enum · `Boundary` · pub
```rust
pub enum Boundary {
    Page { number: u32 },
    Slide { number: u32, title: Option<String> },
    Sheet { name: String, index: u32 },
    Section { title: Option<String> },
    Attachment { name: String, mime: Option<String> },
}
```

### L130 · struct · `MessageHeader` · pub
```rust
pub struct MessageHeader {
    pub subject: Option<String>,
    pub from: Vec<String>,
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub date: Option<String>,
    pub message_id: Option<String>,
    pub in_reply_to: Option<String>,
}
```

### L143 · struct · `Locator` · pub
```rust
pub struct Locator {
    pub page: Option<u32>,
    pub page_end: Option<u32>,
    pub slide: Option<u32>,
    pub slide_end: Option<u32>,
    pub sheet: Option<String>,
    pub range: Option<String>,
    pub message: Option<u32>,
    pub path: Option<String>,
    pub attachment: Option<String>,
}
```

### L158 · struct · `ExtractWarning` · pub
```rust
pub struct ExtractWarning {
    pub code: WarningCode,
    pub detail: String,
}
```

### L166 · enum · `WarningCode` · pub
```rust
pub enum WarningCode {
    HiddenContentSkipped,
    TextSanitized,
    EncodingGuessed,
    AttachmentSkipped,
    EmbeddedObjectSkipped,
    FeatureLimited,
}
```

### L175 · impl · `DocumentIr`
```rust
impl DocumentIr {
    pub fn new(format: FormatId) -> Self
    pub fn push(&mut self, kind: BlockKind, locator: Locator)
    pub fn append_nested(&mut self, name: &str, mime: Option<&str>, mut nested: DocumentIr)
}
```


## `crates/contextra-ingest/src/limits.rs`

### L22 · struct · `IngestLimits` · pub
```rust
pub struct IngestLimits {
    pub max_document_bytes: u64,
    pub max_chunks_per_document: u32,
    pub max_decompressed_bytes: u64,
    pub max_compression_ratio: u32,
    pub max_archive_entries: u32,
    pub max_nesting_depth: u8,
    pub max_xml_depth: u32,
    pub max_xml_events: u64,
    pub max_text_bytes: u64,
    pub max_pages: u32,
    pub max_table_cells: u64,
    pub max_path_len: usize,
}
```

### L49 · impl · `Default for IngestLimits`
```rust
impl Default for IngestLimits {
    fn default() -> Self
}
```

### L71 · struct · `ExtractPolicy` · pub
```rust
pub struct ExtractPolicy {
    pub include_hidden: bool,
    pub include_comments: bool,
    pub include_tracked_deletions: bool,
    pub include_headers_footers: bool,
    pub keep_personal_metadata: bool,
}
```

### L84 · impl · `Default for ExtractPolicy`
```rust
impl Default for ExtractPolicy {
    fn default() -> Self
}
```


## `crates/contextra-ingest/src/pipeline.rs`

### L29 · struct · `IngestRequest` · pub
```rust
pub struct IngestRequest<'a> {
    pub bytes: &'a [u8],
    pub filename: Option<&'a str>,
    pub mime: Option<&'a str>,
    pub format_override: Option<FormatId>,
    pub doc_id: DocId,
}
```

### L39 · struct · `IngestConfig` · pub
```rust
pub struct IngestConfig {
    pub limits: IngestLimits,
    pub policy: ExtractPolicy,
    pub chunking: ChunkingConfig,
}
```

### L47 · struct · `IngestOutput` · pub
```rust
pub struct IngestOutput {
    pub format: FormatId,
    pub meta: DocMeta,
    pub chunks: Vec<ContextChunk>,
    pub warnings: Vec<ExtractWarning>,
    pub canonical_hash: String,
}
```

- L56 · pub · `pub fn ingest( req: &IngestRequest<'_>, cfg: &IngestConfig, registry: &ExtractorRegistry, ) -> Result<IngestOutput, IngestError>`

## `crates/contextra-ingest/src/registry.rs`

### L27 · struct · `ExtractorRegistry` · pub
```rust
pub struct ExtractorRegistry {
    extractors: BTreeMap<FormatId, Arc<dyn DocumentExtractor>>,
}
```

### L31 · impl · `ExtractorRegistry`
```rust
impl ExtractorRegistry {
    pub fn new_empty() -> Self
    pub fn register(&mut self, extractor: Box<dyn DocumentExtractor>)
    pub fn with_defaults() -> Self
    pub fn extract( &self, format: FormatId, bytes: &[u8], ctx: &ExtractContext<'_>, ) -> Result<DocumentIr, IngestError>
}
```


## `crates/contextra-ingest/src/safe/archive.rs`

### L25 · struct · `SafeArchive` · pub
```rust
pub struct SafeArchive<'a> {
    archive: ZipArchive<Cursor<&'a [u8]>>,
}
```

### L29 · impl · `<'a> SafeArchive<'a>`
```rust
impl<'a> SafeArchive<'a> {
    pub fn new(bytes: &'a [u8], _budget: &ResourceBudget) -> Result<Self, IngestError>
    pub fn read_entry( &mut self, name: &str, budget: &ResourceBudget, ) -> Result<Vec<u8>, IngestError>
    pub fn has_entry(&mut self, name: &str) -> bool
    pub fn list_entries(&mut self) -> Vec<String>
}
```

- L161 · pub · `pub fn validate_archive_entry_path(path: &str, max_len: usize) -> Result<(), IngestError>`
- L200 · pub · `pub fn validate_zip_archive<R: Read + Seek>( reader: R, limits: &IngestLimits, ) -> Result<(), IngestError>`

## `crates/contextra-ingest/src/safe/opc.rs`

### L26 · struct · `OpcRelationship` · pub
```rust
pub struct OpcRelationship {
    pub id: String,
    pub rel_type: String,
    pub target: String,
    pub target_mode: Option<String>,
}
```

### L35 · struct · `OpcRels` · pub
```rust
pub struct OpcRels {
    pub rels_by_id: BTreeMap<String, OpcRelationship>,
}
```

### L39 · impl · `OpcRels`
```rust
impl OpcRels {
    pub fn parse(xml_bytes: &[u8], budget: &ResourceBudget) -> Result<Self, IngestError>
    pub fn target_for_id(&self, id: &str) -> Option<&str>
    pub fn get_target(&self, id: &str) -> Option<&str>
    pub fn target_for_type(&self, rel_type: &str) -> Option<&str>
    pub fn find_targets_by_type_suffix(&self, suffix: &str) -> Vec<&str>
}
```

### L98 · struct · `OpcPackage` · pub
```rust
pub struct OpcPackage<'a> {
    archive: SafeArchive<'a>,
}
```

### L102 · impl · `<'a> OpcPackage<'a>`
```rust
impl<'a> OpcPackage<'a> {
    pub fn open(bytes: &'a [u8], budget: &ResourceBudget) -> Result<Self, IngestError>
    pub fn has_part(&mut self, path: &str) -> bool
    pub fn read_part( &mut self, path: &str, budget: &ResourceBudget, ) -> Result<Vec<u8>, IngestError>
    pub fn parse_relationships( &mut self, rels_path: &str, max_xml_depth: u32, budget: &ResourceBudget, ) -> Result<Vec<OpcRelationship>, IngestError>
    pub fn main_document_part( &mut self, max_xml_depth: u32, budget: &ResourceBudget, ) -> Result<String, IngestError>
    pub fn resolve_target(base_part_path: &str, target: &str) -> String
}
```

- L210 · pub · `pub fn resolve_opc_target(base_part_path: &str, target: &str) -> String`

## `crates/contextra-ingest/src/safe/xml.rs`

### L26 · struct · `SafeXmlReader` · pub
```rust
pub struct SafeXmlReader<'a> {
    reader: Reader<&'a [u8]>,
    depth: u32,
    max_depth: u32,
    pending: Option<Event<'static>>,
}
```

### L34 · impl · `<'a> SafeXmlReader<'a>`
```rust
impl<'a> SafeXmlReader<'a> {
    pub fn new(bytes: &'a [u8], max_depth: u32) -> Self
    pub fn next_event(&mut self, budget: &ResourceBudget) -> Result<Event<'static>, IngestError>
    fn read_event(&mut self, budget: &ResourceBudget) -> Result<Event<'static>, IngestError>
}
```

- L129 · privat · `fn push_text(out: &mut String, text: &BytesText<'_>)`
- L135 · privat · `fn push_reference(out: &mut String, reference: &BytesRef<'_>)`
- L152 · privat · `fn append_text(parent: &mut XmlElement, text: String)`
### L164 · enum · `XmlNode` · pub
```rust
pub enum XmlNode {
    Element(XmlElement),
    Text(String),
}
```

### L171 · struct · `XmlElement` · pub
```rust
pub struct XmlElement {
    pub name: String,
    pub attributes: BTreeMap<String, String>,
    pub children: Vec<XmlNode>,
}
```

### L177 · impl · `XmlElement`
```rust
impl XmlElement {
    pub fn local_name(&self) -> &str
    pub fn attr(&self, key: &str) -> Option<&str>
    pub fn child_elements(&self) -> Vec<&XmlElement>
    pub fn find_children<'a>(&'a self, name: &'a str) -> Vec<&'a XmlElement>
    pub fn find_first_child(&self, name: &str) -> Option<&XmlElement>
    pub fn collect_text(&self) -> String
    fn collect_text_into(&self, buf: &mut String)
}
```

- L257 · pub · `pub fn parse_xml(bytes: &[u8], budget: &ResourceBudget) -> Result<XmlElement, IngestError>`

## `crates/contextra-ingest/src/sections.rs`

### L31 · struct · `Section` · pub
```rust
pub struct Section {
    pub heading_path: Vec<String>,
    pub text: String,
    pub page: Option<u32>,
}
```

- L40 · pub · `pub fn sections(ir: &DocumentIr) -> Vec<Section>`
### L74 · struct · `Builder` · privat
```rust
struct Builder {
    out: Vec<Section>,
    stack: Vec<(u8, String)>,
    page: Option<u32>,
    headings: Vec<String>,
    current: String,
    current_chars: usize,
}
```

### L84 · impl · `Builder`
```rust
impl Builder {
    fn markdown(&mut self, text: &str)
    fn heading(&mut self, level: u8, title: &str)
    fn paragraph(&mut self, text: &str)
    fn push(&mut self, piece: &str, separator: &str)
    fn emit(&mut self)
    fn flush(&mut self)
    fn finish(mut self) -> Vec<Section>
}
```

- L188 · privat · `fn hard_split(mut text: &str) -> Vec<&str>`

