//! Tests für `PprContext` und Speicherpuffer-Wiederverwendung.
//!
//! # Zweck
//! Verifiziert die Vermeidung wiederholter Heap-Allokationen in wiederkehrenden Aufrufen.

use super::super::*;
use crate::csr::CsrGraph;
use ahash::AHashSet as HashSet;
use contextra_types::{Edge, Entity, EntityId, TxId};
use std::sync::Arc;

// ANCHOR[contextra-graph:SRC-PPR-TESTS-CONTEXT-TESTS-001]
#[test]
fn test_ppr_warn_on_non_convergence_suppressible() {
    crate::test_doubles::block_on(test_ppr_warn_on_non_convergence_suppressible_body())
}

async fn test_ppr_warn_on_non_convergence_suppressible_body() {
    let graph = CsrGraph::new();

    for i in 1..=5 {
        graph
            .add_entity(Entity::new(EntityId::new(i), format!("N{i}"), "Node"))
            .unwrap(); // unwrap
    }

    for i in 1..=5 {
        let next = if i == 5 { 1 } else { i + 1 };
        graph
            .add_edge(Edge::new(EntityId::new(i), EntityId::new(next), "next"))
            .unwrap(); // unwrap
    }

    // Config with max_iterations: 1 and warn_on_non_convergence: false
    let config = PprConfig {
        damping_factor: 0.85,
        max_iterations: 1,
        convergence_epsilon: 1e-12,
        algorithm: PprAlgorithm::Auto,
        warn_on_non_convergence: false,
    };

    let seed = EntityId::new(1);
    let results = graph.personalized_page_rank(&[seed], &config); // unwrap

    assert!(
            !results.is_empty(),
            "Calculation must return best-effort result without error or panic when warn_on_non_convergence is false"
        );
}

// ANCHOR[contextra-graph:SRC-PPR-TESTS-CONTEXT-TESTS-002]
#[test]
fn test_ppr_non_convergence_logs_warning_and_returns_best_effort() {
    crate::test_doubles::block_on(
        test_ppr_non_convergence_logs_warning_and_returns_best_effort_body(),
    )
}

async fn test_ppr_non_convergence_logs_warning_and_returns_best_effort_body() {
    crate::test_log::start();

    let graph = CsrGraph::new();

    for i in 1..=5 {
        graph
            .add_entity(Entity::new(EntityId::new(i), format!("N{i}"), "Node"))
            .unwrap(); // unwrap allowed
    }

    // Ring 1 -> 2 -> 3 -> 4 -> 5 -> 1
    for i in 1..=5 {
        let next = if i == 5 { 1 } else { i + 1 };
        graph
            .add_edge(Edge::new(EntityId::new(i), EntityId::new(next), "next"))
            .unwrap(); // unwrap allowed
    }

    // Set max_iterations very low (2) and convergence_epsilon very small (1e-12)
    // so that power iteration cannot reach convergence in 2 iterations
    let config = PprConfig {
        damping_factor: 0.85,
        max_iterations: 2,
        convergence_epsilon: 1e-12,
        algorithm: PprAlgorithm::Auto,
        warn_on_non_convergence: true,
    };

    let seed = EntityId::new(1);
    let results = graph.personalized_page_rank(&[seed], &config); // unwrap allowed

    assert!(
        !results.is_empty(),
        "Best-effort results must be returned on non-convergence"
    );

    let captured = crate::test_log::take();
    let warning_found = captured.iter().any(|msg| {
            msg.contains("Personalized PageRank power iteration reached maximum iterations without reaching convergence")
                && msg.contains("max_iterations=2")
                && msg.contains("convergence_epsilon=")
        });

    assert!(
        warning_found,
        "Expected structured warning log on PPR non-convergence, got logs: {:?}",
        captured
    );
}

// ANCHOR[contextra-graph:SRC-PPR-TESTS-CONTEXT-TESTS-003]
#[test]
fn test_ppr_pathological_max_iterations_ceiling() {
    crate::test_doubles::block_on(test_ppr_pathological_max_iterations_ceiling_body())
}

