//! # MemTable - In-Memory Schreibpuffer (Ring 1)
//!
//! Verwaltet aktive Mutationen im Hauptspeicher mit sequenzbasierter
//! Sortierung und MVCC-Unterstuetzung vor dem Schreiben auf Festplatte.

// FILE-CONTEXT
// STAND: 2026-08-30T15:00:19Z (SESSION: 283abf0f)
// ZWECK: In-Memory BTreeMap MemTable-Sharding mit MVCC Snapshot-Isolation.
// INVARIANTEN: Sharding per Range-Sharding über 2-Byte-Key-Präfixe für normale Keys, Hash-Sharding der Suffixe für reservierte Systempräfixe; tombstone via TOMBSTONE_BIT in seq_no.
// NICHT-OFFENSICHTLICH: Rollback(tx_id) entfernt alle Einträge der Transaktion atomar aus allen Shards.
//   iter() nutzt size()-basierte Kapazitätsschätzung (AVG_ENTRY_BYTES=64) um Reallokationen
//   beim Flush zu minimieren. put() pre-allokiert Vec<MemTableEntry> mit capacity=2 für den
//   1-2-Versionen-Normalfall (MVCC-Muster).
// HOTSPOTS: MemTable::put, MemTable::get_at_seq, MemTable::rollback
// SIEHE AUCH: crates/contextra-store/AGENTS.md, DECISIONS.md

//! In-memory sorted MemTable for the LSM-Tree with MVCC support.
//!
//! Entries are sharded across `SHARD_COUNT` independent `BTreeMap` partitions,
//! each protected by its own `parking_lot::RwLock`. This reduces write-lock
//! contention when multiple coroutines insert concurrently (e.g. the 8-way
//! `buffer_unordered` ingestion pipeline).
//!
//! Standard user keys are sharded via deterministic 2-byte prefix range sharding
//! (`(b0 << 8) | b1`), preserving key monotonicity across shards for standard keys.
//! Reserved system prefixes (e.g. `__col:`, `__meta:`, `__rel:`, `__graph:`, etc.)
//! use hash-sharding on the key remainder after the system prefix to distribute
//! system writes evenly across all shards and eliminate write contention.
//!
//! Within each shard, each key maps to a versioned list of values, enabling
//! Snapshot Isolation through point-in-time reads.
//!
//! ## Module Invariants
//! - **INVARIANT 1**: All entries are keyed by (key, seq_no). Higher seq_no shadows lower for same key.
//! - **INVARIANT 2**: Tombstone entries have TOMBSTONE_BIT set in seq_no.
//! - **INVARIANT 3**: flush() serializes entries in ascending key order (required by SSTable format).
//! - **INVARIANT 4**: rollback(tx_id) removes ALL entries from that transaction atomically.
//! - **INVARIANT 5**: Sequence numbers assigned to concurrent writes may arrive out of order at a key's version list. put() maintains version lists strictly sorted by raw sequence number (seq & !TOMBSTONE_BIT) in ascending order so that binary search and MVCC snapshot reads remain valid.

use bytes::Bytes;
use contextra_mvcc::tx_buffer::STAGING_ENTRY_OVERHEAD_BYTES;
use contextra_types::{TxId, TOMBSTONE_BIT};
use parking_lot::RwLock;
use std::collections::BTreeMap;
use std::ops::Bound;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

// Compile-time Invariante: TOMBSTONE_BIT muss exakt Bit 63 sein für atomare Bitmaskierung.
const _: () = assert!(TOMBSTONE_BIT == 1u64 << 63);

/// Helper function to check if a sequence number has TOMBSTONE_BIT set.
#[inline]
pub const fn is_tombstone(seq: u64) -> bool {
    (seq & TOMBSTONE_BIT) != 0
}

/// Validates whether start and end key range bounds define a non-empty, valid interval (`start <= end`).
#[inline]
pub fn is_valid_range_bounds(start: Bound<&[u8]>, end: Bound<&[u8]>) -> bool {
    match (start, end) {
        (Bound::Included(s), Bound::Included(e)) => s <= e,
        (Bound::Included(s), Bound::Excluded(e))
        | (Bound::Excluded(s), Bound::Included(e))
        | (Bound::Excluded(s), Bound::Excluded(e)) => s < e,
        _ => true,
    }
}

type SequenceNumber = u64;
type TransactionId = u64;
type MemTableEntry = (SequenceNumber, Bytes, TransactionId);
type MemTableMap = BTreeMap<Bytes, Vec<MemTableEntry>>;

/// Number of independent shards. 16 provides sufficient parallelism for the
/// 8-concurrent-embed pipeline while keeping memory overhead negligible.
/// Must be > 0 (compile-time const, enforced by type system).
const SHARD_COUNT: usize = 16;

/// Inclusive lower bound of the hash-sharded system key band (`__*`).
///
/// ## Invariant (`INV-MT-SHARD-1`)
/// Keys in `B = [HASH_BAND_START, HASH_BAND_END)` (`key.starts_with(b"__")`) are hash-distributed
/// across all shards to prevent write hotspots on system prefixes.
/// Keys outside `B` are strictly range-partitioned (`a <= b => shard_for(a) <= shard_for(b)`).
/// Every prefix or range scan whose interval overlaps `B` scans all shards; all others scan only
/// `shard_for(start)..=shard_for(end)`.
const HASH_BAND_START: &[u8] = b"__";

/// Exclusive upper bound of the hash-sharded system key band (`0x5F, 0x60`).
const HASH_BAND_END: &[u8] = b"_\x60";

/// Shard index that contains the non-band keys adjacent to `HASH_BAND_START` / `HASH_BAND_END`.
/// Verified: `(0x5F5F * 16) / 65536 == 5` and `(0x5F60 * 16) / 65536 == 5`.
const HASH_BAND_ADJACENT_SHARD: usize = 5;

/// List of known reserved system key prefixes.
pub const RESERVED_PREFIXES: &[&[u8]] = &[
    b"__col:",
    b"__col_idx:",
    b"__meta:",
    b"__rel:",
    b"__idx:",
    b"__graph:",
    b"__txt:",
    b"__docid:",
    b"__tx_intent:",
    b"__kv_spill:",
    b"__session_dag:",
    b"__maintenance_intent:",
];

