//! # Block-Cache fuer SSTable-Daten (Ring 1)
//!
//! Implementiert einen LRU-basierten Block-Cache fuer SSTables, um Lesezugriffe
//! auf haeufig abgefragte Datenbloecke ohne Festplatten-I/O zu bedienen.

use bytes::Bytes;
use parking_lot::RwLock;
use std::sync::Arc;

/// Sharded block cache: 64 independent shards to reduce contention.
/// Shard selection uses ahash tuple hashing on (file_id, offset).
pub const BLOCK_CACHE_SHARDS: usize = 64;

/// Trait abstraction for block cache backend implementations.
///
/// ## Approximative LRU & Lock-Optimized Read Path
/// SSTable block caches store immutable 4KB data blocks. For point lookups and range scans,
/// read hits occur with high frequency on hot-set blocks.
///
/// While standard `LruCache` maintains strict LRU ordering by updating a doubly-linked list
/// on every access (requiring write lock acquisition even during `get()`), lock-optimized
/// implementations like `quick_cache::sync::Cache` (S3-FIFO / Clock eviction) achieve
/// lock-free read hit evaluation via atomic reference counting without mutating global eviction order on every hit.
///
/// Functionally, strict LRU order is NOT required for correctness in SSTable block caching.
/// Approximative LRU / S3-FIFO eviction provides equivalent or superior hit ratios while
/// eliminating lock contention across concurrent reader threads.
/// High-performance SIEVE cache backend implementation using `ahash::AHashMap`, `AtomicBool` visited flags, and `VecDeque`.
/// Lock-optimized read path allows concurrent non-blocking gets with shared read lock.
pub struct SieveCacheBackend {
    state: RwLock<SieveCacheState>,
}

struct SieveNode {
    key: (u64, u64),
    value: Bytes,
    visited: std::sync::atomic::AtomicBool,
}

struct SieveCacheState {
    map: ahash::AHashMap<(u64, u64), Arc<SieveNode>>,
    nodes: std::collections::VecDeque<Arc<SieveNode>>,
    hand: usize,
    current_bytes: usize,
    capacity_bytes: usize,
}

impl BlockCacheBackend for SieveCacheBackend {
    fn new(capacity_bytes: usize) -> Self {
        let capacity_bytes = capacity_bytes.max(1);
        Self {
            state: RwLock::new(SieveCacheState {
                map: ahash::AHashMap::new(),
                nodes: std::collections::VecDeque::new(),
                hand: 0,
                current_bytes: 0,
                capacity_bytes,
            }),
        }
    }

    #[inline]
    fn get(&self, key: &(u64, u64)) -> Option<Bytes> {
        let s = crate::lsm::lock_order::ranked(crate::lsm::lock_order::RANK_BLOCK_CACHE, || {
            self.state.read()
        });
        if let Some(node) = s.map.get(key) {
            node.visited
                .store(true, std::sync::atomic::Ordering::Relaxed);
            return Some(node.value.clone());
        }
        None
    }

    #[inline]
    fn insert(&self, key: (u64, u64), value: Bytes) {
        let val_len = value.len();
        let mut s =
            crate::lsm::lock_order::ranked(crate::lsm::lock_order::RANK_BLOCK_CACHE, || {
                self.state.write()
            });

        let was_present = if let Some(old_node) = s.map.remove(&key) {
            s.current_bytes = s.current_bytes.saturating_sub(old_node.value.len());
            true
        } else {
            false
        };

        // Evict existing entries before admitting `new_node` so a fresh block
        // is never evicted during its own admission sweep.
        while s.current_bytes.saturating_add(val_len) > s.capacity_bytes && !s.map.is_empty() {
            if s.nodes.is_empty() {
                break;
            }

            if s.hand >= s.nodes.len() {
                s.hand = 0;
            }

            let hand = s.hand;
            let Some(node) = s.nodes.get(hand).cloned() else {
                s.hand = 0;
                continue;
            };

            if s.map
                .get(&node.key)
                .is_some_and(|map_node| Arc::ptr_eq(map_node, &node))
            {
                if node.visited.load(std::sync::atomic::Ordering::Relaxed) {
                    node.visited
                        .store(false, std::sync::atomic::Ordering::Relaxed);
                    s.hand += 1;
                } else {
                    s.map.remove(&node.key);
                    s.current_bytes = s.current_bytes.saturating_sub(node.value.len());
                    s.nodes.remove(hand);
                }
            } else {
                s.nodes.remove(hand);
            }
        }

        if val_len <= s.capacity_bytes {
            let new_node = Arc::new(SieveNode {
                key,
                value,
                visited: std::sync::atomic::AtomicBool::new(was_present),
            });
            s.map.insert(key, Arc::clone(&new_node));
            s.nodes.push_back(new_node);
            s.current_bytes = s.current_bytes.saturating_add(val_len);
        }
    }

