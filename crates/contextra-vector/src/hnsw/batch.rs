use std::borrow::Cow;
use std::sync::atomic::Ordering;

use crate::types::ChunkSlot;

use super::arena::{BacklinkTable, HnswArena};
use super::types::{HnswIndexCore, HnswNode, VectorData};

pub struct PreparedInsert {
    pub doc_id: ChunkSlot,
    pub vector_data: VectorData,
    pub new_layer: usize,
    pub new_idx: usize,
    pub final_connections: Vec<Vec<u32>>,
    pub neighbor_backlinks: Vec<NeighborBacklink>,
    pub should_update_entry_point: bool,
    pub should_update_ram_entry_point: bool,
}

/// Back-link connection update for a neighbor node at a specific layer.
#[derive(Debug)]
pub struct NeighborBacklink {
    pub neighbor_ram_idx: usize,
    pub layer: usize,
    pub updated_connections: Vec<u32>,
}

/// Batch tracking context for running state across multi-operation transaction commits.
#[derive(Debug)]
pub struct BatchContext {
    pub running_max_layer: usize,
    pub has_entry_point: bool,
    pub has_ram_entry_point: bool,
    pub backlink_map: BacklinkTable,
}

impl BatchContext {
    pub fn new(core: &HnswIndexCore) -> Self {
        Self {
            running_max_layer: usize::try_from(core.hot.max_layer.load(Ordering::SeqCst))
                .unwrap_or(usize::MAX),
            has_entry_point: core.hot.get_entry_point().is_some(),
            has_ram_entry_point: core.hot.get_ram_entry_point().is_some(),
            backlink_map: BacklinkTable::new(),
        }
    }
}

pub(super) fn get_neighbor_conns_in_batch_into(
    core: &HnswIndexCore,
    neighbor_idx: usize,
    layer: usize,
    base_batch_idx: usize,
    prior_prepared: &[PreparedInsert],
    batch_ctx: &BatchContext,
    out: &mut Vec<u32>,
) {
    out.clear();
    if neighbor_idx >= base_batch_idx {
        let offset = neighbor_idx - base_batch_idx;
        if let Some(conns) = prior_prepared
            .get(offset)
            .and_then(|p| p.final_connections.get(layer))
        {
            out.extend_from_slice(conns);
        }
        return;
    }

    if let Some(conns) = batch_ctx.backlink_map.get(neighbor_idx, layer) {
        out.extend_from_slice(conns);
        return;
    }

    core.hot
        .arena
        .read_ram_node_connections_into(neighbor_idx, layer, core.cold.config.m, out);
}

/// Helper to resolve nodes, including in-flight batch prepared inserts.
pub(super) struct SearchContext<'a> {
    pub(super) nodes: &'a [HnswNode],
    pub(super) prior_prepared: &'a [PreparedInsert],
    pub(super) backlink_map: Option<&'a BacklinkTable>,
    pub(super) quantizer: Option<Cow<'a, crate::quantize::ScalarQuantizer>>,
    pub(super) arena: &'a HnswArena,
}
