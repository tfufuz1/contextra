//! Exakter Flat-Scan über SQ8-Codes mit `f32`-Rescoring als Grundpfad (SPEC §8.3, `D-70`).
//!
//! Bis `flat_threshold` Vektoren je Collection gibt es keinen HNSW-Graphen:
//! `FlatIndex` durchsucht alle erlaubten Slots (`allowed: &RoaringBitmap`) exakt
//! über 8-Bit-quantisierte Codes (SQ8) und berechnet für die Top `max(2·k, 64)`
//! Kandidaten die exakte `f32`-Distanz nach.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use roaring::RoaringBitmap;

use crate::distance::{
    compute_distance_trusted, try_cosine_similarity_parts_u8, try_dot_product_u8,
    try_euclidean_distance_sq_u8, validate_vector,
};
use crate::error::{Result, VectorError};
use crate::quantize::ScalarQuantizer;
use crate::types::{ChunkSlot, DistanceMetric};

/// Leer-Sentinel in der dichten Slot-Tabelle (`slot_to_pos`).
const EMPTY_POS: u32 = u32::MAX;

/// Kompakte 8-Bit-quantisierte Vektoren (SQ8) in einem zusammenhängenden Puffer.
#[derive(Debug, Clone)]
pub struct Sq8Codes {
    dimension: usize,
    quantizer: ScalarQuantizer,
    /// Zusammenhängender Puffer: Position `pos` liegt bei `pos * dimension .. (pos + 1) * dimension`.
    codes: Vec<u8>,
    /// Anzahl gespeicherter Vektoren.
    count: usize,
}

impl Sq8Codes {
    /// Erzeugt einen neuen SQ8-Code-Speicher mit Standardbereich `[-1.0, 1.0]`
    /// (geeignet für L2-normalisierte Embeddings).
    pub fn new(dimension: usize) -> Result<Self> {
        if dimension == 0 {
            return Err(VectorError::InvalidInput(
                "FlatIndex dimension must be greater than 0".into(),
            ));
        }
        let low = vec![-1.0f32; dimension];
        let high = vec![1.0f32; dimension];
        let samples: [&[f32]; 2] = [&low, &high];
        let quantizer = ScalarQuantizer::try_train(&samples, dimension)?;
        Ok(Self {
            dimension,
            quantizer,
            codes: Vec::new(),
            count: 0,
        })
    }

    /// Erzeugt einen SQ8-Code-Speicher mit einem bereits kalibrierten `ScalarQuantizer`.
    pub fn with_quantizer(dimension: usize, quantizer: ScalarQuantizer) -> Result<Self> {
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
            quantizer,
            codes: Vec::new(),
            count: 0,
        })
    }

    /// Quantisiert `vector` und hängt den SQ8-Code hinten an. Gibt die neue Position zurück.
    pub fn push(&mut self, vector: &[f32]) -> Result<usize> {
        let code = self.quantizer.quantize(vector)?;
        let pos = self.count;
        self.codes.extend_from_slice(&code);
        self.count = self.count.saturating_add(1);
        Ok(pos)
    }

    /// Überschreibt den SQ8-Code an einer bestehenden Position `pos`.
    pub fn set(&mut self, pos: usize, vector: &[f32]) -> Result<()> {
        let code = self.quantizer.quantize(vector)?;
        let start = pos
            .checked_mul(self.dimension)
            .ok_or_else(|| VectorError::Index("Sq8Codes offset overflow".into()))?;
        let end = start
            .checked_add(self.dimension)
            .ok_or_else(|| VectorError::Index("Sq8Codes offset overflow".into()))?;
        let slice = self
            .codes
            .get_mut(start..end)
            .ok_or_else(|| VectorError::Index("Sq8Codes position out of bounds".into()))?;
        slice.copy_from_slice(&code);
        Ok(())
    }

    /// Liefert den SQ8-Code an Position `pos`.
    #[inline]
    pub fn get(&self, pos: usize) -> Option<&[u8]> {
        let start = pos.checked_mul(self.dimension)?;
        let end = start.checked_add(self.dimension)?;
        self.codes.get(start..end)
    }

    /// Quantisiert einen Anfragevektor mit demselben Quantisierer.
    #[inline]
    pub fn quantize_query(&self, query: &[f32]) -> Result<Vec<u8>> {
        self.quantizer.quantize(query)
    }

    /// Anzahl gespeicherter Codes.
    #[inline]
    pub fn len(&self) -> usize {
        self.count
    }

    /// `true`, wenn keine Codes gespeichert sind.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Dimension der gespeicherten Vektoren.
    #[inline]
    pub fn dimension(&self) -> usize {
        self.dimension
    }
}

