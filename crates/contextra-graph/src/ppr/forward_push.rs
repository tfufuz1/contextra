// ANCHOR[contextra-graph:SRC-PPR-FORWARD-PUSH-001]
//! Forward-Push-Algorithmus (Andersen et al.) für personalisierten PageRank.
//!
//! # Zweck
//! Ermöglicht hochgradig lokalisierte Diffusionsberechnungen mit sublinearer Laufzeitkomplexität.

use super::dense::{collect_valid_seeds, compute_out_weight_sums};
use super::types::PprContext;
use super::view::ScopedView;
use contextra_types::{EntityId, PprConfig};
use std::collections::BTreeMap;

fn push_mass_to_neighbors(
    view: &ScopedView<'_>,
    u: usize,
    push_mass: f32,
    w_u: f32,
    r: &mut BTreeMap<usize, f32>,
) {
    view.for_each_edge(u, |target, weight| {
        *r.entry(target).or_insert(0.0) += push_mass * (weight / w_u);
    });
}

fn select_best_push_candidate(
    r: &BTreeMap<usize, f32>,
    out_weight_sums: &[f32],
    epsilon: f32,
) -> Option<(usize, f32, f32)> {
    let mut best_candidate: Option<(usize, f32, f32, f32)> = None;

    for (&u, &res_u) in r {
        if res_u <= 0.0 {
            continue;
        }
        let w_u = out_weight_sums.get(u).copied().unwrap_or(0.0);
        let ratio = if w_u > 0.0 { res_u / w_u } else { res_u };

        if ratio > epsilon {
            match best_candidate {
                Some((_, _, _, best_ratio)) => {
                    if ratio > best_ratio + 1e-7 {
                        best_candidate = Some((u, res_u, w_u, ratio));
                    }
                }
                None => {
                    best_candidate = Some((u, res_u, w_u, ratio));
                }
            }
        }
    }

    best_candidate.map(|(u, res_u, w_u, _)| (u, res_u, w_u))
}

struct ForwardPushLoopArgs<'a> {
    view: &'a ScopedView<'a>,
    alpha: f32,
    epsilon: f32,
    max_push_steps: usize,
    ctx: &'a PprContext,
}

fn run_forward_push_loop(
    args: ForwardPushLoopArgs<'_>,
    p: &mut BTreeMap<usize, f32>,
    r: &mut BTreeMap<usize, f32>,
) -> bool {
    let seed_count = args.ctx.valid_seeds.len() as f32;
    let mut push_steps = 0;

    loop {
        if push_steps >= args.max_push_steps {
            return true;
        }

        let (u, res_u, w_u) =
            match select_best_push_candidate(r, &args.ctx.out_weight_sums, args.epsilon) {
                Some(cand) => cand,
                None => break,
            };

        push_steps += 1;
        r.remove(&u);

        *p.entry(u).or_insert(0.0) += args.alpha * res_u;

        let push_mass = (1.0 - args.alpha) * res_u;
        if push_mass <= 0.0 {
            continue;
        }

        if w_u > 0.0 {
            push_mass_to_neighbors(args.view, u, push_mass, w_u, r);
        } else {
            let seed_share = push_mass / seed_count;
            for &s in &args.ctx.valid_seeds {
                *r.entry(s).or_insert(0.0) += seed_share;
            }
        }
    }

    false
}

fn extract_push_results(
    view: &ScopedView<'_>,
    mut p: BTreeMap<usize, f32>,
) -> Vec<(EntityId, f32)> {
    let total_sum: f32 = p.values().sum();
    if total_sum > 0.0 {
        for rank in p.values_mut() {
            *rank /= total_sum;
        }
    }

    let mut results = Vec::new();
    for (idx, rank) in p {
        if rank > 0.0 && view.is_live(idx) {
            if let Some(&id) = view.inner.reverse_map.get(idx) {
                results.push((id, rank));
            }
        }
    }

    // Totale Ordnung (`I-GRA-2`): Score absteigend, bei Gleichstand `EntityId` aufsteigend.
    results.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    results
}

pub(crate) fn forward_push_ppr(
    view: &ScopedView<'_>,
    seed_nodes: &[EntityId],
    config: &PprConfig,
    ctx: &mut PprContext,
) -> Vec<(EntityId, f32)> {
    let n = view.inner.reverse_map.len();
    if n == 0 || seed_nodes.is_empty() {
        return Vec::new();
    }

    if !collect_valid_seeds(view, seed_nodes, ctx) {
        return Vec::new();
    }

    compute_out_weight_sums(view, n, ctx);

    let alpha = if config.damping_factor.is_nan()
        || config.damping_factor <= 0.0
        || config.damping_factor >= 1.0
    {
        0.15f32
    } else {
        1.0f32 - config.damping_factor
    };

    let epsilon = if config.convergence_epsilon.is_nan() || config.convergence_epsilon <= 0.0 {
        1e-6
    } else {
        config.convergence_epsilon
    };

    let max_push_steps = (config.max_iterations.min(1000) as usize) * 10;

    let mut p: BTreeMap<usize, f32> = BTreeMap::new();
    let mut r: BTreeMap<usize, f32> = BTreeMap::new();

    let seed_count = ctx.valid_seeds.len() as f32;
    let initial_r = 1.0 / seed_count;
    for &s in &ctx.valid_seeds {
        r.insert(s, initial_r);
    }

    let loop_args = ForwardPushLoopArgs {
        view,
        alpha,
        epsilon,
        max_push_steps,
        ctx,
    };

    let max_steps_reached = run_forward_push_loop(loop_args, &mut p, &mut r);

    if max_steps_reached && config.warn_on_non_convergence {
        tracing::warn!(
            max_iterations = config.max_iterations,
            convergence_epsilon = epsilon,
            "Personalized PageRank power iteration reached maximum iterations without reaching convergence; returning best-effort rank allocation"
        );
    }

    extract_push_results(view, p)
}
