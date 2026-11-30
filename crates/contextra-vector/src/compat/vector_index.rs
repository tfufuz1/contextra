//! `contextra_ports::VectorIndex` für `HnswIndex`: dünne Wrapper über die `_core`-Methoden.

use contextra_ports::VectorIndex;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::hnsw::types::HnswIndex;

impl VectorIndex for HnswIndex {
    async fn insert(
        &self,
        tx: contextra_types::TxId,
        id: contextra_types::DocId,
        embedding: &[f32],
    ) -> contextra_types::Result<()> {
        Ok(self
            .insert_core(tx.into(), id.try_into()?, embedding)
            .await?)
    }

    async fn search(
        &self,
        query: &[f32],
        k: usize,
    ) -> contextra_types::Result<Vec<contextra_types::ScoredDocument>> {
        let hits = self.search_core(query, k).await?;
        Ok(hits
            .into_iter()
            .map(contextra_types::ScoredDocument::try_from)
            .collect::<std::result::Result<Vec<_>, _>>()?)
    }

    async fn search_at(
        &self,
        query: &[f32],
        k: usize,
        seq_no: u64,
    ) -> contextra_types::Result<Vec<contextra_types::ScoredDocument>> {
        let hits = self.search_at_core(query, k, seq_no).await?;
        Ok(hits
            .into_iter()
            .map(contextra_types::ScoredDocument::try_from)
            .collect::<std::result::Result<Vec<_>, _>>()?)
    }

    async fn search_filtered(
        &self,
        query: &[f32],
        k: usize,
        filter: Option<&(dyn Fn(contextra_types::DocId) -> bool + Send + Sync)>,
    ) -> contextra_types::Result<Vec<contextra_types::ScoredDocument>> {
        let conversion_failed = AtomicBool::new(false);
        let conversion_failed_ref = &conversion_failed;
        let adapter = filter.map(|f| {
            move |d: crate::types::DocId| match contextra_types::DocId::try_from(d) {
                Ok(doc_id) => f(doc_id),
                Err(_) => {
                    conversion_failed_ref.store(true, Ordering::Relaxed);
                    false
                }
            }
        });
        let dyn_filter: Option<&(dyn Fn(crate::types::DocId) -> bool + Send + Sync)> = adapter
            .as_ref()
            .map(|c| c as &(dyn Fn(crate::types::DocId) -> bool + Send + Sync));
        let hits = self.search_filtered_core(query, k, dyn_filter).await?;
        if conversion_failed.load(Ordering::Relaxed) {
            return Err(contextra_types::ContextraError::invalid_input(
                "vector DocId cannot be represented by the workspace filter",
            ));
        }
        Ok(hits
            .into_iter()
            .map(contextra_types::ScoredDocument::try_from)
            .collect::<std::result::Result<Vec<_>, _>>()?)
    }

    async fn delete(
        &self,
        tx: contextra_types::TxId,
        id: contextra_types::DocId,
    ) -> contextra_types::Result<()> {
        Ok(self.delete_core(tx.into(), id.try_into()?).await?)
    }

    async fn commit(&self, tx: contextra_types::TxId) -> contextra_types::Result<()> {
        Ok(self.commit_core(tx.into()).await?)
    }

    async fn rollback(&self, tx: contextra_types::TxId) -> contextra_types::Result<()> {
        Ok(self.rollback_core(tx.into()).await?)
    }

    async fn rollback_to_tx(&self, tx_id: contextra_types::TxId) -> contextra_types::Result<()> {
        Ok(self.rollback_to_tx_core(tx_id.into()).await?)
    }

    async fn last_tx_id(&self) -> contextra_types::Result<contextra_types::TxId> {
        Ok(self.last_tx_id_core().await?.into())
    }

    async fn all_doc_ids(&self) -> contextra_types::Result<Vec<contextra_types::DocId>> {
        let ids = self.all_doc_ids_core().await?;
        Ok(ids
            .into_iter()
            .map(contextra_types::DocId::try_from)
            .collect::<std::result::Result<Vec<_>, _>>()?)
    }

    async fn len(&self) -> usize {
        self.len_core().await
    }

    fn is_rebuild_required(&self) -> bool {
        self.is_rebuild_required_core()
    }

    fn trigger_rebuild_async(&self) {
        self.trigger_rebuild_async_core()
    }

    async fn stats(&self) -> contextra_types::Result<contextra_ports::VectorIndexStats> {
        Ok(self.stats_core().await?.into())
    }
}
