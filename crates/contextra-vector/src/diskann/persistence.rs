use std::sync::Arc;
// FILE-CONTEXT
// ZWECK: DiskANN-Graphindex für Out-of-Core Approximate Nearest Neighbor Search (WP-4.3).
// INVARIANTEN: Lock-Hierarchie: header -> mmap -> cache / quantizer / doc_ids; atomic rename + parent dir sync bei file persistence.
// NICHT-OFFENSICHTLICH: Mmap für Vektor- & Graphlesezugriffe, ausgelagert an contextra-sys::mmap_readonly.
// STAND: TS:2026-09-10T19:30:00Z (SESSION: a9d67eae)

use super::config::{CachedNode, DiskAnnFallbackPolicy, VectorData};
use super::format::{
    DiskAnnFooter, DiskAnnHeader, DISKANN_FOOTER_MAGIC, DISKANN_INTEGRITY_KEY, DISKANN_MAGIC,
    DISKANN_VERSION,
};
use super::types::{DiskAnnIndex, DiskAnnIndexInner};
use crate::error::Result;
use crate::error::VectorError;
use crate::types::DocId;
use std::sync::atomic::Ordering;

impl DiskAnnIndex {
    pub fn trigger_background_persist_delta(&self) {
        if !self.inner.flushing_in_progress.swap(true, Ordering::AcqRel) {
            let index_clone = self.clone();
            self.inner.compute_pool.execute(move || {
                struct FlushGuard(Arc<DiskAnnIndexInner>);
                impl Drop for FlushGuard {
                    fn drop(&mut self) {
                        self.0.flushing_in_progress.store(false, Ordering::Release);
                    }
                }
                let _guard = FlushGuard(Arc::clone(&index_clone.inner));
                if let Err(e) = index_clone.persist_delta_sync() {
                    tracing::error!(error = %e, "DiskANN Hintergrund-persist_delta fehlgeschlagen");
                }
            });
        }
    }

    pub async fn persist_delta(&self) -> Result<()> {
        self.persist_delta_sync()
    }

    pub fn persist_delta_sync(&self) -> Result<()> {
        let pending = {
            let mut guard = self.inner.pending_inserts.write();
            self.inner.pending_count.store(0, Ordering::Relaxed);
            std::mem::take(&mut *guard)
        };

        if pending.is_empty() {
            let pending_wal = self.inner.config.index_path.with_extension("pending.wal");
            if pending_wal.exists() {
                let _ = std::fs::remove_file(&pending_wal);
            }
            return Ok(());
        }

        let existing_count = self.len_sync();
        let total = existing_count + pending.len();
        let pending_ratio = pending.len() as f64 / total.max(1) as f64;

        if pending_ratio > 0.10 || existing_count == 0 {
            // Vollrebuild: bestehende + pending
            let (mut all_vecs, mut all_ids) = self.load_all_vectors_from_mmap()?;
            for (id, vec) in &pending {
                all_vecs.push(vec.clone());
                all_ids.push(*id);
            }
            return self.build_sync(&all_vecs, &all_ids);
        }

        // Inkrementeller Pfad
        let tmp_path = crate::persistence::durable::unique_tmp_path(&self.inner.config.index_path);
        if let Err(e) = self.write_incremental_to_file_sync(&tmp_path, &pending) {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(e);
        }

        // Atomares Rename + Parent-fsync (INV-DISKANN-1, P3)
        let index_path = self.inner.config.index_path.clone();
        crate::persistence::durable::sync_and_publish(&tmp_path, &index_path)
            .map_err(VectorError::from)?;

        let pending_wal = self.inner.config.index_path.with_extension("pending.wal");
        if pending_wal.exists() {
            let _ = std::fs::remove_file(&pending_wal);
        }

        self.load_sync() // Mmap neu laden
    }

    pub(crate) fn load_all_vectors_from_mmap(&self) -> Result<(Vec<Vec<f32>>, Vec<DocId>)> {
        let disk_count = {
            let guard = self.inner.header.read();
            guard
                .as_ref()
                .map(|h| crate::casting::u64_to_usize(h.node_count))
                .transpose()?
                .unwrap_or(0)
        };
        let mut all_vecs = Vec::with_capacity(disk_count);
        let mut all_ids = Vec::with_capacity(disk_count);

        let tombstones = self.inner.tombstones.read();
        let disk_count_u32 = crate::casting::to_u32(disk_count)?;

        for i in 0..disk_count_u32 {
            let node = self.load_node(i)?;
            if tombstones.contains(node.doc_id.inner()) {
                continue;
            }
            let vec_f32 = match node.vector {
                VectorData::F32(v) => v,
                VectorData::U8(v) => {
                    let q_guard = self.inner.quantizer.read();
                    let q = q_guard
                        .as_ref()
                        .ok_or_else(|| VectorError::Index("Quantizer missing".into()))?;
                    q.dequantize(&v)?
                }
            };
            all_vecs.push(vec_f32);
            all_ids.push(node.doc_id);
        }
        Ok((all_vecs, all_ids))
    }

