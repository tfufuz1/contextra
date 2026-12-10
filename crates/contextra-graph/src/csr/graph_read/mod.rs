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
            && snapshot.tombstoned_edges.is_empty()
            && snapshot.offsets.len() == num_nodes + 1
        {
            return;
        }
        drop(snapshot);

        let mut inner = self.inner_write();
        let num_nodes = inner.reverse_map.len();
        if inner.is_dirty
            || !inner.pending_edges.is_empty()
            || !inner.tombstoned_edges.is_empty()
            || inner.offsets.len() != num_nodes + 1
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
            || !snapshot.tombstoned_edges.is_empty()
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
            let estimated_peak_bytes = estimated_bytes * 2;
            let max_bytes = max_mb * 1024 * 1024;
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

    /// Ausgehende Nachbarn eines Knotens mit Kantengewicht (CSR und Pending, ohne Tombstones).
    ///
    /// Leer für unbekannte oder gelöschte Knoten; jeder Nachbar erscheint höchstens einmal.
    pub fn neighbors_with_weights(&self, node: EntityId) -> Vec<(EntityId, f32)> {
        let inner = self.inner_read();
        let node_idx = match inner.id_map.get(&node) {
            Some(&idx) => idx,
            None => return Vec::new(),
        };
        if inner.entity_at(node_idx).is_none() {
            return Vec::new();
        }

        let mut result = Vec::new();
        let mut seen = ahash::AHashSet::new();

        for (_, neighbor_idx, weight) in inner.csr_edges(node_idx) {
            if !inner.tombstoned_edges.contains(&(node_idx, neighbor_idx))
                && inner.entity_at(neighbor_idx).is_some()
            {
                if let Some(&id) = inner.reverse_map.get(neighbor_idx) {
                    if seen.insert(id) {
                        result.push((id, weight));
                    }
                }
            }
        }

        if let Some(pending) = inner.pending_edges.get(&node_idx) {
            for edge in pending {
                let neighbor_idx = edge.target;
                if !inner.tombstoned_edges.contains(&(node_idx, neighbor_idx))
                    && inner.entity_at(neighbor_idx).is_some()
                {
                    if let Some(&id) = inner.reverse_map.get(neighbor_idx) {
                        if seen.insert(id) {
                            result.push((id, edge.weight));
                        }
                    }
                }
            }
        }

        result
    }

    /// Direkte Nachbarn (CSR und Pending) ohne Tombstones und gelöschte Ziele.
    pub fn neighbors(&self, start: EntityId) -> Vec<EntityId> {
        let inner = self.inner_read();
        let start_idx = match inner.id_map.get(&start) {
            Some(&idx) => idx,
            None => return Vec::new(),
        };
        if inner.entity_at(start_idx).is_none() {
            return Vec::new();
        }

        let mut seen: ahash::AHashSet<EntityId> = ahash::AHashSet::new();
        let mut neighbors: Vec<EntityId> = Vec::new();

        let mut push_if_new = |id: EntityId| {
            if seen.insert(id) {
                neighbors.push(id);
            }
        };

        if start_idx < inner.offsets.len() - 1 {
            let start_e = inner.offsets.get(start_idx).copied().unwrap_or(0);
            let end_e = inner.offsets.get(start_idx + 1).copied().unwrap_or(0);
            for edge_idx in start_e..end_e {
                if let Some(&neighbor_idx) = inner.targets.get(edge_idx) {
                    if !inner.tombstoned_edges.contains(&(start_idx, neighbor_idx))
                        && inner.entity_at(neighbor_idx).is_some()
                    {
                        if let Some(&id) = inner.reverse_map.get(neighbor_idx) {
                            push_if_new(id);
                        }
                    }
                }
            }
        }
        if let Some(pending) = inner.pending_edges.get(&start_idx) {
            for edge in pending {
                let neighbor_idx = edge.target;
                if !inner.tombstoned_edges.contains(&(start_idx, neighbor_idx))
                    && inner.entity_at(neighbor_idx).is_some()
                {
                    if let Some(&id) = inner.reverse_map.get(neighbor_idx) {
                        push_if_new(id);
                    }
                }
            }
        }
        neighbors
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
        inner.targets.len()
            + inner.pending_edge_count
            + inner.staged_edges.values().map(|v| v.len()).sum::<usize>()
    }
}
