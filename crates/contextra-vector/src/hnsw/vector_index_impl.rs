use std::borrow::Cow;
use std::sync::atomic::Ordering;

use crate::error::Result;
use crate::error::VectorError;
use crate::types::DistanceMetric;
use crate::types::DocId;
use crate::types::ScoredDocument;
use crate::types::TxId;
use crate::types::VectorIndexStats;

use super::batch::{BatchContext, SearchContext};
use super::config::validate_vector;
use super::sq8_bias::Sq8Bias;
use super::types::{HnswIndex, HnswNode, SnapshotPinGuard, VectorData};

impl HnswIndex {
    pub(crate) async fn insert_core(&self, tx: TxId, id: DocId, embedding: &[f32]) -> Result<()> {
        if let Some(ref err) = self.inner.cold.validation_error {
            return Err(VectorError::InvalidInput(format!(
                "Invalid index configuration: {}",
                err
            )));
        }
        if embedding.len() != self.inner.cold.config.dimension {
            return Err(VectorError::InvalidInput(format!(
                "Expected dimension {}, got {}",
                self.inner.cold.config.dimension,
                embedding.len()
            )));
        }

        validate_vector(embedding)?;

        self.inner.cold.tx_buffer.stage(
            tx,
            super::staging::VectorStagingOp::Insert {
                doc_id: id,
                embedding: embedding.to_vec(),
            },
        )
    }

