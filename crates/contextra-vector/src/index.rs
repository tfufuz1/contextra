//! Einheitlicher Vektorindex: `FlatIndex` bis `flat_threshold`, darüber
//! `HNSW([0, covered)) ∪ Flat(tail)` (SPEC §8.3, `D-70`, `A-03`, `A-04`).
//!
//! Sichtbarkeit und Snapshots liegen nicht in diesem Crate, sondern kommen
//! ausschließlich als `&RoaringBitmap` (`allowed`) aus `QueryScope` (`I-VEC-1`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use roaring::RoaringBitmap;

use crate::error::{Result, VectorError};
use crate::flat::FlatIndex;
use crate::hnsw::{HnswConfig, HnswIndex};
use crate::types::{ChunkSlot, DistanceMetric, DocId};

/// Standard-Umschaltgrenze zwischen reinem Flat-Scan und HNSW+Tail (SPEC §8.3, `E-V1`).
pub const DEFAULT_FLAT_THRESHOLD: usize = 20_000;

/// Suchanfrage für [`VectorIndex::search`] (abgestimmt mit `contextra-engine`).
#[derive(Debug, Clone, Copy)]
pub struct SearchRequest<'a> {
    /// Suchvektor in `f32`.
    pub query: &'a [f32],
    /// Maximale Anzahl zurückgegebener Treffer.
    pub k: usize,
    /// Sichtbare Slots aus `QueryScope` (`I-VEC-1`: Treffer ⊆ `allowed`).
    pub allowed: &'a RoaringBitmap,
    /// Optionales `ef_search` für den HNSW-Anteil.
    pub ef: Option<usize>,
}

impl<'a> SearchRequest<'a> {
    /// Erzeugt eine neue Suchanfrage ohne explizites `ef`.
    #[inline]
    pub fn new(query: &'a [f32], k: usize, allowed: &'a RoaringBitmap) -> Self {
        Self {
            query,
            k,
            allowed,
            ef: None,
        }
    }

    /// Setzt ein explizites `ef_search` für den HNSW-Beschleuniger.
    #[inline]
    pub fn with_ef(mut self, ef: usize) -> Self {
        self.ef = Some(ef);
        self
    }
}

/// Magic-Bytes für Vektor-Segmentdateien (`VSEG`).
pub const SEGMENT_MAGIC: [u8; 4] = *b"VSEG";
/// Aktuelle Segment-Formatversion.
pub const SEGMENT_VERSION: u32 = 1;
/// Feste Header-Größe in Bytes (4 Magic + 4 Version + 4 Dim + 1 Metric + 3 Reserved + 8 Count + 32 BLAKE3 = 56).
pub const SEGMENT_HEADER_SIZE: usize = 56;

/// Geparster Header einer Vektor-Segmentdatei (zero-panic, fuzzbar).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentHeader {
    pub version: u32,
    pub dimension: u32,
    pub metric: DistanceMetric,
    pub vector_count: u64,
    pub payload_blake3: [u8; 32],
}

/// Parst einen [`SegmentHeader`] aus fremden Bytes ohne Panics (SPEC §8.3).
pub fn parse_segment_header(bytes: &[u8]) -> Result<SegmentHeader> {
    if bytes.len() < SEGMENT_HEADER_SIZE {
        return Err(VectorError::Io("Segment header truncated".into()));
    }
    let magic = bytes
        .get(0..4)
        .ok_or_else(|| VectorError::Io("Segment magic missing".into()))?;
    if magic != SEGMENT_MAGIC {
        return Err(VectorError::Io("Invalid segment magic".into()));
    }
    let version = u32::from_le_bytes(
        bytes
            .get(4..8)
            .ok_or_else(|| VectorError::Io("Segment version missing".into()))?
            .try_into()
            .map_err(|_| VectorError::Io("Invalid segment version".into()))?,
    );
    if version != SEGMENT_VERSION {
        return Err(VectorError::Io(format!(
            "Unsupported segment version: {version}"
        )));
    }
    let dimension = u32::from_le_bytes(
        bytes
            .get(8..12)
            .ok_or_else(|| VectorError::Io("Segment dimension missing".into()))?
            .try_into()
            .map_err(|_| VectorError::Io("Invalid segment dimension".into()))?,
    );
    let metric_byte = *bytes
        .get(12)
        .ok_or_else(|| VectorError::Io("Segment metric missing".into()))?;
    let metric = match metric_byte {
        0 => DistanceMetric::Cosine,
        1 => DistanceMetric::Euclidean,
        2 => DistanceMetric::DotProduct,
        other => {
            return Err(VectorError::Io(format!(
                "Invalid segment metric tag: {other}"
            )));
        }
    };
    let vector_count = u64::from_le_bytes(
        bytes
            .get(16..24)
            .ok_or_else(|| VectorError::Io("Segment vector_count missing".into()))?
            .try_into()
            .map_err(|_| VectorError::Io("Invalid segment vector_count".into()))?,
    );
    let mut payload_blake3 = [0u8; 32];
    let hash_slice = bytes
        .get(24..56)
        .ok_or_else(|| VectorError::Io("Segment checksum missing".into()))?;
    payload_blake3.copy_from_slice(hash_slice);

    Ok(SegmentHeader {
        version,
        dimension,
        metric,
        vector_count,
        payload_blake3,
    })
}