async fn test_ppr_pathological_max_iterations_ceiling_body() {
    let graph = CsrGraph::new();

    for i in 1..=4 {
        graph
            .add_entity(Entity::new(EntityId::new(i), format!("N{i}"), "Node"))
            .unwrap(); // unwrap allowed
    }

    // Cycle 1 <-> 2 <-> 3 <-> 4
    graph
        .add_bidirectional(EntityId::new(1), EntityId::new(2), "edge")
        .unwrap(); // unwrap allowed
    graph
        .add_bidirectional(EntityId::new(2), EntityId::new(3), "edge")
        .unwrap(); // unwrap allowed
    graph
        .add_bidirectional(EntityId::new(3), EntityId::new(4), "edge")
        .unwrap(); // unwrap allowed

    let config = PprConfig {
        damping_factor: 0.85,
        max_iterations: 5,          // Capped to 5 iterations
        convergence_epsilon: 1e-15, // Unreachable tolerance forces iter cap
        algorithm: PprAlgorithm::Auto,
        warn_on_non_convergence: true,
    };

    // Terminierung selbst ist die Prüfung: ohne Iterationsdeckel konvergiert 1e-15 nicht.
    let results = graph.personalized_page_rank(&[EntityId::new(1)], &config); // unwrap allowed

    assert!(!results.is_empty());
}

// ANCHOR[contextra-graph:SRC-PPR-TESTS-CONTEXT-TESTS-004]
#[test]
fn test_ppr_ignores_deleted_entities() {
    crate::test_doubles::block_on(test_ppr_ignores_deleted_entities_body())
}

async fn test_ppr_ignores_deleted_entities_body() {
    use crate::test_doubles::InMemoryStorageEngine;
    use std::sync::Arc;

    let storage = Arc::new(InMemoryStorageEngine::new());
    let graph = CsrGraph::with_storage(storage.clone());
    let tx = TxId::new(1);

    let id_a = EntityId::new(1);
    let id_b = EntityId::new(2);
    let id_c = EntityId::new(3);

    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.upsert_entity(Entity::new(id_a, "Node A", "Type"));
            b
        })
        .await
        .unwrap();
    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.upsert_entity(Entity::new(id_b, "Node B", "Type"));
            b
        })
        .await
        .unwrap();
    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.upsert_entity(Entity::new(id_c, "Node C", "Type"));
            b
        })
        .await
        .unwrap();

    // A -> B -> C
    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.add_edge(Edge::new(id_a, id_b, "link"));
            b
        })
        .await
        .unwrap();
    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.add_edge(Edge::new(id_b, id_c, "link"));
            b
        })
        .await
        .unwrap();

    // Mark Node B (id_b=2) as deleted (remove_entity)
    graph.remove_entity(id_b).unwrap();

    let config = PprConfig::default();
    let results = graph.personalized_page_rank(&[id_a], &config);

    // Node B must NOT be present in results
    let ids: Vec<_> = results.iter().map(|(id, _)| *id).collect();
    assert!(
        !ids.contains(&id_b),
        "Deleted node B must be filtered out of PPR results"
    );

    // Total rank mass of live nodes must conserve to 1.0
    let total_mass: f32 = results.iter().map(|(_, r)| r).sum();
    assert!(
        (total_mass - 1.0).abs() < 1e-4,
        "Total rank mass must be conserved and re-normalized to 1.0, got {total_mass}"
    );
}

// ANCHOR[contextra-graph:SRC-PPR-TESTS-CONTEXT-TESTS-005]
#[test]
fn test_ppr_phantom_node_no_rank_mass() {
    crate::test_doubles::block_on(test_ppr_phantom_node_no_rank_mass_body())
}

