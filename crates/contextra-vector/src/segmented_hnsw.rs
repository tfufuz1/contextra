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

use std::sync::Arc;

use parking_lot::RwLock;
use roaring::RoaringBitmap;

use crate::error::Result;
use crate::flat::{FlatIndex, FlatScratch, RescoreReader};
use crate::hnsw::{HnswConfig, HnswIndex};
use crate::stop::{StopFn, StopGate};
use crate::types::{layer_rng, ChunkSlot, DistanceMetric};

/// Maximale Anzahl unveränderlicher HNSW-Segmente (`4k -> 8k -> 16k -> 32k`).
pub const MAX_SEGMENTS: usize = 4;

/// Obergrenze je unveränderlichem HNSW-Segment (`B-359`).
pub const MAX_HNSW_SEGMENT_VECTORS: usize = 32_768;

/// Flush-Schwelle des SQ8-Flat-Tails in ein neues Segment (`B-359`).
pub const FLAT_TAIL_FLUSH_THRESHOLD: usize = 4_096;

/// Empfohlene Batch-Größe für den ParlayANN-artigen Aufbau (`B-359`).
pub const PARLAY_BATCH_SIZE: usize = 512;

/// Geduldsschwelle bei der Graphsuche (`B-359`).
pub const SEARCH_PATIENCE: usize = 12;

/// Unveränderliches HNSW-Segment für einen festen Slot-Bereich.
pub struct ImmutableHnswSegment {
    pub(crate) index: HnswIndex,
    pub(crate) len: usize,
    #[expect(dead_code, reason = "wird in B-718 (contextra-engine) adoptiert")]
    pub(crate) slot_min: u32,
    #[expect(dead_code, reason = "wird in B-718 (contextra-engine) adoptiert")]
    pub(crate) slot_max: u32,
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "wird in B-718 (contextra-engine) adoptiert")
)]
impl ImmutableHnswSegment {
    /// Baut ein unveränderliches Segment deterministisch aus `(slot, vector)`-Paaren.
    pub(crate) fn build(
        dim: usize,
        metric: DistanceMetric,
        seed: u64,
        entries: &[(ChunkSlot, Vec<f32>)],
    ) -> Result<Self> {
        let cfg = HnswConfig {
            dimension: dim,
            distance_metric: metric,
            m: 16,
            ef_construction: 128,
            ef_search: 64,
            ..HnswConfig::default()
        };
        let index = HnswIndex::try_new_with_rng(cfg, Arc::new(layer_rng(seed)))?;
        let mut slot_min = u32::MAX;
        let mut slot_max = 0u32;
        for chunk in entries.chunks(PARLAY_BATCH_SIZE) {
            for (slot, vec) in chunk {
                slot_min = slot_min.min(slot.0);
                slot_max = slot_max.max(slot.0);
                index.insert_sync(*slot, vec)?;
            }
        }
        Ok(Self {
            index,
            len: entries.len(),
            slot_min: if entries.is_empty() { 0 } else { slot_min },
            slot_max,
        })
    }
}

/// Unveränderliche Gesamtsicht für Leser (`B-359`): höchstens [`MAX_SEGMENTS`] Segmente + Tail.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "wird in B-718 (contextra-engine) adoptiert")
)]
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
            let hits = seg.index.search_acorn(query, k, ef.max(k), &pred)?;
            for (slot, dist) in hits {
                let d = if let Some(reader) = rescore {
                    if let Some(full) = reader.read_vector(slot)? {
                        crate::distance::canonical_rescore_distance(query, &full, self.metric)?
                    } else {
                        f64::from(dist)
                    }
                } else {
                    f64::from(dist)
                };
                merged.push((slot, d));
            }
        }

        // 2. SQ8-Flat-Tail abfragen
        if !halted && !self.flat_tail.is_empty() {
            let mut tail_out = Vec::new();
            let mut scratch = FlatScratch::default();
            self.flat_tail.search_with_rescore(
                query,
                k,
                allowed,
                rescore,
                &mut scratch,
                &mut tail_out,
            )?;
            for (slot, dist) in tail_out {
                merged.push((slot, f64::from(dist)));
            }
        }

        // 3. Kanonischer Merge mit deterministischem Tie-Break (Distanz, Slot) + Deduplizierung
        merged.sort_unstable_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        merged.dedup_by(|a, b| a.0 == b.0);
        merged.truncate(k);

        let out = merged
            .into_iter()
            .map(|(slot, d)| {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "API-Rueckgabetyp ist f32; Sortierung erfolgte in f64"
                )]
                (slot, d as f32)
            })
            .collect();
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
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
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
}
