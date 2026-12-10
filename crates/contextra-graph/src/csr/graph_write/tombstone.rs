//! Soft-Delete- und Tombstone-Verwaltung für Kanten und Hyperkanten.
//!
//! # Zweck
//! Markiert gelöschte Elemente mit Transaktionszeitstempeln zur Wahrung von MVCC-Sichtbarkeiten.

use super::CsrGraph;
use ahash::AHashSet as HashSet;
use contextra_types::{EntityId, Result, TxId};

impl CsrGraph {
    #[allow(clippy::type_complexity)]
    pub(crate) fn tombstone_edges_direct(
        &self,
        edges: &[(EntityId, EntityId)],
        wal_tx: TxId,
    ) -> Result<(usize, Vec<(EntityId, EntityId)>, Vec<EntityId>)> {
        let mut inner = self.inner_write();
        let mut newly_tombstoned = Vec::new();
        let mut affected_nodes_set = HashSet::new();

        for &(from_id, to_id) in edges {
            let from_idx = inner.id_map.get(&from_id).copied();
            let to_idx = inner.id_map.get(&to_id).copied();

            if let (Some(f_idx), Some(t_idx)) = (from_idx, to_idx) {
                if std::sync::Arc::make_mut(&mut inner.tombstoned_edges).insert((f_idx, t_idx)) {
                    if let Some(pending) = inner.pending_edges.get_mut(&f_idx) {
                        for edge in pending.iter_mut() {
                            if edge.target == t_idx {
                                edge.tx_valid_to = Some(wal_tx);
                            }
                        }
                    }
                    let matching: Vec<usize> = inner
                        .csr_edges(f_idx)
                        .filter(|&(_, target, _)| target == t_idx)
                        .map(|(j, _, _)| j)
                        .collect();
                    for j in matching {
                        if let Some(tx_to) =
                            std::sync::Arc::make_mut(&mut inner.tx_valid_tos).get_mut(j)
                        {
                            *tx_to = wal_tx;
                        }
                    }
                    inner.is_dirty = true;
                    newly_tombstoned.push((from_id, to_id));
                    affected_nodes_set.insert(from_id);
                    affected_nodes_set.insert(to_id);
                }
            }
        }

        let mut affected_node_ids: Vec<EntityId> = affected_nodes_set.into_iter().collect();
        affected_node_ids.sort();

        Ok((newly_tombstoned.len(), newly_tombstoned, affected_node_ids))
    }

    // ANCHOR[contextra-graph:SRC-CSR-GRAPH-WRITE-TOMBSTONE-001]
    pub fn tombstone_hyperedge(&self, id: crate::hyperedge::HyperEdgeId, wal_tx: TxId) -> bool {
        let mut inner = self.inner_write();
        let inner_ptr = &mut *inner;
        let existing = match inner_ptr.hyperedges.get(&id) {
            Some(edge) => {
                if edge.tx_valid_to.is_some() {
                    return false;
                }
                edge.clone()
            }
            None => return false,
        };

        let mut updated = (*existing).clone();
        updated.tx_valid_to = Some(wal_tx);
        let updated_arc = std::sync::Arc::new(updated);

        inner_ptr.unindex_hyperedge(&updated_arc);
        inner_ptr.hyperedges.insert(id, updated_arc);

        true
    }
}
