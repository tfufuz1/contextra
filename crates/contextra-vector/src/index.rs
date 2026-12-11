//! Einheitlicher Vektorindex: `FlatIndex` bis `flat_threshold`, darüber
//! `HNSW([0, covered)) ∪ Flat(tail)` (SPEC §8.3, `D-70`, `A-03`, `A-04`).
//!
//! Sichtbarkeit und Snapshots liegen nicht in diesem Crate, sondern kommen
//! ausschließlich als `&RoaringBitmap` (`allowed`) aus `QueryScope` (`I-VEC-1`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use roaring::RoaringBitmap;

use crate::error::{Result, VectorError};
use crate::flat::FlatIndex;
use crate::hnsw::{HnswConfig, HnswIndex};
use crate::publish::PublishCell;
use crate::types::{ChunkSlot, DistanceMetric};

/// Standard-Umschaltgrenze zwischen reinem Flat-Scan und HNSW+Tail (SPEC §8.3, `E-V1`).
pub const DEFAULT_FLAT_THRESHOLD: usize = 20_000;

/// Standardgrenze für den Flat-Tail oberhalb von `flat_threshold` (`D-70`, `E-5`).
pub const DEFAULT_TAIL_LIMIT: usize = 8_192;

/// Konfiguration je Collection; die Engine setzt sie (`PLAN` §10, `E-5`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VectorConfig {
    /// Distanzmetrik.
    pub metric: DistanceMetric,
    /// Bis zu dieser Anzahl Vektoren sucht der Index nur exakt (Flat-Scan).
    pub flat_threshold: usize,
    /// Größte Tail-Länge oberhalb von `flat_threshold`; darüber liefert `insert`
    /// [`InsertOutcome::TailFull`] (Rückstau, `D-55`).
    pub tail_limit: usize,
}

impl VectorConfig {
    /// Konfiguration mit den Standardgrenzen [`DEFAULT_FLAT_THRESHOLD`] und [`DEFAULT_TAIL_LIMIT`].
    pub fn new(metric: DistanceMetric) -> Self {
        Self {
            metric,
            flat_threshold: DEFAULT_FLAT_THRESHOLD,
            tail_limit: DEFAULT_TAIL_LIMIT,
        }
    }
}

/// Ergebnis von [`VectorWriter::insert`].
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertOutcome {
    /// Der Vektor ist im Arbeitsstand gespeichert.
    Inserted,
    /// Nichts gespeichert: der Tail hat `tail_limit` erreicht. Der Aufrufer muss erst
    /// einen HNSW-Aufbau veröffentlichen lassen und dann erneut einfügen (`D-55`).
    TailFull,
}

/// Kennzahlen eines Standes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VectorStats {
    /// Gespeicherte Vektoren.
    pub len: usize,
    /// Präfixgrenze: Slots `< covered` liegen im HNSW, alle anderen im Flat-Tail.
    pub covered: u32,
    /// Vektoren mit Slot `>= covered`.
    pub tail_len: usize,
}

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

/// Unveränderlicher Stand des Index: Flat-Daten, HNSW-Beschleuniger und abgedeckte Slots.
///
/// Ein `View` ist entweder der Arbeitsstand des [`VectorWriter`] oder ein veröffentlichter
/// Snapshot hinter [`PublishCell`]. `clone` kopiert nur Zeiger (`FlatIndex` teilt Seiten).
#[derive(Clone)]
struct View {
    flat: Option<FlatIndex>,
    hnsw: Option<Arc<HnswIndex>>,
    /// Präfixgrenze dieses Standes: Slots `< covered` sucht der HNSW, den Rest der Flat-Tail.
    /// Slots, die der Graph erst nach dem Snapshot aufnimmt, liegen für den Snapshot
    /// oberhalb seiner Grenze und bleiben damit im Tail.
    covered: u32,
    /// Vektoren mit Slot `>= covered`.
    tail_len: usize,
    flat_threshold: usize,
}

impl View {
    fn empty(flat_threshold: usize) -> Self {
        Self {
            flat: None,
            hnsw: None,
            covered: 0,
            tail_len: 0,
            flat_threshold,
        }
    }

    fn len(&self) -> usize {
        self.flat.as_ref().map_or(0, FlatIndex::len)
    }

    fn stats(&self) -> VectorStats {
        VectorStats {
            len: self.len(),
            covered: self.covered,
            tail_len: self.tail_len,
        }
    }

