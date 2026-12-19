//! `ReadView`: every lock a search needs, taken exactly once and in rank order.
//!
//! `parking_lot` blocks new readers while a writer is queued, so a helper that
//! re-reads a lock its caller already holds deadlocks as soon as a writer arrives
//! in between (V-04). Search code therefore builds one view and passes it down.
//! Nothing called while a view is alive may lock `nodes`, `deleted_nodes`,
//! `mmap_index` or `quantizer` again.

use std::borrow::Cow;

use parking_lot::RwLockReadGuard;
use roaring::RoaringTreemap;

use super::batch::SearchContext;
use super::types::{HnswIndexCore, HnswNode};
use crate::error::Result;
use crate::persistence::MmapIndex;
use crate::quantize::ScalarQuantizer;

pub(super) struct ReadView<'a> {
    core: &'a HnswIndexCore,
    // Declaration order is acquisition order (L3 -> L5 -> L6 -> L7).
    nodes: RwLockReadGuard<'a, Vec<HnswNode>>,
    deleted: RwLockReadGuard<'a, RoaringTreemap>,
    mmap: RwLockReadGuard<'a, Option<MmapIndex>>,
    quantizer: Option<RwLockReadGuard<'a, Option<ScalarQuantizer>>>,
    mmap_node_count: usize,
}

impl HnswIndexCore {
    pub(super) fn read_view(&self) -> Result<ReadView<'_>> {
        let nodes = self.hot.nodes.read();
        let deleted = self.cold.deleted_nodes.read();
        let mmap = self.cold.mmap_index.read();
        let quantizer = self
            .cold
            .config
            .quantize
            .then(|| self.cold.quantizer.read());
        let mmap_node_count = mmap
            .as_ref()
            .map(|m| crate::casting::u64_to_usize(m.header().node_count()))
            .transpose()?
            .unwrap_or(0);
        Ok(ReadView {
            core: self,
            nodes,
            deleted,
            mmap,
            quantizer,
            mmap_node_count,
        })
    }
}

impl ReadView<'_> {
    pub(super) fn ctx(&self) -> SearchContext<'_> {
        SearchContext {
            nodes: &self.nodes,
            mmap: self.mmap.as_ref(),
            mmap_node_count: self.mmap_node_count,
            prior_prepared: &[],
            backlink_map: None,
            quantizer: self.quantizer().map(Cow::Borrowed),
            arena: &self.core.hot.arena,
        }
    }

    #[cfg(any(test, feature = "adaptive-ef"))]
    pub(super) fn nodes(&self) -> &[HnswNode] {
        &self.nodes
    }

    pub(super) fn deleted(&self) -> &RoaringTreemap {
        &self.deleted
    }

    #[cfg(any(test, feature = "adaptive-ef"))]
    pub(super) fn mmap_node_count(&self) -> usize {
        self.mmap_node_count
    }

    pub(super) fn total_nodes(&self) -> usize {
        self.mmap_node_count.saturating_add(self.nodes.len())
    }

    pub(super) fn quantizer(&self) -> Option<&ScalarQuantizer> {
        self.quantizer.as_ref().and_then(|g| g.as_ref())
    }

    /// Global and RAM entry point; falls back to the first live node and publishes it.
    #[cfg(any(test, feature = "adaptive-ef"))]
    pub(super) fn entry_points(&self) -> Vec<usize> {
        let mut ep = Vec::new();
        self.entry_points_into(&mut ep);
        ep
    }

    /// Writes global and RAM entry points into `ep` without reallocating if capacity suffices.
    pub(super) fn entry_points_into(&self, ep: &mut Vec<usize>) {
        ep.clear();
        let hot = &self.core.hot;
        if let Some(global_ep) = hot.get_entry_point() {
            ep.push(global_ep);
        }
        if let Some(ram_ep) = hot.get_ram_entry_point() {
            if !ep.contains(&ram_ep) {
                ep.push(ram_ep);
            }
        }
        if ep.is_empty() {
            if let Some(i) = (0..self.total_nodes()).find(|&i| !self.deleted.contains(i as u64)) {
                ep.push(i);
                hot.set_entry_point(Some(i));
            }
        }
    }
}
