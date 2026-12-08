//! Resumable document-level HNSW erasure and immediate RAM masking.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use contextra_ports::{
    erasure::{DocScope, ErasureLayer, PurgeCx, PurgeOutcome, ResolvedScope},
    scanner::{LayerScanner, WitnessLayer},
    BoxFuture, LayerError,
};
use contextra_types::{Cursor, LayerErrorKind, LayerProgress};

use super::scanner::HnswScanner;
use crate::hnsw::types::HnswIndex;

/// HNSW participant in the erasure protocol.
pub struct HnswErasure {
    index: Arc<HnswIndex>,
    scanner: HnswScanner,
    disk_path: Option<PathBuf>,
}

impl HnswErasure {
    /// Creates an erasure layer for an index.
    pub fn new(index: Arc<HnswIndex>) -> Self {
        Self {
            scanner: HnswScanner::new(Arc::clone(&index)),
            index,
            disk_path: None,
        }
    }

    /// Associates the persisted `.hnsw` index file path for on-disk compact-save / unlink during purge.
    pub fn with_disk_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.disk_path = Some(path.into());
        self
    }

    fn scoped_docs(
        &self,
        scope: &ResolvedScope,
    ) -> std::result::Result<BTreeSet<crate::types::DocId>, LayerError> {
        let broad = scope
            .docs
            .iter()
            .any(|d| !matches!(d, DocScope::Set { .. }));
        let mut docs = BTreeSet::new();
        for doc_scope in &scope.docs {
            if let DocScope::Set { docs: scoped, .. } = doc_scope {
                for doc in scoped {
                    docs.insert(crate::types::DocId::try_from(*doc).map_err(|_| {
                        Self::layer_error(
                            contextra_types::LayerErrorKind::Permanent,
                            "doc_id_width_mismatch",
                        )
                    })?);
                }
            }
        }
        if broad {
            docs.extend(
                self.index
                    .inner
                    .hot
                    .doc_to_node
                    .read()
                    .keys()
                    .copied()
                    .map(crate::types::DocId::from),
            );
            docs.extend(
                self.index
                    .inner
                    .hot
                    .nodes
                    .read()
                    .iter()
                    .map(|n| n.doc_id)
                    .filter(|d| *d != crate::types::DocId::MIN),
            );
            if let Some(mmap_idx) = self.index.inner.cold.mmap_index.read().as_ref() {
                let count = usize::try_from(mmap_idx.header().node_count()).unwrap_or(0);
                for idx in 0..count {
                    if let Ok(rec) = mmap_idx.get_node_record(idx) {
                        let doc = crate::types::DocId::from(rec.doc_id);
                        if doc != crate::types::DocId::MIN {
                            docs.insert(doc);
                        }
                    }
                }
            }
        }
        Ok(docs)
    }

    fn matching_global_indices(&self, doc: crate::types::DocId) -> Vec<usize> {
        let mut indices = Vec::new();
        let mmap_count = self
            .index
            .inner
            .cold
            .mmap_index
            .read()
            .as_ref()
            .and_then(|m| contextra_types::try_narrow::<_, usize>(m.header().node_count()))
            .unwrap_or(0);
        if let Some(mmap_idx) = self.index.inner.cold.mmap_index.read().as_ref() {
            for idx in 0..mmap_count {
                if let Ok(rec) = mmap_idx.get_node_record(idx) {
                    if rec.doc_id == doc.inner() {
                        indices.push(idx);
                    }
                }
            }
        }
        if let Some(&idx) = self.index.inner.hot.doc_to_node.read().get(&doc.inner()) {
            indices.push(idx);
        }
        let nodes = self.index.inner.hot.nodes.read();
        for (ram_idx, node) in nodes.iter().enumerate() {
            if node.doc_id == doc {
                indices.push(mmap_count + ram_idx);
            }
        }
        indices.sort_unstable();
        indices.dedup();
        indices
    }

    fn scrub_ram_slots_and_backlinks(
        &self,
        doc: crate::types::DocId,
        target_indices: &[usize],
    ) -> bool {
        use zeroize::Zeroize;

        let _write_lock = self.index.inner.hot.write_mutex.lock();
        let mmap_count = self
            .index
            .inner
            .cold
            .mmap_index
            .read()
            .as_ref()
            .and_then(|m| contextra_types::try_narrow::<_, usize>(m.header().node_count()))
            .unwrap_or(0);
        let m = self.index.inner.cold.config.m;
        let mut zeroized = false;
        let mut nodes = self.index.inner.hot.nodes.write();
        for (ram_idx, node) in nodes.iter_mut().enumerate() {
            let global_idx = mmap_count + ram_idx;
            if node.doc_id == doc || target_indices.contains(&global_idx) {
                if node.doc_id == doc {
                    match &mut node.vector {
                        crate::hnsw::types::VectorData::F32(v) => v.as_mut_slice().zeroize(),
                        crate::hnsw::types::VectorData::U8(v) => v.as_mut_slice().zeroize(),
                    }
                    node.doc_id = crate::types::DocId::MIN;
                    zeroized = true;
                }
                self.index
                    .inner
                    .hot
                    .arena
                    .zeroize_node_connections(ram_idx, node.max_layer, m);
            }
        }

        // Remove ghost edges pointing to purged/tombstoned nodes from surviving RAM nodes.
        let deleted = self.index.inner.cold.deleted_nodes.read();
        for (ram_idx, node) in nodes.iter().enumerate() {
            let global_idx = mmap_count + ram_idx;
            if deleted.contains(global_idx as u64) {
                continue;
            }
            for layer in 0..=node.max_layer {
                let conns = self
                    .index
                    .inner
                    .hot
                    .arena
                    .get_ram_node_connections(ram_idx, layer, m);
                if conns.iter().any(|&c| {
                    let ci = c as usize;
                    target_indices.contains(&ci) || deleted.contains(c as u64)
                }) {
                    let kept: Vec<u32> = conns
                        .into_iter()
                        .filter(|&c| {
                            let ci = c as usize;
                            !target_indices.contains(&ci) && !deleted.contains(c as u64)
                        })
                        .collect();
                    if let Err(err) = self
                        .index
                        .inner
                        .hot
                        .arena
                        .update_backlink(ram_idx, layer, m, &kept)
                    {
                        tracing::debug!(error = %err, ram_idx, layer, "ghost edge scrub skipped");
                    }
                }
            }
        }
        zeroized
    }

    fn doc_has_non_zero_mmap_record(&self, doc: crate::types::DocId) -> bool {
        let guard = self.index.inner.cold.mmap_index.read();
        let Some(mmap_idx) = guard.as_ref() else {
            return false;
        };
        let count = usize::try_from(mmap_idx.header().node_count()).unwrap_or(0);
        for idx in 0..count {
            if let Ok(rec) = mmap_idx.get_node_record(idx) {
                if rec.doc_id == doc.inner() {
                    if let Ok(vec_bytes) = mmap_idx.get_vector(&rec) {
                        if vec_bytes.iter().any(|&b| b != 0) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    fn layer_error(kind: contextra_types::LayerErrorKind, detail: &'static str) -> LayerError {
        LayerError {
            kind,
            layer: WitnessLayer::HnswIndex,
            detail,
        }
    }
}

impl ErasureLayer for HnswErasure {
    fn layer(&self) -> WitnessLayer {
        WitnessLayer::HnswIndex
    }

    fn on_gate<'a>(
        &'a self,
        scope: &'a ResolvedScope,
    ) -> BoxFuture<'a, std::result::Result<(), LayerError>> {
        Box::pin(async move {
            let docs = self.scoped_docs(scope)?;
            let mut mask = self.index.inner.cold.erased_docs.write();
            if docs.iter().all(|doc| mask.contains(doc)) {
                return Ok(());
            }
            let mut next = (**mask).clone();
            next.extend(docs);
            *mask = Arc::new(next);
            Ok(())
        })
    }

    fn purge<'a>(
        &'a self,
        scope: &'a ResolvedScope,
        cx: &'a PurgeCx<'a>,
    ) -> BoxFuture<'a, std::result::Result<PurgeOutcome, LayerError>> {
        Box::pin(async move {
            let docs = self.scoped_docs(scope)?;
            let pending_docs: Vec<crate::types::DocId> = {
                let nodes = self.index.inner.hot.nodes.read();
                let doc_map = self.index.inner.hot.doc_to_node.read();
                docs.iter()
                    .copied()
                    .filter(|d| {
                        doc_map.contains_key(&d.inner())
                            || nodes.iter().any(|n| n.doc_id == *d)
                            || self.doc_has_non_zero_mmap_record(*d)
                    })
                    .collect()
            };
            let done_before = match cx.cursor.as_ref().map(Cursor::as_bytes) {
                Some(bytes)
                    if bytes.len() == 17
                        && bytes.first().copied() == Some(1)
                        && bytes.get(1..9) == scope.plan_hash.get(..8) =>
                {
                    let cursor_bytes: [u8; 8] = bytes
                        .get(9..17)
                        .and_then(|s| s.first_chunk().copied())
                        .ok_or_else(|| {
                            Self::layer_error(
                                contextra_types::LayerErrorKind::Permanent,
                                "invalid_cursor",
                            )
                        })?;
                    u64::from_le_bytes(cursor_bytes)
                }
                Some(_) => {
                    return Err(Self::layer_error(
                        contextra_types::LayerErrorKind::Permanent,
                        "invalid_cursor",
                    ))
                }
                None => 0,
            };
            // Removing docs mutates hot/mmap structures, so always consume the current prefix
            // of pending_docs and revisit until empty.
            let batch_len = pending_docs.len().min(cx.max_units.max(1));
            if cx.cancel.is_cancelled() {
                return Err(Self::layer_error(
                    contextra_types::LayerErrorKind::Cancelled,
                    "cancelled",
                ));
            }
            let batch = pending_docs.get(..batch_len).unwrap_or(&pending_docs);
            let mut bytes_freed = 0u64;
            let mut units_committed = 0u64;
            let dim_bytes = u64::try_from(self.index.inner.cold.config.dimension)
                .unwrap_or(0)
                .saturating_mul(std::mem::size_of::<f32>() as u64);
            for &doc in batch {
                let had_mmap_record = self.doc_has_non_zero_mmap_record(doc);
                let target_indices = self.matching_global_indices(doc);
                let removed_live = self.index.remove(doc).map_err(|_| {
                    Self::layer_error(LayerErrorKind::Retryable, "node_removal_failed")
                })?;
                let zeroized_slot = self.scrub_ram_slots_and_backlinks(doc, &target_indices);
                if removed_live || zeroized_slot || had_mmap_record {
                    units_committed = units_committed.saturating_add(1);
                    bytes_freed = bytes_freed.saturating_add(dim_bytes);
                }
            }
            let done = done_before.saturating_add(units_committed);
            let plan_prefix = scope
                .plan_hash
                .get(..8)
                .ok_or_else(|| Self::layer_error(LayerErrorKind::Permanent, "invalid_plan_hash"))?;
            let cursor =
                if pending_docs.len() > batch_len {
                    let mut raw = vec![1];
                    raw.extend_from_slice(plan_prefix);
                    raw.extend_from_slice(&done.to_le_bytes());
                    Some(Cursor::new(raw).map_err(|_| {
                        Self::layer_error(LayerErrorKind::Permanent, "cursor_invalid")
                    })?)
                } else {
                    None
                };

            if cursor.is_none() {
                // On-disk compact-save / re-mmap / unlink once all target nodes are zeroized.
                let active_disk_path = self.disk_path.clone().or_else(|| {
                    self.index
                        .inner
                        .cold
                        .mmap_index
                        .read()
                        .as_ref()
                        .and_then(|m| m.path().map(Path::to_path_buf))
                });
                if let Some(path) = active_disk_path {
                    let disk_freed =
                        self.index.compact_or_unlink_disk_sync(&path).map_err(|_| {
                            Self::layer_error(LayerErrorKind::Retryable, "hnsw_disk_compact_failed")
                        })?;
                    bytes_freed = bytes_freed.saturating_add(disk_freed);
                }

                // Clear physically purged docs from the RAM erasure mask to prevent unbounded growth.
                let mut mask = self.index.inner.cold.erased_docs.write();
                if !mask.is_empty() {
                    let mut next = (**mask).clone();
                    for d in &docs {
                        next.remove(d);
                    }
                    *mask = Arc::new(next);
                }
            }

            let progress = LayerProgress {
                cursor,
                units_done: done,
                bytes_freed,
            };
            let layer = WitnessLayer::HnswIndex;
            cx.progress.record(&layer, &progress).await.map_err(|_| {
                Self::layer_error(LayerErrorKind::Retryable, "progress_record_failed")
            })?;
            Ok(PurgeOutcome {
                progress,
                units_committed,
                bytes_freed,
            })
        })
    }

    fn scanner(&self) -> &dyn LayerScanner {
        &self.scanner
    }
}
