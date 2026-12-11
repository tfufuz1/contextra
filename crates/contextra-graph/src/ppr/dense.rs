// ANCHOR[contextra-graph:SRC-PPR-DENSE-001]
//! Dichte Matrix-/Vektorberechnung für personalisierten PageRank (PPR).
//!
//! # Zweck
//! Bietet klassische Matrixmultiplikation für kleine oder dicht vernetzte Teilgraphen.

use super::types::PprContext;
use super::view::ScopedView;
use ahash::AHashSet as HashSet;
use contextra_types::{EntityId, PprConfig};

pub(crate) fn collect_valid_seeds(
    view: &ScopedView<'_>,
    seed_nodes: &[EntityId],
    ctx: &mut PprContext,
) -> bool {
    let inner = view.inner;
    let n = inner.reverse_map.len();
    ctx.valid_seeds.clear();
    let mut seen_seeds = HashSet::new();

    for &seed in seed_nodes {
        if let Some(&idx) = inner.id_map.get(&seed) {
            if idx < n && view.is_live(idx) && seen_seeds.insert(idx) {
                ctx.valid_seeds.push(idx);
            }
        }
    }

    !ctx.valid_seeds.is_empty()
}

/// Füllt `ctx.out_weight_sums` mit den sichtbaren Ausgangsgewichten; tote Knoten haben 0.
pub(crate) fn compute_out_weight_sums(view: &ScopedView<'_>, n: usize, ctx: &mut PprContext) {
    if ctx.out_weight_sums.len() < n {
        ctx.out_weight_sums.resize(n, 0.0);
    }
    let precomputed = view.precomputed_sums();
    for (i, slot) in ctx.out_weight_sums.iter_mut().enumerate().take(n) {
        *slot = if !view.is_live(i) {
            0.0
        } else if let Some(sums) = precomputed {
            sums.get(i).copied().unwrap_or(0.0)
        } else {
            view.out_weight_sum(i)
        };
    }
}

pub(crate) fn distribute_dense_ranks(
    view: &ScopedView<'_>,
    n: usize,
    damping: f32,
    ctx: &mut PprContext,
) {
    for i in 0..n {
        if view.deleted.contains(i) {
            if let Some(slot) = ctx.next_ranks.get_mut(i) {
                *slot = 0.0;
            }
            continue;
        }
        let sum_w = ctx.out_weight_sums.get(i).copied().unwrap_or(0.0);
        let r_i = ctx.ranks.get(i).copied().unwrap_or(0.0);
        if sum_w > 0.0 && r_i > 0.0 {
            let share = damping * r_i / sum_w;
            let next_ranks = &mut ctx.next_ranks;
            view.for_each_edge(i, |target, weight| {
                if let Some(slot) = next_ranks.get_mut(target) {
                    *slot += share * weight;
                }
            });
        }
    }
}

fn run_dense_power_iteration(
    view: &ScopedView<'_>,
    n: usize,
    config: &PprConfig,
    ctx: &mut PprContext,
) {
    let damping = if config.damping_factor.is_nan()
        || config.damping_factor <= 0.0
        || config.damping_factor >= 1.0
    {
        0.85
    } else {
        config.damping_factor
    };
    let max_iters = config.max_iterations.min(1000);
    let epsilon = if config.convergence_epsilon.is_nan() || config.convergence_epsilon <= 0.0 {
        1e-6
    } else {
        config.convergence_epsilon
    };

    let seed_count = ctx.valid_seeds.len() as f32;
    let restart_prob = 1.0 / seed_count;

    let mut last_diff = 0.0f32;
    let mut converged = false;

    for _iter in 0..max_iters {
        if let Some(slice) = ctx.next_ranks.get_mut(..n) {
            slice.fill(0.0);
        }

        let mut dangling_sum = 0.0f32;
        for i in 0..n {
            if !view.deleted.contains(i)
                && view.inner.entity_at(i).is_none()
                && ctx.out_weight_sums.get(i).copied() == Some(0.0)
            {
                if let Some(&r) = ctx.ranks.get(i) {
                    dangling_sum += r;
                }
            }
        }

        let teleport_factor = (1.0 - damping) + damping * dangling_sum;
        for &seed_idx in &ctx.valid_seeds {
            if let Some(slot) = ctx.next_ranks.get_mut(seed_idx) {
                *slot += teleport_factor * restart_prob;
            }
        }

        distribute_dense_ranks(view, n, damping, ctx);

        let diff: f32 = match (ctx.ranks.get(..n), ctx.next_ranks.get(..n)) {
            (Some(r1), Some(r2)) => r1.iter().zip(r2.iter()).map(|(a, b)| (a - b).abs()).sum(),
            _ => 0.0,
        };

        if let (Some(dst), Some(src)) = (ctx.ranks.get_mut(..n), ctx.next_ranks.get(..n)) {
            dst.copy_from_slice(src);
        }
        last_diff = diff;

        if diff < epsilon {
            converged = true;
            break;
        }
    }

    if !converged && config.warn_on_non_convergence {
        tracing::warn!(
            max_iterations = max_iters,
            last_diff = last_diff,
            convergence_epsilon = epsilon,
            "Personalized PageRank power iteration reached maximum iterations without reaching convergence; returning best-effort rank allocation"
        );
    }
}

fn extract_dense_results(
    view: &ScopedView<'_>,
    n: usize,
    ctx: &mut PprContext,
) -> Vec<(EntityId, f32)> {
    let sum: f32 = match ctx.ranks.get(..n) {
        Some(slice) => slice
            .iter()
            .enumerate()
            .filter(|(idx, _)| !view.deleted.contains(*idx))
            .map(|(_, &r)| r)
            .sum(),
        None => 0.0,
    };

    if sum > 0.0 {
        let norm_denom = sum.max(f32::EPSILON);
        if let Some(slice) = ctx.ranks.get_mut(..n) {
            for (idx, r) in slice.iter_mut().enumerate() {
                if !view.deleted.contains(idx) {
                    *r /= norm_denom;
                } else {
                    *r = 0.0;
                }
            }
        }
    }

    let mut results = Vec::new();
    if let Some(slice) = ctx.ranks.get(..n) {
        for (idx, &rank) in slice.iter().enumerate() {
            if !view.deleted.contains(idx) && rank > 0.0 && view.inner.entity_at(idx).is_some() {
                if let Some(&id) = view.inner.reverse_map.get(idx) {
                    results.push((id, rank));
                }
            }
        }
    }

    // Totale Ordnung (`I-GRA-2`): Score absteigend, bei Gleichstand `EntityId` aufsteigend.
    results.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    results
}

pub(crate) fn compute_ppr_dense(
    view: &ScopedView<'_>,
    seed_nodes: &[EntityId],
    config: &PprConfig,
    ctx: &mut PprContext,
) -> Vec<(EntityId, f32)> {
    let n = view.inner.reverse_map.len();
    if n == 0 || seed_nodes.is_empty() {
        return Vec::new();
    }

    ctx.prepare(n);

    if !collect_valid_seeds(view, seed_nodes, ctx) {
        return Vec::new();
    }

    let seed_count = ctx.valid_seeds.len() as f32;
    let restart_prob = 1.0 / seed_count;
    for &seed_idx in &ctx.valid_seeds {
        if let Some(slot) = ctx.ranks.get_mut(seed_idx) {
            *slot = restart_prob;
        }
    }

    compute_out_weight_sums(view, n, ctx);
    run_dense_power_iteration(view, n, config, ctx);
    extract_dense_results(view, n, ctx)
}
