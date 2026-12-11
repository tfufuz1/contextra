// ANCHOR[contextra-graph:SRC-CSR-GRAPH-INDEX-MOD-001]
//! Implementierung des lesenden, synchronen `GraphIndex`-Ports (`I-GRA-4`).
//!
//! Schreiben (`mutations`) und Traversierung (`traversal`) sind inhärente Methoden von `CsrGraph`.

pub mod mutations;
pub mod traversal;

use contextra_ports::{GraphIndex, GraphIndexStats, SourceScope};
use contextra_types::{ContextraError, Entity, EntityId, PprConfig, Result};

use super::graph_write::CsrGraph;
use super::types::MAX_TRAVERSAL_HOPS;

pub(crate) fn validate_traversal_params(max_hops: usize) -> Result<()> {
    if max_hops > 100 {
        return Err(ContextraError::InvalidInput(
            format!("max_hops {max_hops} exceeds upper safety limit of 100").into(),
        ));
    }
    if max_hops > MAX_TRAVERSAL_HOPS as usize {
        tracing::warn!(
            requested_max_hops = max_hops,
            effective_max_hops = MAX_TRAVERSAL_HOPS,
            "traversal requested max_hops ({max_hops}) exceeds internal cap MAX_TRAVERSAL_HOPS ({MAX_TRAVERSAL_HOPS}); capping depth"
        );
    }
    Ok(())
}

impl Default for CsrGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl GraphIndex for CsrGraph {
    fn traverse_at(
        &self,
        start_node: EntityId,
        max_hops: usize,
        scope: &dyn SourceScope,
    ) -> Result<Vec<(EntityId, f32)>> {
        self.traverse_scoped(start_node, max_hops, scope, None)
    }

    fn personalized_page_rank_at(
        &self,
        seed_nodes: &[EntityId],
        config: &PprConfig,
        scope: &dyn SourceScope,
    ) -> Result<Vec<(EntityId, f32)>> {
        // Nur der veröffentlichte Stand, kein `compact`: Leser nehmen nie `writer` (`I-GRA-7`).
        let deleted_view = self.deleted_view();
        let inner = self.inner_read();
        let view = crate::ppr::ScopedView::new(&inner, Some(scope), &deleted_view);
        Ok(crate::ppr::compute_ppr_with_context(
            &view,
            seed_nodes,
            config,
            &mut crate::PprContext::new(),
        ))
    }

    fn stats(&self) -> Result<GraphIndexStats> {
        let inner = self.inner_read();
        let num_entities = inner
            .entities
            .iter()
            .filter(|e| e.id != EntityId::new(0))
            .count();
        let num_edges = inner.targets.len() + inner.pending_edge_count;

        let mem = (inner.reverse_map.len() * std::mem::size_of::<EntityId>())
            + (inner.entities.len() * std::mem::size_of::<Entity>())
            + (inner.offsets.len() * std::mem::size_of::<usize>())
            + (inner.targets.len() * std::mem::size_of::<usize>())
            + (inner.weights.len() * std::mem::size_of::<f32>());

        Ok(GraphIndexStats {
            num_entities,
            num_edges,
            memory_usage_bytes: mem,
        })
    }
}
