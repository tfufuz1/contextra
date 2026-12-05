// FILE-CONTEXT
// ZWECK: Arena-Allocator (HnswArena) für HNSW-Nachbarlisten mit 64-Byte-Alignment, append-only Slots.
// INVARIANTEN: Zero-Panic Doctrine (VectorError bei Kapazität/Grenzen); SIMD-Cacheline Alignment (64 Bytes).

//! Arena Allocator for HNSW neighbor lists and O(1) Backlink management.

use crate::error::Result;
use crate::error::VectorError;
use parking_lot::RwLock;
use std::collections::BTreeMap;

/// Slot alignment in bytes (64-byte alignment = 16 u32 elements for SIMD cache-line compatibility).
pub const ARENA_ALIGNMENT_BYTES: usize = 64;
/// Alignment in u32 elements (64 bytes / 4 bytes = 16 u32 elements).
pub const ARENA_ALIGNMENT_U32: usize = ARENA_ALIGNMENT_BYTES / std::mem::size_of::<u32>();

/// Composite key (neighbor_ram_idx, layer) for backlink lookups.
pub type BacklinkKey = (usize, usize);

/// Deterministic backlink connection table using `BTreeMap`.
#[derive(Debug, Default, Clone)]
pub struct BacklinkTable {
    pub map: BTreeMap<BacklinkKey, Vec<u32>>,
}

impl BacklinkTable {
    /// Creates a new `BacklinkTable`.
    pub fn new() -> Self {
        Self {
            map: BTreeMap::new(),
        }
    }

    /// Gets connection list for (neighbor_ram_idx, layer) in O(1) time.
    #[inline]
    pub fn get(&self, neighbor_ram_idx: usize, layer: usize) -> Option<&Vec<u32>> {
        self.map.get(&(neighbor_ram_idx, layer))
    }

    /// Inserts or updates connection list for (neighbor_ram_idx, layer) in O(1) time.
    #[inline]
    pub fn insert(&mut self, neighbor_ram_idx: usize, layer: usize, connections: Vec<u32>) {
        self.map.insert((neighbor_ram_idx, layer), connections);
    }

    /// Clears all stored backlinks.
    pub fn clear(&mut self) {
        self.map.clear();
    }
}

/// Contiguous 64-byte aligned arena allocator for HNSW node connections.
/// Slots are append-only; they are reclaimed only by a full index rebuild (INV-HNSW-SLOT-1).
#[derive(Debug)]
pub struct HnswArena {
    pub arena: RwLock<Vec<u32>>,
    pub offsets: RwLock<Vec<usize>>,
    pub capacities: RwLock<Vec<usize>>,
    pub count_offsets: RwLock<Vec<usize>>,
    pub counts: RwLock<Vec<u8>>,
}

impl Default for HnswArena {
    fn default() -> Self {
        Self::new()
    }
}

impl HnswArena {
    /// Creates a new `HnswArena`.
    pub fn new() -> Self {
        Self {
            arena: RwLock::new(Vec::new()),
            offsets: RwLock::new(Vec::new()),
            capacities: RwLock::new(Vec::new()),
            count_offsets: RwLock::new(Vec::new()),
            counts: RwLock::new(Vec::new()),
        }
    }

    /// Calculates layer offset within a node's allocated arena block.
    #[inline]
    pub fn layer_offset(node_offset: usize, layer: usize, m: usize) -> usize {
        if layer == 0 {
            node_offset
        } else {
            node_offset + (m * 2) + (layer - 1) * m
        }
    }

    /// Rounds up an allocation size in u32s to the nearest 64-byte (16 x u32) boundary.
    #[inline]
    pub fn align_capacity(raw_capacity: usize) -> usize {
        (raw_capacity + ARENA_ALIGNMENT_U32 - 1) & !(ARENA_ALIGNMENT_U32 - 1)
    }

