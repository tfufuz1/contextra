// FILE-CONTEXT
// ZWECK: Segmentiertes HNSW ohne Voll-Rebuild (`B-359`, P05): max. 4 unveränderliche Segmente
//        (4k -> 8k -> 16k -> 32k) + `Sq8FlatTail` (<= 4.096) mit atomarem `Arc`-Snapshot-Austausch.
// INVARIANTEN: #![forbid(unsafe_code)], Zero-Panic, Leser sehen niemals halbfertige Stände,
//              deterministischer Merge `(distance.total_cmp, slot)`, kooperativer Abbruch alle
//              `DEADLINE_CHECK_STRIDE = 64` Schritte.

//! Segmentiertes HNSW (`B-359`) als Ersatz für den Voll-Rebuild ab Slot 0.
//!
//! Ein [`VectorViewSnapshot`] besteht aus höchstens [`MAX_SEGMENTS`] unveränderlichen
//! [`ImmutableHnswSegment`]s und einem [`FlatIndex`]-SQ8-Tail (≤ [`FLAT_TAIL_FLUSH_THRESHOLD`]).
//! Der Austausch eines Snapshots erfolgt über einen einzigen atomaren `Arc`-Tausch;
//! Leser erhalten immer einen vollständigen, unveränderlichen Stand.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use parking_lot::RwLock;
use roaring::RoaringBitmap;

use crate::build_pool::BuildExecutor;
#[cfg(test)]
use crate::build_pool::ScopedThreads;
use crate::distance::validate_and_norm_sq_checked;
use crate::error::{Result, VectorError};
use crate::flat::{FlatIndex, FlatScratch, Rescore, RescoreReader, DEFAULT_RESCORE_FACTOR};
use crate::hnsw::{HnswConfig, HnswIndex};
use crate::stop::{StopFn, StopGate};
use crate::types::{layer_rng, ChunkSlot, DistanceMetric};

/// Maximale Anzahl unveränderlicher HNSW-Segmente (`4k -> 8k -> 16k -> 32k`).
pub const MAX_SEGMENTS: usize = 4;

/// Obergrenze je unveränderlichem HNSW-Segment (`B-359`).
pub const MAX_HNSW_SEGMENT_VECTORS: usize = 32_768;

/// Fünftes Tier für Bestände > 4 × 32k = 131.072 Vektoren, damit `MAX_SEGMENTS`
/// auch bei 200k+ Vektoren strikt eingehalten wird (V-01).
pub const MAX_HNSW_TIER5_VECTORS: usize = 65_536;

/// Tombstone-Anteil ab dem ein einzelnes Segment zum Neubau markiert wird (V-01).
pub const SEGMENT_TOMBSTONE_REBUILD_RATIO: f32 = 0.10;

/// Flush-Schwelle des SQ8-Flat-Tails in ein neues Segment (`B-359`).
pub const FLAT_TAIL_FLUSH_THRESHOLD: usize = 4_096;

/// Empfohlene Batch-Größe für den ParlayANN-artigen Aufbau (`B-359`).
pub const PARLAY_BATCH_SIZE: usize = 512;

/// Geduldsschwelle bei der Graphsuche (`B-359`).
pub const SEARCH_PATIENCE: usize = 12;

/// Größen-Tier eines Segments (`4k → 8k → 16k → 32k`).
#[inline]
pub(crate) fn segment_tier(len: usize) -> usize {
    if len <= FLAT_TAIL_FLUSH_THRESHOLD {
        FLAT_TAIL_FLUSH_THRESHOLD
    } else if len <= FLAT_TAIL_FLUSH_THRESHOLD * 2 {
        FLAT_TAIL_FLUSH_THRESHOLD * 2
    } else if len <= FLAT_TAIL_FLUSH_THRESHOLD * 4 {
        FLAT_TAIL_FLUSH_THRESHOLD * 4
    } else {
        MAX_HNSW_SEGMENT_VECTORS
    }
}

