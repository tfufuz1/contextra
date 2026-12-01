//! # Bereichsscans im LSM-Tree (Ring 1)
//!
//! Merged Iteratoren ueber MemTable und SSTables mit Snapshot-Sichtbarkeit.

use super::*;
use crate::memtable::is_valid_range_bounds;
use contextra_ports::gate::ReadGate;
use contextra_types::{Result, TOMBSTONE_BIT};

pub(super) enum SstableScanMode<'a> {
    Prefix(&'a [u8]),
    Range(std::ops::Bound<&'a [u8]>, std::ops::Bound<&'a [u8]>),
}

#[inline]
fn upper_bound_for_prefix(prefix: &[u8]) -> Option<Vec<u8>> {
    let mut ub = prefix.to_vec();
    while let Some(last) = ub.pop() {
        if last < 0xFF {
            ub.push(last + 1);
            return Some(ub);
        }
    }
    None
}

#[inline]
pub(super) fn check_in_range(
    k: &[u8],
    start: std::ops::Bound<&[u8]>,
    end: std::ops::Bound<&[u8]>,
) -> bool {
    use std::ops::Bound;
    (match start {
        Bound::Included(s) => k >= s,
        Bound::Excluded(s) => k > s,
        Bound::Unbounded => true,
    }) && (match end {
        Bound::Included(e) => k <= e,
        Bound::Excluded(e) => k < e,
        Bound::Unbounded => true,
    })
}

impl LsmStorage {
    /// Evaluates detailed traversal metrics (evaluated_sstables, bloom_passes, range_passes, block_reads, found) for point lookups.
    pub async fn point_lookup_metrics(&self, key: &[u8]) -> (usize, usize, usize, usize, bool) {
        self.compaction_engine.record_read_op();
        let sstables = self.sstables.read().await;
        let mut total_eval = 0usize;
        let mut total_bloom_pass = 0usize;
        let mut total_range_pass = 0usize;
        let mut total_block_read = 0usize;
        let mut found = false;

        for sst in sstables.iter().rev() {
            total_eval += 1;
            let (b_pass, r_pass, blk_read, k_found) = sst.lookup_metrics(key).await;
            if b_pass {
                total_bloom_pass += 1;
            }
            if r_pass {
                total_range_pass += 1;
            }
            if blk_read {
                total_block_read += 1;
            }
            if k_found {
                found = true;
                break;
            }
        }

        (
            total_eval,
            total_bloom_pass,
            total_range_pass,
            total_block_read,
            found,
        )
    }