/// Returns `true` iff `key` lies in the hash-sharded system band `B = [b"__", b"_\x60")`.
#[inline]
pub fn is_in_hash_band(key: &[u8]) -> bool {
    key >= HASH_BAND_START && key < HASH_BAND_END
}

/// Returns `true` iff the interval `(start, end)` overlaps the hash-sharded band `B = [b"__", b"_\x60")`.
///
/// Single source of truth for `shard_range_for_prefix` and `shard_range_for_bounds` (`DEC-24`).
#[inline]
fn band_overlap(start: Bound<&[u8]>, end: Bound<&[u8]>) -> bool {
    let starts_before_band_end = match start {
        Bound::Unbounded => true,
        Bound::Included(s) | Bound::Excluded(s) => s < HASH_BAND_END,
    };
    let ends_at_or_after_band_start = match end {
        Bound::Unbounded => true,
        Bound::Included(e) => e >= HASH_BAND_START,
        Bound::Excluded(e) => e > HASH_BAND_START,
    };
    starts_before_band_end && ends_at_or_after_band_start
}

/// Helper to detect if a key matches a reserved system prefix within `B`.
#[inline]
fn matching_reserved_prefix(key: &[u8]) -> Option<&'static [u8]> {
    if !is_in_hash_band(key) {
        return None;
    }
    for &prefix in RESERVED_PREFIXES {
        if key.starts_with(prefix) {
            return Some(prefix);
        }
    }
    Some(HASH_BAND_START)
}

/// Helper to compute a deterministic hash for reserved system key remainder.
#[inline]
fn hash_remainder(remainder: &[u8]) -> usize {
    let mut hash = 0xcbf29ce484222325u64;
    for &byte in remainder {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3u64);
    }
    crate::util::hash_index(hash, SHARD_COUNT)
}

/// A single shard of the MemTable, holding a subset of the key space.
#[derive(Debug)]
struct MemTableShard {
    entries: RwLock<MemTableMap>,
}

#[derive(Debug)]
pub struct MemTable {
    /// Sharded storage: each shard holds a disjoint subset of keys.
    /// Shard selection is deterministic via `shard_for()`.
    shards: [MemTableShard; SHARD_COUNT],
    size: AtomicUsize,
    min_tx: AtomicU64,
    max_tx: AtomicU64,
}

impl MemTable {
    /// Creates a new empty MemTable with `SHARD_COUNT` independent shards.
    pub fn new() -> Self {
        Self {
            shards: std::array::from_fn(|_| MemTableShard {
                entries: RwLock::new(BTreeMap::new()),
            }),
            size: AtomicUsize::new(0),
            min_tx: AtomicU64::new(u64::MAX),
            max_tx: AtomicU64::new(0),
        }
    }

    /// Deterministic two-band shard selector mapping keys to independent shards (`INV-MT-SHARD-1`).
    ///
    /// - **Hash band `B = [b"__", b"_\x60")`:** Reserved system keys (`__col:`, `__meta:`, `__idx:`, …)
    ///   are distributed across all `SHARD_COUNT` shards via FNV-1a over the suffix to avoid write
    ///   hotspots on the 8-concurrent-embed pipeline.
    /// - **Monotone range band (all keys outside `B`):** Maps the first two bytes as a big-endian
    ///   `u16` linearly onto `0..SHARD_COUNT`, preserving strict monotonicity:
    ///   `keyA <= keyB => shard_for(keyA) <= shard_for(keyB)`.
    ///
    /// Prefix and range scans use [`band_overlap`] as the single source of truth: queries overlapping
    /// `B` scan all shards; all others scan only `shard_for(start)..=shard_for(end)`.
    ///
    /// Zero-panic and zero-allocation.
    #[inline]
    pub fn shard_for(key: &[u8]) -> usize {
        if let Some(prefix) = matching_reserved_prefix(key) {
            hash_remainder(key.get(prefix.len()..).unwrap_or_default())
        } else {
            let b0 = key.first().copied().unwrap_or(0) as u16;
            let b1 = key.get(1).copied().unwrap_or(0) as u16;
            let val = (b0 << 8) | b1;
            ((val as usize) * SHARD_COUNT) / 65536
        }
    }

    /// Computes the target shard index range for a given key prefix.
    #[inline]
    fn shard_range_for_prefix(prefix: &[u8]) -> std::ops::RangeInclusive<usize> {
        // A prefix `p` overlaps `B = [b"__", b"_\x60")` iff `p` is empty, `p == b"_"`, or `p` is in `B`.
        if prefix.is_empty() || prefix == b"_" || is_in_hash_band(prefix) {
            0..=SHARD_COUNT - 1
        } else if prefix.len() >= 2 {
            let shard = Self::shard_for(prefix);
            shard..=shard
        } else {
            // prefix.len() == 1 (leer wurde oben abgefangen)
            let p0 = prefix.first().copied().unwrap_or(0);
            let start = Self::shard_for(&[p0, 0x00]);
            let end = Self::shard_for(&[p0, 0xFF]);
            start..=end
        }
    }

    /// Computes the target shard index range for start and end key bounds.
    #[inline]
    fn shard_range_for_bounds(
        start: Bound<&[u8]>,
        end: Bound<&[u8]>,
    ) -> std::ops::RangeInclusive<usize> {
        if band_overlap(start, end) {
            0..=SHARD_COUNT - 1
        } else {
            let start_shard = match start {
                Bound::Included(s) | Bound::Excluded(s) => Self::shard_for(s),
                Bound::Unbounded => 0,
            };
            let end_shard = match end {
                Bound::Included(e) | Bound::Excluded(e) => Self::shard_for(e),
                Bound::Unbounded => SHARD_COUNT - 1,
            };
            start_shard..=end_shard
        }
    }

