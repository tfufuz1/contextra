//! # Block-Cache fuer SSTable-Daten (Ring 1, S3-FIFO, `D-196`)
//!
//! Implementiert einen scan-resistenten **S3-FIFO**-Block-Cache (Yang et al., SOSP 2023)
//! mit deterministischem Hashing (`DetMap`/`DetSet`, `D-185`) und sperrarmem Lesepfad.
//!
//! Aufbau je Shard:
//! - **Small-Queue (~10 % Kapazität):** Nimmt neue Blöcke auf und filtert One-Hit-Wonders
//!   sowie sequenzielle Compaction-/`verify-erased`-Scans heraus.
//! - **Main-Queue (~90 % Kapazität):** Nimmt mehrfach genutzte oder über die Ghost-Queue
//!   wiedererkannte Blöcke auf (Clock-Zweitchance mit gesättigtem `freq <= 3`).
//! - **Ghost-Queue (nur Schlüssel):** Merkt sich aus `Small` verdrängte Schlüssel; ein
//!   erneuter Zugriff befördert den Block direkt in `Main`.

use bytes::Bytes;
use contextra_types::{DetMap, DetSet};
use parking_lot::RwLock;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;

/// Sharded block cache: 64 independent shards to reduce contention.
pub const BLOCK_CACHE_SHARDS: usize = 64;

/// Maximale Zugriffsfrequenz je Block-Eintrag (S3-FIFO-Standard: 3).
const S3_FIFO_MAX_FREQ: u8 = 3;

/// Scan-resistentes S3-FIFO-Backend (`D-196`, `D-185`).
///
/// Lesezugriffe (`get`) nutzen ausschließlich einen geteilten Read-Lock und erhöhen
/// `freq` atomar bis `S3_FIFO_MAX_FREQ`.
pub struct S3FifoCacheBackend {
    state: RwLock<S3FifoState>,
}

struct S3FifoEntry {
    key: (u64, u64),
    value: Bytes,
    freq: AtomicU8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum QueueKind {
    Small,
    Main,
}

struct MapSlot {
    entry: Arc<S3FifoEntry>,
    queue: QueueKind,
}

struct S3FifoState {
    map: DetMap<(u64, u64), MapSlot>,
    small: VecDeque<Arc<S3FifoEntry>>,
    main: VecDeque<Arc<S3FifoEntry>>,
    ghost: VecDeque<(u64, u64)>,
    ghost_set: DetSet<(u64, u64)>,
    small_bytes: usize,
    main_bytes: usize,
    small_cap: usize,
    main_cap: usize,
    capacity_bytes: usize,
    ghost_max_entries: usize,
}

impl S3FifoState {
    fn new(capacity_bytes: usize) -> Self {
        let capacity_bytes = capacity_bytes.max(1);
        let small_cap = (capacity_bytes / 10).max(1);
        let main_cap = capacity_bytes.saturating_sub(small_cap);
        let ghost_max_entries = (capacity_bytes / BLOCK_SIZE).max(64);
        Self {
            map: DetMap::default(),
            small: VecDeque::new(),
            main: VecDeque::new(),
            ghost: VecDeque::new(),
            ghost_set: DetSet::default(),
            small_bytes: 0,
            main_bytes: 0,
            small_cap,
            main_cap,
            capacity_bytes,
            ghost_max_entries,
        }
    }

    #[inline]
    fn current_bytes(&self) -> usize {
        self.small_bytes.saturating_add(self.main_bytes)
    }

    fn record_ghost(&mut self, key: (u64, u64)) {
        if self.ghost_set.insert(key) {
            self.ghost.push_back(key);
            while self.ghost.len() > self.ghost_max_entries {
                if let Some(old) = self.ghost.pop_front() {
                    self.ghost_set.remove(&old);
                } else {
                    break;
                }
            }
        }
    }

    /// Entfernt einen Eintrag aus `Main` (Clock-Zweitchance). Liefert `true`, wenn ein
    /// aktiver Eintrag aus `map` verdrängt wurde.
    fn evict_from_main(&mut self) -> bool {
        let max_steps = self.main.len().saturating_mul(4).saturating_add(4);
        for _ in 0..max_steps {
            let Some(node) = self.main.pop_front() else {
                return false;
            };
            let is_live = self.map.get(&node.key).is_some_and(|slot| {
                slot.queue == QueueKind::Main && Arc::ptr_eq(&slot.entry, &node)
            });
            if !is_live {
                continue;
            }
            let f = node.freq.load(Ordering::Relaxed);
            if f > 0 {
                node.freq.store(f.saturating_sub(1), Ordering::Relaxed);
                self.main.push_back(node);
            } else {
                self.map.remove(&node.key);
                self.main_bytes = self.main_bytes.saturating_sub(node.value.len());
                return true;
            }
        }
        false
    }

