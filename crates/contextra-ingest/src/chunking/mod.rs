//! Zentrales Chunking-Modul fuer strukturbewusste Dokumentzerlegung.
//!
//! # Zweck & Architektur
//! Zerlegt die `DocumentIr` in Chunks für Embedding und Volltext. Drei Strategien
//! decken die 1.0-Formate ab: `prose` (Text, Markdown, DOCX), `paged` (PDF) und
//! `email` (EML, MBOX). Formate ohne eigene Strategie fallen auf `prose` zurück.

pub mod common;
pub mod config;
pub mod email;
pub mod meta;
pub mod paged;
pub mod prose;
pub mod types;

pub use types::{ContextChunk, ContextChunkLink, DocId};

use crate::canonical::CanonicalText;
use crate::chunking::config::ChunkingConfig;
use crate::error::IngestError;
use crate::format::ChunkStrategy;
use crate::ir::{DocumentIr, Locator};
use serde_json::{Map, Value};
use std::ops::Range;

/// Entwurf eines Chunks vor der Finalisierung.
#[derive(Debug, Clone, PartialEq, Eq)]
// ANCHOR[contextra-ingest:CHK-0214]
// struct `ChunkDraft` fuer Zentrales Chunking-Modul fuer strukturbewusste Dokumentzerlegung.
pub struct ChunkDraft {
    pub text: String,
    pub span: Range<usize>,
    pub locator: Locator,
    pub breadcrumb: Option<String>,
    pub heading_level: Option<u8>,
    pub extra: Map<String, Value>,
}

/// Trait für strategie-spezifische IrChunker.
// ANCHOR[contextra-ingest:CHK-0215]
// trait `IrChunker` fuer Zentrales Chunking-Modul fuer strukturbewusste Dokumentzerlegung.
pub trait IrChunker: Send + Sync {
    fn strategy(&self) -> ChunkStrategy;
    fn draft(
        &self,
        ir: &DocumentIr,
        canon: &CanonicalText,
        cfg: &ChunkingConfig,
    ) -> Result<Vec<ChunkDraft>, IngestError>;
}

/// Erzeugt ChunkDrafts aus einer `DocumentIr` und deren `CanonicalText`.
// ANCHOR[contextra-ingest:CHK-0216]
// fn `draft_document` fuer Zentrales Chunking-Modul fuer strukturbewusste Dokumentzerlegung.
pub fn draft_document(
    ir: &DocumentIr,
    canon: &CanonicalText,
    cfg: &ChunkingConfig,
) -> Result<Vec<ChunkDraft>, IngestError> {
    let strategy = cfg.strategy.unwrap_or_else(|| ir.format.default_strategy());

    let chunker: Box<dyn IrChunker> = match strategy {
        ChunkStrategy::Prose => Box::new(prose::ProseChunker),
        ChunkStrategy::Paged => Box::new(paged::PagedChunker),
        ChunkStrategy::Email => Box::new(email::EmailChunker),
    };

    chunker.draft(ir, canon, cfg)
}

/// Erzeugt ChunkDrafts für einen Teilbereich von Blöcken einer `DocumentIr`.
// ANCHOR[contextra-ingest:CHK-0217]
// fn `draft_block_range` fuer Zentrales Chunking-Modul fuer strukturbewusste Dokumentzerlegung.
pub fn draft_block_range(
    ir: &DocumentIr,
    canon: &CanonicalText,
    blocks_range: Range<usize>,
    strategy: ChunkStrategy,
    cfg: &ChunkingConfig,
) -> Result<Vec<ChunkDraft>, IngestError> {
    let mut sub_ir = DocumentIr::new(ir.format);
    sub_ir.meta = ir.meta.clone();

    for idx in blocks_range {
        if let Some(block) = ir.blocks.get(idx) {
            sub_ir.blocks.push(block.clone());
        }
    }

    let sub_canon = sub_ir.canonical();
    let mut sub_cfg = cfg.clone();
    sub_cfg.strategy = Some(strategy);

    let drafts = draft_document(&sub_ir, &sub_canon, &sub_cfg)?;

    // Span auf den Parent-Text zurückrechnen
    let mut mapped_drafts = Vec::with_capacity(drafts.len());
    for mut draft in drafts {
        if let Some(pos) = canon.text.find(&draft.text) {
            draft.span = pos..pos + draft.text.len();
        }
        mapped_drafts.push(draft);
    }

    Ok(mapped_drafts)
}