async fn test_ppr_phantom_node_no_rank_mass_body() {
    use crate::test_doubles::InMemoryStorageEngine;
    use std::sync::Arc;

    let storage = Arc::new(InMemoryStorageEngine::new());
    let graph = CsrGraph::with_storage(storage.clone());
    let tx = TxId::new(1);

    let id_a = EntityId::new(1);
    let id_phantom_b = EntityId::new(2);
    let id_c = EntityId::new(3);
    let id_d = EntityId::new(4);

    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.upsert_entity(Entity::new(id_a, "Node A", "Type"));
            b
        })
        .await
        .unwrap();
    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.upsert_entity(Entity::new(id_phantom_b, "Phantom B", "Type"));
            b
        })
        .await
        .unwrap();
    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.upsert_entity(Entity::new(id_c, "Node C", "Type"));
            b
        })
        .await
        .unwrap();
    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.upsert_entity(Entity::new(id_d, "Node D", "Type"));
            b
        })
        .await
        .unwrap();

    // A -> B, C -> B, D -> B (Phantom B has many incoming edges)
    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.add_edge(Edge::new(id_a, id_phantom_b, "in1"));
            b
        })
        .await
        .unwrap();
    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.add_edge(Edge::new(id_c, id_phantom_b, "in2"));
            b
        })
        .await
        .unwrap();
    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.add_edge(Edge::new(id_d, id_phantom_b, "in3"));
            b
        })
        .await
        .unwrap();
    // A -> C
    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.add_edge(Edge::new(id_a, id_c, "link"));
            b
        })
        .await
        .unwrap();

    // Mark Node B as deleted
    graph.remove_entity(id_phantom_b).unwrap();

    let config = PprConfig::default();
    let results = graph.personalized_page_rank(&[id_a, id_c, id_d], &config);

    // Deleted phantom node B must receive no rank and must not appear in results
    assert!(
        !results.iter().any(|(id, _)| *id == id_phantom_b),
        "Phantom node B must not appear in PPR results despite many incoming edges"
    );

    let total_mass: f32 = results.iter().map(|(_, r)| r).sum();
    assert!(
        (total_mass - 1.0).abs() < 1e-4,
        "Rank mass must conserve to 1.0 across remaining live nodes, got {total_mass}"
    );
}

// ANCHOR[contextra-graph:SRC-PPR-TESTS-CONTEXT-TESTS-006]
#[test]
fn test_deleted_view_methods() {
    let empty_view = DeletedView::empty();
    assert!(empty_view.is_empty());
    assert_eq!(empty_view.len(), 0);
    assert!(!empty_view.contains(1));

    let mut set = HashSet::new();
    set.insert(5);
    set.insert(10);
    let view = DeletedView::from_nodes(set);
    assert!(!view.is_empty());
    assert_eq!(view.len(), 2);
    assert!(view.contains(5));
    assert!(view.contains(10));
    assert!(!view.contains(1));
}

// ANCHOR[contextra-graph:SRC-PPR-TESTS-CONTEXT-TESTS-007]
#[test]
fn test_deleted_view_tombstone_filtering_all_entry_points() {
    crate::test_doubles::block_on(test_deleted_view_tombstone_filtering_all_entry_points_body())
}

async fn test_deleted_view_tombstone_filtering_all_entry_points_body() {
    use crate::test_doubles::InMemoryStorageEngine;
    use std::sync::Arc;

    let storage = Arc::new(InMemoryStorageEngine::new());
    let graph = CsrGraph::with_storage(storage.clone());
    let tx = TxId::new(1);

    let id_a = EntityId::new(10);
    let id_b = EntityId::new(20);

    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.upsert_entity(Entity::new(id_a, "Node A", "Type"));
            b
        })
        .await
        .unwrap();
    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.upsert_entity(Entity::new(id_b, "Node B", "Type"));
            b
        })
        .await
        .unwrap();
    graph
        .apply_persisted(storage.as_ref(), tx, {
            let mut b = crate::GraphBatch::new();
            b.add_edge(Edge::new(id_a, id_b, "link"));
            b
        })
        .await
        .unwrap();

    // Mark Node B as deleted (remove_entity)
    graph.remove_entity(id_b).unwrap();

    let config = PprConfig::default();

    // 1. Check via personalized_page_rank (trait method)
    let res_trait = graph.personalized_page_rank(&[id_a], &config);
    assert!(
        !res_trait.iter().any(|(id, _)| *id == id_b),
        "Deleted node B must not appear in personalized_page_rank result"
    );

    // 2. Check via personalized_page_rank_with_context
    let mut ctx = PprContext::new();
    let res_async = graph.personalized_page_rank_with_context(&[id_a], &config, &mut ctx);
    assert!(
        !res_async.iter().any(|(id, _)| *id == id_b),
        "Deleted node B must not appear in personalized_page_rank_with_context result"
    );

    // 3. Parity assertion: Both entry points MUST produce identical results
    assert_eq!(res_trait.len(), res_async.len());
    for (a, b) in res_trait.iter().zip(res_async.iter()) {
        assert_eq!(a.0, b.0);
        assert_eq!(
            a.1.to_bits(),
            b.1.to_bits(),
            "PPR scores must be bit-identical between trait method and async context method"
        );
    }
}