    /// Inserts a key-value pair with a sequence number and transaction ID.
    ///
    /// ## Concurrent Sequence Invariant
    /// Sequence numbers pre-allocated to concurrent transactions may arrive out-of-order
    /// at the shard lock. To ensure MVCC snapshot readers (`get`, `get_at_seq`, `iter_latest`,
    /// `scan_prefix_into`) correctly resolve the latest visible version, `put` preserves
    /// ascending sequence number order for each key's version list. If a lower sequence
    /// number arrives after a higher sequence number, it is inserted into its sorted
    /// position via binary search rather than appended.
    pub fn put(&self, key: Bytes, value: Bytes, seq_no: u64, tx_id: u64) {
        let additional_size = key.len() + value.len() + STAGING_ENTRY_OVERHEAD_BYTES;
        let shard_idx = Self::shard_for(&key);
        let mut entries = self.shard_at(shard_idx).entries.write();

        let versions = entries.entry(key).or_insert_with(|| Vec::with_capacity(2));
        let raw_seq = seq_no & !TOMBSTONE_BIT;

        if versions
            .last()
            .is_none_or(|(last_s, _, _)| (*last_s & !TOMBSTONE_BIT) <= raw_seq)
        {
            // Fast path: sequence numbers are monotonically non-decreasing
            versions.push((seq_no, value, tx_id));
        } else {
            // Out-of-order insertion: find the correct sorted position for `raw_seq`
            let idx = match versions.binary_search_by_key(&raw_seq, |(s, _, _)| *s & !TOMBSTONE_BIT)
            {
                Ok(i) => {
                    let mut pos = i + 1;
                    while versions
                        .get(pos)
                        .is_some_and(|(s, _, _)| (*s & !TOMBSTONE_BIT) == raw_seq)
                    {
                        pos += 1;
                    }
                    pos
                }
                Err(i) => i,
            };
            versions.insert(idx, (seq_no, value, tx_id));
        }

        // Note: Simple size tracking (sums all versions)
        self.size.fetch_add(additional_size, Ordering::Relaxed);

        // Track TX range
        loop {
            let current_min = self.min_tx.load(Ordering::Acquire);
            if tx_id >= current_min
                || self
                    .min_tx
                    .compare_exchange(current_min, tx_id, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
            {
                break;
            }
        }
        loop {
            let current_max = self.max_tx.load(Ordering::Acquire);
            if tx_id <= current_max
                || self
                    .max_tx
                    .compare_exchange(current_max, tx_id, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
            {
                break;
            }
        }
    }

    /// Returns the transaction ID range covered by this MemTable.
    pub fn tx_range(&self) -> (u64, u64) {
        (
            self.min_tx.load(Ordering::Acquire),
            self.max_tx.load(Ordering::Acquire),
        )
    }

    /// Removes all entries associated with the specified transaction ID from the MemTable.
    pub fn rollback(&self, tx_id: u64) {
        let mut total_freed_size = 0usize;
        let mut new_min_tx = u64::MAX;
        let mut new_max_tx = 0u64;
        let mut has_entries = false;

        for shard in &self.shards {
            let mut entries = shard.entries.write();
            entries.retain(|key, versions| {
                versions.retain(|(_seq, val, tx)| {
                    if *tx == tx_id {
                        total_freed_size += key.len() + val.len() + STAGING_ENTRY_OVERHEAD_BYTES;
                        false
                    } else {
                        new_min_tx = new_min_tx.min(*tx);
                        new_max_tx = new_max_tx.max(*tx);
                        has_entries = true;
                        true
                    }
                });
                !versions.is_empty()
            });
        }

        if total_freed_size > 0 {
            #[cfg(debug_assertions)]
            {
                let before = self.size.load(Ordering::Acquire);
                debug_assert!(
                    before >= total_freed_size,
                    "MemTable size underflow detected: before={before}, freed={total_freed_size}"
                );
            }
            self.saturating_sub_size(total_freed_size);
        }

        if !has_entries {
            self.min_tx.store(u64::MAX, Ordering::Release);
            self.max_tx.store(0, Ordering::Release);
        } else {
            self.min_tx.store(new_min_tx, Ordering::Release);
            self.max_tx.store(new_max_tx, Ordering::Release);
        }
    }

    /// Entfernt alle Versionen, für die `drop(key, raw_seq, tombstone)` `true` liefert (§7.1).
    ///
    /// Gibt `(entfernte_versionen, freigegebene_bytes)` zurück.
    /// Nimmt je Shard kurz den Schreib-Lock (Rang 700), niemals über `.await`.
    pub fn retain<F>(&self, mut drop: F) -> (u64, u64)
    where
        F: FnMut(&[u8], u64, bool) -> bool,
    {
        let mut dropped_count = 0u64;
        let mut total_freed_size = 0usize;
        let mut new_min_tx = u64::MAX;
        let mut new_max_tx = 0u64;
        let mut has_entries = false;

        for shard in &self.shards {
            let mut entries = shard.entries.write();
            entries.retain(|key, versions| {
                versions.retain(|(seq, val, tx)| {
                    let raw_seq = *seq & !TOMBSTONE_BIT;
                    let tombstone = (*seq & TOMBSTONE_BIT) != 0;
                    if drop(key.as_ref(), raw_seq, tombstone) {
                        dropped_count = dropped_count.saturating_add(1);
                        total_freed_size = total_freed_size
                            .saturating_add(key.len() + val.len() + STAGING_ENTRY_OVERHEAD_BYTES);
                        false
                    } else {
                        new_min_tx = new_min_tx.min(*tx);
                        new_max_tx = new_max_tx.max(*tx);
                        has_entries = true;
                        true
                    }
                });
                !versions.is_empty()
            });
        }

        if total_freed_size > 0 {
            self.saturating_sub_size(total_freed_size);
        }

        if !has_entries {
            self.min_tx.store(u64::MAX, Ordering::Release);
            self.max_tx.store(0, Ordering::Release);
        } else {
            self.min_tx.store(new_min_tx, Ordering::Release);
            self.max_tx.store(new_max_tx, Ordering::Release);
        }

        (dropped_count, total_freed_size as u64)
    }

    /// Retrieves the latest value and sequence number by key.
    pub fn get(&self, key: &[u8]) -> Option<(Bytes, u64)> {
        let shard_idx = Self::shard_for(key);
        let entries = self.shard_at(shard_idx).entries.read();
        entries
            .get(key)
            .and_then(|versions| versions.last().map(|(seq, val, _tx)| (val.clone(), *seq)))
    }

    /// Retrieves a value, sequence number, and transaction ID by key at or below a specific sequence number
    /// and bounded by maximum transaction ID for Snapshot Isolation.
    pub fn get_at_seq(&self, key: &[u8], seq_no: u64, max_tx: u64) -> Option<(Bytes, u64, u64)> {
        let shard_idx = Self::shard_for(key);
        let entries = self.shard_at(shard_idx).entries.read();
        let versions = entries.get(key)?;

        use contextra_types::{TxId, TOMBSTONE_BIT};

        let target_raw_seq = seq_no & !TOMBSTONE_BIT;

        let idx =
            match versions.binary_search_by_key(&target_raw_seq, |(s, _, _)| *s & !TOMBSTONE_BIT) {
                Ok(i) => {
                    let mut last = i;
                    while versions
                        .get(last + 1)
                        .is_some_and(|(s, _, _)| (*s & !TOMBSTONE_BIT) == target_raw_seq)
                    {
                        last += 1;
                    }
                    last
                }
                Err(i) => {
                    if i == 0 {
                        return None;
                    }
                    i - 1
                }
            };

        // Linear search backwards for the latest version satisfying (tx <= max_tx || tx >= INTERNAL_BASE)
        for (s, v, tx) in versions.iter().take(idx + 1).rev() {
            if *tx <= max_tx || *tx >= TxId::INTERNAL_BASE {
                return Some((v.clone(), *s, *tx));
            }
        }
        None
    }

    /// Atomically subtracts `n` from `self.size` with saturation to zero,
    /// preventing integer underflow wrap-around to `usize::MAX`.
    #[inline]
    fn saturating_sub_size(&self, n: usize) {
        let _ = self
            .size
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
                Some(v.saturating_sub(n))
            });
    }