    /// Rein lesende Suche (`I-VEC-1`, `I-VEC-2`, `I-VEC-3`).
    ///
    /// - Wenn `len() <= flat_threshold` oder `|allowed| <= flat_threshold` oder kein
    ///   HNSW-Präfix aktiv ist: exakter `FlatIndex`-Scan.
    /// - Sonst: `HNSW([0, covered)) ∪ Flat(tail)` mit exakter Vereinigung.
    fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>> {
        let Some(ref flat) = self.flat else {
            return Ok(Vec::new());
        };
        if req.k == 0 || req.allowed.is_empty() {
            return Ok(Vec::new());
        }

        let allowed_count = usize::try_from(req.allowed.len()).unwrap_or(usize::MAX);
        let use_hnsw = self.len() > self.flat_threshold
            && allowed_count > self.flat_threshold
            && self.covered > 0
            && self.hnsw.is_some();

        if !use_hnsw {
            return flat.search(req.query, req.k, req.allowed);
        }

        let Some(ref hnsw) = self.hnsw else {
            return flat.search(req.query, req.k, req.allowed);
        };

        let mut allowed_hnsw = req.allowed.clone();
        allowed_hnsw.remove_range(self.covered..);
        let mut allowed_tail = req.allowed.clone();
        allowed_tail.remove_range(..self.covered);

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

/// Lesender Zugriff auf den zuletzt veröffentlichten Stand (`PLAN` §5.2).
///
/// Klonbar, `Send + Sync`; jede Suche arbeitet auf genau einem Snapshot (`I-VEC-6`).
#[derive(Clone)]
pub struct VectorReader {
    published: PublishCell<View>,
}

impl VectorReader {
    /// Sucht im aktuell veröffentlichten Snapshot (`I-VEC-1`…`I-VEC-3`, `I-VEC-6`).
    pub fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>> {
        self.published.load().search(req)
    }

    /// Anzahl der Vektoren im veröffentlichten Snapshot.
    pub fn len(&self) -> usize {
        self.published.load().len()
    }

    /// `true`, wenn der veröffentlichte Snapshot leer ist.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Kennzahlen des veröffentlichten Snapshots.
    pub fn stats(&self) -> VectorStats {
        self.published.load().stats()
    }
}

/// Einziger Schreiber eines Vektorindex (`PLAN` §5.2).
///
/// Änderungen landen im Arbeitsstand und werden erst mit [`Self::publish`] für alle
/// [`VectorReader`] sichtbar. `insert` schreibt nur in den Flat-Tail und wartet nie auf HNSW.
pub struct VectorWriter {
    work: View,
    published: PublishCell<View>,
    config: VectorConfig,
}

impl VectorWriter {
    /// Erzeugt einen leeren Schreiber.
    pub fn new(config: VectorConfig) -> Self {
        let work = View::empty(config.flat_threshold);
        Self {
            published: PublishCell::new(work.clone()),
            work,
            config,
        }
    }

    /// Neuer Leser auf den veröffentlichten Stand dieses Schreibers.
    pub fn reader(&self) -> VectorReader {
        VectorReader {
            published: self.published.clone(),
        }
    }

    /// Veröffentlicht den Arbeitsstand atomar für alle Leser (`I-VEC-6`).
    pub fn publish(&self) {
        self.published.store(self.work.clone());
    }

    /// Fügt einen Vektor in den Flat-Tail ein. Wartet niemals auf HNSW.
    ///
    /// - Slots unterhalb von `covered` sind unveränderlich (`InvalidInput`, kein Slot-Reuse `D-88`).
    /// - Oberhalb von `flat_threshold` gilt `tail_limit`: ist der Tail voll, wird nichts
    ///   gespeichert und [`InsertOutcome::TailFull`] geliefert.
    pub fn insert(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<InsertOutcome> {
        if vector.is_empty() {
            return Err(VectorError::InvalidInput(
                "Vector dimension must be > 0".into(),
            ));
        }
        if slot.0 < self.work.covered {
            return Err(VectorError::InvalidInput(format!(
                "slot {} liegt unter der HNSW-Präfixgrenze {}",
                slot.0, self.work.covered
            )));
        }
        let flat = match self.work.flat.as_mut() {
            Some(f) => f,
            None => self
                .work
                .flat
                .insert(FlatIndex::new(vector.len(), self.config.metric)?),
        };
        let is_new = flat.get_raw_vector(slot).is_none();
        if is_new
            && flat.len() >= self.config.flat_threshold
            && self.work.tail_len >= self.config.tail_limit
        {
            return Ok(InsertOutcome::TailFull);
        }
        flat.insert(slot, vector)?;
        if is_new {
            self.work.tail_len = self.work.tail_len.saturating_add(1);
        }
        Ok(InsertOutcome::Inserted)
    }

    /// Markiert `slot` im HNSW-Beschleuniger als gelöscht und löst ab der Schwelle
    /// (`HNSW_REBUILD_DELETION_RATIO` = 20 %) den Neuaufbau aus (`I-VEC-4`).
    ///
    /// Wirkt sofort auf den gemeinsam genutzten Graphen; Sichtbarkeit regelt ohnehin `allowed`.
    pub fn delete(&mut self, slot: ChunkSlot) -> Result<()> {
        if slot.0 < self.work.covered {
            if let Some(ref hnsw) = self.work.hnsw {
                hnsw.delete_sync(slot)?;
            }
        }
        Ok(())
    }

    /// Nimmt die nächsten Tail-Vektoren in Slot-Reihenfolge in den HNSW auf, bis `count`
    /// Vektoren abgedeckt sind, und schiebt die Präfixgrenze `covered` dahinter.
    ///
    /// Bereits veröffentlichte Snapshots behalten ihre alte Grenze und finden neu
    /// aufgenommene Slots weiter über den Flat-Tail.
    pub fn build_hnsw_prefix(&mut self, count: usize) -> Result<()> {
        let Some(ref flat) = self.work.flat else {
            return Ok(());
        };
        let missing = count.saturating_sub(self.hnsw_covered());
        if missing == 0 {
            return Ok(());
        }
        let hnsw = match self.work.hnsw.as_ref() {
            Some(h) => h,
            None => self
                .work
                .hnsw
                .insert(Arc::new(HnswIndex::try_new(HnswConfig {
                    dimension: flat.dimension(),
                    distance_metric: self.config.metric,
                    ..HnswConfig::default()
                })?)),
        };
        for slot in flat.slots_from(self.work.covered).take(missing) {
            if let Some(vec_data) = flat.get_raw_vector(ChunkSlot(slot)) {
                hnsw.insert_sync(ChunkSlot(slot), vec_data)?;
                self.work.covered = slot.saturating_add(1);
                self.work.tail_len = self.work.tail_len.saturating_sub(1);
            }
        }
        Ok(())
    }

    /// Anzahl der im Arbeitsstand vom HNSW-Präfix abgedeckten Vektoren.
    #[inline]
    pub fn hnsw_covered(&self) -> usize {
        self.work.len().saturating_sub(self.work.tail_len)
    }

    /// Kennzahlen des Arbeitsstandes.
    #[inline]
    pub fn stats(&self) -> VectorStats {
        self.work.stats()
    }

    /// Anzahl der Vektoren im Arbeitsstand.
    #[inline]
    pub fn len(&self) -> usize {
        self.work.len()
    }

    /// `true`, wenn der Arbeitsstand leer ist.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Konfiguration dieses Schreibers.
    #[inline]
    pub fn config(&self) -> VectorConfig {
        self.config
    }

    /// Sucht im Arbeitsstand (inklusive unveröffentlichter Änderungen).
    pub fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>> {
        self.work.search(req)
    }

    /// Persistiert das Vektorsegment atomar über `contextra-sys` (kein eigenes `sync_all`).
    ///
    /// EIO/ENOSPC-Fehler aus `contextra-sys` werden unverändert an den Flush zurückgegeben.
    pub fn flush_segment(&self, dir: &Path, segment_id: u64) -> Result<PathBuf> {
        let dest = dir.join(format!("vec_seg_{segment_id:08}.bin"));
        let dim = self.work.flat.as_ref().map_or(0, FlatIndex::dimension);
        let dim_u32 =
            u32::try_from(dim).map_err(|_| VectorError::Index("Dimension overflows u32".into()))?;
        let metric_tag: u8 = match self.config.metric {
            DistanceMetric::Cosine => 0,
            DistanceMetric::Euclidean => 1,
            DistanceMetric::DotProduct => 2,
        };

        let mut payload = Vec::new();
        let mut count: u64 = 0;
        if let Some(ref flat) = self.work.flat {
            for slot in flat.slots_from(0) {
                if let Some(vec_data) = flat.get_raw_vector(ChunkSlot(slot)) {
                    payload.extend_from_slice(&slot.to_le_bytes());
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
    ///
    /// Die Metrik stammt aus dem Segment-Header. Alle Vektoren liegen danach im Tail;
    /// `tail_limit` greift erst für spätere Inserts.
    pub fn open_segment(
        dir: &Path,
        segment_id: u64,
        flat_threshold: usize,
        tail_limit: usize,
    ) -> Result<Self> {
        let path = dir.join(format!("vec_seg_{segment_id:08}.bin"));
        let file = std::fs::File::open(&path)
            .map_err(|e| VectorError::Io(format!("Failed to open segment: {e}")))?;

        let mapped = crate::persistence::mmap::map_file(&file)
            .map_err(|e| VectorError::Io(format!("Failed to map segment: {e}")))?;
        let bytes: &[u8] = &mapped;

        let header = parse_segment_header(bytes)?;
        let payload = bytes
            .get(SEGMENT_HEADER_SIZE..)
            .ok_or_else(|| VectorError::Io("Segment payload missing".into()))?;
        let actual_hash = blake3::hash(payload);
        if actual_hash.as_bytes() != &header.payload_blake3 {
            return Err(VectorError::Io("Segment BLAKE3 checksum mismatch".into()));
        }

        let mut index = Self::new(VectorConfig {
            metric: header.metric,
            flat_threshold,
            tail_limit: usize::MAX,
        });
        let dim = usize::try_from(header.dimension)
            .map_err(|_| VectorError::Index("Segment dimension overflows usize".into()))?;
        if dim == 0 || header.vector_count == 0 {
            index.config.tail_limit = tail_limit;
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
            // Mit `tail_limit = usize::MAX` kann hier kein `TailFull` entstehen.
            let _inserted = index.insert(ChunkSlot(slot_u32), &vec_buf)?;
        }

        index.config.tail_limit = tail_limit;
        Ok(index)
    }
}

/// Einfache Fassade für Tests, Beispiele und Benchmarks: ein Schreiber, der nach jeder
/// Änderung selbst sucht (`PLAN` §5.2). Nebenläufige Leser nutzen [`VectorWriter::reader`].
///
/// Ohne Tail-Grenze: Aufrufer bauen den HNSW-Präfix selbst mit [`Self::build_hnsw_prefix`].
pub struct VectorIndex {
    writer: VectorWriter,
}

impl VectorIndex {
    /// Erzeugt einen neuen `VectorIndex` mit gegebener Metrik und Umschaltgrenze.
    pub fn new(metric: DistanceMetric, flat_threshold: usize) -> Self {
        Self {
            writer: VectorWriter::new(VectorConfig {
                metric,
                flat_threshold,
                tail_limit: usize::MAX,
            }),
        }
    }

    /// Erzeugt einen `VectorIndex` mit der Standard-Umschaltgrenze [`DEFAULT_FLAT_THRESHOLD`].
    pub fn with_default_threshold(metric: DistanceMetric) -> Self {
        Self::new(metric, DEFAULT_FLAT_THRESHOLD)
    }

    /// Siehe [`VectorWriter::insert`].
    pub fn insert(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<()> {
        match self.writer.insert(slot, vector)? {
            InsertOutcome::Inserted => Ok(()),
            InsertOutcome::TailFull => Err(VectorError::Index(
                "Tail voll trotz unbegrenzter Fassaden-Konfiguration".into(),
            )),
        }
    }

    /// Siehe [`VectorWriter::delete`].
    pub fn delete(&mut self, slot: ChunkSlot) -> Result<()> {
        self.writer.delete(slot)
    }

    /// Siehe [`VectorWriter::build_hnsw_prefix`].
    pub fn build_hnsw_prefix(&mut self, count: usize) -> Result<()> {
        self.writer.build_hnsw_prefix(count)
    }

    /// Anzahl der bereits vom HNSW-Präfix abgedeckten Vektoren.
    #[inline]
    pub fn hnsw_covered(&self) -> usize {
        self.writer.hnsw_covered()
    }

    /// Gesamtanzahl gespeicherter Vektoren.
    #[inline]
    pub fn len(&self) -> usize {
        self.writer.len()
    }

    /// `true`, wenn noch kein Vektor eingefügt wurde.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.writer.is_empty()
    }

    /// Aktuelle Umschaltgrenze `flat_threshold`.
    #[inline]
    pub fn flat_threshold(&self) -> usize {
        self.writer.config().flat_threshold
    }

    /// Persistiert das Vektorsegment, siehe [`VectorWriter::flush_segment`].
    pub fn flush_segment(&self, dir: &Path, segment_id: u64) -> Result<PathBuf> {
        self.writer.flush_segment(dir, segment_id)
    }

    /// Öffnet ein Segment ohne HNSW-Neuaufbau, siehe [`VectorWriter::open_segment`].
    pub fn open_segment(dir: &Path, segment_id: u64, flat_threshold: usize) -> Result<Self> {
        Ok(Self {
            writer: VectorWriter::open_segment(dir, segment_id, flat_threshold, usize::MAX)?,
        })
    }

    /// Rein lesende Suche im aktuellen Stand (`I-VEC-1`, `I-VEC-2`, `I-VEC-3`).
    pub fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>> {
        self.writer.search(req)
    }
}
