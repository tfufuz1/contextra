//! Copy-on-Write (COW) Datenstrukturen für O(1)-Snapshot-Publishing in `GraphInner` (WP-13).
//!
//! # Zweck
//! Verhindert den O(N+E) Deep-Clone in `InnerWriteGuard::drop` bei einzelnen `add_edge`-
//! und `insert_entity_direct`-Mutationen, ohne Lock-Free-Reads über `ArcSwap` aufzugeben.
//!
//! # Komplexität
//! - `CowVec::clone`: O(N / 4096) (~25 `Arc`-Clones bei 100k Knoten)
//! - `CowVec::get` / `get_mut` / `push`: O(1) (klont maximal einen 64-Element-Blattblock)
//! - `CowIdMap::clone`: O(1) (32 `Arc`-Clones)
//! - `CowIdMap::get` / `insert`: O(1) (klont maximal 1 von 1024 Shards)
//! - `CowPendingEdges::clone`: O(1) (32 `Arc`-Clones)
//! - `CowPendingEdges::get` / `push_edge`: O(1) (klont maximal 1 Shard + 1 Knoten-Kantenliste)

#[cfg(test)]
use std::ops::{Index, IndexMut};
use std::sync::Arc;

use contextra_types::EntityId;

use super::super::types::{EdgePayload, InternalIndex};

const LEAF_SHIFT: usize = 6;
const LEAF_SIZE: usize = 1 << LEAF_SHIFT; // 64
const LEAF_MASK: usize = LEAF_SIZE - 1;

const MID_SHIFT: usize = 6;
const MID_SIZE: usize = 1 << MID_SHIFT; // 64
const MID_MASK: usize = MID_SIZE - 1;
const TOP_SHIFT: usize = LEAF_SHIFT + MID_SHIFT; // 12 (4096 Elemente je Top-Block)

/// Zweistufiger Copy-on-Write-Vektor mit Blockgröße 64 × 64 = 4096.
#[derive(Clone, Debug)]
pub struct CowVec<T: Clone> {
    root: Vec<Arc<Vec<Arc<Vec<T>>>>>,
    len: usize,
}

impl<T: Clone> Default for CowVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone> CowVec<T> {
    pub(crate) fn new() -> Self {
        Self {
            root: Vec::new(),
            len: 0,
        }
    }

    #[inline]
    pub(crate) fn len(&self) -> usize {
        self.len
    }

    #[allow(dead_code)]
    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline]
    pub(crate) fn get(&self, idx: usize) -> Option<&T> {
        if idx >= self.len {
            return None;
        }
        let top = idx >> TOP_SHIFT;
        let mid = (idx >> LEAF_SHIFT) & MID_MASK;
        let leaf = idx & LEAF_MASK;
        self.root
            .get(top)
            .and_then(|m| m.get(mid))
            .and_then(|l| l.get(leaf))
    }

    #[inline]
    pub(crate) fn get_mut(&mut self, idx: usize) -> Option<&mut T> {
        if idx >= self.len {
            return None;
        }
        let top = idx >> TOP_SHIFT;
        let mid = (idx >> LEAF_SHIFT) & MID_MASK;
        let leaf = idx & LEAF_MASK;
        let mid_vec = Arc::make_mut(self.root.get_mut(top)?);
        let leaf_vec = Arc::make_mut(mid_vec.get_mut(mid)?);
        leaf_vec.get_mut(leaf)
    }

    pub(crate) fn push(&mut self, val: T) {
        let idx = self.len;
        let top = idx >> TOP_SHIFT;
        let mid = (idx >> LEAF_SHIFT) & MID_MASK;

        if top == self.root.len() {
            self.root.push(Arc::new(Vec::with_capacity(4)));
        }
        let Some(top_arc) = self.root.get_mut(top) else {
            return;
        };
        let mid_vec = Arc::make_mut(top_arc);
        if mid == mid_vec.len() {
            mid_vec.push(Arc::new(Vec::with_capacity(LEAF_SIZE.min(8))));
        }
        let Some(leaf_arc) = mid_vec.get_mut(mid) else {
            return;
        };
        Arc::make_mut(leaf_arc).push(val);
        self.len += 1;
    }

    pub(crate) fn resize(&mut self, new_len: usize, val: T) {
        if new_len <= self.len {
            self.truncate(new_len);
            return;
        }
        let to_add = new_len - self.len;
        for _ in 0..to_add {
            self.push(val.clone());
        }
    }

    pub(crate) fn truncate(&mut self, new_len: usize) {
        if new_len >= self.len {
            return;
        }
        if new_len == 0 {
            self.clear();
            return;
        }
        let last_idx = new_len - 1;
        let last_top = last_idx >> TOP_SHIFT;
        let last_mid = (last_idx >> LEAF_SHIFT) & MID_MASK;
        let last_leaf_len = (last_idx & LEAF_MASK) + 1;

        self.root.truncate(last_top + 1);
        if let Some(top_arc) = self.root.get_mut(last_top) {
            let mid_vec = Arc::make_mut(top_arc);
            mid_vec.truncate(last_mid + 1);
            if let Some(leaf_arc) = mid_vec.get_mut(last_mid) {
                let leaf_vec = Arc::make_mut(leaf_arc);
                leaf_vec.truncate(last_leaf_len);
            }
        }
        self.len = new_len;
    }

    pub(crate) fn clear(&mut self) {
        self.root.clear();
        self.len = 0;
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &T> {
        self.root
            .iter()
            .flat_map(|mid| mid.iter())
            .flat_map(|leaf| leaf.iter())
    }

    #[inline]
    pub(crate) fn capacity(&self) -> usize {
        self.root
            .iter()
            .flat_map(|mid| mid.iter())
            .map(|leaf| leaf.capacity())
            .sum()
    }
}