    /// Returns the approximate size in bytes.
    pub fn size(&self) -> usize {
        self.size.load(Ordering::Relaxed)
    }

    /// Returns true if the memtable is empty.
    ///
    /// WARNING: This reads all shards sequentially. The result is not an
    /// atomic snapshot, but this method is only called on the flush guard
    /// path which is a rare, single-threaded check.
    pub fn is_empty(&self) -> bool {
        self.shards.iter().all(|s| s.entries.read().is_empty())
    }

    /// Iterates over all entries (all versions) in sorted key order.
    /// Returns (Key, Value, SeqNo, TxId).
    pub fn iter(&self) -> Vec<(Bytes, Bytes, u64, u64)> {
        let estimated_entries = {
            let total_bytes = self.size.load(Ordering::Relaxed);
            const AVG_ENTRY_BYTES: usize = 64;
            std::cmp::max(16, total_bytes / AVG_ENTRY_BYTES)
        };
        self.collect_sorted(false, estimated_entries)
    }

    /// Collects entries across all shards in globally sorted key order in
    /// `O(n_non_band + n_band * log(SHARD_COUNT))` time (`DEC-24`).
    ///
    /// Because keys outside `B = [HASH_BAND_START, HASH_BAND_END)` are monotonically partitioned
    /// across shards (with `HASH_BAND_ADJACENT_SHARD` holding both `< HASH_BAND_START` and
    /// `>= HASH_BAND_END`), non-band keys require no global sort — only direct shard concatenation.
    /// Keys inside `B` are k-way merged from the per-shard sorted runs.
    fn collect_sorted(
        &self,
        latest_only: bool,
        estimated_entries: usize,
    ) -> Vec<(Bytes, Bytes, u64, u64)> {
        type Entry = (Bytes, Bytes, u64, u64);

        struct BandRun {
            head: Entry,
            rest: std::iter::Peekable<std::vec::IntoIter<Entry>>,
        }
        impl PartialEq for BandRun {
            fn eq(&self, other: &Self) -> bool {
                self.head.0 == other.head.0
            }
        }
        impl Eq for BandRun {}
        impl PartialOrd for BandRun {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }
        impl Ord for BandRun {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                // Reverse order for min-heap behavior in `BinaryHeap`.
                other.head.0.cmp(&self.head.0)
            }
        }

        let push_versions = |out: &mut Vec<Entry>, k: &Bytes, versions: &[MemTableEntry]| {
            if latest_only {
                if let Some((seq, val, tx)) = versions.last() {
                    out.push((k.clone(), val.clone(), *seq, *tx));
                }
            } else {
                for (seq, val, tx) in versions {
                    out.push((k.clone(), val.clone(), *seq, *tx));
                }
            }
        };

        let mut results = Vec::with_capacity(estimated_entries);
        let mut after_band = Vec::new();
        let mut band_heap: std::collections::BinaryHeap<BandRun> =
            std::collections::BinaryHeap::with_capacity(SHARD_COUNT);

        for (shard_idx, shard) in self.shards.iter().enumerate() {
            let entries = shard.entries.read();
            if entries.is_empty() {
                continue;
            }

            // 1. Non-band keys strictly before HASH_BAND_START (shards 0..=HASH_BAND_ADJACENT_SHARD)
            if shard_idx <= HASH_BAND_ADJACENT_SHARD {
                for (k, versions) in
                    entries.range::<[u8], _>((Bound::Unbounded, Bound::Excluded(HASH_BAND_START)))
                {
                    push_versions(&mut results, k, versions);
                }
            }

            // 2. Hash-band keys in [HASH_BAND_START, HASH_BAND_END) (possible in every shard)
            let mut band_run = Vec::new();
            for (k, versions) in entries.range::<[u8], _>((
                Bound::Included(HASH_BAND_START),
                Bound::Excluded(HASH_BAND_END),
            )) {
                push_versions(&mut band_run, k, versions);
            }
            let mut run_iter = band_run.into_iter().peekable();
            if let Some(head) = run_iter.next() {
                band_heap.push(BandRun {
                    head,
                    rest: run_iter,
                });
            }

            // 3. Non-band keys >= HASH_BAND_END (shards HASH_BAND_ADJACENT_SHARD..SHARD_COUNT)
            if shard_idx >= HASH_BAND_ADJACENT_SHARD {
                for (k, versions) in
                    entries.range::<[u8], _>((Bound::Included(HASH_BAND_END), Bound::Unbounded))
                {
                    push_versions(&mut after_band, k, versions);
                }
            }
        }

