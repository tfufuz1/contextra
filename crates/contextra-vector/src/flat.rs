//! Exakter Flat-Scan über SQ8-Codes mit `f32`-Rescoring als Grundpfad (SPEC §8.3, `D-70`).
//!
//! Bis `flat_threshold` Vektoren je Collection gibt es keinen HNSW-Graphen:
//! `FlatIndex` durchsucht alle erlaubten Slots (`allowed: &RoaringBitmap`) exakt
//! über 8-Bit-quantisierte Codes (SQ8) und berechnet für die Top `max(2·k, 64)`
//! Kandidaten die exakte `f32`-Distanz nach.

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::sync::Arc;

use roaring::RoaringBitmap;

use crate::distance::{
    compute_distance_trusted, try_cosine_similarity_parts_u8, try_dot_product_u8,
    try_euclidean_distance_sq_u8, validate_vector,
};
use crate::error::{Result, VectorError};
use crate::quantize::ScalarQuantizer;
use crate::types::{ChunkSlot, DistanceMetric};

/// Slots je Seite. Eine Seite ist die Einheit für Copy-on-Write: ein Snapshot teilt alle Seiten,
/// der Schreiber kopiert höchstens die Seite, die ein Leser noch hält (SPEC §6.9, `PLAN` §5.3).
pub const PAGE_SLOTS: usize = 128;

/// Größter erlaubter Abstand eines neuen Slots hinter dem bisher höchsten Slot. Schützt vor
/// unbegrenzter Allokation durch einen fehlerhaften Slot (gleiche Grenze wie die HNSW-Slot-Tabelle).
pub const MAX_SLOT_GAP: u32 = 1 << 20;

/// Eine Seite fester Größe: SQ8-Codes und `f32`-Rohvektoren für `PAGE_SLOTS` aufeinanderfolgende Slots.
#[derive(Debug, Clone)]
struct Page {
    codes: Vec<u8>,
    raw: Vec<f32>,
    /// Bit `i` gesetzt ⇔ Slot `page_start + i` trägt einen Vektor.
    present: u128,
}

impl Page {
    fn new(dimension: usize) -> Self {
        Self {
            codes: vec![0; PAGE_SLOTS.saturating_mul(dimension)],
            raw: vec![0.0; PAGE_SLOTS.saturating_mul(dimension)],
            present: 0,
        }
    }

    #[inline]
    fn has(&self, off: usize) -> bool {
        off < PAGE_SLOTS && (self.present >> off) & 1 == 1
    }
}

/// Zerlegt einen Slot in (Seite, Versatz in der Seite).
#[inline]
fn locate(slot: u32) -> Option<(usize, usize)> {
    let Ok(idx) = usize::try_from(slot) else {
        return None;
    };
    Some((idx / PAGE_SLOTS, idx % PAGE_SLOTS))
}

/// Bereich `off * dim .. (off + 1) * dim` innerhalb einer Seite.
#[inline]
fn span(off: usize, dimension: usize) -> Option<std::ops::Range<usize>> {
    let start = off.checked_mul(dimension)?;
    Some(start..start.checked_add(dimension)?)
}

/// Max-Heap-Eintrag für die begrenzte Top-`rescore_k`-Vorauswahl.
#[derive(Debug, Clone, Copy)]
struct HeapCandidate {
    distance: f32,
    slot: u32,
}

impl PartialEq for HeapCandidate {
    fn eq(&self, other: &Self) -> bool {
        self.distance.to_bits() == other.distance.to_bits() && self.slot == other.slot
    }
}

impl Eq for HeapCandidate {}

impl PartialOrd for HeapCandidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for HeapCandidate {
    fn cmp(&self, other: &Self) -> Ordering {
        self.distance
            .total_cmp(&other.distance)
            .then_with(|| self.slot.cmp(&other.slot))
    }
}

/// Exakter Flat-Index über SQ8-Codes mit `f32`-Rescoring (SPEC §8.3).
///
/// Adressiert direkt über den Slot (Seite = `slot / PAGE_SLOTS`), ohne Positionstabelle.
/// `clone` ist billig (nur Seitenzeiger) und liefert einen unveränderlichen Snapshot für Leser.
#[derive(Debug, Clone)]
pub struct FlatIndex {
    dimension: usize,
    metric: DistanceMetric,
    quantizer: Arc<ScalarQuantizer>,
    pages: Vec<Option<Arc<Page>>>,
    len: usize,
    /// Eins hinter dem höchsten belegten Slot (`0` bei leerem Index).
    next_slot: u32,
}

