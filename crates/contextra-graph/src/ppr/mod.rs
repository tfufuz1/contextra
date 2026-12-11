//! Modul für personalisierten PageRank (PPR) und Relevanzdiffusion im Wissensgraphen.
//!
//! # Zweck
//! Orchestriert Dense-, Forward-Push- und Schattenmodus-Verfahren zur Relevanzbewertung.
//! Alle Verfahren lesen über eine [`ScopedView`]: keine Kopie des Graphen, kein `compact`
//! im Lesepfad (`GX-16`, `GX-17`).

pub mod cost;
pub mod dense;
pub mod forward_push;
pub mod types;
pub(crate) mod view;

use self::cost::{estimate_ppr_cost, GraphStats};
use self::dense::compute_ppr_dense;
use self::forward_push::forward_push_ppr;
pub use self::types::{DeletedView, PprContext};
pub(crate) use self::view::ScopedView;
use crate::csr::GraphInner;
use contextra_types::{EntityId, PprAlgorithm, PprConfig};

/// PPR ohne Scope: jede Kante ist sichtbar.
pub(crate) fn compute_ppr(
    inner: &GraphInner,
    seed_nodes: &[EntityId],
    config: &PprConfig,
    deleted_nodes: &DeletedView,
) -> Vec<(EntityId, f32)> {
    let view = ScopedView::new(inner, None, deleted_nodes);
    compute_ppr_with_context(&view, seed_nodes, config, &mut PprContext::new())
}

pub(crate) fn select_auto_ppr_algorithm(
    inner: &GraphInner,
    seed_count: usize,
    config: &PprConfig,
) -> PprAlgorithm {
    if seed_count == 0 {
        return PprAlgorithm::ForwardPush;
    }

    let node_count = inner.reverse_map.len();
    let edge_count = inner.targets.len() + inner.pending_edge_count;
    let stats = GraphStats::new(node_count, edge_count);

    let (_estimate, choice) = estimate_ppr_cost(Some(&stats), seed_count, config);
    choice
}

fn execute_shadow_mode(
    view: &ScopedView<'_>,
    seed_nodes: &[EntityId],
    config: &PprConfig,
    ctx: &mut PprContext,
) -> Vec<(EntityId, f32)> {
    let dense_results = compute_ppr_dense(view, seed_nodes, config, ctx);
    let fp_results = forward_push_ppr(view, seed_nodes, config, ctx);

    let max_diff = dense_results
        .iter()
        .zip(fp_results.iter())
        .map(|((id1, s1), (id2, s2))| if id1 == id2 { (s1 - s2).abs() } else { 1.0 })
        .fold(0.0f32, f32::max);

    let len_diff = (dense_results.len() as isize - fp_results.len() as isize).abs();

    if max_diff > config.convergence_epsilon * 10.0 || len_diff > 0 {
        tracing::warn!(
            max_diff = max_diff,
            dense_count = dense_results.len(),
            forward_push_count = fp_results.len(),
            seed_count = seed_nodes.len(),
            "PPR Shadow Mode discrepancy detected between Dense Power Iteration and Forward Push"
        );
    }

    dense_results
}

pub(crate) fn compute_ppr_with_context(
    view: &ScopedView<'_>,
    seed_nodes: &[EntityId],
    config: &PprConfig,
    ctx: &mut PprContext,
) -> Vec<(EntityId, f32)> {
    let chosen_algorithm = match config.algorithm {
        PprAlgorithm::Auto => select_auto_ppr_algorithm(view.inner, seed_nodes.len(), config),
        other => other,
    };

    match chosen_algorithm {
        PprAlgorithm::ForwardPush => forward_push_ppr(view, seed_nodes, config, ctx),
        PprAlgorithm::DensePowerIteration => compute_ppr_dense(view, seed_nodes, config, ctx),
        PprAlgorithm::ShadowMode => execute_shadow_mode(view, seed_nodes, config, ctx),
        // `Auto` ist oben aufgelöst; TL-HFD-Varianten fallen auf Forward-Push zurück.
        _ => forward_push_ppr(view, seed_nodes, config, ctx),
    }
}

#[cfg(test)]
mod tests;