    pub(crate) async fn search_core(&self, query: &[f32], k: usize) -> Result<Vec<ScoredDocument>> {
        if k > crate::types::MAX_SEARCH_K {
            return Err(VectorError::InvalidInput(format!(
                "Requested k ({}) exceeds maximum allowed search limit ({})",
                k,
                crate::types::MAX_SEARCH_K
            )));
        }
        if let Some(ref err) = self.inner.cold.validation_error {
            return Err(VectorError::InvalidInput(format!(
                "Invalid index configuration: {}",
                err
            )));
        }
        if query.len() != self.inner.cold.config.dimension {
            return Err(VectorError::InvalidInput(format!(
                "Expected dimension {}, got {}",
                self.inner.cold.config.dimension,
                query.len()
            )));
        }

        for &val in query {
            if !val.is_finite() {
                return Err(VectorError::InvalidInput(
                    "Query vector contains NaN or infinite values".into(),
                ));
            }
        }

        let _layout = self.inner.hot.layout_lock.read();
        let query_quantized: Option<Vec<u8>> = None;

        let mmap_guard = self.inner.cold.mmap_index.read();
        let mmap_node_count = mmap_guard
            .as_ref()
            .and_then(|m| usize::try_from(m.header().node_count()).ok())
            .unwrap_or(0);

        let mut ep = Vec::new();
        if let Some(global_ep) = self.inner.hot.get_entry_point() {
            ep.push(global_ep);
        }
        if let Some(ram_ep) = self.inner.hot.get_ram_entry_point() {
            if !ep.contains(&ram_ep) {
                ep.push(ram_ep);
            }
        }

        if ep.is_empty() {
            let nodes = self.inner.hot.nodes.read();
            let deleted = self.inner.cold.deleted_nodes.read();
            let mmap_guard = self.inner.cold.mmap_index.read();
            let mmap_node_count = mmap_guard
                .as_ref()
                .and_then(|m| usize::try_from(m.header().node_count()).ok())
                .unwrap_or(0);
            let total = mmap_node_count + nodes.len();
            for i in 0..total {
                if !deleted.contains(i as u64) {
                    ep.push(i);
                    self.inner.hot.set_entry_point(Some(i));
                    break;
                }
            }
        }

        if ep.is_empty() {
            return Ok(Vec::new());
        }

        let max_layer =
            usize::try_from(self.inner.hot.max_layer.load(Ordering::SeqCst)).unwrap_or(usize::MAX);

        for layer in (1..=max_layer).rev() {
            let layer_ef = 1;
            let best =
                self.inner
                    .search_layer(query, query_quantized.as_deref(), &ep, layer_ef, layer)?;
            if let Some(closest) = best.first() {
                ep = vec![closest.index];
            }
        }

        if let Some(ram_ep) = self.inner.hot.get_ram_entry_point() {
            if !ep.contains(&ram_ep) {
                ep.push(ram_ep);
            }
        }

        let ef = if self.inner.cold.config.quantize {
            self.inner.cold.config.ef_search.max(k) * 4
        } else {
            self.inner.cold.config.ef_search.max(k)
        };
        let candidates = self
            .inner
            .search_layer(query, query_quantized.as_deref(), &ep, ef, 0)?;

        let score = self.inner.connectivity_score();
        if score < self.inner.cold.config.rebuild_threshold {
            let deleted_ratio = (1.0 - score) * 100.0;
            let err = crate::error::VectorError::ConnectivityDegraded { deleted_ratio };
            tracing::warn!(
                error = %err,
                connectivity_score = score,
                rebuild_threshold = self.inner.cold.config.rebuild_threshold,
                "HNSW index degraded — consider calling rebuild()"
            );
        }

        let nodes = self.inner.hot.nodes.read();
        let deleted = self.inner.cold.deleted_nodes.read();
        let mut results = Vec::with_capacity(k);

        let q_guard = if self.inner.cold.config.quantize {
            Some(self.inner.cold.quantizer.read())
        } else {
            None
        };
        let q_ref = q_guard.as_ref().and_then(|g| g.as_ref());

        let ctx = SearchContext {
            nodes: &nodes,
            mmap: mmap_guard.as_ref(),
            mmap_node_count,
            prior_prepared: &[],
            backlink_map: None,
            quantizer: q_ref.map(Cow::Borrowed),
            arena: &self.inner.hot.arena,
        };

        for c in candidates.iter() {
            if deleted.contains(c.index as u64) {
                continue;
            }
            if c.index >= mmap_node_count {
                if let Some(node) = nodes.get(c.index - mmap_node_count) {
                    if node.committed_tx == 0 {
                        continue;
                    }
                }
            }
            let doc_id = self.inner.resolve_doc_id(c.index, &ctx)?;

            let final_dist = if self.inner.cold.config.quantize {
                self.inner.resolve_dist(c.index, query, None, &ctx)?
            } else {
                c.distance
            };

            let score = match self.inner.cold.config.distance_metric {
                DistanceMetric::Cosine => 1.0 - final_dist,
                DistanceMetric::Euclidean => 1.0 / (1.0 + final_dist),
                DistanceMetric::DotProduct => -final_dist,
            };
            results.push(ScoredDocument::new(doc_id, score, final_dist));
        }

        if results.len() > k {
            results.select_nth_unstable_by(k - 1, |a, b| {
                b.score
                    .total_cmp(&a.score)
                    .then_with(|| a.doc_id.cmp(&b.doc_id))
            });
            results.truncate(k);
        }
        results.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| a.doc_id.cmp(&b.doc_id))
        });

        Ok(results)
    }

    pub(crate) async fn search_filtered_core(
        &self,
        query: &[f32],
        k: usize,
        filter: Option<&(dyn Fn(DocId) -> bool + Send + Sync)>,
    ) -> Result<Vec<ScoredDocument>> {
        self.search_filtered_internal(query, k, filter, None).await
    }

    pub(crate) async fn delete_core(&self, tx: TxId, id: DocId) -> Result<()> {
        if let Some(ref err) = self.inner.cold.validation_error {
            return Err(VectorError::InvalidInput(format!(
                "Invalid index configuration: {}",
                err
            )));
        }
        self.inner
            .cold
            .tx_buffer
            .stage(tx, super::staging::VectorStagingOp::Delete { doc_id: id })
    }

    pub(crate) async fn commit_core(&self, tx: TxId) -> Result<()> {
        if let Some(ref err) = self.inner.cold.validation_error {
            return Err(VectorError::InvalidInput(format!(
                "Invalid index configuration: {}",
                err
            )));
        }
        let _lock = self.inner.hot.write_mutex.lock();
        let ops = self.inner.cold.tx_buffer.drain(tx);

        if self.inner.cold.config.quantize && self.inner.cold.quantizer.read().is_none() {
            let mut train_data = Vec::with_capacity(256.min(ops.len()));
            for op in &ops {
                if let super::staging::VectorStagingOp::Insert { ref embedding, .. } = op {
                    train_data.push(embedding.clone());
                    if train_data.len() >= 256 {
                        break;
                    }
                }
            }

            if train_data.len() < 256 {
                let nodes = self.inner.hot.nodes.read();
                for node in nodes.iter() {
                    if let VectorData::F32(v) = &node.vector {
                        train_data.push(v.clone());
                        if train_data.len() >= 256 {
                            break;
                        }
                    }
                }
            }

            if train_data.len() >= 50 {
                let training_refs: Vec<&[f32]> = train_data.iter().map(|v| v.as_slice()).collect();
                let q = crate::quantize::ScalarQuantizer::train(
                    &training_refs,
                    self.inner.cold.config.dimension,
                );
                let bias =
                    Sq8Bias::calibrate(&training_refs, &q, self.inner.cold.config.distance_metric);
                *self.inner.cold.quantizer.write() = Some(q.clone());
                *self.inner.cold.sq8_bias.write() = bias;

                let mut nodes = self.inner.hot.nodes.write();
                for node in nodes.iter_mut() {
                    if let VectorData::F32(v) = &node.vector {
                        node.vector = VectorData::U8(q.quantize(v)?);
                    }
                }
            }
        }

        let mut prepared_inserts = Vec::new();
        let mut deletes_to_apply = Vec::new();
        let mut batch_ctx = BatchContext::new(&self.inner);

        for op in &ops {
            match op {
                super::staging::VectorStagingOp::Insert { doc_id, embedding } => {
                    let prepared = self.inner.compute_insert_with_context(
                        *doc_id,
                        embedding,
                        prepared_inserts.len(),
                        &mut prepared_inserts,
                        &mut batch_ctx,
                    )?;
                    prepared_inserts.push(prepared);
                }
                super::staging::VectorStagingOp::Delete { doc_id } => {
                    deletes_to_apply.push(*doc_id);
                }
            }
        }

        for doc_id in deletes_to_apply {
            self.inner.do_delete(doc_id)?;
        }

        let seq = tx.inner();
        let mut inserted_doc_ids = Vec::with_capacity(prepared_inserts.len());
        for prepared in prepared_inserts {
            inserted_doc_ids.push(prepared.doc_id);
            self.inner.apply_insert(prepared, seq)?;
        }

        let mut seq_log = self.inner.cold.seq_log.write();
        for op in &ops {
            match op {
                super::staging::VectorStagingOp::Insert { doc_id, .. } => {
                    seq_log.record_insert(*doc_id, seq);
                }
                super::staging::VectorStagingOp::Delete { doc_id } => {
                    seq_log.record_delete(*doc_id, seq);
                }
            }
        }
        drop(seq_log);

        if self.inner.is_rebuild_required() {
            tracing::warn!(
                "HNSW index rebuild threshold reached (rebuild_threshold: {:.2}, quantizer_drift_threshold: {:.2})",
                self.inner.cold.config.rebuild_threshold,
                self.inner.cold.config.quantizer_drift_threshold
            );
            self.trigger_rebuild_async();
        }

        #[cfg(feature = "partial-index-rebuild")]
        self.check_and_trigger_partial_rebuild();

        self.inner
            .hot
            .last_tx_id
            .fetch_max(tx.inner(), Ordering::SeqCst);
        Ok(())
    }

    /// Executes a point-in-time HNSW vector search at a pinned sequence number (`seq_no`).
    ///
    /// ## Invariant (v17 K-02 / SSI-Determinism & Pin-first):
    /// This method pins the sequence log via [`SnapshotPinGuard`] and applies `is_visible(doc_id, seq_no)`
    /// filtering over all candidates. Searches executed concurrently with background index rebuilds
    /// ([`super::types::HnswIndexCore::rebuild`]) yield identical document results as pre-rebuild
    /// searches at the same pinned sequence number, regardless of rebuild progress or graph swaps.
    ///
    /// Verified by integration tests `crates/contextra-vector/tests/k02_snapshot_rebuild_determinism.rs` and
    /// `crates/contextra-vector/tests/hnsw_rebuild_search_consistency.rs` across multiple deterministic seeds and
    /// targeted timing execution inside the critical rebuild swap window.
    pub(crate) async fn search_at_core(
        &self,
        query: &[f32],
        k: usize,
        seq_no: u64,
    ) -> Result<Vec<ScoredDocument>> {
        let _pin_guard = SnapshotPinGuard::new(&self.inner, seq_no);
        let log = {
            let guard = self.inner.cold.seq_log.read();
            guard.clone()
        };
        let filter_fn = move |doc_id: DocId| -> bool { log.is_visible(doc_id, seq_no) };
        self.search_filtered_internal(query, k, Some(&filter_fn), Some(seq_no))
            .await
    }

    pub(crate) async fn rollback_core(&self, tx: TxId) -> Result<()> {
        if let Some(ref err) = self.inner.cold.validation_error {
            return Err(VectorError::InvalidInput(format!(
                "Invalid index configuration: {}",
                err
            )));
        }
        self.inner.cold.tx_buffer.discard(tx);
        Ok(())
    }

    pub(crate) async fn rollback_to_tx_core(&self, tx_id: TxId) -> Result<()> {
        if let Some(ref err) = self.inner.cold.validation_error {
            return Err(VectorError::InvalidInput(format!(
                "Invalid index configuration: {}",
                err
            )));
        }

        let target = tx_id.inner();

        let _guard = self.inner.hot.write_mutex.lock();

        let indices_to_remove: Vec<usize> = {
            let nodes = self.inner.hot.nodes.read();
            nodes
                .iter()
                .enumerate()
                .filter(|(_, node)| node.committed_tx > target && node.committed_tx != 0)
                .map(|(i, _)| i)
                .collect()
        };

        if indices_to_remove.is_empty() {
            self.inner.hot.last_tx_id.store(target, Ordering::SeqCst);
            return Ok(());
        }

        {
            let nodes = self.inner.hot.nodes.read();
            let mut map = self.inner.hot.doc_to_node.write();
            for &idx in &indices_to_remove {
                if let Some(node) = nodes.get(idx) {
                    map.remove(&node.doc_id.inner());
                }
            }
        }

        {
            let mmap_count = self
                .inner
                .cold
                .mmap_index
                .read()
                .as_ref()
                .and_then(|m| usize::try_from(m.header().node_count()).ok())
                .unwrap_or(0);
            let mut deleted = self.inner.cold.deleted_nodes.write();
            for &idx in &indices_to_remove {
                deleted.insert((mmap_count + idx) as u64);
            }
            self.inner
                .hot
                .deleted_count
                .fetch_add(indices_to_remove.len() as u64, Ordering::SeqCst);
        }

        self.inner.cold.tx_buffer.discard(tx_id);
        self.inner.hot.last_tx_id.store(target, Ordering::SeqCst);

        tracing::info!(
            removed = indices_to_remove.len(),
            rollback_target = target,
            "HNSW physical rollback completed"
        );

        Ok(())
    }

    pub(crate) async fn last_tx_id_core(&self) -> Result<TxId> {
        Ok(TxId::new(self.inner.hot.last_tx_id.load(Ordering::SeqCst)))
    }

    pub(crate) async fn all_doc_ids_core(&self) -> Result<Vec<DocId>> {
        if self.inner.cold.validation_error.is_some() {
            return Ok(Vec::new());
        }
        let nodes = self.inner.hot.nodes.read();
        let mmap_guard = self.inner.cold.mmap_index.read();
        let mmap_node_count = mmap_guard
            .as_ref()
            .and_then(|m| usize::try_from(m.header().node_count()).ok())
            .unwrap_or(0);
        let deleted = self.inner.cold.deleted_nodes.read();

        let ctx = SearchContext {
            nodes: &nodes,
            mmap: mmap_guard.as_ref(),
            mmap_node_count,
            prior_prepared: &[],
            backlink_map: None,
            quantizer: None,
            arena: &self.inner.hot.arena,
        };

        let total_nodes = mmap_node_count + nodes.len();
        let mut ids = Vec::with_capacity(
            total_nodes.saturating_sub(usize::try_from(deleted.len()).unwrap_or(usize::MAX)),
        );

        for i in 0..total_nodes {
            if !deleted.contains(i as u64) {
                ids.push(self.inner.resolve_doc_id(i, &ctx)?);
            }
        }
        Ok(ids)
    }

    pub(crate) async fn len_core(&self) -> usize {
        if self.inner.cold.validation_error.is_some() {
            return 0;
        }
        let mmap_count = self
            .inner
            .cold
            .mmap_index
            .read()
            .as_ref()
            .and_then(|m| usize::try_from(m.header().node_count()).ok())
            .unwrap_or(0);
        let total = mmap_count + self.inner.hot.nodes.read().len();
        let deleted = usize::try_from(self.inner.hot.deleted_count.load(Ordering::SeqCst))
            .unwrap_or(usize::MAX);
        total.saturating_sub(deleted)
    }

    pub(crate) fn is_rebuild_required_core(&self) -> bool {
        self.inner.is_rebuild_required()
    }

    pub(crate) fn trigger_rebuild_async_core(&self) {
        self.trigger_rebuild_async();
    }

    pub(crate) async fn stats_core(&self) -> Result<VectorIndexStats> {
        let nodes = self.inner.hot.nodes.read();
        let mmap_guard = self.inner.cold.mmap_index.read();
        let mmap_count = mmap_guard
            .as_ref()
            .and_then(|m| usize::try_from(m.header().node_count()).ok())
            .unwrap_or(0);

        let deleted_count = usize::try_from(self.inner.hot.deleted_count.load(Ordering::SeqCst))
            .unwrap_or(usize::MAX);
        let num_vectors = (mmap_count + nodes.len()).saturating_sub(deleted_count);

        let mut vector_memory: usize = nodes
            .iter()
            .map(|n| match &n.vector {
                VectorData::F32(v) => v.len() * std::mem::size_of::<f32>(),
                VectorData::U8(v) => v.len() * std::mem::size_of::<u8>(),
            })
            .sum();

        let connection_memory: usize =
            self.inner.hot.arena.arena.read().len() * std::mem::size_of::<u32>();

        if let Some(mmap) = mmap_guard.as_ref() {
            vector_memory += mmap.mapped_len();
        }

        Ok(VectorIndexStats {
            num_vectors,
            memory_usage_bytes: vector_memory
                + connection_memory
                + (nodes.len() * std::mem::size_of::<HnswNode>()),
            num_layers: usize::try_from(self.inner.hot.max_layer.load(Ordering::SeqCst))
                .unwrap_or(usize::MAX)
                .saturating_add(1),
            deleted_ratio: self.inner.deleted_ratio(),
            rebuild_count: self.inner.rebuild_count(),
        })
    }
}