/// Einheitlicher Vektorindex mit Flat-Grundpfad und optionalem HNSW-Präfix.
///
/// - Bis `flat_threshold`: reiner exakter `FlatIndex`-Scan (`I-VEC-2`).
/// - Darüber: `HNSW([0, covered)) ∪ Flat(tail)` — `insert` schreibt nur in den
///   Flat-Tail und wartet nie auf HNSW.
/// - `search(&self, ...)` verändert keinen Zustand (`I-VEC-3`).
pub struct VectorIndex {
    flat: Option<FlatIndex>,
    hnsw: Option<HnswIndex>,
    covered_slots: RoaringBitmap,
    slot_order: Vec<ChunkSlot>,
    flat_threshold: usize,
    metric: DistanceMetric,
    dimension: Option<usize>,
    rebuilt_on_open: bool,
}

impl VectorIndex {
    /// Erzeugt einen neuen `VectorIndex` mit gegebener Metrik und Umschaltgrenze.
    pub fn new(metric: DistanceMetric, flat_threshold: usize) -> Self {
        Self {
            flat: None,
            hnsw: None,
            covered_slots: RoaringBitmap::new(),
            slot_order: Vec::new(),
            flat_threshold,
            metric,
            dimension: None,
            rebuilt_on_open: false,
        }
    }

    /// Erzeugt einen `VectorIndex` mit der Standard-Umschaltgrenze [`DEFAULT_FLAT_THRESHOLD`].
    pub fn with_default_threshold(metric: DistanceMetric) -> Self {
        Self::new(metric, DEFAULT_FLAT_THRESHOLD)
    }

