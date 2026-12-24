//! Test-Hilfen für `HnswIndex` ohne Transaktions-Staging.
//!
//! Ersetzt die frühere Testschicht `insert_core`/`commit_core` mit `TxId`-Puffer (Altpfad,
//! `D-118`). Einfügen läuft über `insert_sync`, Suchen über `search_allowed_sync` mit allen
//! Slots als `allowed`.

use std::sync::atomic::Ordering;

use roaring::RoaringBitmap;

use crate::error::Result;
use crate::types::ChunkSlot;

use super::types::{HnswIndex, HnswIndexCore};

/// Obergrenze der Slots, die Tests verwenden.
const TEST_SLOT_LIMIT: u32 = 1 << 20;

impl HnswIndex {
    /// Ungefilterte Suche (alle Test-Slots `< 2^20` erlaubt); Ergebnis
    /// `(slot, distance)`. Nicht `RoaringBitmap::full()`: das legt ~512 MiB Container an.
    pub(crate) fn search_for_test(&self, query: &[f32], k: usize) -> Result<Vec<(ChunkSlot, f32)>> {
        let mut allowed = RoaringBitmap::new();
        allowed.insert_range(0..TEST_SLOT_LIMIT);
        self.search_allowed_sync(query, k, &allowed, None)
    }

    /// Anzahl lebender Knoten (abzüglich gelöschter).
    pub(crate) fn live_len(&self) -> usize {
        let total = self.inner.hot.nodes.read().len();
        let deleted = usize::try_from(self.inner.hot.deleted_count.load(Ordering::SeqCst))
            .unwrap_or(usize::MAX);
        total.saturating_sub(deleted)
    }
}

impl HnswIndexCore {
    pub(super) fn do_delete(&self, id: ChunkSlot) -> Result<()> {
        let node_idx = self.hot.doc_to_node.write().remove(id);
        if let Some(idx) = node_idx {
            self.cold.deleted_nodes.write().insert(idx as u64);
            self.hot.deleted_count.fetch_add(1, Ordering::SeqCst);

            let ep_val = self.hot.get_entry_point();
            let ram_ep_val = self.hot.get_ram_entry_point();

            if ep_val == Some(idx) || ram_ep_val == Some(idx) {
                let nodes = self.hot.nodes.read();
                let deleted = self.cold.deleted_nodes.read();

                let mut best_node = None;
                let mut best_ram_node = None;
                let mut max_layer = 0;
                let mut max_ram_layer = 0;

                for (i, node) in nodes.iter().enumerate() {
                    if i != idx && !deleted.contains(i as u64) {
                        if node.max_layer > max_layer
                            || (node.max_layer == max_layer && best_node.is_none_or(|b| i < b))
                        {
                            max_layer = node.max_layer;
                            best_node = Some(i);
                        }
                        if node.max_layer > max_ram_layer
                            || (node.max_layer == max_ram_layer
                                && best_ram_node.is_none_or(|b| i < b))
                        {
                            max_ram_layer = node.max_layer;
                            best_ram_node = Some(i);
                        }
                    }
                }

                if ep_val == Some(idx) {
                    self.hot.set_entry_point(best_node);
                    if let Some(new_idx) = best_node {
                        let node_max_layer = nodes.get(new_idx).map(|n| n.max_layer).unwrap_or(0);
                        self.hot
                            .max_layer
                            .store(node_max_layer as u64, Ordering::SeqCst);
                    } else {
                        self.hot.max_layer.store(0, Ordering::SeqCst);
                    }
                }

                if ram_ep_val == Some(idx) {
                    self.hot.set_ram_entry_point(best_ram_node);
                }
            }
        }
        Ok(())
    }
}