    /// Verarbeitet den Kopf der `Small`-Queue: bei `freq >= 1` Beförderung nach `Main`,
    /// sonst Verdrängung inkl. Ghost-Vermerk.
    fn evict_from_small(&mut self) -> bool {
        let max_steps = self.small.len().saturating_add(2);
        for _ in 0..max_steps {
            let Some(node) = self.small.pop_front() else {
                return false;
            };
            let is_live = self.map.get(&node.key).is_some_and(|slot| {
                slot.queue == QueueKind::Small && Arc::ptr_eq(&slot.entry, &node)
            });
            if !is_live {
                continue;
            }
            let len = node.value.len();
            let f = node.freq.load(Ordering::Relaxed);
            if f > 0 && self.main_cap >= len {
                // Promotion: Small -> Main (freq zurücksetzen).
                node.freq.store(0, Ordering::Relaxed);
                self.small_bytes = self.small_bytes.saturating_sub(len);
                self.main_bytes = self.main_bytes.saturating_add(len);
                if let Some(slot) = self.map.get_mut(&node.key) {
                    slot.queue = QueueKind::Main;
                }
                self.main.push_back(node);
                while self.main_bytes > self.main_cap {
                    if !self.evict_from_main() {
                        break;
                    }
                }
                return true;
            } else {
                self.map.remove(&node.key);
                self.small_bytes = self.small_bytes.saturating_sub(len);
                self.record_ghost(node.key);
                return true;
            }
        }
        false
    }

    fn evict_one(&mut self) -> bool {
        if (self.small_bytes > self.small_cap || self.main.is_empty()) && self.evict_from_small() {
            return true;
        }
        if self.evict_from_main() {
            return true;
        }
        self.evict_from_small()
    }
}

impl BlockCacheBackend for S3FifoCacheBackend {
    fn new(capacity_bytes: usize) -> Self {
        Self {
            state: RwLock::new(S3FifoState::new(capacity_bytes)),
        }
    }