/// Plant eine Merge-Operation ausschließlich für **benachbarte gleich große (gleiches Tier)**
/// Segmente unter Einhaltung von [`MAX_HNSW_SEGMENT_VECTORS`] (`B-359`).
///
/// Gibt `Some(idx)` zurück, wenn `sizes[idx]` und `sizes[idx + 1]` zusammengeführt werden
/// sollen, sonst `None`.
pub(crate) fn plan_adjacent_merge(sizes: &[usize]) -> Option<usize> {
    if sizes.len() < 2 {
        return None;
    }
    let mut i = sizes.len().saturating_sub(1);
    while i > 0 {
        let left_idx = i - 1;
        let (Some(&left), Some(&right)) = (sizes.get(left_idx), sizes.get(i)) else {
            break;
        };
        let combined = left.saturating_add(right);
        if segment_tier(left) == segment_tier(right) && combined <= MAX_HNSW_SEGMENT_VECTORS {
            return Some(left_idx);
        }
        i -= 1;
    }
    // Falls mehr als MAX_SEGMENTS vorhanden sind, zwei kleinste benachbarte Paare mergen:
    // bevorzugt bis MAX_HNSW_TIER5_VECTORS, sonst bedingungslos das kleinste Paar,
    // damit die Segmentzahl auch oberhalb von 131.072 Vektoren strikt begrenzt bleibt (V-01).
    if sizes.len() > MAX_SEGMENTS {
        let mut best_capped: Option<(usize, usize)> = None;
        let mut best_any: Option<(usize, usize)> = None;
        for left_idx in 0..sizes.len().saturating_sub(1) {
            if let (Some(&l), Some(&r)) = (sizes.get(left_idx), sizes.get(left_idx + 1)) {
                let sum = l.saturating_add(r);
                if sum <= MAX_HNSW_TIER5_VECTORS
                    && best_capped.is_none_or(|(_, best_sum)| sum < best_sum)
                {
                    best_capped = Some((left_idx, sum));
                }
                if best_any.is_none_or(|(_, best_sum)| sum < best_sum) {
                    best_any = Some((left_idx, sum));
                }
            }
        }
        return best_capped.or(best_any).map(|(idx, _)| idx);
    }
    None
}

