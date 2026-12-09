//! Einheitlicher Vektorindex: `FlatIndex` bis `flat_threshold`, darüber
//! `HNSW([0, covered)) ∪ Flat(tail)` (SPEC §8.3, `D-70`, `A-03`, `A-04`).
//!
//! Sichtbarkeit und Snapshots liegen nicht in diesem Crate, sondern kommen
//! ausschließlich als `&RoaringBitmap` (`allowed`) aus `QueryScope` (`I-VEC-1`).

use std::collections::BTreeMap;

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