        // K-way merge of hash-band runs directly into `results`.
        while let Some(mut run) = band_heap.pop() {
            let current_key = run.head.0.clone();
            results.push(run.head);
            while let Some(next) = run.rest.peek() {
                if next.0 == current_key {
                    if let Some(same_key_entry) = run.rest.next() {
                        results.push(same_key_entry);
                    }
                } else {
                    break;
                }
            }
            if let Some(next_head) = run.rest.next() {
                band_heap.push(BandRun {
                    head: next_head,
                    rest: run.rest,
                });
            }
        }

        results.extend(after_band);
        results
    }

    /// Scans entries matching a key prefix into `target` according to MVCC visibility rules.
    ///
    /// Iterates over each shard's range starting at `prefix` and merges matching visible entries directly
    /// into `target`. Higher `seq_no` versions shadow lower `seq_no` versions.
    pub fn scan_prefix_into(
        &self,
        prefix: &[u8],
        seq_no: u64,
        max_tx: TxId,
        target: &mut BTreeMap<Bytes, (Bytes, u64)>,
    ) {
        self.scan_prefix_into_matching(prefix, seq_no, max_tx, target, |_, _, _| true);
    }

    /// Scans entries matching a key prefix into `target` with an additional matching predicate.
    pub fn scan_prefix_into_matching<F>(
        &self,
        prefix: &[u8],
        seq_no: u64,
        max_tx: TxId,
        target: &mut BTreeMap<Bytes, (Bytes, u64)>,
        predicate: F,
    ) where
        F: Fn(&[u8], u64, u64) -> bool,
    {
        let max_tx_val = max_tx.inner();
        let max_seq = seq_no & !TOMBSTONE_BIT;
        let shard_range = Self::shard_range_for_prefix(prefix);

        for shard_idx in shard_range {
            let entries = self.shard_at(shard_idx).entries.read();
            for (k, versions) in
                entries.range::<[u8], _>((Bound::Included(prefix), Bound::Unbounded))
            {
                if !k.starts_with(prefix) {
                    break;
                }
                let mut best_version: Option<(&Bytes, u64)> = None;
                for (seq, val, tx) in versions {
                    let raw_seq = seq & !TOMBSTONE_BIT;
                    if raw_seq <= max_seq
                        && (*tx <= max_tx_val || *tx >= TxId::INTERNAL_BASE)
                        && predicate(k.as_ref(), raw_seq, *tx)
                    {
                        match best_version {
                            Some((_, best_seq)) => {
                                if raw_seq > (best_seq & !TOMBSTONE_BIT) {
                                    best_version = Some((val, *seq));
                                }
                            }
                            None => {
                                best_version = Some((val, *seq));
                            }
                        }
                    }
                }
                if let Some((val, seq)) = best_version {
                    let raw_seq = seq & !TOMBSTONE_BIT;
                    let entry = target
                        .entry(k.clone())
                        .or_insert_with(|| (val.clone(), seq));
                    if raw_seq > (entry.1 & !TOMBSTONE_BIT) {
                        *entry = (val.clone(), seq);
                    }
                }
            }
        }
    }

    /// Scans entries matching a key range into `target` according to MVCC visibility rules.
    ///
    /// Iterates over each shard's range defined by `(start, end)` bounds and merges matching visible entries directly
    /// into `target`. Higher `seq_no` versions shadow lower `seq_no` versions.
    pub fn scan_range_into(
        &self,
        start: Bound<&[u8]>,
        end: Bound<&[u8]>,
        seq_no: u64,
        max_tx: TxId,
        target: &mut BTreeMap<Bytes, (Bytes, u64)>,
    ) {
        self.scan_range_into_matching(start, end, seq_no, max_tx, target, |_, _, _| true);
    }

    /// Scans entries matching a key range into `target` with an additional matching predicate.
    pub fn scan_range_into_matching<F>(
        &self,
        start: Bound<&[u8]>,
        end: Bound<&[u8]>,
        seq_no: u64,
        max_tx: TxId,
        target: &mut BTreeMap<Bytes, (Bytes, u64)>,
        predicate: F,
    ) where
        F: Fn(&[u8], u64, u64) -> bool,
    {
        if !is_valid_range_bounds(start, end) {
            return;
        }
        let max_tx_val = max_tx.inner();
        let max_seq = seq_no & !TOMBSTONE_BIT;
        let shard_range = Self::shard_range_for_bounds(start, end);

        for shard_idx in shard_range {
            let entries = self.shard_at(shard_idx).entries.read();
            for (k, versions) in entries.range::<[u8], _>((start, end)) {
                let mut best_version: Option<(&Bytes, u64)> = None;
                for (seq, val, tx) in versions {
                    let raw_seq = seq & !TOMBSTONE_BIT;
                    if raw_seq <= max_seq
                        && (*tx <= max_tx_val || *tx >= TxId::INTERNAL_BASE)
                        && predicate(k.as_ref(), raw_seq, *tx)
                    {
                        match best_version {
                            Some((_, best_seq)) => {
                                if raw_seq > (best_seq & !TOMBSTONE_BIT) {
                                    best_version = Some((val, *seq));
                                }
                            }
                            None => {
                                best_version = Some((val, *seq));
                            }
                        }
                    }
                }
                if let Some((val, seq)) = best_version {
                    let raw_seq = seq & !TOMBSTONE_BIT;
                    let entry = target
                        .entry(k.clone())
                        .or_insert_with(|| (val.clone(), seq));
                    if raw_seq > (entry.1 & !TOMBSTONE_BIT) {
                        *entry = (val.clone(), seq);
                    }
                }
            }
        }
    }

    /// Iterates over only the latest version of each key in sorted key order.
    /// Returns (Key, Value, SeqNo, TxId).
    pub fn iter_latest(&self) -> Vec<(Bytes, Bytes, u64, u64)> {
        let estimated_entries: usize = self.shards.iter().map(|s| s.entries.read().len()).sum();
        self.collect_sorted(true, estimated_entries)
    }

    /// Returns entry count for each shard (used for testing shard distribution).
    #[doc(hidden)]
    pub fn shard_entry_counts(&self) -> [usize; SHARD_COUNT] {
        std::array::from_fn(|i| self.shard_at(i).entries.read().len())
    }

    /// Panikfreier Shard-Zugriff. `shard_for`/`shard_range_*` liefern stets `< SHARD_COUNT`;
    /// der Rückfall auf Shard 0 ist daher unerreichbar und nur Zero-Panic-Absicherung (`R-1`).
    #[inline]
    fn shard_at(&self, idx: usize) -> &MemTableShard {
        let [first, ..] = &self.shards;
        self.shards.get(idx).unwrap_or(first)
    }
}

