//! Unveränderliche HNSW-Segmente (`B-359`) statt Voll-Rebuild ab Slot 0.
//!
//! `VectorWriter` hält höchstens [`MAX_SEGMENTS`] [`ImmutableHnswSegment`]s und darüber den
//! Flat-Tail; veröffentlicht wird der ganze Stand über `PublishCell`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use roaring::RoaringBitmap;

use crate::build_pool::BuildExecutor;
#[cfg(test)]
use crate::build_pool::ScopedThreads;
use crate::error::{Result, VectorError};
use crate::flat::FlatIndex;
use crate::hnsw::{HnswConfig, HnswIndex};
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
        // Parität mit der hnswlib-Referenz des Recall-Gates (`tests/hnsw_recall_probe.rs`).
        ef_construction: 200,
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

    /// Zurückgezogene Slots, die dieses Segment noch als Knoten trägt. Bereits beim Bau
    /// ausgelassene Slots seines Bereichs zählen nicht.
    pub(crate) fn retired_nodes(&self, retired: &RoaringBitmap) -> usize {
        self.index
            .contained_slots(retired.range(self.slot_min..=self.slot_max))
    }

    /// Erzeugt ein neues, unabhängiges Segment mit umgeschlüsselten Slots (`B-359`).
    ///
    /// Geteilte `Arc`-Instanzen bleiben unverändert; entfernte Slots (`u32::MAX`)
    /// werden in der neuen Kopie über `HnswIndex::remap_slots` mit `Zeroize` überschrieben.
    /// Ein SQ8-only-Segment liest danach aus `source`, dem bereits umgeschlüsselten Flat-Index.
    pub(crate) fn remapped(&self, old_to_new: &[u32], source: Option<&FlatIndex>) -> Result<Self> {
        let mut index = self.index.deep_clone()?;
        index.remap_slots(old_to_new)?;
        let (len, slot_min, slot_max) = index.active_slot_bounds();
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::distance::validate_and_norm_sq_checked;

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

    /// Treffer aller `segments` für `query`, zusammengeführt nach `(Distanz, Slot)`.
    fn search_segments(
        segments: &[&ImmutableHnswSegment],
        query: &[f32],
        k: usize,
        allowed: &RoaringBitmap,
    ) -> Vec<(ChunkSlot, f32)> {
        let valid = validate_and_norm_sq_checked(DistanceMetric::Cosine, query).unwrap();
        let pred = |s: ChunkSlot| allowed.contains(s.0);
        let mut hits: Vec<(ChunkSlot, f32)> = segments
            .iter()
            .flat_map(|seg| seg.index.search_acorn(valid, k, 128, &pred).unwrap())
            .collect();
        hits.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        hits.truncate(k);
        hits
    }

    #[test]
    fn remapped_aendert_die_quelle_nicht_und_nimmt_entfernte_slots_heraus() {
        let dim = 32usize;
        let entries: Vec<_> = (0..48u32)
            .map(|i| (ChunkSlot(i), cluster_vec((i % 4) as usize, i as usize, dim)))
            .collect();
        let seg = ImmutableHnswSegment::build(dim, DistanceMetric::Cosine, 1234, &entries).unwrap();
        let query = cluster_vec(0, 777, dim);
        let all: RoaringBitmap = (0..48u32).collect();
        let before = search_segments(&[&seg], &query, 10, &all);
        assert_eq!(before.len(), 10);

        let map: Vec<u32> = (0..48u32)
            .map(|old| if old == 0 { u32::MAX } else { old + 100 })
            .collect();
        let mapped = seg.remapped(&map, None).unwrap();
        assert_eq!(
            (mapped.len, mapped.slot_min, mapped.slot_max),
            (47, 101, 147)
        );
        let mut allowed: RoaringBitmap = (100..148u32).collect();
        allowed.insert(0);
        let after = search_segments(&[&mapped], &query, 10, &allowed);
        assert!(after.iter().all(|(s, _)| s.0 >= 101), "{after:?}");
        assert_eq!(search_segments(&[&seg], &query, 10, &all), before);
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
        let seg0 = ImmutableHnswSegment::build_with_budget(
            dim,
            DistanceMetric::Cosine,
            11,
            &entries[..256],
            2,
        )
        .unwrap();
        let seg1 = ImmutableHnswSegment::build_with_budget(
            dim,
            DistanceMetric::Cosine,
            22,
            &entries[256..],
            2,
        )
        .unwrap();
        let mut exact_flat = FlatIndex::new(dim, DistanceMetric::Cosine).unwrap();
        for (slot, v) in &entries {
            exact_flat.insert(*slot, v).unwrap();
        }
        let allowed: RoaringBitmap = (0..n as u32).collect();
        let k = 10usize;
        let queries = 40usize;
        let mut total_hits = 0usize;
        for q_idx in (0..n).step_by(n / queries).take(queries) {
            let q = &entries[q_idx].1;
            let truth = exact_flat.search(q, k, &allowed).unwrap();
            let got = search_segments(&[&seg0, &seg1], q, k, &allowed);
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

    // Ein Zeitbudget sagt nur im Release-Build etwas aus.
    #[cfg(not(debug_assertions))]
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
                segments.push(seg);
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
