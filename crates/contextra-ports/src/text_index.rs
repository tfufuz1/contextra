//! Text index and segment synthesizer traits.

// FILE-CONTEXT
// ZWECK: TextIndex & SegmentSynthesizer Trait-Definitionen für BM25/Inverted Index.
// INVARIANTEN: AFIT for TextIndex, BoxFuture for SegmentSynthesizer.

use super::BoxFuture;
use crate::types::{DocId, ScoredDocument, TxId};
use crate::Result;
use serde::{Deserialize, Serialize};
use std::future::Future;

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

/// Text-Index Trait — abstrahiert BM25/Inverted-Index-Operationen.
///
/// # Dyn-Kompatibilität
/// Verwendet native `async fn` (AFIT) für statischen Dispatch.
pub trait TextIndex: Send + Sync + 'static {
    /// Searches for documents matching the query.
    fn search(
        &self,
        query: &str,
        k: usize,
    ) -> impl Future<Output = Result<Vec<ScoredDocument>>> + Send;

    /// Searches for documents matching the query at a specific sequence number.
    ///
    /// # Errors
    /// Returns [`ContextraError::CapabilityUnsupported`][crate::ContextraError::CapabilityUnsupported]
    /// with capability `"snapshot_read_at"` if snapshot-isolated text search is not implemented.
    /// Tested via `capability_coverage` test module.
    fn search_at(
        &self,
        query: &str,
        k: usize,
        seq_no: u64,
    ) -> impl Future<Output = Result<Vec<ScoredDocument>>> + Send {
        async move {
            let _ = (query, k, seq_no);
            Err(crate::error::ContextraError::capability_unsupported(
                "snapshot_read_at",
                "Text search snapshot isolation (search_at) is not supported by default — tracked in ADR-024",
            ))
        }
    }

    /// Inserts or updates a document in the index.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei I/O-, Tokenisierungs- oder Speicherfehlern.
    /// # Crash
    /// Transaktional gepuffert bis zum Commit; vor Commit kein persistenter Schaden.
    fn insert(&self, tx: TxId, id: DocId, text: &str) -> impl Future<Output = Result<()>> + Send;

    /// Deletes a document from the index.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei Transaktions- oder I/O-Fehlern.
    /// # Crash
    /// Transaktional isoliert; bei Crash vor Commit bleibt der Vorzustand erhalten.
    fn delete(&self, tx: TxId, id: DocId) -> impl Future<Output = Result<()>> + Send;

    /// Commits a transaction.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei WAL-, Flush- oder Fsync-Fehlern.
    /// # Crash
    /// WAL-first; Commit ist nach erfolgreichem Fsync dauerhaft wiederherstellbar.
    fn commit(&self, tx: TxId) -> impl Future<Output = Result<()>> + Send;

    /// Rolls back a transaction.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei Transaktionsverwaltungsproblemen.
    /// # Crash
    /// Verwirft uncommittete Schreibpuffer im RAM; Zustand bleibt konsistent.
    fn rollback(&self, tx: TxId) -> impl Future<Output = Result<()>> + Send;

    /// Rolls back the entire index state to a specific transaction ID.
    ///
    /// # Fehler
    /// Liefert `ContextraError` falls der Zielzustand nicht auffindbar oder korrupt ist.
    /// # Crash
    /// Atomarer Rollback; bei Unterbrechung stellt Recovery den sauberen Zustand her.
    fn rollback_to_tx(&self, tx_id: TxId) -> impl Future<Output = Result<()>> + Send;

    /// Returns the last transaction ID processed by the index.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei Lesefehlern des Manifests/Indexheaders.
    /// # Crash
    /// Reiner Statusabruf ohne Mutation.
    fn last_tx_id(&self) -> impl Future<Output = Result<TxId>> + Send;

    /// Returns the number of documents in the index.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei.
    /// # Crash
    /// Reiner Statusabruf aus Header oder RAM-Zustand.
    fn len(&self) -> impl Future<Output = usize> + Send;

    /// Returns true if the index is empty.
    ///
    /// # Fehler
    /// Keine; delegiert panikfrei an `len`.
    /// # Crash
    /// Reiner Statusabruf ohne Seiteneffekte.
    fn is_empty(&self) -> impl Future<Output = bool> + Send {
        async { self.len().await == 0 }
    }

    /// Returns index statistics.
    ///
    /// # Fehler
    /// Liefert `ContextraError` falls Statistiken nicht aggregiert werden können.
    /// # Crash
    /// Reiner Lesevorgang ohne Zustandsänderung.
    fn stats(&self) -> impl Future<Output = Result<TextIndexStats>> + Send;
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

    #[tokio::test]
    async fn test_text_index_search_at_capability() {
        struct TextIndexPlaceholder;
        impl TextIndex for TextIndexPlaceholder {
            async fn search(&self, _: &str, _: usize) -> Result<Vec<ScoredDocument>> {
                Ok(vec![])
            }
            async fn search_at(&self, _: &str, _: usize, _: u64) -> Result<Vec<ScoredDocument>> {
                Ok(vec![])
            }
            async fn insert(&self, _: TxId, _: DocId, _: &str) -> Result<()> {
                Ok(())
            }
            async fn delete(&self, _: TxId, _: DocId) -> Result<()> {
                Ok(())
            }
            async fn commit(&self, _: TxId) -> Result<()> {
                Ok(())
            }
            async fn rollback(&self, _: TxId) -> Result<()> {
                Ok(())
            }
            async fn rollback_to_tx(&self, _: TxId) -> Result<()> {
                Ok(())
            }
            async fn last_tx_id(&self) -> Result<TxId> {
                Ok(TxId(0))
            }
            async fn len(&self) -> usize {
                0
            }
            async fn stats(&self) -> Result<TextIndexStats> {
                Ok(TextIndexStats {
                    num_documents: 0,
                    num_tokens: 0,
                    memory_usage_bytes: 0,
                })
            }
        }
        let text_index = TextIndexPlaceholder;
        let res = text_index.search_at("test", 5, 1).await;
        assert!(
            !matches!(
                res,
                Err(crate::ContextraError::CapabilityUnsupported { .. })
            ),
            "search_at returned CapabilityUnsupported"
        );
    }

    #[tokio::test]
    async fn test_text_index_defaults() {
        struct MockTextIndex;
        impl TextIndex for MockTextIndex {
            async fn search(&self, _: &str, _: usize) -> Result<Vec<ScoredDocument>> {
                Ok(vec![])
            }
            async fn insert(&self, _: TxId, _: DocId, _: &str) -> Result<()> {
                Ok(())
            }
            async fn delete(&self, _: TxId, _: DocId) -> Result<()> {
                Ok(())
            }
            async fn commit(&self, _: TxId) -> Result<()> {
                Ok(())
            }
            async fn rollback(&self, _: TxId) -> Result<()> {
                Ok(())
            }
            async fn rollback_to_tx(&self, _: TxId) -> Result<()> {
                Ok(())
            }
            async fn last_tx_id(&self) -> Result<TxId> {
                Ok(TxId(0))
            }
            async fn len(&self) -> usize {
                0
            }
            async fn stats(&self) -> Result<TextIndexStats> {
                Ok(TextIndexStats {
                    num_documents: 0,
                    num_tokens: 0,
                    memory_usage_bytes: 0,
                })
            }
        }

        let index = MockTextIndex;
        let res = index.search_at("query", 10, 42).await;
        match res {
            Err(crate::error::ContextraError::CapabilityUnsupported(d)) => {
                assert_eq!(d.capability, "snapshot_read_at");
                assert!(
                    d.reason.contains("ADR-024"),
                    "Unexpected reason: {}",
                    d.reason
                );
            }
            _ => panic!("Expected CapabilityUnsupported for search_at"),
        }
    }
}