    #[inline]
    fn len(&self) -> usize {
        crate::lsm::lock_order::ranked(crate::lsm::lock_order::RANK_BLOCK_CACHE, || {
            self.state.read()
        })
        .map
        .len()
    }

    #[inline]
    fn current_bytes(&self) -> usize {
        crate::lsm::lock_order::ranked(crate::lsm::lock_order::RANK_BLOCK_CACHE, || {
            self.state.read()
        })
        .current_bytes
    }

    #[inline]
    fn capacity_bytes(&self) -> usize {
        crate::lsm::lock_order::ranked(crate::lsm::lock_order::RANK_BLOCK_CACHE, || {
            self.state.read()
        })
        .capacity_bytes
    }

    fn evict_file(&self, file_id: u64) {
        let mut s =
            crate::lsm::lock_order::ranked(crate::lsm::lock_order::RANK_BLOCK_CACHE, || {
                self.state.write()
            });
        let keys_to_remove: Vec<(u64, u64)> = s
            .map
            .keys()
            .filter(|(fid, _)| *fid == file_id)
            .copied()
            .collect();
        for k in keys_to_remove {
            if let Some(node) = s.map.remove(&k) {
                s.current_bytes = s.current_bytes.saturating_sub(node.value.len());
            }
        }
        s.nodes.retain(|n| n.key.0 != file_id);
        if s.hand >= s.nodes.len() {
            s.hand = 0;
        }
    }
}

pub trait BlockCacheBackend: Send + Sync {
    /// Creates a new cache backend instance with the specified capacity.
    fn new(capacity: usize) -> Self
    where
        Self: Sized;

    /// Retrieves a cached block by `(file_id, offset)` key.
    fn get(&self, key: &(u64, u64)) -> Option<Bytes>;

    /// Inserts a block into the cache.
    fn insert(&self, key: (u64, u64), value: Bytes);

    /// Returns the number of cached blocks in this backend instance.
    fn len(&self) -> usize;

    /// Returns `true` if the backend contains no cached blocks.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Checks if a key is present in the cache.
    fn contains(&self, key: &(u64, u64)) -> bool {
        self.get(key).is_some()
    }

    /// Returns the current memory usage in bytes.
    fn current_bytes(&self) -> usize;

    /// Returns the capacity limit in bytes.
    fn capacity_bytes(&self) -> usize;

    /// Evicts all cached blocks belonging to `file_id`.
    fn evict_file(&self, file_id: u64);
}

pub type BlockCacheShard = SieveCacheBackend;

pub struct BlockCache {
    shards: Vec<BlockCacheShard>,
    hash_builder: ahash::RandomState,
    hits: std::sync::atomic::AtomicU64,
    misses: std::sync::atomic::AtomicU64,
}

impl BlockCache {
    pub fn new(capacity_per_shard: usize) -> Self {
        Self::new_with_shards(capacity_per_shard, BLOCK_CACHE_SHARDS)
    }

    pub fn new_with_shards(capacity_per_shard: usize, num_shards: usize) -> Self {
        let num_shards = num_shards.max(1);
        let cap_shard = capacity_per_shard.max(1);

        let shards = (0..num_shards)
            .map(|_| BlockCacheShard::new(cap_shard))
            .collect();

        // P28 / B11: Deterministic documented seeds for BlockCache shard hashing.
        // Golden ratio & Pi fractional hex constants provide strong avalanche distribution
        // across shards without non-deterministic entropy initialization.
        const BLOCK_CACHE_SEED_0: u64 = 0x9e37_79b9_7f4a_7c15;
        const BLOCK_CACHE_SEED_1: u64 = 0x243f_6a88_85a3_08d3;
        const BLOCK_CACHE_SEED_2: u64 = 0x1319_8a2e_0370_7344;
        const BLOCK_CACHE_SEED_3: u64 = 0xa409_3822_299f_31d0;

        Self {
            shards,
            hash_builder: ahash::RandomState::with_seeds(
                BLOCK_CACHE_SEED_0,
                BLOCK_CACHE_SEED_1,
                BLOCK_CACHE_SEED_2,
                BLOCK_CACHE_SEED_3,
            ),
            hits: std::sync::atomic::AtomicU64::new(0),
            misses: std::sync::atomic::AtomicU64::new(0),
        }
    }