impl FlatIndex {
    /// Erzeugt einen neuen `FlatIndex`. Der SQ8-Bereich ist `[-1, 1]` je Dimension
    /// (passend für L2-normalisierte Embeddings; Kalibrierung auf Daten folgt in `VEC-WP-20`).
    pub fn new(dimension: usize, metric: DistanceMetric) -> Result<Self> {
        if dimension == 0 {
            return Err(VectorError::InvalidInput(
                "FlatIndex dimension must be greater than 0".into(),
            ));
        }
        let low = vec![-1.0f32; dimension];
        let high = vec![1.0f32; dimension];
        let samples: [&[f32]; 2] = [&low, &high];
        let quantizer = ScalarQuantizer::try_train(&samples, dimension)?;
        Self::with_quantizer(dimension, metric, quantizer)
    }

    /// Erzeugt einen `FlatIndex` mit vorgegebenem `ScalarQuantizer`.
    pub fn with_quantizer(
        dimension: usize,
        metric: DistanceMetric,
        quantizer: ScalarQuantizer,
    ) -> Result<Self> {
        if dimension == 0 {
            return Err(VectorError::InvalidInput(
                "FlatIndex dimension must be greater than 0".into(),
            ));
        }
        if quantizer.mins().len() != dimension {
            return Err(VectorError::DimensionMismatch {
                expected: dimension,
                actual: quantizer.mins().len(),
            });
        }
        Ok(Self {
            dimension,
            metric,
            quantizer: Arc::new(quantizer),
            pages: Vec::new(),
            len: 0,
            next_slot: 0,
        })
    }

    /// Fügt einen Vektor für `slot` ein (oder überschreibt ihn bei erneutem Aufruf).
    ///
    /// Prüft Dimension, NaN/Inf und den Slot-Abstand ([`MAX_SLOT_GAP`]), bevor Daten
    /// gespeichert werden. Eine von einem Snapshot geteilte Seite wird vorher kopiert.
    pub fn insert(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<()> {
        if vector.len() != self.dimension {
            return Err(VectorError::DimensionMismatch {
                expected: self.dimension,
                actual: vector.len(),
            });
        }
        validate_vector(vector)?;
        if slot.0 > self.next_slot.saturating_add(MAX_SLOT_GAP) {
            return Err(VectorError::InvalidInput(format!(
                "slot {} liegt mehr als {MAX_SLOT_GAP} hinter dem höchsten Slot {}",
                slot.0, self.next_slot
            )));
        }
        let (page_idx, off) =
            locate(slot.0).ok_or_else(|| VectorError::Index("ChunkSlot overflows usize".into()))?;
        let range = span(off, self.dimension)
            .ok_or_else(|| VectorError::Index("FlatIndex offset overflow".into()))?;
        let code = self.quantizer.quantize(vector)?;

        if page_idx >= self.pages.len() {
            self.pages.resize(page_idx.saturating_add(1), None);
        }
        let dimension = self.dimension;
        let entry = self
            .pages
            .get_mut(page_idx)
            .ok_or_else(|| VectorError::Index("FlatIndex page missing".into()))?;
        let page = Arc::make_mut(entry.get_or_insert_with(|| Arc::new(Page::new(dimension))));
        page.codes
            .get_mut(range.clone())
            .ok_or_else(|| VectorError::Index("FlatIndex code range out of bounds".into()))?
            .copy_from_slice(&code);
        page.raw
            .get_mut(range)
            .ok_or_else(|| VectorError::Index("FlatIndex raw range out of bounds".into()))?
            .copy_from_slice(vector);
        if !page.has(off) {
            page.present |= 1u128 << off;
            self.len = self.len.saturating_add(1);
        }
        self.next_slot = self.next_slot.max(slot.0.saturating_add(1));
        Ok(())
    }

    /// Anzahl gespeicherter Vektoren.
    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    /// `true`, wenn der Index leer ist.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Eins hinter dem höchsten belegten Slot (`0` bei leerem Index).
    #[inline]
    pub fn next_slot(&self) -> u32 {
        self.next_slot
    }

    /// Dimension der gespeicherten Vektoren.
    #[inline]
    pub fn dimension(&self) -> usize {
        self.dimension
    }

    /// Distanzmetrik dieses Index.
    #[inline]
    pub fn metric(&self) -> DistanceMetric {
        self.metric
    }

    #[inline]
    fn page_of(&self, slot: u32) -> Option<(&Page, usize)> {
        let (page_idx, off) = locate(slot)?;
        let page = self.pages.get(page_idx)?.as_deref()?;
        page.has(off).then_some((page, off))
    }

    /// Liefert den gespeicherten `f32`-Rohvektor für `slot`, falls vorhanden.
    #[inline]
    pub fn get_raw_vector(&self, slot: ChunkSlot) -> Option<&[f32]> {
        let (page, off) = self.page_of(slot.0)?;
        page.raw.get(span(off, self.dimension)?)
    }

    /// Belegte Slots ab `start` in aufsteigender Reihenfolge.
    pub fn slots_from(&self, start: u32) -> impl Iterator<Item = u32> + '_ {
        let first_page = locate(start).map_or(usize::MAX, |(page, _)| page);
        self.pages
            .iter()
            .enumerate()
            .skip(first_page)
            .filter_map(|(page_idx, page)| Some((page_idx, page.as_deref()?)))
            .flat_map(|(page_idx, page)| {
                (0..PAGE_SLOTS)
                    .filter(|&off| page.has(off))
                    .filter_map(move |off| {
                        let idx = page_idx.checked_mul(PAGE_SLOTS)?.checked_add(off)?;
                        let Ok(slot) = u32::try_from(idx) else {
                            return None;
                        };
                        Some(slot)
                    })
            })
            .filter(move |&slot| slot >= start)
    }