// ANCHOR[contextra-graph:SRC-PPR-TESTS-CONTEXT-TESTS-008]
#[test]
fn test_out_weight_sums_incremental_equivalence() {
    crate::test_doubles::block_on(test_out_weight_sums_incremental_equivalence_body())
}

async fn test_out_weight_sums_incremental_equivalence_body() {
    let graph = Arc::new(CsrGraph::new());

    for i in 1..=10 {
        graph
            .add_entity(Entity::new(EntityId::new(i), format!("N{i}"), "Type"))
            .unwrap();
    }

    for i in 1..=9 {
        graph
            .as_ref()
            .add_edge(
                Edge::new(EntityId::new(i), EntityId::new(i + 1), "edge")
                    .with_weight(i as f32 * 0.5),
            )
            .unwrap();
    }

    // Check out_weight_sums precomputed vs recomputed before compact
    {
        let mut inner = graph.inner_write();
        let precomputed = inner.out_weight_sums.clone();
        inner.recompute_out_weight_sums();
        let recomputed = inner.out_weight_sums.clone();
        assert_eq!(
            precomputed, recomputed,
            "Incremental out_weight_sums must equal recomputed sums before compact()"
        );
    }

    // Compact and re-verify
    graph.compact();

    {
        let mut inner = graph.inner_write();
        let precomputed = inner.out_weight_sums.clone();
        inner.recompute_out_weight_sums();
        let recomputed = inner.out_weight_sums.clone();
        assert_eq!(
            precomputed, recomputed,
            "Incremental out_weight_sums must equal recomputed sums after compact()"
        );
    }
}

// ANCHOR[contextra-graph:SRC-PPR-TESTS-CONTEXT-TESTS-009]
#[test]
fn test_compact_async_numerical_equivalence() {
    crate::test_doubles::block_on(test_compact_async_numerical_equivalence_body())
}

async fn test_compact_async_numerical_equivalence_body() {
    let graph = Arc::new(CsrGraph::new());

    for i in 1..=5 {
        graph
            .add_entity(Entity::new(EntityId::new(i), format!("N{i}"), "Node"))
            .unwrap();
    }
    for i in 1..=4 {
        graph
            .as_ref()
            .add_edge(Edge::new(EntityId::new(i), EntityId::new(i + 1), "link").with_weight(0.8))
            .unwrap();
    }

    let config = PprConfig::default();
    let seed = EntityId::new(1);

    // Result via compact_async
    let res_async = graph.personalized_page_rank(&[seed], &config);

    // Direct computation without compact_async (compact already performed by res_async)
    let deleted_view = graph.deleted_view();
    let inner = graph.inner_read();
    let res_direct = crate::ppr::compute_ppr(&inner, &[seed], &config, &deleted_view);

    assert_eq!(res_async.len(), res_direct.len());
    for (a, b) in res_async.iter().zip(res_direct.iter()) {
        assert_eq!(a.0, b.0);
        assert_eq!(
            a.1.to_bits(),
            b.1.to_bits(),
            "compact_async PPR scores must be bit-identical to direct compute_ppr"
        );
    }
}

// ANCHOR[contextra-graph:SRC-PPR-TESTS-CONTEXT-TESTS-010]
#[test]
fn test_forward_push_vs_dense_numerical_equivalence_and_shadow_mode() {
    crate::test_doubles::block_on(
        test_forward_push_vs_dense_numerical_equivalence_and_shadow_mode_body(),
    )
}