#[cfg(test)]
thread_local! {
    /// Zählt je Thread die in neue Segmente eingefügten Knoten (Nachweis „kein Neuaufbau“).
    pub(crate) static BUILT_NODES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Graphparameter jedes Segments; der Cache lädt nur Segmente mit genau diesen.
pub(crate) fn segment_config(dim: usize, metric: DistanceMetric) -> HnswConfig {
    HnswConfig {
        dimension: dim,
        distance_metric: metric,
        m: 16,
        ef_construction: 128,
        ef_search: 64,
        ..HnswConfig::default()
    }
}

/// Unveränderliches HNSW-Segment für einen festen Slot-Bereich.
pub struct ImmutableHnswSegment {
    pub(crate) index: HnswIndex,
    pub(crate) len: usize,
    pub(crate) slot_min: u32,
    pub(crate) slot_max: u32,
}

impl ImmutableHnswSegment {
    /// Baut ein unveränderliches Segment deterministisch über `slots` aus `source`.
    ///
    /// Die Vektoren werden je Batch aus `source` geholt. Hält `source` keine `f32`
    /// (SQ8-only), teilt das Segment dessen Seiten und speichert selbst keine Vektoren.
    /// Nutzt die deterministische Batch-Parallelisierung (`insert_batch_sync`, `V-01`/`V-02`)
    /// auf `executor`; der Graph ist für jede Threadzahl bitgleich. `cancel` wird zwischen
    /// den Batches geprüft.
    pub(crate) fn build_on(
        source: &FlatIndex,
        seed: u64,
        slots: &[ChunkSlot],
        executor: &dyn BuildExecutor,
        cancel: Option<&AtomicBool>,
    ) -> Result<Self> {
        let (dim, metric) = (source.dimension(), source.metric());
        let cfg = segment_config(dim, metric);
        #[cfg(test)]
        BUILT_NODES.with(|n| n.set(n.get().saturating_add(slots.len())));
        let mut index = HnswIndex::try_new_with_rng(cfg, Arc::new(layer_rng(seed)))?;
        if !source.stores_raw() {
            index.set_source(source.clone())?;
        }
        let mut slot_min = u32::MAX;
        let mut slot_max = 0u32;
        for chunk in slots.chunks(PARLAY_BATCH_SIZE) {
            if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
                return Err(VectorError::Cancelled);
            }
            let mut batch = Vec::with_capacity(chunk.len());
            for &slot in chunk {
                slot_min = slot_min.min(slot.0);
                slot_max = slot_max.max(slot.0);
                let mut vector = Vec::new();
                if !source.vector_into(slot, &mut vector) {
                    return Err(VectorError::Index(format!(
                        "HNSW build: slot {} has no vector",
                        slot.0
                    )));
                }
                batch.push((slot, vector));
            }
            let inserted = index.insert_batch_sync(&batch, executor);
            for (_, vector) in &mut batch {
                zeroize::Zeroize::zeroize(vector);
            }
            inserted?;
        }
        let slot_min = if slots.is_empty() { 0 } else { slot_min };
        if !source.stores_raw() {
            let mut own = source.clone();
            own.restrict_to(slot_min, slot_max);
            index.set_source(own)?;
        }
        Ok(Self {
            index,
            len: slots.len(),
            slot_min,
            slot_max,
        })
    }

    /// [`Self::build_on`] mit eigenen Scope-Threads, ohne Abbruch.
    #[cfg(test)]
    pub(crate) fn build_with_budget(
        dim: usize,
        metric: DistanceMetric,
        seed: u64,
        entries: &[(ChunkSlot, Vec<f32>)],
        build_thread_budget: usize,
    ) -> Result<Self> {
        let executor = ScopedThreads(build_thread_budget);
        let mut source = FlatIndex::new(dim, metric)?;
        for (slot, vector) in entries {
            source.insert(*slot, vector)?;
        }
        let slots: Vec<ChunkSlot> = entries.iter().map(|(slot, _)| *slot).collect();
        Self::build_on(&source, seed, &slots, &executor, None)
    }

    /// Bequemer Wrapper mit `build_thread_budget = 1`.
    #[cfg(test)]
    pub(crate) fn build(
        dim: usize,
        metric: DistanceMetric,
        seed: u64,
        entries: &[(ChunkSlot, Vec<f32>)],
    ) -> Result<Self> {
        Self::build_with_budget(dim, metric, seed, entries, 1)
    }

    /// Nummeriert die Slot-Zuordnungen des Segments in-place um (O(n), keine Distanzberechnung, `V-01`).
    ///
    /// Wird intern von [`Self::remapped`] auf einer unabhängigen Kopie genutzt,
    /// damit geteilte `Arc`-Segmente niemals unter `&self` mutiert werden.
    pub(crate) fn remap_slots(&self, old_to_new: &[u32]) -> Result<()> {
        self.index.remap_slots(old_to_new)
    }

    /// Erzeugt ein neues, unabhängiges Segment mit umgeschlüsselten Slots (`B-359`).
    ///
    /// Geteilte `Arc`-Instanzen bleiben unverändert; entfernte Slots (`u32::MAX`)
    /// werden in der neuen Kopie über `remap_slots` mit `Zeroize` überschrieben.
    /// Ein SQ8-only-Segment liest danach aus `source`, dem bereits umgeschlüsselten Flat-Index.
    pub(crate) fn remapped(&self, old_to_new: &[u32], source: Option<&FlatIndex>) -> Result<Self> {
        let cloned_index = self.index.deep_clone()?;
        let cloned = Self {
            index: cloned_index,
            len: 0,
            slot_min: 0,
            slot_max: 0,
        };
        cloned.remap_slots(old_to_new)?;
        let (len, slot_min, slot_max) = cloned.index.active_slot_bounds();
        let mut index = cloned.index;
        if index.source().is_some() {
            let mut own = source
                .ok_or_else(|| VectorError::Index("remap without vector source".into()))?
                .clone();
            own.restrict_to(slot_min, slot_max);
            index.set_source(own)?;
        }
        Ok(Self {
            index,
            len,
            slot_min,
            slot_max,
        })
    }
}

