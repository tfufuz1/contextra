// ANCHOR[contextra-graph:SRC-CSR-GRAPH-INDEX-MUTATIONS-001]
//! Schreibseite von `CsrGraph`: atomare Batches (graph `G5`, `D-150`).
//!
//! # Zweck
//! Ein [`GraphBatch`] wird mit [`CsrGraph::apply`] ganz oder gar nicht übernommen und mit
//! einem einzigen `publish()` sichtbar (`I-GRA-3`). Der Graph führt kein Staging und keine
//! eigenen Transaktionen: Die Atomarität eines Commits liefert der Aufrufer (ab `G7` der
//! `CommitApplier`), Sichtbarkeit entscheidet beim Lesen der `SourceScope`.

use ahash::AHashSet as HashSet;

use contextra_types::{ContextraError, DocId, Edge, Entity, EntityId, Result};

use super::super::graph_write::CsrGraph;
use super::super::inner::{sentinel_entity, GraphInner};
use super::super::types::{EdgePayload, InternalIndex};

/// Eine Änderung in einem [`GraphBatch`].
#[derive(Debug, Clone)]
pub(crate) enum GraphOp {
    UpsertEntity(Entity),
    AddEdge(Edge),
    RemoveEdge(EntityId, EntityId),
    RemoveEntity(EntityId),
}

/// Geordnete Folge von Graph-Änderungen, die atomar übernommen wird.
#[derive(Debug, Clone, Default)]
pub struct GraphBatch {
    pub(crate) ops: Vec<GraphOp>,
}

impl GraphBatch {
    /// Leerer Batch.
    pub fn new() -> Self {
        Self::default()
    }

    /// Legt eine Entität an oder ersetzt sie.
    pub fn upsert_entity(&mut self, entity: Entity) -> &mut Self {
        self.ops.push(GraphOp::UpsertEntity(entity));
        self
    }

    /// Fügt eine gerichtete Kante hinzu; Herkunft und Geschäftszeit kommen aus `edge`.
    pub fn add_edge(&mut self, edge: Edge) -> &mut Self {
        self.ops.push(GraphOp::AddEdge(edge));
        self
    }

    /// Entfernt alle Kanten `from → to` physisch.
    pub fn remove_edge(&mut self, from: EntityId, to: EntityId) -> &mut Self {
        self.ops.push(GraphOp::RemoveEdge(from, to));
        self
    }

    /// Entfernt eine Entität samt ein- und ausgehender Kanten physisch.
    pub fn remove_entity(&mut self, entity: EntityId) -> &mut Self {
        self.ops.push(GraphOp::RemoveEntity(entity));
        self
    }

    /// Prüft alle Änderungen, bevor irgendetwas übernommen oder geschrieben wird.
    pub(crate) fn validate(&self) -> Result<()> {
        for op in &self.ops {
            match op {
                GraphOp::UpsertEntity(entity) => reject_reserved_id(entity.id)?,
                GraphOp::AddEdge(edge) => {
                    reject_reserved_id(edge.from)?;
                    reject_reserved_id(edge.to)?;
                    // Quelle 0 ist im CSR der Platzhalter für „ohne Quelle“ (`source_doc_ids`).
                    if edge.source_doc_id == Some(DocId::new(0)) {
                        return Err(ContextraError::InvalidInput(
                            "source DocId 0 is reserved and cannot be used".into(),
                        ));
                    }
                    if !edge.weight.is_finite() || edge.weight < 0.0 {
                        return Err(ContextraError::InvalidInput(
                            format!(
                                "Invalid edge weight {}: weight must be finite and non-negative",
                                edge.weight
                            )
                            .into(),
                        ));
                    }
                }
                GraphOp::RemoveEdge(..) | GraphOp::RemoveEntity(_) => {}
            }
        }
        Ok(())
    }
}

/// `EntityId(0)` markiert leere Plätze im Entitätsvektor (`sentinel_entity`) und ist
/// deshalb als Nutzer-ID reserviert (`GX-19`).
fn reject_reserved_id(id: EntityId) -> Result<()> {
    if id == EntityId::new(0) {
        return Err(ContextraError::InvalidInput(
            "EntityId 0 is reserved and cannot be used".into(),
        ));
    }
    Ok(())
}

/// Vorgemerkte physische Entfernungen innerhalb eines Batches.
#[derive(Default)]
struct Removals {
    edges: HashSet<(InternalIndex, InternalIndex)>,
    nodes: HashSet<InternalIndex>,
    /// Eine neue Kante hat eine ältere mit gleicher Identität `(from, to, source)` ersetzt;
    /// die ältere wird beim nächsten `flush` entfernt (§5.3).
    replaced: bool,
}

impl Removals {
    fn is_empty(&self) -> bool {
        self.edges.is_empty() && self.nodes.is_empty() && !self.replaced
    }