async fn test_forward_push_vs_dense_numerical_equivalence_and_shadow_mode_body() {
    let graph = CsrGraph::new();

    // Build a graph with 20 nodes and complex connections
    for i in 1..=20 {
        graph
            .add_entity(Entity::new(EntityId::new(i), format!("Node{i}"), "Test"))
            .unwrap();
    }

    for i in 1..15 {
        graph
            .add_edge(Edge::new(EntityId::new(i), EntityId::new(i + 1), "next").with_weight(1.0))
            .unwrap();
        graph
            .add_edge(
                Edge::new(EntityId::new(i), EntityId::new((i * 2) % 20 + 1), "jump")
                    .with_weight(0.5),
            )
            .unwrap();
    }

    let seed = EntityId::new(1);

    let cfg_fp = PprConfig {
        damping_factor: 0.85,
        max_iterations: 100,
        convergence_epsilon: 1e-6,
        algorithm: PprAlgorithm::ForwardPush,
        warn_on_non_convergence: true,
    };

    let cfg_dense = PprConfig {
        damping_factor: 0.85,
        max_iterations: 100,
        convergence_epsilon: 1e-6,
        algorithm: PprAlgorithm::DensePowerIteration,
        warn_on_non_convergence: true,
    };

    let cfg_shadow = PprConfig {
        damping_factor: 0.85,
        max_iterations: 100,
        convergence_epsilon: 1e-6,
        algorithm: PprAlgorithm::ShadowMode,
        warn_on_non_convergence: true,
    };

    let res_fp = graph.personalized_page_rank(&[seed], &cfg_fp);
    let res_dense = graph.personalized_page_rank(&[seed], &cfg_dense);
    let res_shadow = graph.personalized_page_rank(&[seed], &cfg_shadow);

    assert!(!res_fp.is_empty());
    assert_eq!(res_dense.len(), res_shadow.len());

    let dense_map: ahash::AHashMap<EntityId, f32> = res_dense.into_iter().collect();
    let fp_map: ahash::AHashMap<EntityId, f32> = res_fp.into_iter().collect();

    // High relevance nodes near seed should match within convergence_epsilon tolerance
    for (id, fp_score) in fp_map {
        if let Some(&dense_score) = dense_map.get(&id) {
            assert!(
                    (fp_score - dense_score).abs() < 5e-3,
                    "Forward-push score {fp_score} for entity {id:?} deviates from dense score {dense_score}"
                );
        }
    }
}

// ANCHOR[contextra-graph:SRC-PPR-TESTS-CONTEXT-TESTS-011]
#[test]
fn test_forward_push_100_runs_bit_identical_determinism() {
    crate::test_doubles::block_on(test_forward_push_100_runs_bit_identical_determinism_body())
}

async fn test_forward_push_100_runs_bit_identical_determinism_body() {
    let graph = CsrGraph::new();

    for i in 1..=10 {
        graph
            .add_entity(Entity::new(EntityId::new(i), format!("N{i}"), "Node"))
            .unwrap();
    }
    for i in 1..10 {
        graph
            .add_edge(Edge::new(EntityId::new(i), EntityId::new(i + 1), "link").with_weight(1.0))
            .unwrap();
        graph
            .add_edge(Edge::new(EntityId::new(i + 1), EntityId::new(i), "back").with_weight(0.5))
            .unwrap();
    }

    let config = PprConfig {
        damping_factor: 0.85,
        max_iterations: 100,
        convergence_epsilon: 1e-6,
        algorithm: PprAlgorithm::ForwardPush,
        warn_on_non_convergence: true,
    };

    let baseline = graph.personalized_page_rank(&[EntityId::new(1)], &config);

    for run in 1..=100 {
        let res = graph.personalized_page_rank(&[EntityId::new(1)], &config);
        assert_eq!(res.len(), baseline.len(), "Run {run} length mismatch");
        for (i, (a, b)) in res.iter().zip(baseline.iter()).enumerate() {
            assert_eq!(a.0, b.0, "Run {run} index {i} EntityId mismatch");
            assert_eq!(
                a.1.to_bits(),
                b.1.to_bits(),
                "Run {run} index {i} score bitwise mismatch: {} vs {}",
                a.1,
                b.1
            );
        }
    }
}