impl Default for MemTable {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_put_get() {
        let mt = MemTable::new();
        mt.put(Bytes::from("key1"), Bytes::from("val1"), 1, 1);
        mt.put(Bytes::from("key2"), Bytes::from("val2"), 2, 2);

        let (val, seq) = mt.get(b"key1").expect("key1 should exist"); // #[cfg(test)]
        assert_eq!(val.as_ref(), b"val1");
        assert_eq!(seq, 1);

        let (val, seq) = mt.get(b"key2").expect("key2 should exist"); // #[cfg(test)]
        assert_eq!(val.as_ref(), b"val2");
        assert_eq!(seq, 2);

        assert!(mt.get(b"key3").is_none());
    }

    #[test]
    fn test_mvcc_get_at_seq() {
        let mt = MemTable::new();
        mt.put(Bytes::from("key1"), Bytes::from("v1"), 10, 1);
        mt.put(Bytes::from("key1"), Bytes::from("v2"), 20, 2);
        mt.put(Bytes::from("key1"), Bytes::from("v3"), 30, 3);

        // Before any version
        assert!(mt.get_at_seq(b"key1", 5, u64::MAX).is_none());

        // Exact match
        let (val, seq, tx) = mt.get_at_seq(b"key1", 20, u64::MAX).unwrap(); // #[cfg(test)]
        assert_eq!(val.as_ref(), b"v2");
        assert_eq!(seq, 20);
        assert_eq!(tx, 2);

        // Between versions
        let (val, seq, tx) = mt.get_at_seq(b"key1", 25, u64::MAX).unwrap(); // #[cfg(test)]
        assert_eq!(val.as_ref(), b"v2");
        assert_eq!(seq, 20);
        assert_eq!(tx, 2);

        // Filtered by max_tx: seq 20 has tx=2, max_tx=1 should fallback to seq 10 tx 1
        let (val, seq, tx) = mt.get_at_seq(b"key1", 25, 1).unwrap(); // #[cfg(test)]
        assert_eq!(val.as_ref(), b"v1");
        assert_eq!(seq, 10);
        assert_eq!(tx, 1);

        // Latest version
        let (val, seq, tx) = mt.get_at_seq(b"key1", 100, u64::MAX).unwrap(); // #[cfg(test)]
        assert_eq!(val.as_ref(), b"v3");
        assert_eq!(seq, 30);
        assert_eq!(tx, 3);
    }

