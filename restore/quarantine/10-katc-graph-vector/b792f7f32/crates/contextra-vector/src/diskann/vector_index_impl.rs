// FILE-CONTEXT
// ZWECK: DiskANN-Graphindex für Out-of-Core Approximate Nearest Neighbor Search (WP-4.3).
// INVARIANTEN: Lock-Hierarchie: header -> mmap -> cache / quantizer / doc_ids; atomic rename + parent dir sync bei file persistence.
// NICHT-OFFENSICHTLICH: Mmap für Vektor- & Graphlesezugriffe, ausgelagert an contextra-sys::mmap_readonly.
// STAND: TS:2026-09-10T19:30:00Z (SESSION: a9d67eae)

use super::format::compute_adaptive_flush_threshold;
use super::types::DiskAnnIndex;
use crate::distance::validate_vector;
use crate::error::Result;
use crate::error::VectorError;
use crate::types::DocId;
use crate::types::ScoredDocument;
use crate::types::TxId;
use crate::types::VectorIndexStats;
use std::sync::atomic::Ordering;

impl DiskAnnIndex {
    pub(crate) async fn insert_core(&self, tx: TxId, id: DocId, embedding: &[f32]) -> Result<()> {
        let fallback_opt = self.inner.hnsw_fallback.read().clone();
        if let Some(hnsw) = fallback_opt {
            return hnsw.insert_core(tx, id, embedding).await;
        }

        validate_vector(embedding)?;
        self.check_quantizer_drift(embedding);

        let pending_wal = self.inner.config.index_path.with_extension("pending.wal");
        Self::append_to_pending_wal(&pending_wal, id, embedding).await?;

        let count = {
            let mut pending = self.inner.pending_inserts.write();
            pending.push((id, embedding.to_vec()));
            self.inner.pending_count.fetch_add(1, Ordering::Relaxed) + 1
        };

        // config.pending_flush_threshold dient als Benchmark-Override (z.B. für Tests).
        // Im Normalfall: adaptiver Schwellenwert basierend auf der aktuellen
        // Collection-Größe (ADR-068).
        let n_persisted = self.len_core().await as u64;
        let threshold = self
            .inner
            .config
            .pending_flush_threshold
            .unwrap_or_else(|| compute_adaptive_flush_threshold(n_persisted));

        if count >= threshold {
            self.trigger_background_persist_delta();
        }
        Ok(())
    }

    pub(crate) async fn search_core(&self, query: &[f32], k: usize) -> Result<Vec<ScoredDocument>> {
        self.search_internal(query, k).await
    }

    pub(crate) async fn search_filtered_core(
        &self,
        query: &[f32],
        k: usize,
        filter: Option<&(dyn Fn(DocId) -> bool + Send + Sync)>,
    ) -> Result<Vec<ScoredDocument>> {
        self.search_filtered_internal(query, k, filter).await
    }

    #[allow(clippy::unnecessary_cast)]
    pub(crate) async fn delete_core(&self, tx: TxId, id: DocId) -> Result<()> {
        let fallback_opt = self.inner.hnsw_fallback.read().clone();
        if let Some(hnsw) = fallback_opt {
            return hnsw.delete_core(tx, id).await;
        }

        let doc_id_raw = id.inner();

        if self.inner.tombstones.read().contains(doc_id_raw) {
            return Err(VectorError::NotFound(format!(
                "DocId {} not found in index or already deleted",
                doc_id_raw
            )));
        }

        let exists_in_doc_ids = self.inner.doc_ids.read().contains(&id);
        let exists_in_pending = self
            .inner
            .pending_inserts
            .read()
            .iter()
            .any(|(pid, _)| *pid == id);

        if !exists_in_doc_ids && !exists_in_pending {
            return Err(VectorError::NotFound(format!(
                "DocId {} not found in DiskANN index",
                doc_id_raw
            )));
        }

        self.inner.tombstones.write().insert(doc_id_raw);

        let tombstone_wal = self.inner.config.index_path.with_extension("tombstone.wal");
        Self::append_to_tombstone_wal(&tombstone_wal, id).await?;

        Ok(())
    }

    pub(crate) async fn commit_core(&self, tx: TxId) -> Result<()> {
        let fallback_opt = self.inner.hnsw_fallback.read().clone();
        if let Some(hnsw) = fallback_opt {
            return hnsw.commit_core(tx).await;
        }
        Ok(())
    }

    pub(crate) async fn rollback_core(&self, tx: TxId) -> Result<()> {
        let fallback_opt = self.inner.hnsw_fallback.read().clone();
        if let Some(hnsw) = fallback_opt {
            return hnsw.rollback_core(tx).await;
        }
        Ok(())
    }

    pub(crate) async fn rollback_to_tx_core(&self, tx_id: TxId) -> Result<()> {
        let fallback_opt = self.inner.hnsw_fallback.read().clone();
        if let Some(hnsw) = fallback_opt {
            return hnsw.rollback_to_tx_core(tx_id).await;
        }
        Ok(())
    }

    #[allow(clippy::unnecessary_cast)]
    pub(crate) async fn all_doc_ids_core(&self) -> Result<Vec<DocId>> {
        let fallback_opt = self.inner.hnsw_fallback.read().clone();
        if let Some(hnsw) = fallback_opt {
            return hnsw.all_doc_ids_core().await;
        }
        let tombstones = self.inner.tombstones.read();
        let mut ids = Vec::new();

        for &id in self.inner.doc_ids.read().iter() {
            if !tombstones.contains(id.inner()) {
                ids.push(id);
            }
        }
        for (id, _) in self.inner.pending_inserts.read().iter() {
            if !tombstones.contains(id.inner()) && !ids.contains(id) {
                ids.push(*id);
            }
        }
        Ok(ids)
    }

    pub(crate) async fn last_tx_id_core(&self) -> Result<TxId> {
        Ok(TxId(0))
    }

    pub(crate) async fn len_core(&self) -> usize {
        let fallback_opt = self.inner.hnsw_fallback.read().clone();
        if let Some(hnsw) = fallback_opt {
            return hnsw.len_core().await;
        }
        self.all_doc_ids_core()
            .await
            .map(|ids| ids.len())
            .unwrap_or(0)
    }

    pub(crate) async fn stats_core(&self) -> Result<VectorIndexStats> {
        use std::sync::atomic::Ordering;
        let count = self.len_core().await;
        let node_size =
            crate::casting::u64_to_usize(self.inner.node_size_bytes.load(Ordering::SeqCst))?;
        let cache_usage = self.inner.cache.read().len() * node_size;

        let total_nodes = {
            let disk_nodes = self
                .inner
                .header
                .read()
                .map(|h| crate::casting::u64_to_usize(h.node_count))
                .transpose()?
                .unwrap_or(0);
            let pending_nodes = self.inner.pending_inserts.read().len();
            disk_nodes + pending_nodes
        };
        let deleted_count = crate::casting::u64_to_usize(self.inner.tombstones.read().len())?;
        let deleted_ratio = if total_nodes > 0 {
            deleted_count as f64 / total_nodes as f64
        } else {
            0.0
        };

        Ok(VectorIndexStats {
            num_vectors: count,
            memory_usage_bytes: cache_usage,
            num_layers: 1,
            deleted_ratio,
            rebuild_count: 0,
        })
    }
}
