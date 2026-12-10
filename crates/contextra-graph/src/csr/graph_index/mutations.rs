// ANCHOR[contextra-graph:SRC-CSR-GRAPH-INDEX-MUTATIONS-001]
//! Schreibmethoden von `CsrGraph` (Anwenden; nicht Teil des lesenden `GraphIndex`-Ports, graph `G4`).
//!
//! # Zweck
//! Ermöglicht das transaktionale Hinzufügen und Entfernen von Kanten und Entitäten.

use std::sync::atomic::Ordering;

use contextra_types::{ContextraError, Entity, EntityId, Result, TxId};

use super::super::graph_write::CsrGraph;
use super::super::inner::sentinel_entity;
use super::super::types::{
    EdgePayload, PersistedEdgePayload, StagedEdgePayload, GRAPH_ENTITY_DELETED_PREFIX,
    GRAPH_ENTITY_PREFIX,
};
use super::super::visibility::is_suspicious_tx_id;
use super::collect_entity_incident_edges;

fn validate_tx_id_heuristic(tx: TxId, op_name: &str) {
    debug_assert!(
        tx != TxId::INVALID && tx.is_valid_origin(),
        "TxId {} verletzt AGT-GRAPH-001 Origin-Invariante — Sentinel TxId(0) oder Wall-Clock-abgeleitete IDs korrumpieren rollback_to_tx()-Kausalordnung",
        tx
    );
    if is_suspicious_tx_id(tx) {
        tracing::warn!(
            tx_id = tx.inner(),
            hint = if tx == TxId::INVALID { "Sentinel TxId(0)" } else { "Wall-Clock-ns-Bereich" },
            "AGT-GRAPH-001: Verdächtiger oder unallozierter TxId in {} (weder im plausiblen next_tx-Bereich noch im INTERNAL_BASE-Bereich [u64::MAX - 1_000_000]) — \
             möglicherweise unalloziert oder aus Wall-Clock-Nanosekunden abgeleitet.",
            op_name
        );
    }
}

impl CsrGraph {
    /// Entfernt eine Entität samt aller ein- und ausgehenden Kanten und schreibt
    /// bei angebundenem Storage den Löschmarker. Unbekannte Entitäten sind ein No-op.
    pub async fn remove_entity(&self, tx: TxId, entity: EntityId) -> Result<()> {
        let (target_idx, outgoing_targets, incoming_sources) = {
            let inner = self.inner_read();
            let idx = match inner.id_map.get(&entity) {
                Some(&i) => i,
                None => return Ok(()),
            };
            let (outgoing, incoming) = collect_entity_incident_edges(&inner, idx);
            (idx, outgoing, incoming)
        };

        for to_id in outgoing_targets {
            self.remove_edge(tx, entity, to_id).await?;
        }
        for from_id in incoming_sources {
            self.remove_edge(tx, from_id, entity).await?;
        }

        {
            let mut inner = self.inner_write();
            inner.id_map.remove(&entity);
            if let Some(slot) = inner.entities.get_mut(target_idx) {
                *slot = sentinel_entity();
            }
            inner.is_dirty = true;
            inner.publish();
        }

        if let Some(ref storage) = self.storage {
            let entity_key = [GRAPH_ENTITY_PREFIX, entity.as_bytes().as_slice()].concat();
            storage.delete(tx, &entity_key).await?;

            let deleted_key = [GRAPH_ENTITY_DELETED_PREFIX, entity.as_bytes().as_slice()].concat();
            storage
                .put(tx, &deleted_key, &tx.inner().to_le_bytes())
                .await?;
        }

        self.commit(tx);
        Ok(())
    }
}

impl CsrGraph {
    /// Stellt eine Entität für `tx` bereit; sichtbar nach [`CsrGraph::commit`].
    /// Mit angebundenem Storage wird sie zusätzlich persistiert.
    pub async fn add_entity(&self, tx: TxId, entity: Entity) -> Result<()> {
        validate_tx_id_heuristic(tx, "add_entity");
        {
            let mut inner = self.inner_write();
            std::sync::Arc::make_mut(&mut inner.staged_entities)
                .insert((tx, entity.id), entity.clone());
            inner.publish();
        }

        if let Some(ref storage) = self.storage {
            self.persist_entity(storage.as_ref(), tx, &entity).await?;
        }
        Ok(())
    }