    /// Fügt einen Vektor in den Flat-Pfad / Tail ein. Wartet niemals auf HNSW.
    pub fn insert(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<()> {
        if vector.is_empty() {
            return Err(VectorError::InvalidInput(
                "Vector dimension must be > 0".into(),
            ));
        }
        let flat = match self.flat.as_mut() {
            Some(f) => f,
            None => {
                let dim = vector.len();
                let f = FlatIndex::new(dim, self.metric)?;
                self.dimension = Some(dim);
                self.flat = Some(f);
                self.flat
                    .as_mut()
                    .ok_or_else(|| VectorError::Index("FlatIndex initialization failed".into()))?
            }
        };

        let is_new = flat.get_raw_vector(slot).is_none();
        flat.insert(slot, vector)?;
        if is_new {
            self.slot_order.push(slot);
        }
        Ok(())
    }

    /// Markiert `slot` im HNSW-Beschleuniger als gelöscht und löst ab der Schwelle
    /// (`HNSW_REBUILD_DELETION_RATIO` = 20 %) den Neuaufbau aus (`I-VEC-4`).
    pub fn delete(&mut self, slot: ChunkSlot) -> Result<()> {
        if self.covered_slots.contains(slot.0) {
            if let Some(ref hnsw) = self.hnsw {
                hnsw.delete_sync(DocId::from(u64::from(slot.0)))?;
            }
        }
        Ok(())
    }

    /// Baut den HNSW-Beschleuniger für die ersten `count` eingefügten Vektoren auf
    /// bzw. erweitert die Abdeckung bis `count`.
    pub fn build_hnsw_prefix(&mut self, count: usize) -> Result<()> {
        let Some(ref flat) = self.flat else {
            return Ok(());
        };
        let Some(dim) = self.dimension else {
            return Ok(());
        };

        let target = count.min(self.slot_order.len());
        if target == 0 {
            return Ok(());
        }

        let hnsw = match self.hnsw.as_ref() {
            Some(h) => h,
            None => {
                let config = HnswConfig {
                    dimension: dim,
                    distance_metric: self.metric,
                    ..HnswConfig::default()
                };
                let h = HnswIndex::try_new(config)?;
                self.hnsw = Some(h);
                self.hnsw
                    .as_ref()
                    .ok_or_else(|| VectorError::Index("HnswIndex initialization failed".into()))?
            }
        };

        for &slot in self.slot_order.iter().take(target) {
            if self.covered_slots.contains(slot.0) {
                continue;
            }
            if let Some(vec_data) = flat.get_raw_vector(slot) {
                hnsw.insert_sync(DocId::from(u64::from(slot.0)), vec_data)?;
                self.covered_slots.insert(slot.0);
            }
        }
        Ok(())
    }

    /// Anzahl der bereits vom HNSW-Präfix abgedeckten Vektoren.
    #[inline]
    pub fn hnsw_covered(&self) -> usize {
        usize::try_from(self.covered_slots.len()).unwrap_or(usize::MAX)
    }

    /// Gesamtanzahl gespeicherter Vektoren.
    #[inline]
    pub fn len(&self) -> usize {
        self.flat.as_ref().map_or(0, FlatIndex::len)
    }

    /// `true`, wenn noch kein Vektor eingefügt wurde.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Aktuelle Umschaltgrenze `flat_threshold`.
    #[inline]
    pub fn flat_threshold(&self) -> usize {
        self.flat_threshold
    }

    /// `true`, falls beim Öffnen eines Segments ein Neuaufbau nötig war.
    #[inline]
    pub fn was_rebuilt_on_open(&self) -> bool {
        self.rebuilt_on_open
    }

    /// Persistiert das Vektorsegment atomar über `contextra-sys` (kein eigenes `sync_all`).
    ///
    /// EIO/ENOSPC-Fehler aus `contextra-sys` werden unverändert an den Flush zurückgegeben.
    pub fn flush_segment(&self, dir: &Path, segment_id: u64) -> Result<PathBuf> {
        let dest = dir.join(format!("vec_seg_{segment_id:08}.bin"));
        let dim = self.dimension.unwrap_or(0);
        let dim_u32 =
            u32::try_from(dim).map_err(|_| VectorError::Index("Dimension overflows u32".into()))?;
        let metric_tag: u8 = match self.metric {
            DistanceMetric::Cosine => 0,
            DistanceMetric::Euclidean => 1,
            DistanceMetric::DotProduct => 2,
        };

        let mut payload = Vec::new();
        let mut count: u64 = 0;
        if let Some(ref flat) = self.flat {
            for &slot in &self.slot_order {
                if let Some(vec_data) = flat.get_raw_vector(slot) {
                    payload.extend_from_slice(&slot.0.to_le_bytes());
                    for &val in vec_data {
                        payload.extend_from_slice(&val.to_le_bytes());
                    }
                    count = count.saturating_add(1);
                }
            }
        }

        let hash = blake3::hash(&payload);
        let mut buf = Vec::with_capacity(SEGMENT_HEADER_SIZE.saturating_add(payload.len()));
        buf.extend_from_slice(&SEGMENT_MAGIC);
        buf.extend_from_slice(&SEGMENT_VERSION.to_le_bytes());
        buf.extend_from_slice(&dim_u32.to_le_bytes());
        buf.push(metric_tag);
        buf.extend_from_slice(&[0u8; 3]);
        buf.extend_from_slice(&count.to_le_bytes());
        buf.extend_from_slice(hash.as_bytes());
        buf.extend_from_slice(&payload);

        contextra_sys::durable::write_atomic_bytes(&dest, &buf)
            .map_err(|e| VectorError::Io(format!("Segment flush failed: {e}")))?;
        Ok(dest)
    }

    /// Öffnet ein zuvor per [`Self::flush_segment`] geschriebenes Segment ohne HNSW-Neuaufbau.
    pub fn open_segment(dir: &Path, segment_id: u64, flat_threshold: usize) -> Result<Self> {
        let path = dir.join(format!("vec_seg_{segment_id:08}.bin"));
        let file = std::fs::File::open(&path)
            .map_err(|e| VectorError::Io(format!("Failed to open segment: {e}")))?;

        #[cfg(feature = "mmap")]
        let mapped = contextra_sys::mmap::mmap_readonly(&file)
            .map_err(|e| VectorError::Io(format!("Failed to mmap segment: {e}")))?;
        #[cfg(feature = "mmap")]
        let bytes: &[u8] = &mapped;

        #[cfg(not(feature = "mmap"))]
        let owned = std::fs::read(&path)
            .map_err(|e| VectorError::Io(format!("Failed to read segment: {e}")))?;
        #[cfg(not(feature = "mmap"))]
        let bytes: &[u8] = &owned;

        let header = parse_segment_header(bytes)?;
        let payload = bytes
            .get(SEGMENT_HEADER_SIZE..)
            .ok_or_else(|| VectorError::Io("Segment payload missing".into()))?;
        let actual_hash = blake3::hash(payload);
        if actual_hash.as_bytes() != &header.payload_blake3 {
            return Err(VectorError::Io("Segment BLAKE3 checksum mismatch".into()));
        }

        let mut index = Self::new(header.metric, flat_threshold);
        let dim = usize::try_from(header.dimension)
            .map_err(|_| VectorError::Index("Segment dimension overflows usize".into()))?;
        if dim == 0 || header.vector_count == 0 {
            return Ok(index);
        }

        let record_bytes = 4usize
            .checked_add(
                dim.checked_mul(4)
                    .ok_or_else(|| VectorError::Io("Segment record size overflow".into()))?,
            )
            .ok_or_else(|| VectorError::Io("Segment record size overflow".into()))?;
        let count_usize = usize::try_from(header.vector_count)
            .map_err(|_| VectorError::Io("Segment count overflows usize".into()))?;
        let expected_len = count_usize
            .checked_mul(record_bytes)
            .ok_or_else(|| VectorError::Io("Segment payload size overflow".into()))?;
        if payload.len() != expected_len {
            return Err(VectorError::Io(format!(
                "Segment payload length mismatch: expected {expected_len}, got {}",
                payload.len()
            )));
        }

        let mut vec_buf = vec![0.0f32; dim];
        for i in 0..count_usize {
            let offset = i.saturating_mul(record_bytes);
            let slot_bytes = payload
                .get(offset..offset.saturating_add(4))
                .ok_or_else(|| VectorError::Io("Segment slot truncated".into()))?;
            let slot_u32 = u32::from_le_bytes(
                slot_bytes
                    .try_into()
                    .map_err(|_| VectorError::Io("Invalid slot bytes".into()))?,
            );
            for (d, dst) in vec_buf.iter_mut().enumerate() {
                let f_off = offset.saturating_add(4).saturating_add(d.saturating_mul(4));
                let f_bytes = payload
                    .get(f_off..f_off.saturating_add(4))
                    .ok_or_else(|| VectorError::Io("Segment vector truncated".into()))?;
                *dst = f32::from_le_bytes(
                    f_bytes
                        .try_into()
                        .map_err(|_| VectorError::Io("Invalid f32 bytes".into()))?,
                );
            }
            index.insert(ChunkSlot(slot_u32), &vec_buf)?;
        }

        index.rebuilt_on_open = false;
        Ok(index)
    }

    /// Rein lesende Suche (`I-VEC-1`, `I-VEC-2`, `I-VEC-3`).
    ///
    /// - Wenn `len() <= flat_threshold` oder `|allowed| <= flat_threshold` oder kein
    ///   HNSW-Präfix aktiv ist: exakter `FlatIndex`-Scan.
    /// - Sonst: `HNSW([0, covered)) ∪ Flat(tail)` mit exakter Vereinigung.
    pub fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>> {
        let Some(ref flat) = self.flat else {
            return Ok(Vec::new());
        };
        if req.k == 0 || req.allowed.is_empty() {
            return Ok(Vec::new());
        }

        let allowed_count = usize::try_from(req.allowed.len()).unwrap_or(usize::MAX);
        let use_hnsw = self.len() > self.flat_threshold
            && allowed_count > self.flat_threshold
            && !self.covered_slots.is_empty()
            && self.hnsw.is_some();

        if !use_hnsw {
            return flat.search(req.query, req.k, req.allowed);
        }

        let Some(ref hnsw) = self.hnsw else {
            return flat.search(req.query, req.k, req.allowed);
        };

        let allowed_hnsw = req.allowed & &self.covered_slots;
        let allowed_tail = req.allowed - &self.covered_slots;

        let mut merged: BTreeMap<ChunkSlot, f32> = BTreeMap::new();

        if !allowed_hnsw.is_empty() {
            let hnsw_hits = hnsw.search_allowed_sync(req.query, req.k, &allowed_hnsw, req.ef)?;
            for (slot, dist) in hnsw_hits {
                if req.allowed.contains(slot.0) {
                    merged
                        .entry(slot)
                        .and_modify(|d| {
                            if dist.total_cmp(d).is_lt() {
                                *d = dist;
                            }
                        })
                        .or_insert(dist);
                }
            }
        }

        if !allowed_tail.is_empty() {
            let tail_hits = flat.search(req.query, req.k, &allowed_tail)?;
            for (slot, dist) in tail_hits {
                if req.allowed.contains(slot.0) {
                    merged
                        .entry(slot)
                        .and_modify(|d| {
                            if dist.total_cmp(d).is_lt() {
                                *d = dist;
                            }
                        })
                        .or_insert(dist);
                }
            }
        }

        let mut results: Vec<(ChunkSlot, f32)> = merged.into_iter().collect();
        results.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        results.truncate(req.k);

        // Exakter Rückfall, falls der Graph-Pfad bei selektivem Filter < k Treffer liefert
        let expected_min = req.k.min(allowed_count);
        if results.len() < expected_min {
            return flat.search(req.query, req.k, req.allowed);
        }
        Ok(results)
    }
}