    fn touches(&self, from: InternalIndex, to: InternalIndex) -> bool {
        self.edges.contains(&(from, to)) || self.nodes.contains(&from) || self.nodes.contains(&to)
    }

    /// Entfernt alle vorgemerkten Kanten physisch und leert die Vormerkung.
    fn flush(&mut self, inner: &mut GraphInner) {
        if self.is_empty() {
            return;
        }
        let removals = std::mem::take(self);
        inner.rebuild_edges(|from, edges| {
            edges.retain(|edge| !removals.touches(from, edge.target));
            if removals.replaced {
                keep_newest_per_identity(edges);
            }
        });
    }
}

/// Behält je `(target, source)` nur die zuletzt eingefügte Kante; Reihenfolge bleibt.
fn keep_newest_per_identity(edges: &mut Vec<EdgePayload>) {
    let mut seen = HashSet::new();
    let mut newest_first: Vec<EdgePayload> = edges
        .drain(..)
        .rev()
        .filter(|e| seen.insert((e.target, e.source_doc_id)))
        .collect();
    newest_first.reverse();
    *edges = newest_first;
}

fn upsert_entity(inner: &mut GraphInner, entity: Entity) {
    let idx = inner.get_or_create_index(entity.id);
    if idx >= inner.entities.len() {
        inner.entities.resize(idx + 1, sentinel_entity());
    }
    if let Some(slot) = inner.entities.get_mut(idx) {
        *slot = entity;
    }
    inner.is_dirty = true;
}

fn add_edge(inner: &mut GraphInner, removals: &mut Removals, edge: Edge) {
    let from_idx = inner.get_or_create_index(edge.from);
    let to_idx = inner.get_or_create_index(edge.to);
    // Eine Kante nach ihrer Entfernung im selben Batch darf nicht mit entfernt werden.
    if removals.touches(from_idx, to_idx) {
        removals.flush(inner);
    }
    if inner.has_edge_identity(from_idx, to_idx, edge.source_doc_id) {
        removals.replaced = true;
    }
    if let Some(doc_id) = edge.source_doc_id {
        std::sync::Arc::make_mut(&mut inner.doc_to_edges)
            .entry(doc_id)
            .or_default()
            .insert((edge.from, edge.to));
    }
    inner.add_to_out_weight_sum(from_idx, edge.weight);
    inner.pending_edges.push_edge(
        from_idx,
        EdgePayload {
            target: to_idx,
            weight: edge.weight,
            business_valid_from: edge.business_valid_from,
            business_valid_to: edge.business_valid_to,
            source_doc_id: edge.source_doc_id,
        },
    );
    inner.pending_edge_count += 1;
    inner.is_dirty = true;
}

fn remove_entity(inner: &mut GraphInner, removals: &mut Removals, entity: EntityId) {
    let Some(idx) = inner.id_map.get(&entity).copied() else {
        return;
    };
    // Ohne `id_map`-Eintrag gilt die Entität als entfernt (`is_entity_deleted`); ein späteres
    // Wiederanlegen erhält einen neuen Index.
    inner.id_map.remove(&entity);
    if let Some(slot) = inner.entities.get_mut(idx) {
        *slot = sentinel_entity();
    }
    removals.nodes.insert(idx);
    inner.is_dirty = true;
}

impl CsrGraph {
    /// Übernimmt `batch` atomar: Bei einem Fehler bleibt der veröffentlichte Stand unverändert,
    /// sonst wird er mit genau einem `publish()` ersetzt.
    ///
    /// # Errors
    /// `InvalidInput` bei nicht endlichem oder negativem Kantengewicht.
    pub fn apply(&self, batch: GraphBatch) -> Result<()> {
        batch.validate()?;
        if batch.ops.is_empty() {
            return Ok(());
        }
        let mut inner = self.inner_write();
        let mut removals = Removals::default();
        for op in batch.ops {
            match op {
                GraphOp::UpsertEntity(entity) => upsert_entity(&mut inner, entity),
                GraphOp::AddEdge(edge) => add_edge(&mut inner, &mut removals, edge),
                GraphOp::RemoveEdge(from, to) => {
                    if let (Some(&f), Some(&t)) = (inner.id_map.get(&from), inner.id_map.get(&to)) {
                        removals.edges.insert((f, t));
                    }
                }
                GraphOp::RemoveEntity(entity) => remove_entity(&mut inner, &mut removals, entity),
            }
        }
        removals.flush(&mut inner);
        if inner.pending_edge_count >= self.config.rebuild_threshold {
            inner.compact();
        }
        inner.publish();
        Ok(())
    }

    /// Legt eine Entität an oder ersetzt sie (Batch mit einer Änderung).
    pub fn add_entity(&self, entity: Entity) -> Result<()> {
        let mut batch = GraphBatch::new();
        batch.upsert_entity(entity);
        self.apply(batch)
    }