    /// Stellt eine gerichtete Kante für `tx` bereit; sichtbar nach [`CsrGraph::commit`].
    ///
    /// # Errors
    /// `InvalidInput` bei nicht endlichem oder negativem Gewicht.
    pub async fn add_edge(&self, tx: TxId, edge: contextra_types::Edge) -> Result<()> {
        validate_tx_id_heuristic(tx, "add_edge");
        if !edge.weight.is_finite() || edge.weight < 0.0 {
            return Err(ContextraError::InvalidInput(
                format!(
                    "Invalid edge weight {}: weight must be finite and non-negative",
                    edge.weight
                )
                .into(),
            ));
        }

        let tx_valid_from = edge.tx_valid_from.or(Some(tx));

        {
            let mut inner = self.inner_write();
            std::sync::Arc::make_mut(&mut inner.staged_edges)
                .entry((tx, edge.from))
                .or_default()
                .push(StagedEdgePayload {
                    target: edge.to,
                    weight: edge.weight,
                    tx_valid_from,
                    tx_valid_to: edge.tx_valid_to,
                    business_valid_from: edge.business_valid_from,
                    business_valid_to: edge.business_valid_to,
                    source_doc_id: edge.source_doc_id,
                });
            inner.publish();
        }

        if let Some(ref storage) = self.storage {
            let payload = PersistedEdgePayload {
                weight: edge.weight,
                business_valid_from: edge.business_valid_from,
                business_valid_to: edge.business_valid_to,
                source_doc_id: edge.source_doc_id,
            };
            self.persist_edge(storage.as_ref(), tx, &edge.from, &edge.to, &payload)
                .await?;
        }
        Ok(())
    }

    /// Übernimmt die bereitgestellten Änderungen von `tx` und veröffentlicht den Snapshot.
    pub fn commit(&self, tx: TxId) {
        validate_tx_id_heuristic(tx, "commit");
        let mut inner = self.inner_write();

        commit_staged_entities(&mut inner, tx);
        commit_staged_edges(&mut inner, tx);
        commit_staged_removals(&mut inner, tx);

        if inner.pending_edge_count >= self.config.rebuild_threshold {
            inner.compact();
        }
        inner.publish();

        self.last_tx_id.fetch_max(tx.inner(), Ordering::SeqCst);
    }

    /// Stellt das Entfernen der Kante `from → to` für `tx` bereit.
    pub async fn remove_edge(&self, tx: TxId, from: EntityId, to: EntityId) -> Result<()> {
        validate_tx_id_heuristic(tx, "remove_edge");
        {
            let mut inner = self.inner_write();
            std::sync::Arc::make_mut(&mut inner.staged_removals)
                .entry(tx)
                .or_default()
                .push((from, to));
            inner.publish();
        }
        if let Some(ref storage) = self.storage {
            self.delete_edge_persistence(storage.as_ref(), tx, &from, &to)
                .await?;
        }
        Ok(())
    }

    /// Verwirft die bereitgestellten Änderungen von `tx`.
    pub fn rollback(&self, tx: TxId) {
        let mut inner = self.inner_write();
        if !inner.staged_entities.is_empty() {
            std::sync::Arc::make_mut(&mut inner.staged_entities).retain(|&(t, _), _| t != tx);
        }
        if !inner.staged_edges.is_empty() {
            std::sync::Arc::make_mut(&mut inner.staged_edges).retain(|&(t, _), _| t != tx);
        }
        if inner.staged_removals.contains_key(&tx) {
            std::sync::Arc::make_mut(&mut inner.staged_removals).remove(&tx);
        }
        inner.publish();
    }
}