/// Unveränderliche Gesamtsicht für Leser (`B-359`): höchstens [`MAX_SEGMENTS`] Segmente + Tail.
pub struct VectorViewSnapshot {
    pub(crate) segments: Vec<Arc<ImmutableHnswSegment>>,
    pub(crate) flat_tail: FlatIndex,
    pub(crate) metric: DistanceMetric,
    pub(crate) generation: u64,
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "wird in B-718 (contextra-engine) adoptiert")
)]
impl VectorViewSnapshot {
    /// Gesamtzahl aller Vektoren über Segmente + Tail.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "wird in B-718 (contextra-engine) adoptiert")
    )]
    pub(crate) fn total_len(&self) -> usize {
        self.segments
            .iter()
            .fold(self.flat_tail.len(), |acc, s| acc.saturating_add(s.len))
    }

    /// Erzeugt eine neue, unabhängige Gesamtsicht mit umgeschlüsselten Slots (`B-359`).
    ///
    /// Geteilte `Arc`-Segmente werden nicht mutiert; entfernte Slots (`u32::MAX`)
    /// werden in den neuen Segmentkopien mit `Zeroize` überschrieben und im Tail entfernt.
    pub(crate) fn remapped(&self, old_to_new: &[u32]) -> Result<Self> {
        let flat_tail = self.flat_tail.remapped(old_to_new)?;
        let mut segments = Vec::with_capacity(self.segments.len());
        for seg in &self.segments {
            let mapped = seg.remapped(old_to_new, Some(&flat_tail))?;
            if mapped.len > 0 {
                segments.push(Arc::new(mapped));
            }
        }
        Ok(Self {
            segments,
            flat_tail,
            metric: self.metric,
            generation: self.generation.saturating_add(1),
        })
    }

    /// Durchsucht alle Segmente + SQ8-Flat-Tail mit kooperativem Abbruch (`DEADLINE_CHECK_STRIDE = 64`)
    /// und kanonischem Merge `(distance.total_cmp, slot)`.
    pub(crate) fn search(
        &self,
        query: &[f32],
        k: usize,
        ef: usize,
        allowed: &RoaringBitmap,
        rescore: Option<&dyn RescoreReader>,
        stop: Option<StopFn<'_>>,
    ) -> Result<(Vec<(ChunkSlot, f32)>, bool)> {
        if k == 0 || allowed.is_empty() {
            return Ok((Vec::new(), false));
        }
        self.flat_tail.check_dimension(query)?;
        let valid = validate_and_norm_sq_checked(self.metric, query)?;
        let rescore = Rescore {
            reader: rescore,
            factor: DEFAULT_RESCORE_FACTOR,
            end_k: k,
        };
        let pool = rescore.pool(k);
        let mut gate = StopGate::new(stop);
        let mut merged: Vec<(ChunkSlot, f64)> = Vec::new();
        let mut halted = false;

        // 1. Segmente abfragen
        let pred = |s: ChunkSlot| allowed.contains(s.0);
        for seg in &self.segments {
            if stop.is_some_and(|s| (s.0)()) || gate.tick() {
                halted = true;
                break;
            }
            let hits = seg.index.search_acorn(valid, pool, ef.max(pool), &pred)?;
            merged.extend(hits.into_iter().map(|(slot, d)| (slot, f64::from(d))));
        }

        // 2. SQ8-Flat-Tail abfragen
        let mut scratch = FlatScratch::default();
        if !halted && !self.flat_tail.is_empty() {
            self.flat_tail
                .candidates_into(valid, pool, allowed, 0, None, &mut scratch)?;
            merged.extend_from_slice(&scratch.cands);
        }

        // 3. Kanonischer Merge (Distanz, Slot), Deduplizierung, gebündelte Nachbewertung
        let mut out = Vec::new();
        self.flat_tail
            .rank_into(valid, k, rescore, &mut scratch, &mut merged, &mut out)?;
        Ok((out, halted))
    }
}

/// Atomare Snapshot-Zelle für segmentiertes HNSW (`B-359`).
pub(crate) struct SegmentedHnswCell {
    current: RwLock<Arc<VectorViewSnapshot>>,
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "wird in B-718 (contextra-engine) adoptiert")
)]
impl SegmentedHnswCell {
    pub(crate) fn new(dim: usize, metric: DistanceMetric) -> Result<Self> {
        let flat_tail = FlatIndex::new_sq8_only(dim, metric)?;
        let snap = VectorViewSnapshot {
            segments: Vec::new(),
            flat_tail,
            metric,
            generation: 0,
        };
        Ok(Self {
            current: RwLock::new(Arc::new(snap)),
        })
    }

    /// Einziger atomarer `Arc`-Austausch bei der Veröffentlichung.
    pub(crate) fn publish(&self, next: VectorViewSnapshot) -> Arc<VectorViewSnapshot> {
        let arc = Arc::new(next);
        let mut guard = self.current.write();
        *guard = Arc::clone(&arc);
        arc
    }

    /// Leser holen genau einen unveränderlichen Snapshot-Zeiger.
    pub(crate) fn load(&self) -> Arc<VectorViewSnapshot> {
        Arc::clone(&self.current.read())
    }