    #[inline]
    fn get(&self, key: &(u64, u64)) -> Option<Bytes> {
        let s = crate::lsm::lock_order::ranked(crate::lsm::lock_order::RANK_BLOCK_CACHE, || {
            self.state.read()
        });
        if let Some(slot) = s.map.get(key) {
            let prev = slot.entry.freq.load(Ordering::Relaxed);
            if prev < S3_FIFO_MAX_FREQ {
                slot.entry
                    .freq
                    .store(prev.saturating_add(1), Ordering::Relaxed);
            }
            return Some(slot.entry.value.clone());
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

        let was_present = if let Some(old_slot) = s.map.remove(&key) {
            let old_len = old_slot.entry.value.len();
            match old_slot.queue {
                QueueKind::Small => s.small_bytes = s.small_bytes.saturating_sub(old_len),
                QueueKind::Main => s.main_bytes = s.main_bytes.saturating_sub(old_len),
            }
            true
        } else {
            false
        };

        if val_len > s.capacity_bytes {
            return;
        }

        let in_ghost = s.ghost_set.remove(&key);
        let admit_to_main = (was_present || in_ghost) && s.main_cap >= val_len;

        // Bestehende Einträge verdrängen, bevor der neue Block aufgenommen wird.
        let max_evictions = s.map.len().saturating_mul(2).saturating_add(8);
        for _ in 0..max_evictions {
            if s.current_bytes().saturating_add(val_len) <= s.capacity_bytes || s.map.is_empty() {
                break;
            }
            if !s.evict_one() {
                break;
            }
        }

        if s.current_bytes().saturating_add(val_len) > s.capacity_bytes {
            return;
        }

        let entry = Arc::new(S3FifoEntry {
            key,
            value,
            freq: AtomicU8::new(0),
        });
        if admit_to_main {
            s.map.insert(
                key,
                MapSlot {
                    entry: Arc::clone(&entry),
                    queue: QueueKind::Main,
                },
            );
            s.main.push_back(entry);
            s.main_bytes = s.main_bytes.saturating_add(val_len);
            while s.main_bytes > s.main_cap && s.main.len() > 1 {
                if !s.evict_from_main() {
                    break;
                }
            }
        } else {
            s.map.insert(
                key,
                MapSlot {
                    entry: Arc::clone(&entry),
                    queue: QueueKind::Small,
                },
            );
            s.small.push_back(entry);
            s.small_bytes = s.small_bytes.saturating_add(val_len);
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
        .current_bytes()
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
            if let Some(slot) = s.map.remove(&k) {
                let len = slot.entry.value.len();
                match slot.queue {
                    QueueKind::Small => s.small_bytes = s.small_bytes.saturating_sub(len),
                    QueueKind::Main => s.main_bytes = s.main_bytes.saturating_sub(len),
                }
            }
        }
        s.small.retain(|n| n.key.0 != file_id);
        s.main.retain(|n| n.key.0 != file_id);
        s.ghost.retain(|(fid, _)| *fid != file_id);
        s.ghost_set.retain(|(fid, _)| *fid != file_id);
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

pub type BlockCacheShard = S3FifoCacheBackend;

/// 128-Byte-ausgerichteter Shard (`B-545`, `D-208`): verhindert Cache-Line-Ping-Pong
/// (x86 L2 Spatial Prefetcher + ARM big.LITTLE) auf den `hits`/`misses`-Zählern.
#[repr(align(128))]
struct PaddedShard {
    backend: BlockCacheShard,
    hits: AtomicU64,
    misses: AtomicU64,
}

impl PaddedShard {
    fn new(cap_shard: usize) -> Self {
        Self {
            backend: BlockCacheShard::new(cap_shard),
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
        }
    }
}

pub struct BlockCache {
    shards: Vec<PaddedShard>,
    hash_builder: ahash::RandomState,
}

impl BlockCache {
    pub fn new(capacity_per_shard: usize) -> Self {
        Self::new_with_shards(capacity_per_shard, BLOCK_CACHE_SHARDS)
    }

    pub fn new_with_shards(capacity_per_shard: usize, num_shards: usize) -> Self {
        let num_shards = num_shards.max(1);
        let cap_shard = capacity_per_shard.max(1);

        let shards = (0..num_shards)
            .map(|_| PaddedShard::new(cap_shard))
            .collect();

        // P28 / B11: Deterministic documented seeds for BlockCache shard hashing.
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
    fn shard(&self, file_id: u64, offset: u64) -> Option<&PaddedShard> {
        self.shards.get(self.shard_idx(file_id, offset))
    }

    #[inline]
    pub fn get(&self, file_id: u64, offset: u64) -> Option<Bytes> {
        let shard = self.shard(file_id, offset)?;
        let res = shard.backend.get(&(file_id, offset));
        if res.is_some() {
            shard.hits.fetch_add(1, Ordering::Relaxed);
        } else {
            shard.misses.fetch_add(1, Ordering::Relaxed);
        }
        res
    }

    #[inline]
    pub fn insert(&self, file_id: u64, offset: u64, data: Bytes) {
        if let Some(s) = self.shard(file_id, offset) {
            s.backend.insert((file_id, offset), data);
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.shards.iter().map(|s| s.backend.len()).sum()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn contains(&self, file_id: u64, offset: u64) -> bool {
        self.shard(file_id, offset)
            .is_some_and(|s| s.backend.contains(&(file_id, offset)))
    }

    /// Returns the total number of cache hits recorded.
    #[inline]
    pub fn hits(&self) -> u64 {
        self.shards
            .iter()
            .map(|s| s.hits.load(Ordering::Relaxed))
            .sum()
    }

    /// Returns the total number of cache misses recorded.
    #[inline]
    pub fn misses(&self) -> u64 {
        self.shards
            .iter()
            .map(|s| s.misses.load(Ordering::Relaxed))
            .sum()
    }

    /// Returns current memory usage in bytes across all shards.
    pub fn current_bytes(&self) -> usize {
        self.shards.iter().map(|s| s.backend.current_bytes()).sum()
    }

    /// Gesamtkapazität aller Shards in Bytes (Obergrenze von [`Self::current_bytes`]).
    pub fn capacity_bytes(&self) -> usize {
        self.shards.iter().map(|s| s.backend.capacity_bytes()).sum()
    }

    /// Evicts all cached blocks belonging to `file_id` across all shards.
    pub fn evict_file(&self, file_id: u64) {
        for shard in &self.shards {
            shard.backend.evict_file(file_id);
        }
    }
}

/// Binary search for a key index inside a SSTable data block.
pub const SSTABLE_MAGIC_MFSX: u32 = 0x5853_464D; // "MFSX" in hex
pub const SSTABLE_MAGIC_LEGACY: u32 = 0x4D46_5354; // "MFST" in hex

/// Creates a new block cache instance with default shard count. Capacity is in MB (assuming 4KB blocks).
pub fn create_block_cache(capacity_mb: usize) -> Arc<BlockCache> {
    create_block_cache_with_shards(capacity_mb, BLOCK_CACHE_SHARDS)
}

/// Creates a new block cache instance with configurable shard count. Capacity is in MB.
///
/// Die Gesamtkapazität ist genau `capacity_mb` (gleich auf die Shards verteilt, Rest
/// abgerundet); es gibt keine Untergrenze, damit das RAM-Budget gilt (`SB-19`).
pub fn create_block_cache_with_shards(capacity_mb: usize, num_shards: usize) -> Arc<BlockCache> {
    let num_shards = num_shards.max(1);
    let total_bytes = capacity_mb.saturating_mul(1024 * 1024);
    Arc::new(BlockCache::new_with_shards(
        total_bytes / num_shards,
        num_shards,
    ))
}

/// Block size for SSTable data blocks (4KB).
pub(super) const BLOCK_SIZE: usize = 4096;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s3_fifo_resists_sequential_scan() {
        // 100 KB Shard: ~10 KB Small, ~90 KB Main.
        let cache = S3FifoCacheBackend::new(100 * 1024);
        let block = Bytes::from(vec![0xABu8; 4096]);

        // 10 heiße Blöcke (40 KB < Main 90 KB) einfügen und zweimal lesen,
        // damit freq > 0 und sie bei Verdrängung aus Small nach Main befördert werden.
        for i in 0..10u64 {
            cache.insert((1, i * 4096), block.clone());
            assert!(cache.get(&(1, i * 4096)).is_some());
            assert!(cache.get(&(1, i * 4096)).is_some());
        }

        // Sequenzieller Scan mit 120 One-Hit-Wonders (480 KB ≈ 5x Kapazität).
        for i in 0..120u64 {
            cache.insert((2, i * 4096), block.clone());
        }

        let survived = (0..10u64)
            .filter(|i| cache.get(&(1, i * 4096)).is_some())
            .count();
        assert!(
            survived >= 8,
            "S3-FIFO muss Hot-Set gegen sequenziellen Scan schützen, überlebt: {survived}/10"
        );
        assert!(cache.current_bytes() <= cache.capacity_bytes());
    }

    #[test]
    fn s3_fifo_ghost_promotes_to_main() {
        // 40 KB Shard: 4 KB Small (1 Block), 36 KB Main (9 Blöcke).
        let cache = S3FifoCacheBackend::new(40 * 1024);
        let block = Bytes::from(vec![0xCDu8; 4096]);

        // Block A in Small einfügen, dann Cache über Kapazität füllen (11 Blöcke),
        // sodass A ohne Hit aus Small in Ghost verdrängt wird.
        cache.insert((1, 0), block.clone());
        for i in 1..12u64 {
            cache.insert((1, i * 4096), block.clone());
        }
        assert!(
            cache.get(&(1, 0)).is_none(),
            "A sollte in Ghost verdrängt sein"
        );

        // Erneutes Einfügen von A erkennt Ghost-Treffer -> direkte Aufnahme in Main.
        cache.insert((1, 0), block.clone());

        // Scan über 20 weitere Blöcke darf A in Main nicht verdrängen.
        for i in 10..30u64 {
            cache.insert((9, i * 4096), block.clone());
        }
        assert!(
            cache.get(&(1, 0)).is_some(),
            "Ghost-beförderter Block A muss in Main gegen Scan überleben"
        );
    }

    #[test]
    fn s3_fifo_respects_capacity_and_evict_file() {
        let cache = S3FifoCacheBackend::new(16 * 1024);
        let block = Bytes::from(vec![0x55u8; 4096]);
        for i in 0..10u64 {
            cache.insert((7, i * 4096), block.clone());
            assert!(cache.current_bytes() <= cache.capacity_bytes());
        }
        assert!(cache.len() > 0);
        cache.evict_file(7);
        assert_eq!(cache.len(), 0);
        assert_eq!(cache.current_bytes(), 0);
    }
}