impl<T: Clone + PartialEq> PartialEq for CowVec<T> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().zip(other.iter()).all(|(a, b)| a == b)
    }
}

#[cfg(test)]
impl<T: Clone> Index<usize> for CowVec<T> {
    type Output = T;

    #[inline]
    fn index(&self, idx: usize) -> &Self::Output {
        self.get(idx).expect("CowVec index out of bounds")
    }
}

#[cfg(test)]
impl<T: Clone> IndexMut<usize> for CowVec<T> {
    #[inline]
    fn index_mut(&mut self, idx: usize) -> &mut Self::Output {
        self.get_mut(idx).expect("CowVec index out of bounds")
    }
}

const SHARD_TOP: usize = 32;
const SHARD_SUB: usize = 32;

/// Zweistufiger Copy-on-Write-Baum mit `SHARD_TOP * SHARD_SUB` Blaettern.
type ShardTree<M> = [Option<Arc<[Option<Arc<M>>; SHARD_SUB]>>; SHARD_TOP];

#[inline]
fn shard_coords(raw_key: u64) -> (usize, usize) {
    // Fibonacci-Hashing verteilt sequentielle IDs (1..N) gleichmäßig über 1024 Shards.
    let h = raw_key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 54;
    let top = ((h >> 5) & 31) as usize;
    let sub = (h & 31) as usize;
    (top, sub)
}

/// Zweistufig geshardete Copy-on-Write-Map für `EntityId -> InternalIndex` (1024 Shards).
#[derive(Clone, Debug)]
pub struct CowIdMap {
    root: ShardTree<ahash::AHashMap<EntityId, InternalIndex>>,
    len: usize,
}

impl Default for CowIdMap {
    fn default() -> Self {
        Self::new()
    }
}

impl CowIdMap {
    pub(crate) fn new() -> Self {
        Self {
            root: std::array::from_fn(|_| None),
            len: 0,
        }
    }

    #[inline]
    pub(crate) fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub(crate) fn get(&self, key: &EntityId) -> Option<&InternalIndex> {
        let (top, sub) = shard_coords(key.inner());
        self.root.get(top)?.as_ref()?.get(sub)?.as_ref()?.get(key)
    }

    pub(crate) fn insert(&mut self, key: EntityId, value: InternalIndex) -> Option<InternalIndex> {
        let (top, sub) = shard_coords(key.inner());
        // `shard_coords` liefert nur Werte < 32: die `None`-Zweige sind unerreichbar.
        let sub_arc = self
            .root
            .get_mut(top)?
            .get_or_insert_with(|| Arc::new(std::array::from_fn(|_| None)));
        let shard_arc = Arc::make_mut(sub_arc)
            .get_mut(sub)?
            .get_or_insert_with(|| Arc::new(ahash::AHashMap::new()));
        let prev = Arc::make_mut(shard_arc).insert(key, value);
        if prev.is_none() {
            self.len += 1;
        }
        prev
    }

    pub(crate) fn remove(&mut self, key: &EntityId) -> Option<InternalIndex> {
        let (top, sub) = shard_coords(key.inner());
        let sub_arc = self.root.get_mut(top)?.as_mut()?;
        if !sub_arc.get(sub)?.as_ref()?.contains_key(key) {
            return None;
        }
        let shard_arc = Arc::make_mut(sub_arc).get_mut(sub)?.as_mut()?;
        let shard = Arc::make_mut(shard_arc);
        let removed = shard.remove(key);
        if removed.is_some() {
            self.len -= 1;
        }
        removed
    }