// ---------------------------------------------------------------------------
// Normative Klasse-A-Schnittstellen (SPEC §4.3 / B1–B12)
// ---------------------------------------------------------------------------

use crate::contract::{Error as ContractError, ExternalId, Result as ContractResult, ScoredPoint};

/// Normative Index-Schnittstelle gemäß SPEC §4.3 (Klasse A).
pub trait Index<Id, Query: ?Sized> {
    /// Treffertyp der Suchoperation.
    type Hit;

    /// Fügt ein Dokument mit gegebener ID und Byte-Nutzlast in den Index ein.
    fn insert(&mut self, id: Id, payload: &[u8]) -> ContractResult<()>;

    /// Entfernt ein Dokument anhand seiner ID aus dem Index.
    fn remove(&mut self, id: &Id) -> ContractResult<bool>;

    /// Führt eine Suche anhand der Query aus und liefert bis zu `limit` Treffer zurück.
    fn search(&self, query: &Query, limit: usize) -> ContractResult<Vec<Self::Hit>>;
}

/// Normative Wartungsschnittstelle gemäß SPEC §4.3 (Klasse A).
pub trait Maintain {
    /// Statistiktyp der Kompaktierungsoperation.
    type Stats;

    /// Führt eine Kompaktierung durch und gibt gelöschte Einträge tatsächlich frei.
    fn compact(&mut self) -> ContractResult<Self::Stats>;

