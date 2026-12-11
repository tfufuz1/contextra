//! Lese- und Inspektionsoperationen auf dem CSR-Graphen.
//!
//! # Zweck
//! Bündelt Nachbarschaftsabfragen, PageRank-Evaluation und Pfadfindungszugriffe.

pub mod pagerank;

use contextra_types::EntityId;

use super::graph_write::CsrGraph;

impl CsrGraph {
    // ANCHOR[contextra-graph:SRC-CSR-GRAPH-READ-MOD-001]
    pub fn compact(&self) {
        let snapshot = self.inner_read();
        let num_nodes = snapshot.reverse_map.len();
        if !snapshot.is_dirty
            && snapshot.pending_edges.is_empty()
            && snapshot.offsets.len() == num_nodes + 1
        {
            return;
        }
        drop(snapshot);

        let mut inner = self.inner_write();
        let num_nodes = inner.reverse_map.len();
        if inner.is_dirty || !inner.pending_edges.is_empty() || inner.offsets.len() != num_nodes + 1
        {
            inner.compact();
            inner.publish();
        }
    }

    /// Kompaktiert, wenn nötig und das Speicherbudget es erlaubt; sonst nur eine Warnung.
    pub fn compact_within_budget(&self) {
        let snapshot = self.inner_read();
        let num_nodes = snapshot.reverse_map.len();
        let is_needed = snapshot.is_dirty
            || !snapshot.pending_edges.is_empty()
            || snapshot.offsets.len() != num_nodes + 1;

        if !is_needed {
            return;
        }

        if let Some(ref tracker) = self.config.resource_tracker {
            if !tracker.has_memory_capacity() {
                tracing::warn!(
                    "compact_within_budget deferred due to global ResourceTracker memory budget exhaustion"
                );
                return;
            }
        }

        if let Some(max_mb) = self.config.max_compaction_peak_memory_mb {
            let estimated_bytes = snapshot.estimate_memory_bytes();
            // Sättigend: `max_mb` ist ein Konfigurationswert und darf nicht überlaufen (`GX-18`).
            let estimated_peak_bytes = estimated_bytes.saturating_mul(2);
            let max_bytes = max_mb.saturating_mul(1024 * 1024);
            if estimated_peak_bytes > max_bytes {
                tracing::warn!(
                    estimated_peak_mb = estimated_peak_bytes / (1024 * 1024),
                    max_compaction_peak_memory_mb = max_mb,
                    "compact_within_budget deferred due to compaction memory budget constraint"
                );
                return;
            }
        }

        self.compact();
    }

    /// Ausgehende Nachbarn eines Knotens mit Kantengewicht (CSR und Pending).
    ///
    /// Leer für unbekannte oder gelöschte Knoten; jeder Nachbar erscheint höchstens einmal.
    pub fn neighbors_with_weights(&self, node: EntityId) -> Vec<(EntityId, f32)> {
        let inner = self.inner_read();
        let Some(&node_idx) = inner.id_map.get(&node) else {
            return Vec::new();
        };
        if inner.entity_at(node_idx).is_none() {
            return Vec::new();
        }
        let mut seen = ahash::AHashSet::new();
        inner
            .node_edges(node_idx)
            .into_iter()
            .filter(|edge| inner.entity_at(edge.target).is_some())
            .filter_map(|edge| {
                let id = *inner.reverse_map.get(edge.target)?;
                seen.insert(id).then_some((id, edge.weight))
            })
            .collect()
    }

    /// Direkte Nachbarn (CSR und Pending) ohne gelöschte Ziele.
    pub fn neighbors(&self, start: EntityId) -> Vec<EntityId> {
        self.neighbors_with_weights(start)
            .into_iter()
            .map(|(id, _)| id)
            .collect()
    }

    // ANCHOR[contextra-graph:SRC-CSR-GRAPH-READ-MOD-002]
    pub fn entity_count(&self) -> usize {
        self.inner_read()
            .entities
            .iter()
            .filter(|e| e.id != EntityId::new(0))
            .count()
    }

    // ANCHOR[contextra-graph:SRC-CSR-GRAPH-READ-MOD-003]
    pub fn entity_exists(&self, id: EntityId) -> bool {
        let inner = self.inner_read();
        if let Some(&idx) = inner.id_map.get(&id) {
            inner.entity_at(idx).is_some()
        } else {
            false
        }
    }

    /// Prüft den Lösch-Marker im Speicher. Ein Lesefehler wird gemeldet und nie
    /// als „lebt“ gedeutet (D-93): sonst würde eine gelöschte Entität sichtbar.
    /// `true`, wenn `entity` angelegt und wieder entfernt wurde (RAM-Sicht, ohne I/O).
    pub fn is_entity_deleted(&self, entity: EntityId) -> bool {
        let inner = self.inner_read();
        inner.id_map.get(&entity).is_none() && inner.reverse_map.iter().any(|id| *id == entity)
    }

    // ANCHOR[contextra-graph:SRC-CSR-GRAPH-READ-MOD-004]
    pub fn edge_count(&self) -> usize {
        let inner = self.inner_read();
        inner.targets.len() + inner.pending_edge_count
    }
}
