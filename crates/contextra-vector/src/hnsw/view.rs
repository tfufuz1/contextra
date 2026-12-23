//! `ReadView`: every lock a search needs, taken exactly once and in rank order.
//!
//! `parking_lot` blocks new readers while a writer is queued, so a helper that
//! re-reads a lock its caller already holds deadlocks as soon as a writer arrives
//! in between (V-04). Search code therefore builds one view and passes it down.
//! Nothing called while a view is alive may lock `nodes`, `deleted_nodes`,
//! or `quantizer` again.

use std::borrow::Cow;

use parking_lot::RwLockReadGuard;
use roaring::RoaringTreemap;

use super::batch::SearchContext;
use super::types::{HnswIndexCore, HnswNode};
use crate::quantize::ScalarQuantizer;

pub(super) struct ReadView<'a> {
    core: &'a HnswIndexCore,
    // Declaration order is acquisition order (L3 -> L5 -> L7).
    nodes: RwLockReadGuard<'a, Vec<HnswNode>>,
    deleted: RwLockReadGuard<'a, RoaringTreemap>,
    quantizer: Option<RwLockReadGuard<'a, Option<ScalarQuantizer>>>,
}

impl HnswIndexCore {
    pub(super) fn read_view(&self) -> ReadView<'_> {
        let nodes = self.hot.nodes.read();
        let deleted = self.cold.deleted_nodes.read();
        let quantizer = self
            .cold
            .config
            .quantize
            .then(|| self.cold.quantizer.read());
        ReadView {
            core: self,
            nodes,
            deleted,
            quantizer,
        }
    }
}

impl ReadView<'_> {
    pub(super) fn ctx(&self) -> SearchContext<'_> {
        SearchContext {
            nodes: &self.nodes,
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

    pub(super) fn total_nodes(&self) -> usize {
        self.nodes.len()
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