    pub(crate) fn write_to_path_sync(
        &self,
        path: &std::path::Path,
        graph: &[Vec<u32>],
        vectors: &[Vec<f32>],
        ids: &[DocId],
    ) -> Result<()> {
        use std::fs::OpenOptions;
        use std::io::Write;
        use std::sync::atomic::Ordering;

        let n = vectors.len();
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)
            .map_err(|e| VectorError::Io(e.to_string()))?;

        let quantizer_opt = {
            let q_guard = self.inner.quantizer.read();
            q_guard.clone()
        };
        let (q_min, q_max, quantized) = if let Some(ref q) = quantizer_opt {
            (
                q.mins().first().copied().unwrap_or(0.0),
                q.maxes().first().copied().unwrap_or(0.0),
                1,
            )
        } else {
            (0.0, 0.0, 0)
        };

        let header = DiskAnnHeader {
            magic: *DISKANN_MAGIC,
            version: DISKANN_VERSION,
            node_count: crate::casting::to_u64(n),
            dimension: crate::casting::to_u32(self.inner.config.dimension)?,
            max_degree: crate::casting::to_u32(self.inner.config.max_degree)?,
            sector_size: crate::casting::to_u32(self.inner.config.sector_size)?,
            entry_point: 0,
            metric: self.inner.config.distance_metric as u8,
            quantized,
            q_min,
            q_max,
            doc_id_width: crate::persistence::HnswHeader::compiled_doc_id_width(),
        };

        let mut hmac = crate::diskann::integrity::DiskAnnHmac::new(DISKANN_INTEGRITY_KEY)?;

        let header_bytes = header.to_bytes();
        hmac.update(&header_bytes);
        file.write_all(&header_bytes)
            .map_err(|e| VectorError::Io(e.to_string()))?;
        let padding = vec![
            0u8;
            self.inner.config.sector_size
                - (DiskAnnHeader::SIZE % self.inner.config.sector_size)
        ];
        hmac.update(&padding);
        file.write_all(&padding)
            .map_err(|e| VectorError::Io(e.to_string()))?;

        for i in 0..n {
            let mut node_buf = Vec::new();
            let vec_i = vectors
                .get(i)
                .ok_or_else(|| VectorError::InvalidInput("vectors length mismatch".into()))?;
            let neighbors = graph
                .get(i)
                .ok_or_else(|| VectorError::InvalidInput("graph length mismatch".into()))?;
            let doc_id_i = ids
                .get(i)
                .ok_or_else(|| VectorError::InvalidInput("ids length mismatch".into()))?;

            if let Some(ref q) = quantizer_opt {
                let qv = q.quantize(vec_i)?;
                node_buf.extend_from_slice(&qv);
            } else {
                for &val in vec_i {
                    node_buf.extend_from_slice(&val.to_le_bytes());
                }
            }

            let neighbors_len_u32 = crate::casting::to_u32(neighbors.len())?;
            node_buf.extend_from_slice(&neighbors_len_u32.to_le_bytes());
            for &neighbor in neighbors {
                node_buf.extend_from_slice(&neighbor.to_le_bytes());
            }
            let padding_count = self.inner.config.max_degree.saturating_sub(neighbors.len());
            node_buf.extend_from_slice(&vec![0u8; padding_count * 4]);
            node_buf.extend_from_slice(&doc_id_i.inner().to_le_bytes());

            let used = node_buf.len();
            let node_size =
                crate::casting::u64_to_usize(self.inner.node_size_bytes.load(Ordering::SeqCst))?;
            if used < node_size {
                node_buf.extend_from_slice(&vec![0u8; node_size - used]);
            }

            hmac.update(&node_buf);
            file.write_all(&node_buf)
                .map_err(|e| VectorError::Io(e.to_string()))?;
        }

        let computed_hmac = hmac.finalize();
        let footer = DiskAnnFooter {
            magic: *DISKANN_FOOTER_MAGIC,
            hmac: computed_hmac,
        };
        file.write_all(&footer.to_bytes())
            .map_err(|e| VectorError::Io(e.to_string()))?;