/// Roh-`f32`-Vektorspeicher für das exakte Rescoring (im RAM oder per `mmap`).
#[derive(Debug, Clone)]
pub struct MmapF32 {
    dimension: usize,
    data: Vec<f32>,
    count: usize,
}

impl MmapF32 {
    /// Erzeugt einen neuen Roh-`f32`-Speicher im RAM.
    pub fn new(dimension: usize) -> Result<Self> {
        if dimension == 0 {
            return Err(VectorError::InvalidInput(
                "MmapF32 dimension must be greater than 0".into(),
            ));
        }
        Ok(Self {
            dimension,
            data: Vec::new(),
            count: 0,
        })
    }

    /// Hängt einen validierten `f32`-Vektor an und liefert seine Position.
    pub fn push(&mut self, vector: &[f32]) -> Result<usize> {
        if vector.len() != self.dimension {
            return Err(VectorError::DimensionMismatch {
                expected: self.dimension,
                actual: vector.len(),
            });
        }
        let pos = self.count;
        self.data.extend_from_slice(vector);
        self.count = self.count.saturating_add(1);
        Ok(pos)
    }

    /// Überschreibt den `f32`-Vektor an Position `pos`.
    pub fn set(&mut self, pos: usize, vector: &[f32]) -> Result<()> {
        if vector.len() != self.dimension {
            return Err(VectorError::DimensionMismatch {
                expected: self.dimension,
                actual: vector.len(),
            });
        }
        let start = pos
            .checked_mul(self.dimension)
            .ok_or_else(|| VectorError::Index("MmapF32 offset overflow".into()))?;
        let end = start
            .checked_add(self.dimension)
            .ok_or_else(|| VectorError::Index("MmapF32 offset overflow".into()))?;
        let slice = self
            .data
            .get_mut(start..end)
            .ok_or_else(|| VectorError::Index("MmapF32 position out of bounds".into()))?;
        slice.copy_from_slice(vector);
        Ok(())
    }

    /// Liefert den `f32`-Vektor an Position `pos`.
    #[inline]
    pub fn get(&self, pos: usize) -> Option<&[f32]> {
        let start = pos.checked_mul(self.dimension)?;
        let end = start.checked_add(self.dimension)?;
        self.data.get(start..end)
    }
}

/// Max-Heap-Eintrag für die begrenzte Top-`rescore_k`-Vorauswahl.
#[derive(Debug, Clone, Copy)]
struct HeapCandidate {
    distance: f32,
    slot: u32,
    pos: usize,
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

/// Exakter Flat-Index über SQ8-Codes mit optionalem `f32`-Rescoring (SPEC §8.3).
#[derive(Debug, Clone)]
pub struct FlatIndex {
    /// SQ8-quantisierte Codes für schnellen Grobscan.
    pub codes: Sq8Codes,
    /// Optionale `f32`-Rohvektoren für exaktes Rescoring der Top `max(2·k, 64)`.
    pub raw: Option<MmapF32>,
    metric: DistanceMetric,
    /// Dichte Abbildung `slot.0 -> Position` in `codes`/`raw` (`EMPTY_POS` = unbelegt).
    slot_to_pos: Vec<u32>,
}

impl FlatIndex {
    /// Erzeugt einen neuen `FlatIndex` mit SQ8-Codes und `f32`-Rescoring.
    pub fn new(dimension: usize, metric: DistanceMetric) -> Result<Self> {
        Ok(Self {
            codes: Sq8Codes::new(dimension)?,
            raw: Some(MmapF32::new(dimension)?),
            metric,
            slot_to_pos: Vec::new(),
        })
    }

    /// Erzeugt einen `FlatIndex` mit vorgegebenem `ScalarQuantizer`.
    pub fn with_quantizer(
        dimension: usize,
        metric: DistanceMetric,
        quantizer: ScalarQuantizer,
    ) -> Result<Self> {
        Ok(Self {
            codes: Sq8Codes::with_quantizer(dimension, quantizer)?,
            raw: Some(MmapF32::new(dimension)?),
            metric,
            slot_to_pos: Vec::new(),
        })
    }

