use std::sync::atomic::Ordering;

use crate::error::Result;
use crate::error::VectorError;
use crate::types::ChunkSlot;
use crate::types::DistanceMetric;
use crate::types::ScoredDocument;
use crate::types::TxId;

use super::batch::BatchContext;
use super::config::validate_vector;
use super::core_search::SearchQuery;
use super::sq8_bias::Sq8Bias;
use super::types::{HnswIndex, VectorData};

impl HnswIndex {
    pub(crate) async fn insert_core(
        &self,
        tx: TxId,
        id: ChunkSlot,
        embedding: &[f32],
    ) -> Result<()> {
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

        // Locks `nodes` and `deleted_nodes` itself, so it runs before the view.
        let score = self.inner.connectivity_score();
        let view = self.inner.read_view()?;
        let ctx = view.ctx();

        let mut ep = view.entry_points();
        if ep.is_empty() {
            return Ok(Vec::new());
        }

        let max_layer =
            usize::try_from(self.inner.hot.max_layer.load(Ordering::SeqCst)).unwrap_or(usize::MAX);

        #[cfg(test)]
        self.inner.hot.run_before_traversal_hook();

        for layer in (1..=max_layer).rev() {
            let layer_ef = 1;
            let best = self.inner.traverse(
                &ctx,
                view.deleted(),
                SearchQuery {
                    f32: query,
                    sq8: query_quantized.as_deref(),
                },
                &ep,
                layer_ef,
                layer,
            )?;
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
        let candidates = self.inner.traverse(
            &ctx,
            view.deleted(),
            SearchQuery {
                f32: query,
                sq8: query_quantized.as_deref(),
            },
            &ep,
            ef,
            0,
        )?;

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

        let nodes = view.nodes();
        let deleted = view.deleted();
        let mmap_node_count = view.mmap_node_count();
        let mut results = Vec::with_capacity(k);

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

    pub(crate) async fn delete_core(&self, tx: TxId, id: ChunkSlot) -> Result<()> {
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

        if self.inner.is_rebuild_required() {
            tracing::warn!(
                "HNSW index rebuild threshold reached (rebuild_threshold: {:.2}, quantizer_drift_threshold: {:.2})",
                self.inner.cold.config.rebuild_threshold,
                self.inner.cold.config.quantizer_drift_threshold
            );
            self.trigger_rebuild_async();
        }

        self.inner
            .hot
            .last_tx_id
            .fetch_max(tx.inner(), Ordering::SeqCst);
        Ok(())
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
            .and_then(|m| contextra_types::try_narrow::<_, usize>(m.header().node_count()))
            .unwrap_or(0);
        let total = mmap_count + self.inner.hot.nodes.read().len();
        let deleted = usize::try_from(self.inner.hot.deleted_count.load(Ordering::SeqCst))
            .unwrap_or(usize::MAX);
        total.saturating_sub(deleted)
    }

    pub(crate) fn is_rebuild_required_core(&self) -> bool {
        self.inner.is_rebuild_required()
    }
}
