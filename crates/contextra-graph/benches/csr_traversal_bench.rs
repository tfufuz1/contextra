//! Benchmarks für den Compressed Sparse Row (CSR) Graphen.
//!
//! # Zweck
//! Misst auf synthetischen Graphen: 1-Hop/2-Hop-Abfragen mit und ohne Delta-Kanten,
//! Commit einer Einzelkante (Delta-Puffer gegen Neuaufbau), Kompaktierung, 2-Hop über
//! einen Hub und PPR (Forward-Push gegen Power-Iteration).
//! Reine Messung ohne Regressions-Gate; Speicherverbrauch wird nicht gemessen.

// Benchmark: unwrap/cast erlaubt
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::cast_possible_truncation
)]

use contextra_graph::csr::CsrGraph;
use contextra_graph::csr::CsrGraphConfig;
use contextra_ports::GraphIndex;
use contextra_types::{Edge, PprAlgorithm, PprConfig};
use contextra_types::{Entity, EntityId, TxId};
use criterion::{black_box, criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion};
use std::sync::Arc;
use tokio::runtime::Runtime;

fn build_test_graph(rt: &Runtime, n_nodes: usize, n_edges: usize) -> Arc<CsrGraph> {
    let graph = Arc::new(CsrGraph::with_config(
        contextra_graph::csr::CsrGraphConfig {
            rebuild_threshold: 10_000_000,
            ..Default::default()
        },
    ));
    rt.block_on(async {
        for i in 0..n_nodes {
            graph
                .insert_entity_direct(Entity::new(
                    EntityId::new(i as u64),
                    format!("Node_{i}"),
                    "TestEntity",
                ))
                .unwrap();
        }
        let tx = TxId::new(1);
        let mut seed = 42u64;
        for _ in 0..n_edges {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let src = (seed as usize) % n_nodes;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let dst = (seed as usize) % n_nodes;
            GraphIndex::add_edge(
                graph.as_ref(),
                tx,
                contextra_types::Edge::new(
                    EntityId::new(src as u64),
                    EntityId::new(dst as u64),
                    "link",
                )
                .with_weight(1.0),
            )
            .await
            .unwrap();
        }
        graph.commit(tx).await.unwrap();
        graph.compact();
    });
    graph
}

fn build_test_graph_with_pending(
    rt: &Runtime,
    n_nodes: usize,
    n_edges: usize,
    pending_count: usize,
) -> Arc<CsrGraph> {
    let graph = build_test_graph(rt, n_nodes, n_edges);
    rt.block_on(async {
        let tx = TxId::new(999_999);
        let mut seed = 12345u64;
        for _ in 0..pending_count {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let src = (seed as usize) % n_nodes;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let dst = (seed as usize) % n_nodes;
            GraphIndex::add_edge(
                graph.as_ref(),
                tx,
                contextra_types::Edge::new(
                    EntityId::new(src as u64),
                    EntityId::new(dst as u64),
                    "pending_rel",
                )
                .with_weight(1.0),
            )
            .await
            .unwrap();
        }
        graph.commit(tx).await.unwrap();
        // Crucial: do NOT call compact() here so pending edges remain in pending_edges delta buffer.
    });
    graph
}

fn bench_csr_traversal(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let mut group = c.benchmark_group("CSR_Traversal");

    for (n, e) in [(1_000, 3_000), (10_000, 30_000)] {
        let graph = build_test_graph(&rt, n, e);

        // BFS-2-Hop-Traversal
        group.bench_with_input(
            BenchmarkId::new("bfs_2hop", format!("n={n}_e={e}")),
            &n,
            |b, _| {
                b.to_async(&rt).iter(|| async {
                    black_box(
                        graph
                            .traverse(black_box(EntityId::new(0)), 2)
                            .await
                            .expect("Traversierung"),
                    )
                });
            },
        );

        // get_neighbors (single-hop)
        group.bench_with_input(
            BenchmarkId::new("get_neighbors", format!("n={n}_e={e}")),
            &n,
            |b, _| {
                b.to_async(&rt).iter(|| async {
                    black_box(
                        graph
                            .neighbors(black_box(EntityId::new(0)))
                            .await
                            .expect("Traversierung"),
                    )
                });
            },
        );

        // Mit pending_edges (vor compact): Overhead messen
        let graph_dirty = build_test_graph_with_pending(&rt, n, e, 100); // 100 uncompacted edges
        group.bench_with_input(
            BenchmarkId::new("bfs_2hop_with_pending", format!("n={n}_e={e}_p=100")),
            &n,
            |b, _| {
                b.to_async(&rt).iter(|| async {
                    black_box(
                        graph_dirty
                            .traverse(black_box(EntityId::new(0)), 2)
                            .await
                            .expect("Traversierung"),
                    )
                });
            },
        );
    }
    group.finish();
}

