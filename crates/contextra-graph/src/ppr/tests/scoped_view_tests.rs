//! Differenzialtests für PPR über die `ScopedView` (`G6a`, `GX-16`, `GX-17`).
//!
//! # Zweck
//! Hält das Ergebnis des früheren Kopierpfads (gefiltertes, kompaktiertes `GraphInner`) als
//! Golden fest und prüft, dass der Lesepfad den Schreiber-Lock nie nimmt.

use crate::csr::visibility::is_edge_visible;
use crate::csr::{CsrGraph, GraphInner};
use crate::ppr::{compute_ppr_with_context, DeletedView, PprContext};
use contextra_ports::{AllSources, AllowedSources, GraphIndex, SourceScope};
use contextra_types::{DocId, Entity, EntityId, PprAlgorithm, PprConfig};
use std::collections::BTreeMap;
use std::sync::mpsc;
use std::time::Duration;

/// Referenz: der Kopierpfad vor `G6a`. Baut ein neues `GraphInner` aus den sichtbaren
/// Kanten, kompaktiert es und rechnet darauf ohne Scope.
fn copy_ppr_at(
    inner: &GraphInner,
    seeds: &[EntityId],
    config: &PprConfig,
    deleted: &DeletedView,
    scope: &dyn SourceScope,
) -> Vec<(EntityId, f32)> {
    let mut snapshot = GraphInner::new();
    snapshot.id_map = inner.id_map.clone();
    snapshot.reverse_map = inner.reverse_map.clone();
    snapshot.entities = inner.entities.clone();
    let mut pending = 0;
    for i in 0..inner.reverse_map.len() {
        for edge in inner.node_edges(i) {
            if is_edge_visible(&edge, scope, None) {
                pending += 1;
                snapshot.pending_edges.push_edge(i, edge);
            }
        }
    }
    snapshot.pending_edge_count = pending;
    snapshot.compact();
    let view = crate::ppr::ScopedView::new(&snapshot, None, deleted);
    compute_ppr_with_context(&view, seeds, config, &mut PprContext::new())
}

/// Deterministischer Graph: 40 Knoten, Kanten aus vier Quellen und ohne Quelle; ein Teil
/// liegt nach dem `compact` noch als Pending-Kante vor.
fn build_graph() -> CsrGraph {
    let graph = CsrGraph::new();
    for i in 1..=40u64 {
        graph
            .insert_entity_direct(Entity::new(EntityId::new(i), format!("N{i}"), "T"))
            .unwrap();
    }
    let mut state = 0x9E37_79B9_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        state >> 33
    };
    for round in 0..160 {
        let from = next() % 40 + 1;
        let to = next() % 40 + 1;
        let weight = (next() % 9 + 1) as f32 / 4.0;
        let source = match next() % 5 {
            0 => None,
            s => Some(DocId::new(s)),
        };
        graph
            .insert_edge_direct_with_validity(
                EntityId::new(from),
                EntityId::new(to),
                weight,
                None,
                None,
                source,
            )
            .unwrap();
        if round == 100 {
            graph.compact();
        }
    }
    graph
}

fn as_map(res: &[(EntityId, f32)]) -> BTreeMap<EntityId, f32> {
    res.iter().copied().collect()
}

// ANCHOR[contextra-graph:SRC-PPR-TESTS-SCOPED-VIEW-001]
#[test]
fn scoped_view_matches_copy_golden() {
    let graph = build_graph();
    let deleted = graph.deleted_view();
    let inner = graph.inner_read();
    assert!(inner.pending_edge_count > 0, "Test braucht Pending-Kanten");

    let scopes: Vec<Box<dyn SourceScope>> = vec![
        Box::new(AllSources),
        Box::new(AllowedSources([DocId::new(1), DocId::new(2)].into())),
        Box::new(AllowedSources([DocId::new(3)].into())),
        Box::new(AllowedSources(Default::default())),
    ];
    for algorithm in [PprAlgorithm::ForwardPush, PprAlgorithm::DensePowerIteration] {
        let config = PprConfig {
            algorithm,
            max_iterations: 200,
            ..PprConfig::default()
        };
        for scope in &scopes {
            for seed in [1u64, 7, 23] {
                let seeds = [EntityId::new(seed)];
                let golden = as_map(&copy_ppr_at(
                    &inner,
                    &seeds,
                    &config,
                    &deleted,
                    scope.as_ref(),
                ));
                let actual = as_map(
                    &graph
                        .personalized_page_rank_at(&seeds, &config, scope.as_ref())
                        .unwrap(),
                );
                assert_eq!(
                    golden.keys().collect::<Vec<_>>(),
                    actual.keys().collect::<Vec<_>>(),
                    "{algorithm:?}, Seed {seed}"
                );
                for (id, g) in &golden {
                    let a = actual.get(id).copied().unwrap_or(f32::NAN);
                    assert!((g - a).abs() <= 1e-5, "{algorithm:?}, {id:?}: {g} vs {a}");
                }
            }
        }
    }
}

// ANCHOR[contextra-graph:SRC-PPR-TESTS-SCOPED-VIEW-002]
/// `I-GRA-7`: PPR auf einem Graphen mit Pending-Kanten läuft, während ein Schreiber den
/// `writer`-Lock hält.
#[test]
fn ppr_does_not_take_writer_lock() {
    let graph = build_graph();
    assert!(graph.inner_read().pending_edge_count > 0);
    let guard = graph.writer.lock();
    let (tx, rx) = mpsc::channel();
    std::thread::scope(|s| {
        s.spawn(|| {
            let res = graph.personalized_page_rank_at(
                &[EntityId::new(1)],
                &PprConfig::default(),
                &AllSources,
            );
            let _ = tx.send(res.map(|r| r.len()));
        });
        let outcome = rx.recv_timeout(Duration::from_secs(5));
        drop(guard);
        assert!(
            matches!(outcome, Ok(Ok(n)) if n > 0),
            "PPR wartet auf den Schreiber: {outcome:?}"
        );
    });
}

// ANCHOR[contextra-graph:SRC-PPR-TESTS-SCOPED-VIEW-003]
/// Globaler PageRank liest Pending-Kanten ohne `compact` und rechnet wie nach `compact`.
#[test]
fn pagerank_reads_pending_without_compact() {
    let graph = build_graph();
    assert!(graph.inner_read().pending_edge_count > 0);
    let before = graph.pagerank(0.85, 100, 1e-7);
    assert!(
        graph.inner_read().pending_edge_count > 0,
        "Lesen kompaktiert nicht"
    );
    graph.compact();
    let after = graph.pagerank(0.85, 100, 1e-7);
    assert_eq!(before.len(), after.len());
    for (id, b) in &before {
        let a = after.get(id).copied().unwrap_or(f32::NAN);
        assert!((a - b).abs() <= 1e-5, "{id:?}: {b} vs {a}");
    }
}