        crate::persistence::durable::sync_file(&file)
            .map_err(|e| VectorError::Io(e.to_string()))?;
        Ok(())
    }

    pub(crate) fn init_hnsw_fallback(&self) -> Result<Arc<crate::hnsw::HnswIndex>> {
        let hnsw_config = crate::hnsw::HnswConfig {
            dimension: self.inner.config.dimension,
            distance_metric: self.inner.config.distance_metric,
            quantize: self.inner.config.quantize,
            ..crate::hnsw::HnswConfig::default()
        };
        let hnsw = Arc::new(crate::hnsw::HnswIndex::try_new(hnsw_config)?);
        *self.inner.hnsw_fallback.write() = Some(hnsw.clone());
        Ok(hnsw)
    }

    /// Loads the index from the configured path.
    pub async fn load(&self) -> Result<()> {
        self.load_sync()
    }

    pub fn load_sync(&self) -> Result<()> {
        let index_exists = self.inner.config.index_path.exists();
        let pending_wal = self.inner.config.index_path.with_extension("pending.wal");
        let wal_exists = pending_wal.exists();

        if !index_exists && !wal_exists {
            return Err(VectorError::from(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!(
                    "DiskANN index file does not exist: {}",
                    self.inner.config.index_path.display()
                ),
            )));
        }

        if index_exists {
            let inner = Arc::clone(&self.inner);
            let load_closure = move || {
                use std::sync::atomic::Ordering;

                // Clean up any orphaned temporary files from interrupted persist_delta or build calls
                let delta_tmp = inner.config.index_path.with_extension("delta.tmp");
                if delta_tmp.exists() {
                    if let Err(e) = std::fs::remove_file(&delta_tmp) {
                        tracing::warn!(
                            "Failed to remove orphaned delta.tmp file {}: {e}",
                            delta_tmp.display()
                        );
                    }
                }
                let idx_tmp = inner.config.index_path.with_extension("idx.tmp");
                if idx_tmp.exists() {
                    if let Err(e) = std::fs::remove_file(&idx_tmp) {
                        tracing::warn!(
                            "Failed to remove orphaned idx.tmp file {}: {e}",
                            idx_tmp.display()
                        );
                    }
                }

                let file = std::fs::File::open(&inner.config.index_path)
                    .map_err(|e| VectorError::Io(e.to_string()))?;
                let mmap = crate::persistence::mmap::map_file(&file)
                    .map_err(|e| VectorError::Io(e.to_string()))?;

                if mmap.len() < DiskAnnHeader::SIZE + DiskAnnFooter::SIZE {
                    return Err(VectorError::Io(
                        "DiskANN file too small for header and footer".into(),
                    ));
                }

                let header_slice = mmap
                    .get(0..DiskAnnHeader::SIZE)
                    .ok_or_else(|| VectorError::Io("DiskANN file too small for header".into()))?;
                let header = DiskAnnHeader::try_from_bytes(header_slice)?;

                // Verify HMAC integrity footer
                let footer_slice = mmap
                    .get(mmap.len() - DiskAnnFooter::SIZE..)
                    .ok_or_else(|| VectorError::Io("DiskANN file too small for footer".into()))?;
                let footer = DiskAnnFooter::try_from_bytes(footer_slice)?;

                let payload = mmap
                    .get(..mmap.len() - DiskAnnFooter::SIZE)
                    .ok_or_else(|| VectorError::Io("DiskANN payload slice out of bounds".into()))?;

                let mut hmac = crate::diskann::integrity::DiskAnnHmac::new(DISKANN_INTEGRITY_KEY)?;
                hmac.update(payload);
                let computed_hmac = hmac.finalize();

                if footer.hmac != computed_hmac {
                    return Err(VectorError::Io(
                        "DiskANN index file HMAC integrity validation failed: checksum mismatch"
                            .into(),
                    ));
                }

                if inner.config.sector_size != header.sector_size as usize {
                    return Err(VectorError::Index(format!(
                        "DiskANN-Index inkompatibel: Config-sector_size={} stimmt nicht mit \
                         Header-sector_size={} überein. Index muss neu aufgebaut werden.",
                        inner.config.sector_size, header.sector_size
                    )));
                }

                if header.quantized != 0 {
                    let dim = header.dimension as usize;
                    let range = (header.q_max - header.q_min).max(1e-6);
                    *inner.quantizer.write() = Some(crate::quantize::ScalarQuantizer {
                        mins: vec![header.q_min; dim],
                        maxes: vec![header.q_max; dim],
                        scales: vec![255.0 / range; dim],
                        inv_scales: vec![range / 255.0; dim],
                        dimension: dim,
                        total_queries: std::sync::atomic::AtomicU64::new(0),
                        out_of_range_queries: std::sync::atomic::AtomicU64::new(0),
                    });
                }

                let vector_size = if header.quantized != 0 {
                    header.dimension as usize
                } else {
                    header.dimension as usize * 4
                };
                let neighbors_size = 4 + (header.max_degree as usize * 4);
                let doc_id_size = std::mem::size_of::<DocId>();
                let raw_node_size = vector_size + neighbors_size + doc_id_size;
                let node_size_bytes = raw_node_size.div_ceil(header.sector_size as usize)
                    * header.sector_size as usize;
                inner
                    .node_size_bytes
                    .store(node_size_bytes as u64, Ordering::SeqCst);

                let file_len = mmap.len();
                let sector_size = header.sector_size as usize;
                let start_offset = DiskAnnHeader::SIZE.div_ceil(sector_size) * sector_size;
                let node_count_usize = crate::casting::u64_to_usize(header.node_count)?;
                let expected_min_size =
                    start_offset.saturating_add(node_count_usize.saturating_mul(node_size_bytes));
                if file_len < expected_min_size {
                    return Err(VectorError::Io(format!(
                        "DiskANN file truncated or corrupt node_count: file len {}, expected at least {}",
                        file_len, expected_min_size
                    )));
                }

                *inner.header.write() = Some(header);
                *inner.mmap.write() = Some(mmap);
                inner.cache.write().clear();

                let mut ids = Vec::with_capacity(node_count_usize);
                let read_size = node_size_bytes;
                if !read_size.is_multiple_of(sector_size) {
                    return Err(VectorError::Index(
                        "Read size must be a multiple of sector_size".into(),
                    ));
                }

                let node_count_u32 = crate::casting::u64_to_u32(header.node_count)?;
                for i in 0..node_count_u32 {
                    let index_offset =
                        (i as usize).checked_mul(node_size_bytes).ok_or_else(|| {
                            VectorError::Index("Node offset multiplication overflow".into())
                        })?;
                    let offset = start_offset.checked_add(index_offset).ok_or_else(|| {
                        VectorError::Index("Node offset addition overflow".into())
                    })?;
                    if offset % sector_size != 0 {
                        return Err(VectorError::Index(
                            "Read offset must be sector-aligned".into(),
                        ));
                    }
                    let inner_mmap = inner.mmap.read();
                    let mmap_ref = inner_mmap
                        .as_ref()
                        .ok_or(VectorError::Index("Mmap failed".into()))?;
                    let doc_id_offset = offset
                        .checked_add(vector_size)
                        .and_then(|o| o.checked_add(neighbors_size))
                        .ok_or_else(|| VectorError::Index("DocId offset overflow".into()))?;
                    let doc_id_end = doc_id_offset
                        .checked_add(doc_id_size)
                        .ok_or_else(|| VectorError::Index("DocId end offset overflow".into()))?;
                    let doc_id_bytes =
                        mmap_ref.get(doc_id_offset..doc_id_end).ok_or_else(|| {
                            VectorError::Io("DiskANN file truncated before doc_id".into())
                        })?;
                    #[cfg(not(feature = "docid-128"))]
                    let doc_id = u64::from_le_bytes(
                        doc_id_bytes
                            .try_into()
                            .map_err(|_| VectorError::Index("Corrupt doc_id".into()))?,
                    );
                    #[cfg(feature = "docid-128")]
                    let doc_id = u128::from_le_bytes(
                        doc_id_bytes
                            .try_into()
                            .map_err(|_| VectorError::Index("Corrupt doc_id".into()))?,
                    );
                    ids.push(DocId::from(doc_id));
                }
                *inner.doc_ids.write() = ids;
                Ok(())
            };

            let load_res = load_closure();

            if let Err(err) = load_res {
                if self.inner.config.fallback_policy == DiskAnnFallbackPolicy::UseHnswOnFailure {
                    tracing::error!(
                        index_path = %self.inner.config.index_path.display(),
                        error = %err,
                        "DiskANN index loading or integrity validation failed — using HNSW fallback"
                    );
                    self.init_hnsw_fallback()?;
                    return Ok(());
                } else {
                    return Err(err);
                }
            }
        }

        if wal_exists {
            self.recover_pending_delta_sync()?;
        }

        // Recover tombstones from tombstone.wal
        let tombstone_wal = self.inner.config.index_path.with_extension("tombstone.wal");
        if tombstone_wal.exists() {
            let recovered_tombstones = Self::read_tombstone_wal(&tombstone_wal)?;
            *self.inner.tombstones.write() = recovered_tombstones;
        }

        Ok(())
    }

    pub(crate) fn load_node(&self, index: u32) -> Result<CachedNode> {
        use std::sync::atomic::Ordering;
        if let Some(node) = self.inner.cache.read().get(&index) {
            return Ok(node.clone());
        }

        let mmap_guard = self.inner.mmap.read();
        let mmap = mmap_guard
            .as_ref()
            .ok_or_else(|| VectorError::Index("Index not loaded".into()))?;
        let header_guard = self.inner.header.read();
        let header = header_guard
            .as_ref()
            .ok_or_else(|| VectorError::Index("Header missing".into()))?;

        let sector_size = header.sector_size as usize;
        let node_size =
            crate::casting::u64_to_usize(self.inner.node_size_bytes.load(Ordering::SeqCst))?;
        let read_size = node_size;
        if !read_size.is_multiple_of(sector_size) {
            return Err(VectorError::Index(
                "Read size must be a multiple of sector_size".into(),
            ));
        }

        let start_offset = DiskAnnHeader::SIZE.div_ceil(sector_size) * sector_size;
        let index_offset = (index as usize)
            .checked_mul(node_size)
            .ok_or_else(|| VectorError::Index("Node offset multiplication overflow".into()))?;
        let node_offset = start_offset
            .checked_add(index_offset)
            .ok_or_else(|| VectorError::Index("Node offset addition overflow".into()))?;
        if node_offset % sector_size != 0 {
            return Err(VectorError::Index(
                "Node read offset must be sector-aligned".into(),
            ));
        }

        let end_offset = node_offset
            .checked_add(node_size)
            .ok_or_else(|| VectorError::Index("Node end offset addition overflow".into()))?;

        if end_offset > mmap.len() {
            return Err(VectorError::Index("Node offset out of bounds".into()));
        }

        let node_data = mmap
            .get(node_offset..end_offset)
            .ok_or_else(|| VectorError::Index("Node data out of bounds".into()))?;
        let mut cursor: usize = 0;

        let vector = if header.quantized != 0 {
            let dim = header.dimension as usize;
            let next_cursor = cursor
                .checked_add(dim)
                .ok_or_else(|| VectorError::Index("Cursor overflow in quantized vector".into()))?;
            let slice = node_data
                .get(cursor..next_cursor)
                .ok_or_else(|| VectorError::Index("Truncated quantized vector data".into()))?;
            cursor = next_cursor;
            VectorData::U8(slice.to_vec())
        } else {
            let dim = header.dimension as usize;
            let mut v = Vec::with_capacity(dim);
            for _ in 0..dim {
                let next_cursor = cursor
                    .checked_add(4)
                    .ok_or_else(|| VectorError::Index("Cursor overflow in f32 vector".into()))?;
                let slice = node_data
                    .get(cursor..next_cursor)
                    .ok_or_else(|| VectorError::Index("Truncated f32 vector data".into()))?;
                v.push(f32::from_le_bytes(slice.try_into().map_err(|_| {
                    VectorError::Index("Invalid vector data".into())
                })?));
                cursor = next_cursor;
            }
            VectorData::F32(v)
        };

        let next_cursor = cursor
            .checked_add(4)
            .ok_or_else(|| VectorError::Index("Cursor overflow in neighbor count".into()))?;
        let count_bytes = node_data
            .get(cursor..next_cursor)
            .ok_or_else(|| VectorError::Index("Truncated neighbor count".into()))?;
        let neighbor_count = u32::from_le_bytes(
            count_bytes
                .try_into()
                .map_err(|_| VectorError::Index("Invalid neighbor count".into()))?,
        ) as usize;
        cursor = next_cursor;

        if neighbor_count > header.max_degree as usize {
            return Err(VectorError::Index(format!(
                "Corrupt DiskANN node: neighbor_count {} > max_degree {}",
                neighbor_count, header.max_degree
            )));
        }

        let mut neighbors = Vec::with_capacity(neighbor_count);
        for _ in 0..neighbor_count {
            let nxt = cursor
                .checked_add(4)
                .ok_or_else(|| VectorError::Index("Cursor overflow in neighbor ID".into()))?;
            let slice = node_data
                .get(cursor..nxt)
                .ok_or_else(|| VectorError::Index("Truncated neighbor ID".into()))?;
            neighbors.push(u32::from_le_bytes(
                slice
                    .try_into()
                    .map_err(|_| VectorError::Index("Invalid neighbor ID".into()))?,
            ));
            cursor = nxt;
        }

        let skip_bytes = (header.max_degree as usize)
            .checked_sub(neighbor_count)
            .and_then(|diff| diff.checked_mul(4))
            .ok_or_else(|| VectorError::Index("Padding overflow".into()))?;
        cursor = cursor
            .checked_add(skip_bytes)
            .ok_or_else(|| VectorError::Index("Cursor overflow in padding".into()))?;

        let doc_id_size = std::mem::size_of::<DocId>();
        let doc_id_end = cursor
            .checked_add(doc_id_size)
            .ok_or_else(|| VectorError::Index("Cursor overflow in DocId".into()))?;
        let doc_id_bytes = node_data
            .get(cursor..doc_id_end)
            .ok_or_else(|| VectorError::Index("Truncated DocId".into()))?;
        #[cfg(not(feature = "docid-128"))]
        let doc_id = DocId::from(u64::from_le_bytes(
            doc_id_bytes
                .try_into()
                .map_err(|_| VectorError::Index("Invalid DocId".into()))?,
        ));
        #[cfg(feature = "docid-128")]
        let doc_id = DocId::from(u128::from_le_bytes(
            doc_id_bytes
                .try_into()
                .map_err(|_| VectorError::Index("Invalid DocId".into()))?,
        ));

        let node = CachedNode {
            vector,
            neighbors,
            doc_id,
        };

        let mut cache = self.inner.cache.write();
        if cache.len() * node_size >= self.inner.config.memory_budget {
            // FIND-IND-004: Replace full cache wipe with 25% partial eviction
            let to_remove = cache.len() / 4;
            let keys: Vec<_> = cache.keys().take(to_remove).cloned().collect();
            for k in keys {
                cache.remove(&k);
            }
        }
        cache.insert(index, node.clone());

        Ok(node)
    }
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "docid-128")]
    use super::*;
    #[cfg(feature = "docid-128")]
    use crate::diskann::config::DiskAnnConfig;
    #[cfg(feature = "docid-128")]
    use crate::types::DistanceMetric;
    #[cfg(feature = "docid-128")]
    use crate::types::DocId;

    #[cfg(feature = "docid-128")]
    #[tokio::test]
    async fn test_docid_128_mmap_persistence_roundtrip() -> Result<()> {
        let temp_dir = tempfile::tempdir().map_err(|e| VectorError::Io(e.to_string()))?;
        let index_path = temp_dir.path().join("docid128_mmap_roundtrip.idx");

        let config = DiskAnnConfig {
            index_path: index_path.clone(),
            dimension: 4,
            max_degree: 4,
            beam_width: 4,
            distance_metric: DistanceMetric::Euclidean,
            quantize: false,
            ..DiskAnnConfig::default()
        };

        let index = DiskAnnIndex::try_new(config.clone())?;

        // 128-bit DocId values that exceed u64::MAX
        let large_id1 = (u64::MAX as u128) + 123_456_789u128;
        let large_id2 = (1u128 << 80) + 987_654_321u128;

        let doc1 = DocId::from(large_id1);
        let doc2 = DocId::from(large_id2);

        let vectors = vec![vec![1.0, 0.0, 0.0, 0.0], vec![2.0, 0.0, 0.0, 0.0]];
        let ids = vec![doc1, doc2];

        index.build(&vectors, &ids).await?;

        // Reload index from disk
        let reloaded = DiskAnnIndex::try_new(config)?;
        reloaded.load().await?;

        // Verify doc_ids in memory match 128-bit values without truncation
        let loaded_ids = reloaded.inner.doc_ids.read().clone();
        assert_eq!(loaded_ids, ids);
        assert_eq!(loaded_ids[0].inner(), large_id1);
        assert_eq!(loaded_ids[1].inner(), large_id2);

        // Verify load_node loads exact 128-bit doc_id
        let node0 = reloaded.load_node(0)?;
        assert_eq!(node0.doc_id, doc1);
        assert_eq!(node0.doc_id.inner(), large_id1);

        let node1 = reloaded.load_node(1)?;
        assert_eq!(node1.doc_id, doc2);
        assert_eq!(node1.doc_id.inner(), large_id2);

        Ok(())
    }
}
