//! Direkte Kanten-Einfügungen ohne Entitäts-Anlage (Laden, Benchmarks, Tests).
//!
//! # Zweck
//! Dünne Hüllen um [`CsrGraph::apply`]: Jede Einfügung ist ein Batch mit einer Kante und
//! wird sofort veröffentlicht (`D-150`).

use super::super::graph_index::mutations::GraphBatch;
use super::CsrGraph;
use contextra_types::{DocId, Edge, EntityId, Result};

fn edge(
    from: EntityId,
    to: EntityId,
    weight: f32,
    business_valid_from: Option<i64>,
    business_valid_to: Option<i64>,
    source_doc_id: Option<DocId>,
) -> Edge {
    let mut edge = Edge::new(from, to, "").with_weight(weight);
    edge.business_valid_from = business_valid_from;
    edge.business_valid_to = business_valid_to;
    edge.source_doc_id = source_doc_id;
    edge
}

impl CsrGraph {
    /// Fügt eine Kante ohne Geschäftszeit und Herkunft ein.
    ///
    /// # Errors
    /// `InvalidInput` bei nicht endlichem oder negativem Gewicht.
    pub fn insert_edge_direct(&self, from: EntityId, to: EntityId, weight: f32) -> Result<()> {
        self.insert_edge_direct_with_validity(from, to, weight, None, None, None)
    }

    /// Fügt eine Kante mit Geschäftszeitfenster `[von, bis)` und Herkunft ein.
    ///
    /// # Errors
    /// `InvalidInput` bei nicht endlichem oder negativem Gewicht.
    pub fn insert_edge_direct_with_validity(
        &self,
        from: EntityId,
        to: EntityId,
        weight: f32,
        business_valid_from: Option<i64>,
        business_valid_to: Option<i64>,
        source_doc_id: Option<DocId>,
    ) -> Result<()> {
        let mut batch = GraphBatch::new();
        batch.add_edge(edge(
            from,
            to,
            weight,
            business_valid_from,
            business_valid_to,
            source_doc_id,
        ));
        self.apply(batch)
    }

    // ANCHOR[contextra-graph:SRC-CSR-GRAPH-WRITE-EDGE-MUTATION-001]
    /// Lädt eine persistierte Kante in den Speicher (gleiche Semantik wie
    /// [`Self::insert_edge_direct_with_validity`]).
    ///
    /// # Errors
    /// `InvalidInput` bei nicht endlichem oder negativem Gewicht.
    pub fn load_edge_direct(
        &self,
        from: EntityId,
        to: EntityId,
        weight: f32,
        business_valid_from: Option<i64>,
        business_valid_to: Option<i64>,
        source_doc_id: Option<DocId>,
    ) -> Result<()> {
        self.insert_edge_direct_with_validity(
            from,
            to,
            weight,
            business_valid_from,
            business_valid_to,
            source_doc_id,
        )
    }
}