    /// Bereinigt fragmentierte interne Strukturen.
    fn vacuum(&mut self) -> ContractResult<()>;
}

/// Statistiken über den Kompaktierungsvorgang des HNSW-Vektorindex.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HnswCompactStats {
    /// Anzahl physisch bereinigter Tombstones.
    pub purged_docs: usize,
    /// Anzahl verbliebener aktiver Dokumente.
    pub active_docs: usize,
}

fn doc_id_from_external(id: ExternalId) -> ContractResult<DocId> {
    #[cfg(feature = "docid-128")]
    {
        Ok(DocId::from(id.0))
    }

    #[cfg(not(feature = "docid-128"))]
    {
        u64::try_from(id.0).map(DocId::from).map_err(|_| {
            ContractError::InvalidInput("External ID exceeds the configured DocId width")
        })
    }
}

impl Index<ExternalId, [f32]> for HnswIndex {
    type Hit = ScoredPoint;

    fn insert(&mut self, id: ExternalId, payload: &[u8]) -> ContractResult<()> {
        let dim = self.inner.cold.config.dimension;
        let expected_bytes =
            dim.checked_mul(std::mem::size_of::<f32>())
                .ok_or(ContractError::CapacityExceeded {
                    requested: usize::MAX,
                    maximum: usize::MAX,
                })?;

        if payload.len() != expected_bytes {
            return Err(ContractError::InvalidInput(
                "Payload byte length does not match index dimension (f32 little-endian)",
            ));
        }

        let mut embedding = Vec::with_capacity(dim);
        for chunk in payload.chunks_exact(4) {
            let arr: [u8; 4] = chunk
                .try_into()
                .map_err(|_| ContractError::Corrupt("Ungültige Byte-Konvertierung"))?;
            let val = f32::from_le_bytes(arr);
            if !val.is_finite() {
                return Err(ContractError::InvalidInput(
                    "Embedding contains NaN or infinite values",
                ));
            }
            embedding.push(val);
        }

        let doc_id = doc_id_from_external(id)?;
        let _lock = self.inner.hot.write_mutex.lock();
        let current_tx = self.inner.hot.last_tx_id.fetch_add(1, Ordering::SeqCst) + 1;

        self.inner
            .do_insert(doc_id, &embedding, current_tx)
            .map_err(|_| ContractError::StateConflict("HNSW insert failed"))?;

        Ok(())
    }

