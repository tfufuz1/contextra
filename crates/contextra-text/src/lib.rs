//! Textanalyse und BM25-Suche von Contextra (Ring 0, synchron, ohne I/O).
//!
//! - [`analyze`] / [`analyze_query`]: deutscher und englischer Analyzer mit Komposita-Zerlegung
//!   und Kennungs-Tokens.
//! - [`TextTail`] und [`SegmentPostings`]: Postings als [`PostingSource`].
//! - [`search`](fn@search) / [`search_stoppable`]: BM25 über die Slots in `allowed`.
//! - [`encode_text_cache`] / [`decode_text_cache`]: Nutzlast für den `IndexCache`-Port (`B-43e`).
//!
//! Persistenz und Sichtbarkeit liegen beim Aufrufer (`contextra-engine`).

#![forbid(unsafe_code)]
#![deny(dead_code)]
#![cfg_attr(not(test), deny(unused_crate_dependencies))]

pub mod analyzer;
mod cache_codec;
pub mod domain;
pub mod error;
pub mod morphology;
pub mod search;
pub mod tail;

pub use analyzer::{
    analyze, analyze_query, analyzer_fingerprint, Analysis, AnalyzerConfig, AnalyzerLimits,
    DomainSet, Lang, Term, ANALYZER_VERSION,
};
pub use cache_codec::{decode_text_cache, encode_text_cache};
pub use domain::DomainVocabulary;
#[cfg(feature = "domain-vocabs")]
pub use domain::{LegalDomainVocabulary, MedicalDomainVocabulary};
pub use error::{Result as LocalResult, TextError};
pub use morphology::{normalize_umlauts, GermanCompoundSplitter, MorphologicalTokenizer};
pub use search::{search, search_stoppable, Bm25Params, CorpusStats, SlotHit, LOCAL_MAX_SEARCH_K};
pub use tail::{
    FrozenPostings, FrozenTextParts, InsertOutcome, PostingCursor, PostingSource, SegmentPostings,
    TextTail, TextTailLimits,
};