    /// Appends a 64-byte aligned slot for a node's neighbor lists across all its layers.
    pub fn allocate_node(
        &self,
        max_layer: usize,
        m: usize,
        final_connections: &[Vec<u32>],
    ) -> Result<usize> {
        let raw_capacity = (m * 2) + max_layer * m;
        if raw_capacity == 0 {
            return Err(VectorError::InvalidInput(
                "Node connection capacity cannot be 0".into(),
            ));
        }
        if final_connections.len() > max_layer + 1 {
            return Err(VectorError::InvalidInput(
                "Node has more layers than max_layer + 1 allows".into(),
            ));
        }
        // Layer lengths are stored as u8 counts; reject configurations where they could truncate.
        if m * 2 > usize::from(u8::MAX) {
            return Err(VectorError::InvalidInput(
                "HNSW m too large: neighbor counts must fit in u8".into(),
            ));
        }
        let layers_needed = final_connections.len();
        let node_capacity = Self::align_capacity(raw_capacity);

        let mut offsets = self.offsets.write();
        let mut capacities = self.capacities.write();
        let mut count_offsets = self.count_offsets.write();
        let mut counts = self.counts.write();
        let mut arena = self.arena.write();

        // Align start offset to 64-byte boundary (16 x u32 elements)
        let aligned_start = Self::align_capacity(arena.len());
        arena.resize(aligned_start, 0);
        let start_offset = aligned_start;
        arena.resize(start_offset + node_capacity, 0);
        offsets.push(start_offset);
        capacities.push(node_capacity);
        let count_start = counts.len();
        count_offsets.push(count_start);
        counts.resize(count_start + layers_needed, 0);
        let ram_idx = offsets.len() - 1;

        for (layer, layer_conns) in final_connections.iter().enumerate() {
            let l_offset = Self::layer_offset(start_offset, layer, m);
            let layer_cap = if layer == 0 { m * 2 } else { m };
            let len = layer_conns.len().min(layer_cap);
            if l_offset + len > arena.len() {
                arena.resize(l_offset + len, 0);
            }
            let dst = arena
                .get_mut(l_offset..l_offset + len)
                .ok_or_else(|| VectorError::Index("Arena slice out of bounds".to_string()))?;
            let src = layer_conns.get(..len).ok_or_else(|| {
                VectorError::Index("Layer connections slice out of bounds".to_string())
            })?;
            dst.copy_from_slice(src);
            let slot = counts
                .get_mut(count_start + layer)
                .ok_or_else(|| VectorError::Index("Layer count region overflow".to_string()))?;
            *slot = crate::casting::to_u8(len)?;
        }

        Ok(ram_idx)
    }

    /// True if the next `allocate_node` call returns slot `ram_idx`.
    ///
    /// Arena slots and RAM node indices must stay in lockstep.
    pub(crate) fn next_slot_is(&self, ram_idx: usize) -> bool {
        self.offsets.read().len() == ram_idx
    }

    /// Gets connection list for a node at a specific layer without panicking.
    pub fn get_ram_node_connections(&self, ram_idx: usize, layer: usize, m: usize) -> Vec<u32> {
        let offsets = self.offsets.read();
        let count_offsets = self.count_offsets.read();
        let counts = self.counts.read();

        let Some(&node_offset) = offsets.get(ram_idx) else {
            return Vec::new();
        };
        let Some(&count_start) = count_offsets.get(ram_idx) else {
            return Vec::new();
        };
        let count_end = count_offsets
            .get(ram_idx + 1)
            .copied()
            .unwrap_or(counts.len());

        if count_start + layer >= count_end {
            return Vec::new();
        }
        let Some(&len_u8) = counts.get(count_start + layer) else {
            return Vec::new();
        };

        let len = len_u8 as usize;
        let l_offset = Self::layer_offset(node_offset, layer, m);

        let arena = self.arena.read();
        arena
            .get(l_offset..l_offset + len)
            .map(<[u32]>::to_vec)
            .unwrap_or_default()
    }

    /// Updates connection list for a backlink update safely.
    pub fn update_backlink(
        &self,
        ram_idx: usize,
        layer: usize,
        m: usize,
        updated_connections: &[u32],
    ) -> Result<()> {
        let offsets = self.offsets.read();
        let count_offsets = self.count_offsets.read();
        let mut counts = self.counts.write();
        let mut arena = self.arena.write();

        let Some(&node_offset) = offsets.get(ram_idx) else {
            return Err(VectorError::Index(format!(
                "Invalid ram_idx {ram_idx} for backlink update"
            )));
        };
        let Some(&count_start) = count_offsets.get(ram_idx) else {
            return Err(VectorError::Index(format!(
                "Invalid ram_idx {ram_idx} for backlink update"
            )));
        };
        let count_end = count_offsets
            .get(ram_idx + 1)
            .copied()
            .unwrap_or(counts.len());

        if count_start + layer < count_end {
            let l_offset = Self::layer_offset(node_offset, layer, m);
            let layer_cap = if layer == 0 { m * 2 } else { m };
            let len = updated_connections.len().min(layer_cap);
            if let (Some(dst), Some(src), Some(slot), Ok(len_u8)) = (
                arena.get_mut(l_offset..l_offset + len),
                updated_connections.get(..len),
                counts.get_mut(count_start + layer),
                u8::try_from(len),
            ) {
                dst.copy_from_slice(src);
                *slot = len_u8;
            }
        }

        Ok(())
    }