    fn remove(&mut self, id: &ExternalId) -> ContractResult<bool> {
        let doc_id = doc_id_from_external(*id)?;
        let _lock = self.inner.hot.write_mutex.lock();
        let was_present = self
            .inner
            .hot
            .doc_to_node
            .read()
            .contains_key(&doc_id.inner());
        if !was_present {
            return Ok(false);
        }

        self.inner
            .do_delete(doc_id)
            .map_err(|_| ContractError::StateConflict("HNSW delete failed"))?;
        Ok(true)
    }

    fn search(&self, query: &[f32], limit: usize) -> ContractResult<Vec<Self::Hit>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        if limit > crate::types::MAX_SEARCH_K {
            return Err(ContractError::CapacityExceeded {
                requested: limit,
                maximum: crate::types::MAX_SEARCH_K,
            });
        }

        let dim = self.inner.cold.config.dimension;
        if query.len() != dim {
            return Err(ContractError::InvalidInput("Query dimension mismatch"));
        }

        for &val in query {
            if !val.is_finite() {
                return Err(ContractError::InvalidInput(
                    "Query vector contains NaN or infinite values",
                ));
            }
        }

        let _layout = self.inner.hot.layout_lock.read();
        let mut ep = Vec::new();
        if let Some(global_ep) = self.inner.hot.get_entry_point() {
            ep.push(global_ep);
        }
        if let Some(ram_ep) = self.inner.hot.get_ram_entry_point() {
            if !ep.contains(&ram_ep) {
                ep.push(ram_ep);
            }
        }

