//! # Modul: search::fusion
//!
//! **Zweck:** Gewichtete Reciprocal Rank Fusion (`fuse_weighted`) über `ChunkSlot`
//! (AP-6, `D-135`).
//!
//! Eine zentrale RRF-Konstante (`RRF_K = 60.0`), Standardgewichte `1.0 / 0.65 / 0.35`,
//! Sort-Merge über `ChunkSlot` und Top-k-Auswahl über `select_nth_unstable_by`.

use contextra_types::{ChunkSlot, ContextraError, FusionMode, Result};

/// Zentrale RRF-Konstante (`SPEC §8.3`).
pub const RRF_K: f64 = 60.0;

/// Standardgewicht für das Primärsignal (Vektor).
pub const DEFAULT_VECTOR_WEIGHT: f64 = 1.0;

/// Standardgewicht für das Sekundärsignal (Text / BM25).
pub const DEFAULT_TEXT_WEIGHT: f64 = 0.65;

/// Standardgewicht für ein optionales Tertiärsignal.
pub const DEFAULT_TERTIARY_WEIGHT: f64 = 0.35;

/// Ein einzelner Signaltreffer vor der Fusion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SignalHit {
    pub slot: ChunkSlot,
    pub score: f64,
}

/// Ein fusionierter Treffer nach `fuse_weighted`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FusedHit {
    pub slot: ChunkSlot,
    pub score: f64,
}

/// Eine gewichtete Trefferliste eines Signals (nach absteigendem Score sortiert).
#[derive(Debug, Clone, Copy)]
pub struct WeightedSignal<'a> {
    pub weight: f64,
    pub hits: &'a [SignalHit],
}

/// Fusioniert nach `mode`.
///
/// # Errors
/// `CapabilityUnsupported` für jeden Modus außer `WeightedRrf`: `ConvexCombination` ist in 1.0
/// nur der Anker (`B-715`), und ein still ersetzter Modus änderte das Ranking unbemerkt.
pub fn fuse(mode: FusionMode, signals: &[WeightedSignal<'_>], k: usize) -> Result<Vec<FusedHit>> {
    match mode {
        FusionMode::WeightedRrf => Ok(fuse_weighted(signals, k)),
        other => Err(ContextraError::capability_unsupported(
            "fusion_mode",
            format!("{other:?} ist nicht umgesetzt"),
        )),
    }
}

/// Führt gewichtetes RRF über beliebige Signale mittels Sort-Merge über `ChunkSlot`
/// aus und liefert deterministisch die Top-`k` Treffer.
///
/// Gleichstände beim Score werden deterministisch über aufsteigende `ChunkSlot`-ID
/// aufgelöst (`I-ENG-5`).
pub fn fuse_weighted(signals: &[WeightedSignal<'_>], k: usize) -> Vec<FusedHit> {
    if k == 0 || signals.is_empty() {
        return Vec::new();
    }

    let total_entries: usize = signals.iter().map(|s| s.hits.len()).sum();
    if total_entries == 0 {
        return Vec::new();
    }

    // (slot_id, rrf_contribution)
    let mut contributions: Vec<(u32, f64)> = Vec::with_capacity(total_entries);
    for sig in signals {
        if sig.weight <= 0.0 || !sig.weight.is_finite() {
            continue;
        }
        for (rank_zero, hit) in sig.hits.iter().enumerate() {
            let rank = (rank_zero as f64) + 1.0;
            let contrib = sig.weight / (RRF_K + rank);
            contributions.push((hit.slot.0, contrib));
        }
    }

    if contributions.is_empty() {
        return Vec::new();
    }

    // Sort-Merge nach ChunkSlot.
    contributions.sort_unstable_by_key(|&(slot, _)| slot);

    let mut fused: Vec<FusedHit> = Vec::with_capacity(contributions.len());
    let mut iter = contributions.into_iter();
    if let Some((mut cur_slot, mut cur_score)) = iter.next() {
        for (slot, contrib) in iter {
            if slot == cur_slot {
                cur_score += contrib;
            } else {
                fused.push(FusedHit {
                    slot: ChunkSlot(cur_slot),
                    score: cur_score,
                });
                cur_slot = slot;
                cur_score = contrib;
            }
        }
        fused.push(FusedHit {
            slot: ChunkSlot(cur_slot),
            score: cur_score,
        });
    }

    // Top-k per select_nth_unstable_by, danach sortieren für deterministische Ordnung.
    let cmp = |a: &FusedHit, b: &FusedHit| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| a.slot.0.cmp(&b.slot.0))
    };

    if fused.len() > k {
        let nth = k.saturating_sub(1);
        fused.select_nth_unstable_by(nth, cmp);
        fused.truncate(k);
    }
    fused.sort_unstable_by(cmp);
    fused
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fusion_mode_convex_combination_ist_nicht_unterstuetzt() {
        let res = fuse(FusionMode::ConvexCombination, &[], 3);
        assert!(
            matches!(res, Err(ContextraError::CapabilityUnsupported(_))),
            "{res:?}"
        );
        assert!(fuse(FusionMode::WeightedRrf, &[], 3).unwrap().is_empty());
    }

    #[test]
    fn fuse_weighted_combines_signals_and_breaks_ties_deterministically() {
        let vec_hits = vec![
            SignalHit {
                slot: ChunkSlot(2),
                score: 0.9,
            },
            SignalHit {
                slot: ChunkSlot(1),
                score: 0.8,
            },
        ];
        let text_hits = vec![
            SignalHit {
                slot: ChunkSlot(1),
                score: 10.0,
            },
            SignalHit {
                slot: ChunkSlot(3),
                score: 5.0,
            },
        ];
        let fused = fuse_weighted(
            &[
                WeightedSignal {
                    weight: DEFAULT_VECTOR_WEIGHT,
                    hits: &vec_hits,
                },
                WeightedSignal {
                    weight: DEFAULT_TEXT_WEIGHT,
                    hits: &text_hits,
                },
            ],
            2,
        );
        assert_eq!(fused.len(), 2);
        // Slot 1 ist in beiden Signalen → gewinnt.
        assert_eq!(fused[0].slot, ChunkSlot(1));
        assert_eq!(fused[1].slot, ChunkSlot(2));
    }
}