    /// Erzeugt eine neue, unabhängige Zelle mit umgeschlüsselten Slots (`B-359`, `rekey_view`).
    ///
    /// Die Quellsicht bleibt vollständig unverändert; gleichzeitige Leser sehen
    /// weiterhin ausschließlich den alten Stand.
    pub(crate) fn remapped(&self, old_to_new: &[u32]) -> Result<Self> {
        let src = self.load();
        let next = src.remapped(old_to_new)?;
        Ok(Self {
            current: RwLock::new(Arc::new(next)),
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use std::thread;

    fn cluster_vec(cluster: usize, idx: usize, dim: usize) -> Vec<f32> {
        // Synthetisch strukturierte Testdaten (Mischung aus Clustern — kein reales Embedding).
        let mut v = vec![0.0f32; dim];
        let base = (cluster * 7) % dim;
        for (i, slot) in v.iter_mut().enumerate() {
            let offset = if i >= base && i < (base + 4).min(dim) {
                3.0
            } else {
                0.0
            };
            let noise = (((idx * 131 + i * 17 + cluster * 31) % 100) as f32 / 100.0 - 0.5) * 0.25;
            *slot = offset + noise;
        }
        v
    }

    #[test]
    fn segmented_snapshot_atomic_publish_und_concurrent_reads() {
        let dim = 32usize;
        let cell = Arc::new(SegmentedHnswCell::new(dim, DistanceMetric::Cosine).unwrap());
        let done = Arc::new(AtomicBool::new(false));

        let mut entries_a = Vec::new();
        for i in 0..64u32 {
            entries_a.push((ChunkSlot(i), cluster_vec((i % 4) as usize, i as usize, dim)));
        }
        let seg_a = Arc::new(
            ImmutableHnswSegment::build(dim, DistanceMetric::Cosine, 42, &entries_a).unwrap(),
        );

        let reader_cell = Arc::clone(&cell);
        let reader_done = Arc::clone(&done);
        let q = cluster_vec(0, 999, dim);
        let allowed: RoaringBitmap = (0..128u32).collect();
        let reader_allowed = allowed.clone();

        let reader = thread::spawn(move || {
            let mut prev_gen = 0u64;
            while !reader_done.load(Ordering::Relaxed) {
                let snap = reader_cell.load();
                assert!(
                    snap.generation >= prev_gen,
                    "Generation darf nicht zurückfallen"
                );
                prev_gen = snap.generation;
                if snap.generation >= 1 {
                    assert!(
                        !snap.segments.is_empty(),
                        "Veröffentlichter Stand muss Segmente zeigen"
                    );
                }
                let (hits, _) = snap.search(&q, 5, 32, &reader_allowed, None, None).unwrap();
                if snap.generation >= 1 {
                    assert!(!hits.is_empty());
                }
            }
        });

        let mut tail = FlatIndex::new_sq8_only(dim, DistanceMetric::Cosine).unwrap();
        for i in 64..96u32 {
            tail.insert(
                ChunkSlot(i),
                &cluster_vec((i % 4) as usize, i as usize, dim),
            )
            .unwrap();
        }
        cell.publish(VectorViewSnapshot {
            segments: vec![seg_a],
            flat_tail: tail,
            metric: DistanceMetric::Cosine,
            generation: 1,
        });

        let snap = cell.load();
        assert_eq!(snap.total_len(), 96);
        let (hits, halted) = snap
            .search(&cluster_vec(0, 0, dim), 10, 64, &allowed, None, None)
            .unwrap();
        assert!(!halted);
        assert_eq!(hits.len(), 10);
        // Synthetischer Cluster-0-Test: mindestens 8/10 Treffer stammen aus Cluster 0.
        let c0 = hits.iter().filter(|(s, _)| s.0 % 4 == 0).count();
        assert!(c0 >= 8, "cluster-0 purity zu niedrig: {c0}/10");

        done.store(true, Ordering::Relaxed);
        reader.join().unwrap();
    }

    #[test]
    fn remapped_bitgleich_nicht_mutierend_und_concurrent_sicher() {
        let dim = 32usize;
        let seg_entries: Vec<_> = (0..48u32)
            .map(|i| (ChunkSlot(i), cluster_vec((i % 4) as usize, i as usize, dim)))
            .collect();
        let seg = Arc::new(
            ImmutableHnswSegment::build(dim, DistanceMetric::Cosine, 1234, &seg_entries).unwrap(),
        );
        let mut tail = FlatIndex::new_sq8_only(dim, DistanceMetric::Cosine).unwrap();
        for i in 48..64u32 {
            tail.insert(
                ChunkSlot(i),
                &cluster_vec((i % 4) as usize, i as usize, dim),
            )
            .unwrap();
        }
        let cell = Arc::new(SegmentedHnswCell::new(dim, DistanceMetric::Cosine).unwrap());
        cell.publish(VectorViewSnapshot {
            segments: vec![seg],
            flat_tail: tail,
            metric: DistanceMetric::Cosine,
            generation: 1,
        });

        let query = cluster_vec(0, 777, dim);
        let allowed_all: RoaringBitmap = (0..64u32).collect();
        let (before_hits, _) = cell
            .load()
            .search(&query, 10, 64, &allowed_all, None, None)
            .unwrap();
        assert_eq!(before_hits.len(), 10);

        // Slot 0 (Segment) und Slot 52 (Tail) entfernen; alle anderen um +100 verschieben.
        let removed_seg = 0u32;
        let removed_tail = 52u32;
        let mut map = vec![u32::MAX; 64];
        for (old, dst) in map.iter_mut().enumerate() {
            let old_u32 = old as u32;
            if old_u32 != removed_seg && old_u32 != removed_tail {
                *dst = old_u32 + 100;
            }
        }

        // Gleichzeitiger Leser auf der alten Sicht darf keinerlei Remap-Auswirkungen sehen.
        let done = Arc::new(AtomicBool::new(false));
        let reader_cell = Arc::clone(&cell);
        let reader_done = Arc::clone(&done);
        let reader_q = query.clone();
        let reader_allowed = allowed_all.clone();
        let reader_expected = before_hits.clone();
        let reader = thread::spawn(move || {
            while !reader_done.load(Ordering::Relaxed) {
                let snap = reader_cell.load();
                let (got, _) = snap
                    .search(&reader_q, 10, 64, &reader_allowed, None, None)
                    .unwrap();
                assert_eq!(got, reader_expected, "alte Sicht wurde mutiert!");
                assert_eq!(snap.total_len(), 64);
            }
        });

        let remapped_cell = cell.remapped(&map).unwrap();
        let new_snap = remapped_cell.load();
        assert_eq!(new_snap.total_len(), 62);

        // Alle neuen Slots + alte entfernte Slots erlauben, um sicherzustellen, dass
        // entfernte Slots nirgends mehr auftauchen.
        let mut allowed_new: RoaringBitmap = (100..164u32).collect();
        allowed_new.insert(removed_seg);
        allowed_new.insert(removed_tail);
        let (after_hits, _) = new_snap
            .search(&query, 10, 64, &allowed_new, None, None)
            .unwrap();
        assert!(
            after_hits
                .iter()
                .all(|(s, _)| s.0 != removed_seg && s.0 != removed_tail && s.0 >= 100),
            "entfernte oder alte Slots in remapped gefunden: {after_hits:?}"
        );

        // Reines Umbenennen (ohne Löschung) muss bis auf die Slot-Abbildung bit-identisch sein.
        let shift_only: Vec<u32> = (0..64u32).map(|i| i + 200).collect();
        let shifted_cell = cell.remapped(&shift_only).unwrap();
        let allowed_shifted: RoaringBitmap = (200..264u32).collect();
        let (shifted_hits, _) = shifted_cell
            .load()
            .search(&query, 10, 64, &allowed_shifted, None, None)
            .unwrap();
        let expected_shifted: Vec<(ChunkSlot, u32)> = before_hits
            .iter()
            .map(|(s, d)| (ChunkSlot(s.0 + 200), d.to_bits()))
            .collect();
        let actual_shifted: Vec<(ChunkSlot, u32)> = shifted_hits
            .iter()
            .map(|(s, d)| (*s, d.to_bits()))
            .collect();
        assert_eq!(
            actual_shifted, expected_shifted,
            "Suchergebnisse nach remapped nicht bit-identisch bis auf Slot-Abbildung"
        );

        // Quellsicht bleibt unverändert.
        let (after_src_hits, _) = cell
            .load()
            .search(&query, 10, 64, &allowed_all, None, None)
            .unwrap();
        assert_eq!(after_src_hits, before_hits);

        done.store(true, Ordering::Relaxed);
        reader.join().unwrap();
    }

    #[test]
    fn segmented_hnsw_cooperative_stop() {
        let dim = 16usize;
        let entries: Vec<_> = (0..32u32)
            .map(|i| (ChunkSlot(i), cluster_vec((i % 2) as usize, i as usize, dim)))
            .collect();
        let seg = Arc::new(
            ImmutableHnswSegment::build(dim, DistanceMetric::Cosine, 7, &entries).unwrap(),
        );
        let snap = VectorViewSnapshot {
            segments: vec![seg],
            flat_tail: FlatIndex::new_sq8_only(dim, DistanceMetric::Cosine).unwrap(),
            metric: DistanceMetric::Cosine,
            generation: 1,
        };
        let allowed: RoaringBitmap = (0..32u32).collect();
        let stop = || true;
        let (_, halted) = snap
            .search(
                &cluster_vec(0, 1, dim),
                5,
                32,
                &allowed,
                None,
                Some(StopFn(&stop)),
            )
            .unwrap();
        assert!(halted);
    }

    #[test]
    fn merge_politik_nur_benachbarte_gleiche_tiers() {
        // 4k + 4k -> Merge bei Index 0
        assert_eq!(plan_adjacent_merge(&[4_096, 4_096]), Some(0));
        // 8k + 4k -> unterschiedliche Tiers, <= MAX_SEGMENTS -> kein Merge
        assert_eq!(plan_adjacent_merge(&[8_192, 4_096]), None);
        // 16k + 8k + 4k + 4k -> rechtes Paar 4k+4k bei Index 2
        assert_eq!(plan_adjacent_merge(&[16_384, 8_192, 4_096, 4_096]), Some(2));
        // 32k + 32k -> übersteigt MAX_HNSW_SEGMENT_VECTORS -> kein Merge
        assert_eq!(plan_adjacent_merge(&[32_768, 32_768]), None);
        // 5 Segmente (> MAX_SEGMENTS) -> erzwingt Merge des kleinsten benachbarten Paars
        assert_eq!(
            plan_adjacent_merge(&[16_384, 8_192, 4_096, 2_048, 1_024]),
            Some(3)
        );
        // Echter Merge zweier benachbarter Segmente mit Budget 2 (ohne eigenen Pool)
        let left = synthetic_gaussian_clusters(16, 16, 2, 1);
        let right: Vec<_> = synthetic_gaussian_clusters(16, 16, 2, 2)
            .into_iter()
            .map(|(s, v)| (ChunkSlot(s.0 + 16), v))
            .collect();
        let combined = [left, right].concat();
        let merged =
            ImmutableHnswSegment::build_with_budget(16, DistanceMetric::Cosine, 99, &combined, 2)
                .unwrap();
        assert_eq!(merged.len, 32);
    }

    #[test]
    fn batch_build_bitgleich_fuer_threads_1_2_8() {
        let dim = 32usize;
        let entries = synthetic_gaussian_clusters(256, dim, 8, 0xB47C_1280);
        let seg_1 =
            ImmutableHnswSegment::build_with_budget(dim, DistanceMetric::Cosine, 77, &entries, 1)
                .unwrap();
        let seg_2 =
            ImmutableHnswSegment::build_with_budget(dim, DistanceMetric::Cosine, 77, &entries, 2)
                .unwrap();
        let seg_8 =
            ImmutableHnswSegment::build_with_budget(dim, DistanceMetric::Cosine, 77, &entries, 8)
                .unwrap();
        let snap_1 = seg_1.index.debug_adjacency_snapshot(16);
        let snap_2 = seg_2.index.debug_adjacency_snapshot(16);
        let snap_8 = seg_8.index.debug_adjacency_snapshot(16);
        assert_eq!(snap_1, snap_2, "Threadzahl 1 vs. 2 nicht bitgleich");
        assert_eq!(snap_1, snap_8, "Threadzahl 1 vs. 8 nicht bitgleich");
    }

    #[test]
    fn segment_anzahl_bleibt_bei_200k_vektoren_begrenzt() {
        let mut sizes = Vec::new();
        let mut total = 0usize;
        while total < 200_000 {
            sizes.push(FLAT_TAIL_FLUSH_THRESHOLD);
            total += FLAT_TAIL_FLUSH_THRESHOLD;
            while let Some(idx) = plan_adjacent_merge(&sizes) {
                let sum = sizes[idx] + sizes[idx + 1];
                sizes.splice(idx..=idx + 1, [sum]);
            }
            assert!(
                sizes.len() <= MAX_SEGMENTS,
                "Segmentzahl {} überschritt MAX_SEGMENTS={MAX_SEGMENTS} bei {total} Vektoren: {sizes:?}",
                sizes.len()
            );
        }
        assert_eq!(sizes.iter().sum::<usize>(), total);
    }

    fn lcg(seed: &mut u64) -> f64 {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((*seed >> 11) as f64) / ((1u64 << 53) as f64)
    }

    fn synthetic_gaussian_clusters(
        n: usize,
        dim: usize,
        clusters: usize,
        seed_init: u64,
    ) -> Vec<(ChunkSlot, Vec<f32>)> {
        let mut seed = seed_init;
        let mut centers = Vec::with_capacity(clusters);
        for _ in 0..clusters {
            let mut c: Vec<f32> = (0..dim)
                .map(|_| (lcg(&mut seed) * 2.0 - 1.0) as f32)
                .collect();
            let norm = c.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
            for x in &mut c {
                *x /= norm;
            }
            centers.push(c);
        }
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let c = &centers[i % clusters];
            let mut v = Vec::with_capacity(dim);
            for &cj in c {
                // Box-Muller (synthetisch Gauß-Cluster um Zentrum)
                let u1 = lcg(&mut seed).max(1e-9);
                let u2 = lcg(&mut seed);
                let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
                v.push(cj + (z * 0.12) as f32);
            }
            out.push((ChunkSlot(i as u32), v));
        }
        out
    }

    /// Synthetisch strukturierter Recall-Test (Gauß-Cluster, Ground Truth über exakten Flat-Scan).
    /// Echte Embeddings sind offline nicht beschaffbar (`INV-EGRESS-1`) → dort „Ungeprüft“.
    #[test]
    fn segmented_hnsw_recall_synthetisch_strukturiert() {
        let dim = 64usize;
        let n = 512usize;
        let entries = synthetic_gaussian_clusters(n, dim, 12, 0xC21_BEEF);
        let seg0 = Arc::new(
            ImmutableHnswSegment::build_with_budget(
                dim,
                DistanceMetric::Cosine,
                11,
                &entries[..256],
                2,
            )
            .unwrap(),
        );
        let seg1 = Arc::new(
            ImmutableHnswSegment::build_with_budget(
                dim,
                DistanceMetric::Cosine,
                22,
                &entries[256..],
                2,
            )
            .unwrap(),
        );
        let mut exact_flat = FlatIndex::new(dim, DistanceMetric::Cosine).unwrap();
        for (slot, v) in &entries {
            exact_flat.insert(*slot, v).unwrap();
        }
        let snap = VectorViewSnapshot {
            segments: vec![seg0, seg1],
            flat_tail: FlatIndex::new_sq8_only(dim, DistanceMetric::Cosine).unwrap(),
            metric: DistanceMetric::Cosine,
            generation: 1,
        };
        let allowed: RoaringBitmap = (0..n as u32).collect();
        let k = 10usize;
        let queries = 40usize;
        let mut total_hits = 0usize;
        for q_idx in (0..n).step_by(n / queries).take(queries) {
            let q = &entries[q_idx].1;
            let truth = exact_flat.search(q, k, &allowed).unwrap();
            let (got, _) = snap.search(q, k, 128, &allowed, None, None).unwrap();
            let truth_set: std::collections::BTreeSet<u32> =
                truth.iter().map(|(s, _)| s.0).collect();
            total_hits += got.iter().filter(|(s, _)| truth_set.contains(&s.0)).count();
        }
        let recall = total_hits as f64 / (queries * k) as f64;
        assert!(
            recall >= 0.95,
            "synthetischer Recall@10 zu niedrig: {recall:.4} (< 0.95)"
        );
    }

    #[test]
    #[ignore = "Langlauf-Set: Phase 2 Messung M-C2 (30k x 384d)"]
    fn settle_30k_unter_10s() {
        let dim = 384usize;
        let n = 30_000usize;
        let entries = synthetic_gaussian_clusters(n, dim, 32, 0x030C_0384);
        #[expect(
            clippy::disallowed_methods,
            reason = "Langlauf-Wandzeitmessung im ignorierten Bench-Test"
        )]
        let start = std::time::Instant::now();
        let mut segments = Vec::new();
        let mut offset = 0usize;
        for tier in [16_384usize, 8_192, 4_096] {
            let end = (offset + tier).min(n);
            if end > offset {
                let seg = ImmutableHnswSegment::build_with_budget(
                    dim,
                    DistanceMetric::Cosine,
                    (offset as u64) + 1,
                    &entries[offset..end],
                    4,
                )
                .unwrap();
                segments.push(Arc::new(seg));
                offset = end;
            }
        }
        let mut tail = FlatIndex::new_sq8_only(dim, DistanceMetric::Cosine).unwrap();
        for (slot, v) in &entries[offset..] {
            tail.insert(*slot, v).unwrap();
        }
        let elapsed = start.elapsed();
        eprintln!(
            "settle_30k_unter_10s: {n} x {dim}d in {:.2}s ({} segs + tail {})",
            elapsed.as_secs_f64(),
            segments.len(),
            tail.len()
        );
        assert!(
            elapsed.as_secs_f64() <= 10.0,
            "settle_30k_unter_10s verfehlt: {:.2}s > 10.0s",
            elapsed.as_secs_f64()
        );
    }
}
