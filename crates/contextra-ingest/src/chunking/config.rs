//! Konfiguration der Chunking-Parameter (Groesse, Overlap, Min-Groesse).
//!
//! # Zweck & Architektur
//! Gehoert zur Segmentierungsschicht (Ring 2) in `contextra-ingest`.
//! Zerlegt die hierarchische `DocumentIr` in semantisch zusammenhaengende,
//! budgetierte Einheiten (Chunks) fuer Embeddings und Volltext-Indexierung.
//!
// FILE-CONTEXT
// ZWECK: Konfiguration für das Ingestion-Chunking und Fingerprinting (WP M3).
// INVARIANTEN: Zero-Panic, blake3-Fingerprint für Caching, SPEC-Abweichungen isoliert.
// STAND: TS:2026-10-31T00:00:00Z

use crate::format::ChunkStrategy;
use blake3::Hasher;
use serde::{Deserialize, Serialize};

/// Gesamtkonfiguration für das Ingestion-Chunking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
// ANCHOR[contextra-ingest:CHK-0204]
// struct `ChunkingConfig` fuer Konfiguration der Chunking-Parameter (Groesse, Overlap, Min-Groesse).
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
// ANCHOR[contextra-ingest:CHK-0205]
// struct `ProseOptions` fuer Konfiguration der Chunking-Parameter (Groesse, Overlap, Min-Groesse).
pub struct ProseOptions {
    pub sentence_aware_windows: bool,
    pub footnotes_with_section: bool,
    pub keep_lists_together: bool,
}

impl Default for ProseOptions {
    fn default() -> Self {
        Self {
            sentence_aware_windows: true,
            footnotes_with_section: true,
            keep_lists_together: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
// ANCHOR[contextra-ingest:CHK-0208]
// struct `PagedOptions` fuer Konfiguration der Chunking-Parameter (Groesse, Overlap, Min-Groesse).
pub struct PagedOptions {
    pub merge_small_pages: bool,
    pub join_cross_page_paragraphs: bool,
    pub notes_with_slide: bool,
}

impl Default for PagedOptions {
    fn default() -> Self {
        Self {
            merge_small_pages: true,
            join_cross_page_paragraphs: false,
            notes_with_slide: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
// ANCHOR[contextra-ingest:CHK-0210]
// struct `EmailOptions` fuer Konfiguration der Chunking-Parameter (Groesse, Overlap, Min-Groesse).
pub struct EmailOptions {
    pub include_quoted: bool,
    pub header_context: bool,
}

impl Default for EmailOptions {
    fn default() -> Self {
        Self {
            include_quoted: false,
            header_context: true,
        }
    }
}

impl Default for ChunkingConfig {
    fn default() -> Self {
        Self {
            strategy: None,
            max_tokens: 512,
            min_tokens: 50,
            hard_limit_pct: 120,
            overlap_pct: 20,
            include_breadcrumbs: true,
            split_levels: vec![1, 2, 3],
            prose: ProseOptions::default(),
            paged: PagedOptions::default(),
            email: EmailOptions::default(),
        }
    }
}

impl ChunkingConfig {
    /// Erzeugt einen deterministischen BLAKE3-Fingerprint der Konfiguration (Hex-String).
    ///
    /// # Errors
    /// `IngestError::Chunking`, wenn die Konfiguration nicht serialisierbar ist; ein
    /// Fingerprint über leere Bytes würde verschiedene Konfigurationen gleichsetzen.
    pub fn fingerprint(&self) -> Result<String, crate::error::IngestError> {
        let json = serde_json::to_vec(self).map_err(|e| crate::error::IngestError::Chunking {
            detail: format!("ChunkingConfig nicht serialisierbar: {e}"),
        })?;
        let mut hasher = Hasher::new();
        hasher.update(&json);
        Ok(hasher.finalize().to_hex().to_string())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_chunking_config_fingerprint() {
        let cfg1 = ChunkingConfig::default();
        let cfg2 = ChunkingConfig::default();
        assert_eq!(cfg1.fingerprint().unwrap(), cfg2.fingerprint().unwrap());

        let cfg3 = ChunkingConfig {
            max_tokens: 256,
            ..Default::default()
        };
        assert_ne!(cfg1.fingerprint().unwrap(), cfg3.fingerprint().unwrap());
    }
}