        if ep.is_empty() {
            let nodes = self.inner.hot.nodes.read();
            let deleted = self.inner.cold.deleted_nodes.read();
            let mmap_guard = self.inner.cold.mmap_index.read();
            let mmap_node_count = mmap_guard
                .as_ref()
                .and_then(|m| usize::try_from(m.header().node_count()).ok())
                .unwrap_or(0);
            let total = mmap_node_count + nodes.len();
            for i in 0..total {
                if !deleted.contains(i as u64) {
                    ep.push(i);
                    self.inner.hot.set_entry_point(Some(i));
                    break;
                }
            }
        }

        if ep.is_empty() {
            return Ok(Vec::new());
        }

        let max_layer =
            usize::try_from(self.inner.hot.max_layer.load(Ordering::SeqCst)).unwrap_or(usize::MAX);

        for layer in (1..=max_layer).rev() {
            let best = self
                .inner
                .search_layer(query, None, &ep, 1, layer)
                .map_err(|_| ContractError::StateConflict("search_layer descent failed"))?;
            if let Some(closest) = best.first() {
                ep = vec![closest.index];
            }
        }

        if let Some(ram_ep) = self.inner.hot.get_ram_entry_point() {
            if !ep.contains(&ram_ep) {
                ep.push(ram_ep);
            }
        }