    /// Fügt einen Vektor für `slot` ein (oder überschreibt ihn bei erneutem Aufruf).
    ///
    /// Prüft Dimension und NaN/Inf (`InvalidInput`), bevor Daten gespeichert werden.
    pub fn insert(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<()> {
        if vector.len() != self.codes.dimension() {
            return Err(VectorError::DimensionMismatch {
                expected: self.codes.dimension(),
                actual: vector.len(),
            });
        }
        validate_vector(vector)?;

        let slot_idx = usize::try_from(slot.0)
            .map_err(|_| VectorError::Index("ChunkSlot overflows usize".into()))?;

        if let Some(&existing_pos) = self.slot_to_pos.get(slot_idx) {
            if existing_pos != EMPTY_POS {
                let pos = usize::try_from(existing_pos)
                    .map_err(|_| VectorError::Index("Position overflows usize".into()))?;
                self.codes.set(pos, vector)?;
                if let Some(ref mut raw) = self.raw {
                    raw.set(pos, vector)?;
                }
                return Ok(());
            }
        }

        let pos = self.codes.push(vector)?;
        if let Some(ref mut raw) = self.raw {
            let raw_pos = raw.push(vector)?;
            if raw_pos != pos {
                return Err(VectorError::Index(
                    "FlatIndex codes and raw storage out of sync".into(),
                ));
            }
        }

        let pos_u32 = u32::try_from(pos)
            .map_err(|_| VectorError::Index("FlatIndex capacity exceeds u32::MAX".into()))?;
        if slot_idx >= self.slot_to_pos.len() {
            self.slot_to_pos
                .resize(slot_idx.saturating_add(1), EMPTY_POS);
        }
        if let Some(entry) = self.slot_to_pos.get_mut(slot_idx) {
            *entry = pos_u32;
        }
        Ok(())
    }

    /// Anzahl gespeicherter Vektoren.
    #[inline]
    pub fn len(&self) -> usize {
        self.codes.len()
    }

    /// `true`, wenn der Index leer ist.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.codes.is_empty()
    }

    /// Dimension der gespeicherten Vektoren.
    #[inline]
    pub fn dimension(&self) -> usize {
        self.codes.dimension()
    }

    /// Distanzmetrik dieses Index.
    #[inline]
    pub fn metric(&self) -> DistanceMetric {
        self.metric
    }

    /// Liefert den gespeicherten `f32`-Rohvektor für `slot`, falls vorhanden.
    #[inline]
    pub fn get_raw_vector(&self, slot: ChunkSlot) -> Option<&[f32]> {
        let Ok(slot_idx) = usize::try_from(slot.0) else {
            return None;
        };
        let &pos_u32 = self.slot_to_pos.get(slot_idx)?;
        if pos_u32 == EMPTY_POS {
            return None;
        }
        let Ok(pos) = usize::try_from(pos_u32) else {
            return None;
        };
        self.raw.as_ref()?.get(pos)
    }

    /// Exakte Suche über alle erlaubten Slots in `allowed` (`I-VEC-1`, `I-VEC-2`, `I-VEC-3`).
    ///
    /// 1. Grobscan über SQ8-Codes für alle `slot ∈ allowed` → Top `max(2·k, 64)`.
    /// 2. Falls `raw` vorhanden: exaktes `f32`-Rescoring dieser Kandidaten.
    /// 3. Deterministische Sortierung nach `(distance, slot)`.
    pub fn search(
        &self,
        query: &[f32],
        k: usize,
        allowed: &RoaringBitmap,
    ) -> Result<Vec<(ChunkSlot, f32)>> {
        if query.len() != self.codes.dimension() {
            return Err(VectorError::DimensionMismatch {
                expected: self.codes.dimension(),
                actual: query.len(),
            });
        }
        validate_vector(query)?;

        if k == 0 || allowed.is_empty() || self.is_empty() {
            return Ok(Vec::new());
        }

        let q_code = self.codes.quantize_query(query)?;
        let rescore_k = k.saturating_mul(2).max(64);
        let mut heap: BinaryHeap<HeapCandidate> =
            BinaryHeap::with_capacity(rescore_k.saturating_add(1));

        for slot in allowed.iter() {
            let Ok(slot_idx) = usize::try_from(slot) else {
                continue;
            };
            let Some(&pos_u32) = self.slot_to_pos.get(slot_idx) else {
                // `RoaringBitmap` ist aufsteigend sortiert: größere Slots existieren hier nicht.
                break;
            };
            if pos_u32 == EMPTY_POS {
                continue;
            }
            let Ok(pos) = usize::try_from(pos_u32) else {
                continue;
            };
            let Some(code) = self.codes.get(pos) else {
                continue;
            };

            let approx_dist = self.sq8_distance(&q_code, code)?;
            let cand = HeapCandidate {
                distance: approx_dist,
                slot,
                pos,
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
        if let Some(ref raw) = self.raw {
            for cand in heap {
                if let Some(raw_vec) = raw.get(cand.pos) {
                    let exact_dist = compute_distance_trusted(query, raw_vec, self.metric)?;
                    candidates.push((ChunkSlot(cand.slot), exact_dist));
                }
            }
        } else {
            for cand in heap {
                candidates.push((ChunkSlot(cand.slot), cand.distance));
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