    /// Fügt eine gerichtete Kante hinzu (Batch mit einer Änderung).
    ///
    /// # Errors
    /// `InvalidInput` bei nicht endlichem oder negativem Gewicht.
    pub fn add_edge(&self, edge: Edge) -> Result<()> {
        let mut batch = GraphBatch::new();
        batch.add_edge(edge);
        self.apply(batch)
    }

    /// Entfernt alle Kanten `from → to` physisch (Batch mit einer Änderung).
    pub fn remove_edge(&self, from: EntityId, to: EntityId) -> Result<()> {
        let mut batch = GraphBatch::new();
        batch.remove_edge(from, to);
        self.apply(batch)
    }

    /// Entfernt eine Entität samt Kanten physisch (Batch mit einer Änderung).
    /// Unbekannte Entitäten sind ein No-op.
    pub fn remove_entity(&self, entity: EntityId) -> Result<()> {
        let mut batch = GraphBatch::new();
        batch.remove_entity(entity);
        self.apply(batch)
    }
}

#[cfg(test)]
impl CsrGraph {
    /// Testhelfer: Kante in beide Richtungen mit demselben Label.
    pub(crate) fn add_bidirectional(
        &self,
        from: EntityId,
        to: EntityId,
        label: &str,
    ) -> Result<()> {
        let mut batch = GraphBatch::new();
        batch
            .add_edge(Edge::new(from, to, label))
            .add_edge(Edge::new(to, from, label));
        self.apply(batch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use contextra_types::Entity;
    use std::sync::Arc;

    fn graph_mit_knoten(ids: &[u64]) -> CsrGraph {
        let graph = CsrGraph::new();
        let mut batch = GraphBatch::new();
        for &id in ids {
            batch.upsert_entity(Entity::new(EntityId::new(id), "N", "T"));
        }
        graph.apply(batch).unwrap(); // unwrap
        graph
    }

    #[test]
    fn ungueltiger_batch_veroeffentlicht_nichts() {
        let graph = graph_mit_knoten(&[1, 2]);
        let vorher = graph.inner_read();
        let mut batch = GraphBatch::new();
        batch
            .add_edge(Edge::new(EntityId::new(1), EntityId::new(2), "ok"))
            .add_edge(Edge::new(EntityId::new(2), EntityId::new(1), "bad").with_weight(f32::NAN));
        assert!(graph.apply(batch).is_err());
        assert!(
            Arc::ptr_eq(&vorher, &graph.inner_read()),
            "kein publish bei Fehler"
        );
        assert_eq!(graph.edge_count(), 0);
    }

    #[test]
    fn batch_veroeffentlicht_genau_einmal() {
        let graph = graph_mit_knoten(&[1, 2, 3]);
        let vorher = graph.inner_read();
        let mut batch = GraphBatch::new();
        batch
            .add_edge(Edge::new(EntityId::new(1), EntityId::new(2), "a"))
            .add_edge(Edge::new(EntityId::new(2), EntityId::new(3), "b"));
        graph.apply(batch).unwrap(); // unwrap
                                     // Der alte Snapshot bleibt unverändert: beide Kanten erscheinen gemeinsam.
        assert_eq!(vorher.pending_edge_count + vorher.targets.len(), 0);
        assert_eq!(graph.edge_count(), 2);
    }

    #[test]
    fn entfernen_und_neu_anlegen_im_selben_batch() {
        let graph = graph_mit_knoten(&[1, 2]);
        graph
            .add_edge(Edge::new(EntityId::new(1), EntityId::new(2), "alt").with_weight(0.5))
            .unwrap(); // unwrap
        let mut batch = GraphBatch::new();
        batch
            .remove_edge(EntityId::new(1), EntityId::new(2))
            .add_edge(Edge::new(EntityId::new(1), EntityId::new(2), "neu").with_weight(0.9));
        graph.apply(batch).unwrap(); // unwrap
        assert_eq!(graph.edge_count(), 1, "alte Kante physisch entfernt");
        let w = graph.neighbors_with_weights(EntityId::new(1));
        assert_eq!(w, vec![(EntityId::new(2), 0.9)]);
    }

    #[test]
    fn entfernte_entitaet_verliert_kanten() {
        let graph = graph_mit_knoten(&[1, 2, 3]);
        graph
            .add_bidirectional(EntityId::new(1), EntityId::new(2), "r")
            .unwrap(); // unwrap
        graph
            .add_edge(Edge::new(EntityId::new(2), EntityId::new(3), "r"))
            .unwrap(); // unwrap
        graph.remove_entity(EntityId::new(2)).unwrap(); // unwrap
        assert_eq!(graph.edge_count(), 0);
        assert!(graph.neighbors(EntityId::new(1)).is_empty());
    }
}