    #[test]
    fn test_iter_all_versions() {
        let mt = MemTable::new();
        mt.put(Bytes::from("a"), Bytes::from("v1"), 1, 1);
        mt.put(Bytes::from("a"), Bytes::from("v2"), 2, 2);
        mt.put(Bytes::from("b"), Bytes::from("v3"), 3, 3);

        let entries = mt.iter();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].2, 1);
        assert_eq!(entries[1].2, 2);
        assert_eq!(entries[2].2, 3);
    }

    #[test]
    fn test_mvcc_tombstone_binary_search() {
        use contextra_types::TOMBSTONE_BIT;
        let mt = MemTable::new();
        let key = Bytes::from("key1");

        // Insert a value then a tombstone at a higher sequence number
        mt.put(key.clone(), Bytes::from("val1"), 10, 1);
        mt.put(key.clone(), Bytes::new(), 20 | TOMBSTONE_BIT, 2);

        // Read at seq 15 -> should get val1
        let (val, seq, tx) = mt.get_at_seq(&key, 15, u64::MAX).expect("Should find v1"); // #[cfg(test)]
        assert_eq!(val.as_ref(), b"val1");
        assert_eq!(seq, 10);
        assert_eq!(tx, 1);

        // Read at seq 25 -> should get tombstone
        let (val, seq, tx) = mt
            .get_at_seq(&key, 25, u64::MAX)
            .expect("Should find tombstone"); // #[cfg(test)]
        assert_eq!(val.len(), 0);
        assert_eq!(seq, 20 | TOMBSTONE_BIT);
        assert_eq!(tx, 2);
    }

    #[test]
    fn test_iter_latest() {
        let mt = MemTable::new();
        mt.put(Bytes::from("a"), Bytes::from("v1"), 1, 1);
        mt.put(Bytes::from("a"), Bytes::from("v2"), 2, 2);
        mt.put(Bytes::from("b"), Bytes::from("v3"), 3, 3);

        let entries = mt.iter_latest();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].0.as_ref(), b"a");
        assert_eq!(entries[0].2, 2);
        assert_eq!(entries[1].0.as_ref(), b"b");
        assert_eq!(entries[1].2, 3);
    }

    #[test]
    fn test_iter_ordering_across_shards() {
        let mt = MemTable::new();
        // Insert keys that map to various shards in reverse order
        let keys = ["z", "m", "a", "k", "b", "c", "x", "p"];
        for (i, &k) in keys.iter().enumerate() {
            mt.put(
                Bytes::from(k),
                Bytes::from(format!("val_{}", k)),
                (i + 1) as u64,
                (i + 1) as u64,
            );
        }

        let latest = mt.iter_latest();
        let fetched_keys: Vec<&[u8]> = latest.iter().map(|(k, _, _, _)| k.as_ref()).collect();
        assert_eq!(
            fetched_keys,
            vec![b"a", b"b", b"c", b"k", b"m", b"p", b"x", b"z"]
        );

        let all = mt.iter();
        let fetched_all_keys: Vec<&[u8]> = all.iter().map(|(k, _, _, _)| k.as_ref()).collect();
        assert_eq!(
            fetched_all_keys,
            vec![b"a", b"b", b"c", b"k", b"m", b"p", b"x", b"z"]
        );
    }

    #[test]
    fn test_size_estimation_accuracy() {
        let mt = MemTable::new();
        assert_eq!(mt.size(), 0);

        // Put key (len 4), val (len 4), overhead STAGING_ENTRY_OVERHEAD_BYTES (32) => size = 40
        let key1 = Bytes::from("key1");
        let val1 = Bytes::from("val1");
        mt.put(key1, val1, 1, 1);
        assert_eq!(mt.size(), 40);

        // Put delete tombstone: key (len 4), val (len 0), overhead STAGING_ENTRY_OVERHEAD_BYTES (32) => size += 36
        let key1_del = Bytes::from("key1");
        mt.put(key1_del, Bytes::new(), 2 | TOMBSTONE_BIT, 1);
        assert_eq!(mt.size(), 76);
    }

    #[test]
    fn test_transaction_rollback() {
        let mt = MemTable::new();

        // Begin tx A (tx_id = 100), put 3 keys
        mt.put(Bytes::from("keyA1"), Bytes::from("valA1"), 1, 100);
        mt.put(Bytes::from("keyA2"), Bytes::from("valA2"), 2, 100);
        mt.put(Bytes::from("keyA3"), Bytes::from("valA3"), 3, 100);

        // Begin tx B (tx_id = 200), put 2 keys
        mt.put(Bytes::from("keyB1"), Bytes::from("valB1"), 4, 200);
        mt.put(Bytes::from("keyB2"), Bytes::from("valB2"), 5, 200);

        assert_eq!(mt.iter_latest().len(), 5);

        // Rollback tx A
        mt.rollback(100);

        // Scan all keys — only B's keys should appear
        let latest = mt.iter_latest();
        assert_eq!(latest.len(), 2);
        assert_eq!(latest[0].0.as_ref(), b"keyB1");
        assert_eq!(latest[0].3, 200);
        assert_eq!(latest[1].0.as_ref(), b"keyB2");
        assert_eq!(latest[1].3, 200);

        assert!(mt.get(b"keyA1").is_none());
        assert!(mt.get(b"keyA2").is_none());
        assert!(mt.get(b"keyA3").is_none());
        assert!(mt.get(b"keyB1").is_some());
        assert!(mt.get(b"keyB2").is_some());

        // Verify size tracking updated after rollback
        // Originally: tx A = 3 * (5 + 5 + 32) = 126; tx B = 2 * (5 + 5 + 32) = 84. Total = 210.
        // After rollback tx A: remaining size should be 84.
        assert_eq!(mt.size(), 84);
    }

    #[test]
    fn test_range_sharding_monotonicity() {
        let keys = [
            b"a".as_slice(),
            b"apple".as_slice(),
            b"b".as_slice(),
            b"banana".as_slice(),
            b"m".as_slice(),
            b"mango".as_slice(),
            b"z".as_slice(),
            b"zebra".as_slice(),
        ];
        let mut prev_shard = 0;
        for &k in &keys {
            let shard = MemTable::shard_for(k);
            assert!(
                shard >= prev_shard,
                "Range sharding monotonicity violated for key {:?}: shard {} < prev_shard {}",
                String::from_utf8_lossy(k),
                shard,
                prev_shard
            );
            prev_shard = shard;
        }
    }

    #[test]
    fn test_scan_prefix_prunes_shards() {
        let range = MemTable::shard_range_for_prefix(b"user:");
        assert_eq!(
            range.clone().count(),
            1,
            "2-byte prefix 'user:' should target exactly 1 shard, got {:?}",
            range
        );
    }

    #[test]
    fn test_concurrent_put_no_data_loss() {
        // Write 1000 keys from 8 threads, verify all are readable.
        use std::sync::Arc;
        let mt = Arc::new(MemTable::new());
        let handles: Vec<_> = (0..8u64)
            .map(|t| {
                let mt = Arc::clone(&mt);
                std::thread::spawn(move || {
                    for i in 0..125u64 {
                        let key = Bytes::from(format!("key-{}-{}", t, i));
                        mt.put(key, Bytes::from("val"), t * 125 + i + 1, t);
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().expect("thread panicked"); // #[cfg(test)]
        }
        assert_eq!(mt.iter_latest().len(), 1000);
    }

    #[test]
    fn test_empty_memtable_edge_cases() {
        let mt = MemTable::new();

        // 1. is_empty on new memtable
        assert!(mt.is_empty());
        assert_eq!(mt.size(), 0);

        // 2. tx_range on empty memtable -> (u64::MAX, 0)
        assert_eq!(mt.tx_range(), (u64::MAX, 0));

        // 3. Rollback non-existent transaction on empty or populated memtable
        mt.rollback(999);
        assert!(mt.is_empty());
        assert_eq!(mt.tx_range(), (u64::MAX, 0));

        // Insert and then rollback non-existent tx
        mt.put(Bytes::from("k"), Bytes::from("v"), 1, 10);
        assert!(!mt.is_empty());
        assert_eq!(mt.tx_range(), (10, 10));

        mt.rollback(999); // should do nothing
        assert!(!mt.is_empty());
        assert_eq!(mt.get(b"k").expect("should exist").0.as_ref(), b"v"); // #[cfg(test)]
        assert_eq!(mt.tx_range(), (10, 10));

        // Rollback existing tx
        mt.rollback(10);
        assert!(mt.is_empty());
        assert_eq!(mt.size(), 0);
        assert_eq!(mt.tx_range(), (u64::MAX, 0));
    }

    #[test]
    fn test_saturating_sub_size_underflow_saturates_to_zero() {
        let mt = MemTable::new();
        mt.put(Bytes::from("key1"), Bytes::from("val1"), 1, 1);
        assert!(mt.size() > 0);

        // Directly invoke saturating_sub_size with an amount far larger than current size
        let current_size = mt.size();
        mt.saturating_sub_size(current_size + 1000);

        // Verify size saturates at 0 and does not wrap around to usize::MAX
        assert_eq!(mt.size(), 0);
    }

    #[test]
    fn test_scan_prefix_into_and_scan_range_into() {
        let mt = MemTable::new();

        // Insert versions for keys across prefix and range
        mt.put(Bytes::from("prefix:a"), Bytes::from("val_a_v1"), 10, 1);
        mt.put(Bytes::from("prefix:a"), Bytes::from("val_a_v2"), 20, 2);
        mt.put(Bytes::from("prefix:b"), Bytes::from("val_b_v1"), 15, 1);
        mt.put(Bytes::from("other:c"), Bytes::from("val_c_v1"), 30, 3);

        // Test scan_prefix_into at max_seq=25, max_tx=TxId(2)
        let mut target = BTreeMap::new();
        mt.scan_prefix_into(b"prefix:", 25, TxId(2), &mut target);
        assert_eq!(target.len(), 2);
        assert_eq!(
            target.get(b"prefix:a".as_slice()),
            Some(&(Bytes::from("val_a_v2"), 20))
        );
        assert_eq!(
            target.get(b"prefix:b".as_slice()),
            Some(&(Bytes::from("val_b_v1"), 15))
        );

        // Test scan_prefix_into at max_seq=12, max_tx=TxId(1)
        let mut target2 = BTreeMap::new();
        mt.scan_prefix_into(b"prefix:", 12, TxId(1), &mut target2);
        assert_eq!(target2.len(), 1);
        assert_eq!(
            target2.get(b"prefix:a".as_slice()),
            Some(&(Bytes::from("val_a_v1"), 10))
        );

        // Test scan_range_into bounded range [prefix:a, prefix:z]
        let mut target3 = BTreeMap::new();
        mt.scan_range_into(
            Bound::Included(b"prefix:a".as_slice()),
            Bound::Included(b"prefix:z".as_slice()),
            100,
            TxId(10),
            &mut target3,
        );
        assert_eq!(target3.len(), 2);
        assert_eq!(
            target3.get(b"prefix:a".as_slice()),
            Some(&(Bytes::from("val_a_v2"), 20))
        );
        assert_eq!(
            target3.get(b"prefix:b".as_slice()),
            Some(&(Bytes::from("val_b_v1"), 15))
        );
    }

    #[test]
    fn test_scan_prefix_into_bit_identity_with_iter() {
        let mt = MemTable::new();
        let prefix = b"user:";

        for i in 0..100u64 {
            let k = Bytes::from(format!("user:{:04}", i));
            let v = Bytes::from(format!("val_{}", i));
            mt.put(k.clone(), v.clone(), i + 1, (i % 5) + 1);
            // Put a second version for even keys
            if i % 2 == 0 {
                mt.put(
                    k,
                    Bytes::from(format!("val_v2_{}", i)),
                    i + 101,
                    (i % 5) + 1,
                );
            }
        }

        let max_seq = 150u64;
        let max_tx = TxId(4);

        // 1. Target via scan_prefix_into
        let mut fast_target = BTreeMap::new();
        mt.scan_prefix_into(prefix, max_seq, max_tx, &mut fast_target);

        // 2. Target via legacy mt.iter() filter logic
        let mut legacy_target: BTreeMap<Bytes, (Bytes, u64)> = BTreeMap::new();
        for (k, v, seq, tx) in mt.iter() {
            if k.starts_with(prefix) {
                let raw_seq = seq & !TOMBSTONE_BIT;
                if raw_seq <= (max_seq & !TOMBSTONE_BIT)
                    && (tx <= max_tx.inner() || tx >= TxId::INTERNAL_BASE)
                {
                    let entry = legacy_target.entry(k).or_insert_with(|| (v.clone(), seq));
                    if (seq & !TOMBSTONE_BIT) > (entry.1 & !TOMBSTONE_BIT) {
                        *entry = (v, seq);
                    }
                }
            }
        }

        assert_eq!(
            fast_target, legacy_target,
            "Fast range/prefix scan results must be bit-identical to legacy iter-based filtering"
        );
    }

    #[test]
    fn test_concurrent_writer_and_range_scanner() {
        use std::sync::Arc;
        let mt = Arc::new(MemTable::new());

        // Pre-populate 50 keys
        for i in 0..50u64 {
            mt.put(
                Bytes::from(format!("doc:{:03}", i)),
                Bytes::from(format!("val_{}", i)),
                i + 1,
                1,
            );
        }

        let mt_writer = Arc::clone(&mt);
        let mt_scanner = Arc::clone(&mt);

        let writer_handle = std::thread::spawn(move || {
            for i in 50..150u64 {
                mt_writer.put(
                    Bytes::from(format!("doc:{:03}", i)),
                    Bytes::from(format!("val_{}", i)),
                    i + 1,
                    2,
                );
            }
        });

        let scanner_handle = std::thread::spawn(move || {
            for _ in 0..100 {
                let mut target = BTreeMap::new();
                mt_scanner.scan_prefix_into(b"doc:", 200, TxId(2), &mut target);
                assert!(target.len() >= 50 && target.len() <= 150);
            }
        });

        writer_handle.join().expect("writer finished"); // #[cfg(test)]
        scanner_handle.join().expect("scanner finished"); // #[cfg(test)]
    }

    #[test]
    fn test_out_of_order_seq_put() {
        let mt = MemTable::new();
        let key = Bytes::from("key_ooo");

        // Insert seq 20 first, then seq 10 (out-of-order), then seq 30, then seq 15
        mt.put(key.clone(), Bytes::from("v20"), 20, 2);
        mt.put(key.clone(), Bytes::from("v10"), 10, 1);
        mt.put(key.clone(), Bytes::from("v30"), 30, 3);
        mt.put(key.clone(), Bytes::from("v15"), 15, 2);

        // get() should return the highest sequence version (v30 at seq 30)
        let (val, seq) = mt.get(&key).expect("key should exist");
        assert_eq!(val.as_ref(), b"v30");
        assert_eq!(seq, 30);

        // get_at_seq at seq 12 -> should find v10 at seq 10
        let (val, seq, tx) = mt.get_at_seq(&key, 12, u64::MAX).expect("seq 10 visible");
        assert_eq!(val.as_ref(), b"v10");
        assert_eq!(seq, 10);
        assert_eq!(tx, 1);

        // get_at_seq at seq 18 -> should find v15 at seq 15
        let (val, seq, tx) = mt.get_at_seq(&key, 18, u64::MAX).expect("seq 15 visible");
        assert_eq!(val.as_ref(), b"v15");
        assert_eq!(seq, 15);
        assert_eq!(tx, 2);

        // iter_latest should return key_ooo with seq 30
        let latest = mt.iter_latest();
        assert_eq!(latest.len(), 1);
        assert_eq!(latest[0].2, 30);
    }
}
