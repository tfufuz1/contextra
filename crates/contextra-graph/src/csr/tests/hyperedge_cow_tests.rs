//! Differenz- und Isolationstests für die geshardeten Hyperkanten-Maps (`N9-GRAPH-3`).
//!
//! # Zweck
//! Vergleicht `hyperedges`, `hyperedge_index`, `doc_to_hyperedges` und `child_to_parents` nach
//! jedem Schritt mit einem `BTreeMap`/`BTreeSet`-Referenzmodell und prüft, dass früher
//! gezogene Snapshots von späteren Mutationen unberührt bleiben.

// Tests: unwrap/expect erlaubt
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use super::super::*;
use crate::csr::inner::GraphInner;
use crate::csr::types::EdgeType;
use crate::hyperedge::{HyperEdge, HyperEdgeId, RoleBinding, RoleId};
use contextra_types::{DocId, EntityId, TxId};
use proptest::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Struktur einer Kante: Dokument, Teilnehmer, Kindkanten.
type Shape = (Option<DocId>, Vec<EntityId>, Vec<HyperEdgeId>);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Model {
    /// id -> aktiv?
    edges: BTreeMap<HyperEdgeId, bool>,
    by_entity: BTreeMap<EntityId, BTreeSet<HyperEdgeId>>,
    by_doc: BTreeMap<DocId, BTreeSet<HyperEdgeId>>,
    parents: BTreeMap<HyperEdgeId, BTreeSet<HyperEdgeId>>,
    /// Kopie der Struktur je Kante, um beim Retire zu deindizieren.
    shape: BTreeMap<HyperEdgeId, Shape>,
}

impl Model {
    fn insert(&mut self, e: &HyperEdge) {
        let ents: Vec<EntityId> = e.participants.iter().map(|p| p.entity).collect();
        let kids: Vec<HyperEdgeId> = e.child_edge_ids.to_vec();
        if let Some(d) = e.source_doc_id {
            self.by_doc.entry(d).or_default().insert(e.id);
        }
        for &p in &ents {
            self.by_entity.entry(p).or_default().insert(e.id);
        }
        for &c in &kids {
            self.parents.entry(c).or_default().insert(e.id);
        }
        self.shape.insert(e.id, (e.source_doc_id, ents, kids));
        self.edges.insert(e.id, true);
    }

    fn retire(&mut self, id: HyperEdgeId) {
        if self.edges.get(&id) != Some(&true) {
            return;
        }
        self.edges.insert(id, false);
        let Some((doc, ents, kids)) = self.shape.get(&id).cloned() else {
            return;
        };
        fn drop_member<K: Ord + Copy>(
            m: &mut BTreeMap<K, BTreeSet<HyperEdgeId>>,
            k: K,
            id: HyperEdgeId,
        ) {
            if let Some(s) = m.get_mut(&k) {
                s.remove(&id);
                if s.is_empty() {
                    m.remove(&k);
                }
            }
        }
        if let Some(d) = doc {
            drop_member(&mut self.by_doc, d, id);
        }
        for p in ents {
            drop_member(&mut self.by_entity, p, id);
        }
        for c in kids {
            drop_member(&mut self.parents, c, id);
        }
    }
}

fn view(inner: &GraphInner) -> Model {
    let mut m = Model::default();
    for (&id, e) in inner.hyperedges.iter() {
        m.edges.insert(id, e.tx_valid_to.is_none());
    }
    for (&k, set) in inner.hyperedge_index.iter() {
        m.by_entity.insert(k, set.iter().copied().collect());
    }
    for (&k, set) in inner.doc_to_hyperedges.iter() {
        m.by_doc.insert(k, set.iter().copied().collect());
    }
    for (&k, set) in inner.child_to_parents.iter() {
        m.parents.insert(k, set.iter().copied().collect());
    }
    m
}

fn same_view(a: &Model, b: &Model) -> bool {
    a.edges == b.edges
        && a.by_entity == b.by_entity
        && a.by_doc == b.by_doc
        && a.parents == b.parents
}

#[derive(Clone, Debug)]
enum Op {
    Insert {
        doc: Option<u8>,
        ents: (u8, u8, u8),
        child: Option<u8>,
    },
    Retire(u8),
    Batch {
        retire: u8,
        doc: Option<u8>,
        ents: (u8, u8),
    },
    Compact,
    Snapshot,
}

fn op_strategy() -> impl Strategy<Value = Op> {
    prop_oneof![
        4 => (proptest::option::of(0u8..6), (0u8..12, 0u8..12, 0u8..12), proptest::option::of(0u8..255))
            .prop_map(|(doc, ents, child)| Op::Insert { doc, ents, child }),
        2 => (0u8..255).prop_map(Op::Retire),
        2 => (0u8..255, proptest::option::of(0u8..6), (0u8..12, 0u8..12))
            .prop_map(|(retire, doc, ents)| Op::Batch { retire, doc, ents }),
        1 => Just(Op::Compact),
        1 => Just(Op::Snapshot),
    ]
}