fn commit_staged_entities(inner: &mut super::super::inner::GraphInner, tx: TxId) {
    if inner.staged_entities.is_empty() {
        return;
    }
    let mut tx_entities = Vec::new();
    std::sync::Arc::make_mut(&mut inner.staged_entities).retain(|&(t, id), entity| {
        if t == tx {
            tx_entities.push((id, entity.clone()));
            false
        } else {
            true
        }
    });
    if !tx_entities.is_empty() {
        tx_entities.sort_by_key(|(id, _)| *id);
        for (id, entity) in tx_entities {
            let idx = inner.get_or_create_index(id);
            if idx >= inner.entities.len() {
                inner.entities.resize(idx + 1, sentinel_entity());
            }
            if let Some(slot) = inner.entities.get_mut(idx) {
                *slot = entity;
            }
        }
        inner.is_dirty = true;
    }
}

fn commit_staged_edges(inner: &mut super::super::inner::GraphInner, tx: TxId) {
    if inner.staged_edges.is_empty() {
        return;
    }
    let mut tx_edges = Vec::new();
    std::sync::Arc::make_mut(&mut inner.staged_edges).retain(|&(t, from_id), edges| {
        if t == tx {
            tx_edges.push((from_id, std::mem::take(edges)));
            false
        } else {
            true
        }
    });
    if !tx_edges.is_empty() {
        tx_edges.sort_by_key(|(from_id, _)| *from_id);
        for (from_id, edges) in tx_edges {
            let from_idx = inner.get_or_create_index(from_id);
            let mut converted_edges = Vec::with_capacity(edges.len());
            for edge in edges {
                let to_idx = inner.get_or_create_index(edge.target);
                if let Some(doc_id) = edge.source_doc_id {
                    std::sync::Arc::make_mut(&mut inner.doc_to_edges)
                        .entry(doc_id)
                        .or_default()
                        .insert((from_id, edge.target));
                }
                converted_edges.push(EdgePayload {
                    target: to_idx,
                    weight: edge.weight,
                    tx_valid_from: edge.tx_valid_from,
                    tx_valid_to: edge.tx_valid_to,
                    business_valid_from: edge.business_valid_from,
                    business_valid_to: edge.business_valid_to,
                    source_doc_id: edge.source_doc_id,
                });
            }
            let count = converted_edges.len();
            for edge in converted_edges {
                inner.add_to_out_weight_sum(from_idx, edge.weight);
                inner.pending_edges.push_edge(from_idx, edge);
            }
            inner.pending_edge_count += count;
        }
        inner.is_dirty = true;
    }
}

fn commit_staged_removals(inner: &mut super::super::inner::GraphInner, tx: TxId) {
    if !inner.staged_removals.contains_key(&tx) {
        return;
    }
    if let Some(tx_removals) = std::sync::Arc::make_mut(&mut inner.staged_removals).remove(&tx) {
        for (from_id, to_id) in tx_removals {
            let from_idx = inner.id_map.get(&from_id).copied();
            let to_idx = inner.id_map.get(&to_id).copied();
            if let (Some(f_idx), Some(t_idx)) = (from_idx, to_idx) {
                if let Some(pending) = inner.pending_edges.get_mut(&f_idx) {
                    pending.retain(|edge| edge.target != t_idx);
                }
                std::sync::Arc::make_mut(&mut inner.tombstoned_edges).insert((f_idx, t_idx));
                inner.is_dirty = true;
                inner.recompute_node_out_weight_sum(f_idx);
            }
        }
    }
}

#[cfg(test)]
impl CsrGraph {
    /// Testhelfer: Kante in beide Richtungen mit demselben Label.
    pub(crate) async fn add_bidirectional(
        &self,
        tx: TxId,
        from: EntityId,
        to: EntityId,
        label: &str,
    ) -> Result<()> {
        self.add_edge(tx, contextra_types::Edge::new(from, to, label))
            .await?;
        self.add_edge(tx, contextra_types::Edge::new(to, from, label))
            .await
    }

    /// Testhelfer: höchste bisher bestätigte Transaktion.
    pub(crate) fn last_committed_tx(&self) -> TxId {
        TxId::new(self.last_tx_id.load(std::sync::atomic::Ordering::SeqCst))
    }
}