    /// Internal helper that collects visible entries across SSTables, immutable MemTables,
    /// and active MemTable according to MVCC visibility, tombstone masking, and optional accumulator limits.
    pub(super) async fn collect_visible_entries<F>(
        &self,
        mode: SstableScanMode<'_>,
        entry_filter: F,
        check_accumulator: bool,
        _per_source_limit: Option<usize>,
        context_name: &str,
    ) -> Result<std::collections::BTreeMap<Bytes, (Bytes, u64)>>
    where
        F: Fn(&[u8], u64, u64) -> bool,
    {
        self.compaction_engine.record_read_op();
        let mut map: std::collections::BTreeMap<Bytes, (Bytes, u64)> =
            std::collections::BTreeMap::new();
        let gate = self.erasure.gate_ref();
        let gate_active = gate.is_active();
        if gate_active {
            if let SstableScanMode::Prefix(prefix) = mode {
                if gate.check_prefix(prefix) == contextra_ports::gate::RangeGate::EntirelyBlocked {
                    return Ok(map);
                }
            }
        }
        if let SstableScanMode::Range(s, e) = mode {
            if !is_valid_range_bounds(s, e) {
                return Ok(map);
            }
        }

        // Snapshot Arc handles under short read locks and release BOTH locks BEFORE any SST I/O (N-1 / DEC-35).
        // Holding `state.read()` or `sstables.read()` across `.await` on disk reads blocks flush rotation.
        let (active_memtable, immutable_memtables, sstables_snap, last_tx) = {
            let state = self.state.read().await;
            let sstables = self.sstables.read().await;
            let last_tx = self.last_committed_tx.load(Ordering::Acquire);
            (
                std::sync::Arc::clone(&state.memtable),
                state.immutable_memtables.clone(),
                sstables.clone(),
                last_tx,
            )
        };

        // 1. SSTables (with file-level key-range pruning for both Prefix and Range scans)
        for sst in sstables_snap.iter() {
            let entries = match mode {
                SstableScanMode::Prefix(prefix) => {
                    let first = sst.first_key();
                    let last = sst.last_key();
                    if !first.is_empty() && !last.is_empty() {
                        if prefix > last.as_ref() {
                            continue;
                        }
                        if let Some(prefix_end) = upper_bound_for_prefix(prefix) {
                            if first.as_ref() >= prefix_end.as_slice() {
                                continue;
                            }
                        }
                    }
                    sst.scan_prefix(prefix).await?
                }
                SstableScanMode::Range(start, end) => {
                    let first = sst.first_key();
                    let last = sst.last_key();
                    if !first.is_empty() && !last.is_empty() {
                        let before_sst = match end {
                            std::ops::Bound::Included(e) => e < first.as_ref(),
                            std::ops::Bound::Excluded(e) => e <= first.as_ref(),
                            std::ops::Bound::Unbounded => false,
                        };
                        let after_sst = match start {
                            std::ops::Bound::Included(s) => s > last.as_ref(),
                            std::ops::Bound::Excluded(s) => s >= last.as_ref(),
                            std::ops::Bound::Unbounded => false,
                        };
                        if before_sst || after_sst {
                            continue;
                        }
                    }
                    sst.scan_range(start, end).await?
                }
            };

            let mut source_count = 0usize;
            for (k, v, seq, tx) in entries {
                let raw_seq = seq & !TOMBSTONE_BIT;
                if (tx <= last_tx || tx >= TxId::INTERNAL_BASE)
                    && entry_filter(k.as_ref(), raw_seq, tx)
                {
                    let entry = map.entry(k).or_insert_with(|| (v.clone(), seq));
                    if (seq & !TOMBSTONE_BIT) > (entry.1 & !TOMBSTONE_BIT) {
                        *entry = (v, seq);
                    }
                    if check_accumulator && map.len() > contextra_ports::MAX_SCAN_MERGE_ACCUMULATOR
                    {
                        return Err(ContextraError::LimitExceeded {
                            limit: contextra_ports::MAX_SCAN_MERGE_ACCUMULATOR,
                            context: format!(
                                "{context_name}: internal merge accumulator exceeded — range too wide, narrow the scan range"
                            ),
                        });
                    }
                    source_count += 1;
                    let _ = source_count;
                }
            }
        }

        let scan_memtable =
            |mt: &MemTable, target: &mut std::collections::BTreeMap<Bytes, (Bytes, u64)>| match mode
            {
                SstableScanMode::Prefix(prefix) => {
                    mt.scan_prefix_into_matching(
                        prefix,
                        u64::MAX,
                        TxId(last_tx),
                        target,
                        &entry_filter,
                    );
                }
                SstableScanMode::Range(start, end) => {
                    mt.scan_range_into_matching(
                        start,
                        end,
                        u64::MAX,
                        TxId(last_tx),
                        target,
                        &entry_filter,
                    );
                }
            };

        // 2. Immutable memtables (older -> newer)
        for mt in &immutable_memtables {
            scan_memtable(mt, &mut map);
            if check_accumulator && map.len() > contextra_ports::MAX_SCAN_MERGE_ACCUMULATOR {
                return Err(ContextraError::LimitExceeded {
                    limit: contextra_ports::MAX_SCAN_MERGE_ACCUMULATOR,
                    context: format!(
                        "{context_name}: internal merge accumulator exceeded — range too wide, narrow the scan range"
                    ),
                });
            }
        }

        // 3. Active memtable
        scan_memtable(&active_memtable, &mut map);
        if check_accumulator && map.len() > contextra_ports::MAX_SCAN_MERGE_ACCUMULATOR {
            return Err(ContextraError::LimitExceeded {
                limit: contextra_ports::MAX_SCAN_MERGE_ACCUMULATOR,
                context: format!(
                    "{context_name}: internal merge accumulator exceeded — range too wide, narrow the scan range"
                ),
            });
        }

        if gate_active {
            map.retain(|k, (_v, seq)| {
                !gate
                    .check_version(k.as_ref(), contextra_types::Seq(*seq & !TOMBSTONE_BIT))
                    .is_blocked()
            });
        }

        Ok(map)
    }
}