    #[inline]
    pub(crate) fn capacity(&self) -> usize {
        self.root
            .iter()
            .flatten()
            .flat_map(|sub| sub.iter().flatten())
            .map(|shard| shard.capacity())
            .sum()
    }
}

#[cfg(test)]
impl Index<&EntityId> for CowIdMap {
    type Output = InternalIndex;

    #[inline]
    fn index(&self, key: &EntityId) -> &Self::Output {
        self.get(key)
            .expect("no entry found for EntityId in CowIdMap")
    }
}

/// Zweistufig geshardete Copy-on-Write-Map für `pending_edges` (`InternalIndex -> Vec<EdgePayload>`).
///
/// Jeder Knoten besitzt seine eigene `Arc<Vec<EdgePayload>>`-Liste, sodass `push_edge` nur
/// genau einen von 1024 Shards und genau die Kantenliste des betroffenen Quellknotens klont.
#[derive(Clone, Debug)]
pub struct CowPendingEdges {
    root: ShardTree<ahash::AHashMap<InternalIndex, Arc<Vec<EdgePayload>>>>,
    node_count: usize,
}

impl Default for CowPendingEdges {
    fn default() -> Self {
        Self::new()
    }
}

impl CowPendingEdges {
    pub(crate) fn new() -> Self {
        Self {
            root: std::array::from_fn(|_| None),
            node_count: 0,
        }
    }

    #[inline]
    pub(crate) fn len(&self) -> usize {
        self.node_count
    }

    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.node_count == 0
    }

    #[inline]
    pub(crate) fn get(&self, key: &InternalIndex) -> Option<&Vec<EdgePayload>> {
        let (top, sub) = shard_coords(*key as u64);
        self.root
            .get(top)?
            .as_ref()?
            .get(sub)?
            .as_ref()?
            .get(key)
            .map(|arc| arc.as_ref())
    }

    pub(crate) fn push_edge(&mut self, from: InternalIndex, edge: EdgePayload) {
        let (top, sub) = shard_coords(from as u64);
        let Some(slot) = self.root.get_mut(top) else {
            return;
        };
        let sub_arc = slot.get_or_insert_with(|| Arc::new(std::array::from_fn(|_| None)));
        let Some(shard_slot) = Arc::make_mut(sub_arc).get_mut(sub) else {
            return;
        };
        let shard_arc = shard_slot.get_or_insert_with(|| Arc::new(ahash::AHashMap::new()));
        let shard = Arc::make_mut(shard_arc);
        let is_new = !shard.contains_key(&from);
        let list_arc = shard
            .entry(from)
            .or_insert_with(|| Arc::new(Vec::with_capacity(4)));
        Arc::make_mut(list_arc).push(edge);
        if is_new {
            self.node_count += 1;
        }
    }

    pub(crate) fn get_mut(&mut self, from: &InternalIndex) -> Option<&mut Vec<EdgePayload>> {
        self.get_mut_list(*from)
    }

    #[inline]
    pub(crate) fn capacity(&self) -> usize {
        self.root
            .iter()
            .flatten()
            .flat_map(|sub| sub.iter().flatten())
            .map(|shard| shard.capacity())
            .sum()
    }

    pub(crate) fn get_mut_list(&mut self, from: InternalIndex) -> Option<&mut Vec<EdgePayload>> {
        let (top, sub) = shard_coords(from as u64);
        self.get(&from)?;
        let sub_arc = self.root.get_mut(top)?.as_mut()?;
        let shard_arc = Arc::make_mut(sub_arc).get_mut(sub)?.as_mut()?;
        let shard = Arc::make_mut(shard_arc);
        let list_arc = shard.get_mut(&from)?;
        Some(Arc::make_mut(list_arc))
    }

    pub(crate) fn clear(&mut self) {
        for slot in &mut self.root {
            *slot = None;
        }
        self.node_count = 0;
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (InternalIndex, &Vec<EdgePayload>)> {
        self.root
            .iter()
            .flatten()
            .flat_map(|sub| sub.iter())
            .flatten()
            .flat_map(|shard| shard.iter().map(|(&k, v)| (k, v.as_ref())))
    }

    pub(crate) fn values(&self) -> impl Iterator<Item = &Vec<EdgePayload>> {
        self.iter().map(|(_, v)| v)
    }
}
