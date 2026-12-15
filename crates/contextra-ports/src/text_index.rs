//! Text index and segment synthesizer traits.

// FILE-CONTEXT
// ZWECK: SyncTextIndex & SegmentSynthesizer Trait-Definitionen für BM25/Inverted Index.
// INVARIANTEN: Synchroner ChunkSlot-Suchpfad, BoxFuture for SegmentSynthesizer.

use super::BoxFuture;
use crate::Result;
use serde::{Deserialize, Serialize};

pub use crate::embedding::TextEmbeddingEngine;

/// Trait-Abstraktion für LLM-Synthesizer zur Segment-Zusammenfassung (REM-Phase).
pub trait SegmentSynthesizer: Send + Sync {
    /// Synthetisiert ein Segment von Texten zu einer abstrakten Zusammenfassung.
    fn synthesize_segment<'a>(
        &'a self,
        segment_texts: &'a [&'a str],
    ) -> BoxFuture<'a, Result<String>>;
    /// Gibt die Modell-ID des Synthesizers zurück.
    ///
    /// # Fehler
    /// Keine; statische Identifikator-Abfrage.
    /// # Crash
    /// Reiner Statusabruf ohne persistente Mutation.
    fn model_id(&self) -> &str;
}

/// Synchroner, zustandsloser Textsuch-Port über `ChunkSlot`s (Ring 0, `D-72`, `D-156`).
///
/// Kein `TxId`, kein `async`, kein Schreibpfad (Schreiben erfolgt über [`CommitApplier`](crate::CommitApplier)).
pub trait SyncTextIndex: Send + Sync + 'static {
    /// Liefert bis zu `k` beste Treffer `(slot, score)` für `query` über die erlaubten Slots.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei ungültigen Parametern (`k == 0`) oder beschädigten Quellen.
    fn search_slots(
        &self,
        query: &str,
        k: usize,
        allowed: &dyn Fn(crate::ChunkSlot) -> bool,
    ) -> Result<Vec<(crate::ChunkSlot, f64)>>;

    /// Statistik über die indizierten Dokumente.
    fn stats(&self) -> TextIndexStats;
}

impl<T: SyncTextIndex + ?Sized> SyncTextIndex for std::sync::Arc<T> {
    fn search_slots(
        &self,
        query: &str,
        k: usize,
        allowed: &dyn Fn(crate::ChunkSlot) -> bool,
    ) -> Result<Vec<(crate::ChunkSlot, f64)>> {
        (**self).search_slots(query, k, allowed)
    }

    fn stats(&self) -> TextIndexStats {
        (**self).stats()
    }
}

/// Statistics for a text index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextIndexStats {
    /// Total number of documents indexed.
    pub num_documents: usize,
    /// Total number of tokens across all documents.
    pub num_tokens: usize,
    /// Estimated memory usage in bytes.
    pub memory_usage_bytes: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_index_stats_serialization() {
        let t_stats = TextIndexStats {
            num_documents: 10,
            num_tokens: 1000,
            memory_usage_bytes: 256,
        };
        let ser = serde_json::to_string(&t_stats).unwrap();
        let deser: TextIndexStats = serde_json::from_str(&ser).unwrap();
        assert_eq!(t_stats.num_documents, deser.num_documents);
    }
}