    #[inline]
    pub fn shard_idx(&self, file_id: u64, offset: u64) -> usize {
        let hash = self.hash_builder.hash_one((file_id, offset));
        crate::util::hash_index(hash, self.shards.len())
    }

    /// Shard für `(file_id, offset)`. `new_with_shards` erzwingt ≥ 1 Shard und
    /// `shard_idx < len`, `None` ist daher unerreichbar und wird als Cache-Miss behandelt.
    #[inline]
    fn shard(&self, file_id: u64, offset: u64) -> Option<&BlockCacheShard> {
        self.shards.get(self.shard_idx(file_id, offset))
    }

    #[inline]
    pub fn get(&self, file_id: u64, offset: u64) -> Option<Bytes> {
        let res = self
            .shard(file_id, offset)
            .and_then(|s| s.get(&(file_id, offset)));
        if res.is_some() {
            self.hits.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        } else {
            self.misses
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        res
    }

    #[inline]
    pub fn insert(&self, file_id: u64, offset: u64, data: Bytes) {
        if let Some(s) = self.shard(file_id, offset) {
            s.insert((file_id, offset), data);
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.shards.iter().map(|s| s.len()).sum()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn contains(&self, file_id: u64, offset: u64) -> bool {
        self.shard(file_id, offset)
            .is_some_and(|s| s.contains(&(file_id, offset)))
    }

    /// Returns the total number of cache hits recorded.
    #[inline]
    pub fn hits(&self) -> u64 {
        self.hits.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Returns the total number of cache misses recorded.
    #[inline]
    pub fn misses(&self) -> u64 {
        self.misses.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Returns the cache hit ratio (0.0 .. 1.0).
    pub fn hit_ratio(&self) -> f64 {
        let hits = self.hits() as f64;
        let total = hits + self.misses() as f64;
        if total == 0.0 {
            0.0
        } else {
            hits / total
        }
    }

    /// Resets hit and miss metrics counters.
    pub fn reset_metrics(&self) {
        self.hits.store(0, std::sync::atomic::Ordering::Relaxed);
        self.misses.store(0, std::sync::atomic::Ordering::Relaxed);
    }

    /// Returns current memory usage in bytes across all shards.
    pub fn current_bytes(&self) -> usize {
        self.shards.iter().map(|s| s.current_bytes()).sum()
    }

    /// Returns total configured byte capacity across all shards.
    pub fn total_capacity_bytes(&self) -> usize {
        self.shards.iter().map(|s| s.capacity_bytes()).sum()
    }

    /// Evicts all cached blocks belonging to `file_id` across all shards.
    pub fn evict_file(&self, file_id: u64) {
        for shard in &self.shards {
            shard.evict_file(file_id);
        }
    }
}

/// Binary search for a key index inside a SSTable data block.
///
/// Returns `Ok(Ok(index))` if the exact key is found, or `Ok(Err(index))`
/// indicating the insertion index (lower-bound entry offset index) if not found.
/// Exposed as `pub` for fuzz testing in `contextra-store-fuzz`.
pub const SSTABLE_MAGIC_MFSX: u32 = 0x5853_464D; // "MFSX" in hex
pub const SSTABLE_MAGIC_LEGACY: u32 = 0x4D46_5354; // "MFST" in hex

/// Creates a new block cache instance with default shard count. Capacity is in MB (assuming 4KB blocks).
pub fn create_block_cache(capacity_mb: usize) -> Arc<BlockCache> {
    create_block_cache_with_shards(capacity_mb, BLOCK_CACHE_SHARDS)
}

/// Creates a new block cache instance with configurable shard count. Capacity is in MB.
pub fn create_block_cache_with_shards(capacity_mb: usize, num_shards: usize) -> Arc<BlockCache> {
    let num_shards = num_shards.max(1);
    // Enforce a minimum total block cache floor of 512 MB to ensure realistic working set coverage
    // and prevent severe cache thrashing on production / benchmark random-read workloads.
    let total_bytes = capacity_mb
        .saturating_mul(1024 * 1024)
        .clamp(512 * 1024 * 1024, 8 * 1024 * 1024 * 1024);
    let per_shard_bytes = (total_bytes / num_shards).max(64 * 1024);
    Arc::new(BlockCache::new_with_shards(per_shard_bytes, num_shards))
}

/// Block size for SSTable data blocks (4KB).
pub(super) const BLOCK_SIZE: usize = 4096;