    /// Non-blocking relinking for lazy neighbor pruning during search traversal.
    pub fn try_relink_pruned_neighbors(
        &self,
        ram_idx: usize,
        layer: usize,
        m: usize,
        kept_neighbors: &[u32],
    ) -> bool {
        if let (Some(offsets), Some(count_offsets), Some(mut counts), Some(mut arena)) = (
            self.offsets.try_read(),
            self.count_offsets.try_read(),
            self.counts.try_write(),
            self.arena.try_write(),
        ) {
            if let (Some(&node_offset), Some(&count_start)) =
                (offsets.get(ram_idx), count_offsets.get(ram_idx))
            {
                let count_end = count_offsets
                    .get(ram_idx + 1)
                    .copied()
                    .unwrap_or(counts.len());
                if count_start + layer < count_end {
                    let l_offset = Self::layer_offset(node_offset, layer, m);
                    let layer_cap = if layer == 0 { m * 2 } else { m };
                    let len = kept_neighbors.len().min(layer_cap);
                    if let (Some(dst), Some(src), Some(slot), Ok(len_u8)) = (
                        arena.get_mut(l_offset..l_offset + len),
                        kept_neighbors.get(..len),
                        counts.get_mut(count_start + layer),
                        u8::try_from(len),
                    ) {
                        dst.copy_from_slice(src);
                        *slot = len_u8;
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Zeroizes connection memory for a node slot across all layers and clears counts.
    /// The slot is not released (`INV-VEC-ZEROIZE-1`, `INV-HNSW-SLOT-1`).
    pub fn zeroize_node_connections(&self, ram_idx: usize, max_layer: usize, m: usize) {
        let offsets = self.offsets.read();
        let count_offsets = self.count_offsets.read();
        let mut counts = self.counts.write();
        let mut arena = self.arena.write();

        if let (Some(&node_offset), Some(&count_start)) =
            (offsets.get(ram_idx), count_offsets.get(ram_idx))
        {
            let count_end = count_offsets
                .get(ram_idx + 1)
                .copied()
                .unwrap_or(counts.len());

            for layer in 0..=max_layer {
                if count_start + layer < count_end {
                    let l_offset = Self::layer_offset(node_offset, layer, m);
                    let layer_cap = if layer == 0 { m * 2 } else { m };
                    if let Some(region) = arena.get_mut(l_offset..l_offset + layer_cap) {
                        use zeroize::Zeroize;
                        region.zeroize();
                    }
                    if let Some(slot) = counts.get_mut(count_start + layer) {
                        *slot = 0;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hnsw_arena_allocation_and_retrieval() -> Result<()> {
        let arena = HnswArena::new();
        let m = 8;
        let conns_l0 = vec![1, 2, 3];
        let conns_l1 = vec![4, 5];
        let final_conns = vec![conns_l0.clone(), conns_l1.clone()];

        let idx = arena.allocate_node(1, m, &final_conns)?;
        assert_eq!(idx, 0);

        let got_l0 = arena.get_ram_node_connections(0, 0, m);
        assert_eq!(got_l0, conns_l0);

        let got_l1 = arena.get_ram_node_connections(0, 1, m);
        assert_eq!(got_l1, conns_l1);

        // Verify 64-byte alignment
        let offsets = arena.offsets.read();
        assert_eq!(offsets[0] % ARENA_ALIGNMENT_U32, 0);

        Ok(())
    }

    #[test]
    fn test_backlink_table_operations() {
        let mut backlinks = BacklinkTable::new();
        backlinks.insert(5, 0, vec![10, 20, 30]);

        let retrieved = backlinks.get(5, 0);
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap(), &vec![10, 20, 30]);

        assert!(backlinks.get(5, 1).is_none());
        assert!(backlinks.get(99, 0).is_none());
    }

    #[test]
    fn test_update_backlink_out_of_bounds_returns_err() {
        let arena = HnswArena::new();
        let res = arena.update_backlink(99, 0, 8, &[1, 2]);
        assert!(matches!(res, Err(VectorError::Index(_))));
        assert!(arena.get_ram_node_connections(99, 0, 8).is_empty());
        assert!(!arena.try_relink_pruned_neighbors(99, 0, 8, &[1]));
    }
}