        let ef = self.inner.cold.config.ef_search.max(limit);
        let candidates = self
            .inner
            .search_layer(query, None, &ep, ef, 0)
            .map_err(|_| ContractError::StateConflict("search_layer bottom layer failed"))?;

        let nodes = self.inner.hot.nodes.read();
        let deleted = self.inner.cold.deleted_nodes.read();
        let mmap_guard = self.inner.cold.mmap_index.read();
        let mmap_node_count = mmap_guard
            .as_ref()
            .and_then(|m| usize::try_from(m.header().node_count()).ok())
            .unwrap_or(0);

        let ctx = SearchContext {
            nodes: &nodes,
            mmap: mmap_guard.as_ref(),
            mmap_node_count,
            prior_prepared: &[],
            backlink_map: None,
            quantizer: None,
            arena: &self.inner.hot.arena,
        };

        let mut results = Vec::with_capacity(limit);

        for c in candidates.iter() {
            if deleted.contains(c.index as u64) {
                continue;
            }
            if c.index >= mmap_node_count {
                if let Some(node) = nodes.get(c.index - mmap_node_count) {
                    if node.committed_tx == 0 {
                        continue;
                    }
                }
            }
            let doc_id = self
                .inner
                .resolve_doc_id(c.index, &ctx)
                .map_err(|_| ContractError::Corrupt("Failed to resolve doc_id"))?;

            let final_dist = c.distance;
            let score = match self.inner.cold.config.distance_metric {
                DistanceMetric::Cosine => 1.0 - final_dist,
                DistanceMetric::Euclidean => 1.0 / (1.0 + final_dist),
                DistanceMetric::DotProduct => -final_dist,
            };

            #[cfg(feature = "docid-128")]
            let ext_id = ExternalId(doc_id.inner());
            #[cfg(not(feature = "docid-128"))]
            let ext_id = ExternalId(u128::from(doc_id.inner()));
            results.push(ScoredPoint { id: ext_id, score });
        }

        // Deterministisches Tie-Breaking: Höherer Score zuerst, bei Gleichstand ExternalId aufsteigend
        if results.len() > limit {
            results.select_nth_unstable_by(limit - 1, |a, b| {
                b.score.total_cmp(&a.score).then_with(|| a.id.cmp(&b.id))
            });
            results.truncate(limit);
        }
        results.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.id.cmp(&b.id)));

        Ok(results)
    }
}

impl Maintain for HnswIndex {
    type Stats = HnswCompactStats;

    fn compact(&mut self) -> ContractResult<Self::Stats> {
        let deleted_before = usize::try_from(self.inner.hot.deleted_count.load(Ordering::SeqCst))
            .unwrap_or(usize::MAX);
        self.inner
            .rebuild_sync()
            .map_err(|_| ContractError::StateConflict("HNSW compact / rebuild failed"))?;

        let total_nodes = self.inner.hot.nodes.read().len();
        Ok(HnswCompactStats {
            purged_docs: deleted_before,
            active_docs: total_nodes,
        })
    }

    fn vacuum(&mut self) -> ContractResult<()> {
        let _ = self.compact()?;
        Ok(())
    }
}