/// Hub mit `degree` Blättern, erreichbar über Knoten 0; alle Kanten in einem Commit.
fn build_hub(rt: &Runtime, degree: u64) -> CsrGraph {
    let graph = CsrGraph::with_config(CsrGraphConfig {
        rebuild_threshold: 10_000_000,
        ..Default::default()
    });
    rt.block_on(async {
        let tx = TxId::new(1);
        for i in 0..degree + 2 {
            graph
                .insert_entity_direct(Entity::new(EntityId::new(i), "N", "Node"))
                .unwrap();
        }
        for (src, dst) in std::iter::once((0, 1)).chain((2..degree + 2).map(|leaf| (1, leaf))) {
            let edge = Edge::new(EntityId::new(src), EntityId::new(dst), "link");
            GraphIndex::add_edge(&graph, tx, edge).await.unwrap();
        }
        graph.commit(tx).await.unwrap();
        graph.compact();
    });
    graph
}

fn bench_mutation_and_compaction(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let mut group = c.benchmark_group("CSR_Mutation");
    group.sample_size(10);

    for (label, rebuild_threshold) in [("delta", 10_000_000), ("full_rebuild", 0)] {
        group.bench_function(BenchmarkId::new("commit_one_edge", label), |b| {
            b.iter_batched(
                || {
                    let graph = CsrGraph::with_config(CsrGraphConfig {
                        rebuild_threshold,
                        ..Default::default()
                    });
                    rt.block_on(async {
                        let tx = TxId::new(1);
                        for i in 0..10_000u64 {
                            let edge = Edge::new(
                                EntityId::new(i),
                                EntityId::new((i + 1) % 10_000),
                                "link",
                            );
                            GraphIndex::add_edge(&graph, tx, edge).await.unwrap();
                        }
                        graph.commit(tx).await.unwrap();
                        graph.compact();
                    });
                    graph
                },
                |graph| {
                    rt.block_on(async {
                        let tx = TxId::new(2);
                        let edge = Edge::new(EntityId::new(7), EntityId::new(5_000), "new");
                        GraphIndex::add_edge(&graph, tx, edge).await.unwrap();
                        graph.commit(tx).await.unwrap();
                    });
                    graph
                },
                BatchSize::PerIteration,
            );
        });
    }

    for edges in [10_000usize, 100_000] {
        group.bench_function(BenchmarkId::new("compact_1000_pending", edges), |b| {
            b.iter_batched(
                || build_test_graph_with_pending(&rt, edges, edges, 1_000),
                |graph| {
                    graph.compact();
                    graph
                },
                BatchSize::PerIteration,
            );
        });
    }
    group.finish();
}

fn bench_hub_and_ppr(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let mut group = c.benchmark_group("CSR_Hub_PPR");
    group.sample_size(10);

    for degree in [1_000u64, 100_000] {
        let graph = build_hub(&rt, degree);
        group.bench_function(BenchmarkId::new("bfs_2hop_hub", degree), |b| {
            b.to_async(&rt).iter(|| async {
                black_box(
                    graph
                        .traverse(black_box(EntityId::new(0)), 2)
                        .await
                        .expect("Traversierung"),
                )
            });
        });
    }

    let graph = build_test_graph(&rt, 5_000, 15_000);
    let seeds = [10, 100, 500, 1_000, 4_999].map(EntityId::new);
    for (label, algorithm) in [
        ("forward_push", PprAlgorithm::ForwardPush),
        ("power_iteration", PprAlgorithm::DensePowerIteration),
    ] {
        let config = PprConfig {
            damping_factor: 0.85,
            max_iterations: 100,
            convergence_epsilon: 1e-4,
            algorithm,
            warn_on_non_convergence: false,
        };
        group.bench_function(BenchmarkId::new("ppr_n=5000", label), |b| {
            b.to_async(&rt).iter(|| async {
                black_box(
                    graph
                        .personalized_page_rank(&seeds, &config)
                        .await
                        .expect("PPR"),
                )
            });
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_csr_traversal,
    bench_mutation_and_compaction,
    bench_hub_and_ppr
);
criterion_main!(benches);