    /// Exakte Suche über alle erlaubten Slots in `allowed` (`I-VEC-1`, `I-VEC-2`, `I-VEC-3`).
    ///
    /// 1. Grobscan über SQ8-Codes für alle `slot ∈ allowed` → Top `max(2·k, 64)`.
    /// 2. Exaktes `f32`-Rescoring dieser Kandidaten.
    /// 3. Deterministische Sortierung nach `(distance, slot)`.
    pub fn search(
        &self,
        query: &[f32],
        k: usize,
        allowed: &RoaringBitmap,
    ) -> Result<Vec<(ChunkSlot, f32)>> {
        if query.len() != self.dimension {
            return Err(VectorError::DimensionMismatch {
                expected: self.dimension,
                actual: query.len(),
            });
        }
        validate_vector(query)?;

        if k == 0 || allowed.is_empty() || self.is_empty() {
            return Ok(Vec::new());
        }

        let q_code = self.quantizer.quantize(query)?;
        let rescore_k = k.saturating_mul(2).max(64);
        let mut heap: BinaryHeap<HeapCandidate> =
            BinaryHeap::with_capacity(rescore_k.saturating_add(1));

        for slot in allowed.iter() {
            if slot >= self.next_slot {
                // `RoaringBitmap` ist aufsteigend sortiert: größere Slots existieren hier nicht.
                break;
            }
            let Some((page, off)) = self.page_of(slot) else {
                continue;
            };
            let Some(code) = span(off, self.dimension).and_then(|r| page.codes.get(r)) else {
                continue;
            };

            let cand = HeapCandidate {
                distance: self.sq8_distance(&q_code, code)?,
                slot,
            };
            if heap.len() < rescore_k {
                heap.push(cand);
            } else if let Some(&worst) = heap.peek() {
                if cand < worst {
                    let _ = heap.pop();
                    heap.push(cand);
                }
            }
        }

        let mut candidates: Vec<(ChunkSlot, f32)> = Vec::with_capacity(heap.len());
        for cand in heap {
            let slot = ChunkSlot(cand.slot);
            if let Some(raw_vec) = self.get_raw_vector(slot) {
                candidates.push((slot, compute_distance_trusted(query, raw_vec, self.metric)?));
            }
        }

        candidates.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        candidates.truncate(k);
        Ok(candidates)
    }

    #[inline]
    fn sq8_distance(&self, a: &[u8], b: &[u8]) -> Result<f32> {
        match self.metric {
            DistanceMetric::Euclidean => {
                let d_sq = try_euclidean_distance_sq_u8(a, b)?;
                Ok(d_sq as f32)
            }
            DistanceMetric::DotProduct => {
                let dot = try_dot_product_u8(a, b)?;
                Ok(-(dot as f32))
            }
            DistanceMetric::Cosine => {
                let parts = try_cosine_similarity_parts_u8(a, b)?;
                let denom = ((parts.norm_a_sq as f32) * (parts.norm_b_sq as f32)).sqrt();
                if denom <= f32::EPSILON {
                    Ok(1.0)
                } else {
                    let sim = (parts.dot as f32) / denom;
                    Ok(1.0 - sim)
                }
            }
        }
    }
}