fn make_edge(id: u64, doc: Option<u8>, ents: &[u8], child: Option<HyperEdgeId>) -> HyperEdge {
    let bindings: Vec<RoleBinding> = ents
        .iter()
        .enumerate()
        .map(|(i, &e)| RoleBinding::new(RoleId::new(i as u32 + 1), EntityId::new(u64::from(e) + 1)))
        .collect();
    let mut edge = HyperEdge::new(HyperEdgeId::new(id), EdgeType::Default, bindings, 1.0)
        .with_source_doc_id(doc.map(|d| DocId::new(u64::from(d) + 1)));
    if let Some(c) = child {
        edge = edge.with_child_edge_ids(vec![c]);
    }
    edge
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Differenzialtest: jede Operationsfolge liefert dieselbe Sicht wie das Referenzmodell,
    /// und jeder gezogene Snapshot bleibt bitgleich zu seinem Modellstand.
    #[test]
    fn prop_hyperedge_cow_matches_reference_model(ops in proptest::collection::vec(op_strategy(), 1..60)) {
        let graph = CsrGraph::new();
        let mut model = Model::default();
        let mut next_id = 1u64;
        let mut held: Vec<(Arc<GraphInner>, Model)> = Vec::new();
        let mut tx = 100u64;

        for op in ops {
            match op {
                Op::Insert { doc, ents, child } => {
                    let ids: Vec<HyperEdgeId> = model.edges.keys().copied().collect();
                    let child = child.and_then(|c| ids.get(usize::from(c) % ids.len().max(1)).copied());
                    let e = make_edge(next_id, doc, &[ents.0, ents.1, ents.2], child);
                    next_id += 1;
                    model.insert(&e);
                    graph.insert_hyperedge_direct(e);
                }
                Op::Retire(r) => {
                    let ids: Vec<HyperEdgeId> = model.edges.keys().copied().collect();
                    if let Some(&id) = ids.get(usize::from(r) % ids.len().max(1)) {
                        tx += 1;
                        let was_active = model.edges.get(&id) == Some(&true);
                        prop_assert_eq!(graph.tombstone_hyperedge(id, TxId::new(tx)), was_active);
                        model.retire(id);
                    }
                }
                Op::Batch { retire, doc, ents } => {
                    let ids: Vec<HyperEdgeId> = model.edges.keys().copied().collect();
                    let victim = ids.get(usize::from(retire) % ids.len().max(1)).copied();
                    let e = make_edge(next_id, doc, &[ents.0, ents.1.wrapping_add(1) % 12], None);
                    next_id += 1;
                    tx += 1;
                    let tomb: Vec<HyperEdgeId> = victim.into_iter().collect();
                    graph.commit_super_edge_batch(&tomb, vec![e.clone()], TxId::new(tx)).unwrap();
                    for id in tomb { model.retire(id); }
                    model.insert(&e);
                }
                Op::Compact => graph.compact(),
                Op::Snapshot => held.push(((*graph.inner_read()).clone(), model.clone())),
            }
            let now = view(&graph.inner_read());
            prop_assert!(same_view(&now, &model), "Sicht weicht ab: {:?} vs {:?}", now, model);
            // Iterationsreihenfolge der Index-Mengen ist sortiert (Determinismus).
            for (_, set) in graph.inner_read().hyperedge_index.iter() {
                let v: Vec<_> = set.iter().copied().collect();
                let mut s = v.clone();
                s.sort_unstable();
                prop_assert_eq!(v, s);
            }
        }
        for (snap, expected) in &held {
            prop_assert!(same_view(&view(snap), expected), "gehaltener Snapshot hat sich verändert");
        }
    }
}

/// Ein vor der Mutation gezogener Snapshot bleibt unberührt (alle vier Strukturen).
#[test]
fn held_snapshot_is_isolated_from_later_hyperedge_mutations() {
    let graph = CsrGraph::new();
    for i in 1..=50u64 {
        graph.insert_hyperedge_direct(make_edge(
            i,
            Some((i % 5) as u8),
            &[(i % 12) as u8, ((i + 3) % 12) as u8],
            None,
        ));
    }
    let snap = (*graph.inner_read()).clone();
    let before = view(&snap);

    for i in 51..=120u64 {
        graph.insert_hyperedge_direct(make_edge(
            i,
            Some((i % 7) as u8),
            &[(i % 12) as u8, ((i + 1) % 12) as u8],
            Some(HyperEdgeId::new(i - 50)),
        ));
    }
    for i in 1..=30u64 {
        graph.tombstone_hyperedge(HyperEdgeId::new(i), TxId::new(500 + i));
    }

    assert_eq!(view(&snap), before);
    assert_eq!(snap.hyperedges.len(), 50);
    assert_ne!(view(&graph.inner_read()), before);
}
