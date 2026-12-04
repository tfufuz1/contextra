//! # Lesepfad-Implementierung (Ring 1)
//!
//! Sucht Schluessel hierarchisch: Aktive MemTable -> Immutable MemTables -> L0..LN SSTables.

use super::super::engine::LsmStorage;
use super::super::scan::{ScanMode, ScanPage, ScanRequest};
use super::super::validate_key;
use bytes::Bytes;
use contextra_ports::gate::ReadGate;
use contextra_ports::{KvPair, StorageEngine};
use contextra_types::{Result, TOMBSTONE_BIT};
use std::sync::atomic::Ordering;

pub(crate) async fn get_tracked(
    storage: &LsmStorage,
    tx_id: contextra_types::TxId,
    key: &[u8],
) -> Result<Option<Bytes>> {
    validate_key(key)?;
    let snapshot_seq = storage.last_applied_seq.load(Ordering::Acquire);
    get_at_seq_tracked(storage, tx_id, key, snapshot_seq).await
}

/// Retrieves a value by key at `snapshot_seq`, registering the read in the transaction's ReadSet.
///
/// # Invarianten & SSI ReadSet Clamping
/// `INV-MVCC-SSI-1`: A caller passing `snapshot_seq = u64::MAX` intends to read the latest state.
/// To accurately detect concurrent write conflicts during transaction commit, the registered
/// sequence number must reflect the actual sequence number observed at the time of the read,
/// rather than `u64::MAX`. Therefore, the registered sequence number is clamped to
/// `min(snapshot_seq, storage.last_applied_seq.load(Ordering::Acquire))`, captured *before* reading.
/// Registrieren eines Werts, der nicht größer ist als der tatsächlich gelesene, ist konservativ (im Zweifel ein Konflikt, nie ein übersehener).
/// Reading semantics remain unchanged and continue to query `storage.get_at_seq(key, snapshot_seq)`.
pub(crate) async fn get_at_seq_tracked(
    storage: &LsmStorage,
    tx_id: contextra_types::TxId,
    key: &[u8],
    snapshot_seq: u64,
) -> Result<Option<Bytes>> {
    validate_key(key)?;
    let current_seq = storage.last_applied_seq.load(Ordering::Acquire);
    let registered_seq = snapshot_seq.min(current_seq);
    storage
        .tx_buffer
        .register_read(tx_id, key.to_vec(), registered_seq);
    storage.get_at_seq(key, snapshot_seq).await
}

pub(crate) async fn scan_prefix_tracked(
    storage: &LsmStorage,
    tx_id: contextra_types::TxId,
    prefix: &[u8],
) -> Result<Vec<KvPair>> {
    let snapshot_seq = storage.last_applied_seq.load(Ordering::Acquire);
    // Vor dem Lesen: ein später eingefügter Schlüssel unter `prefix` ist ein Konflikt
    // (Phantomschutz), auch wenn der Scan nichts liefert.
    storage
        .tx_buffer
        .register_prefix(tx_id, prefix.to_vec(), snapshot_seq);
    let results = storage.scan_prefix_at(prefix, snapshot_seq).await?;
    for (k, _) in &results {
        storage
            .tx_buffer
            .register_read(tx_id, k.to_vec(), snapshot_seq);
    }
    Ok(results)
}

pub(super) async fn get(storage: &LsmStorage, key: &[u8]) -> Result<Option<Bytes>> {
    validate_key(key)?;
    let snapshot_seq = storage.last_applied_seq.load(Ordering::Acquire);
    let res = storage.get_at_seq(key, snapshot_seq).await?;
    tracing::debug!(
        "LsmStorage::get key={:?} seq={} found={}",
        String::from_utf8_lossy(key),
        snapshot_seq,
        res.is_some()
    );
    Ok(res)
}

pub(super) async fn get_at_seq(
    storage: &LsmStorage,
    key: &[u8],
    seq_no: u64,
) -> Result<Option<Bytes>> {
    validate_key(key)?;
    storage.compaction_engine.record_read_op();
    // Genau EINMAL laden — Snapshot-Konsistenz über die gesamte Methode (INVARIANT-2)
    let snapshot_tx = storage.last_committed_tx.load(Ordering::Acquire);
    let (memtable, immutable_memtables) = {
        let state = storage.state.read().await;
        (
            std::sync::Arc::clone(&state.memtable),
            state.immutable_memtables.clone(),
        )
    };
    tracing::debug!(
        "LsmStorage::get_at_seq key={:?} seq={} snapshot_tx={}",
        String::from_utf8_lossy(key),
        seq_no,
        snapshot_tx
    );

    let gate = storage.erasure.gate_ref();
    let gate_active = gate.is_active();

    // 1. MemTable (only if seq_no in entry <= target seq_no AND tx_id <= snapshot_tx)
    if let Some((val, seq, _tx)) = memtable.get_at_seq(key, seq_no, snapshot_tx) {
        if (seq & TOMBSTONE_BIT) != 0 {
            return Ok(None);
        }
        if gate_active
            && gate
                .check_version(key, contextra_types::Seq(seq & !TOMBSTONE_BIT))
                .is_blocked()
        {
            return Ok(None);
        }
        return Ok(Some(val));
    }

    // 2. Immutable MemTables (newest first)
    for mt in immutable_memtables.iter().rev() {
        if let Some((val, seq, _tx)) = mt.get_at_seq(key, seq_no, snapshot_tx) {
            if (seq & TOMBSTONE_BIT) != 0 {
                return Ok(None);
            }
            if gate_active
                && gate
                    .check_version(key, contextra_types::Seq(seq & !TOMBSTONE_BIT))
                    .is_blocked()
            {
                return Ok(None);
            }
            return Ok(Some(val));
        }
    }

    // 3. SSTables (newest first, filtered by seq_no and snapshot_tx)
    let sstables = storage.sstables.read().await.clone();
    for sst in sstables.iter().rev() {
        if (sst.metadata().min_tx_id < contextra_types::TxId::INTERNAL_BASE
            && snapshot_tx < sst.metadata().min_tx_id)
            || seq_no < sst.metadata().min_seq
        {
            continue;
        }
        if let Some((val, seq, tx)) = sst.get_at(key, seq_no, snapshot_tx).await? {
            tracing::debug!(
                "LsmStorage::get_at_seq SSTable check: seq={} target_seq={} tx={} snapshot_tx={}",
                seq & !TOMBSTONE_BIT,
                seq_no,
                tx,
                snapshot_tx
            );
            if (seq & TOMBSTONE_BIT) != 0 {
                tracing::debug!("LsmStorage::get_at_seq FOUND TOMBSTONE");
                return Ok(None);
            }
            if gate_active
                && gate
                    .check_version(key, contextra_types::Seq(seq & !TOMBSTONE_BIT))
                    .is_blocked()
            {
                return Ok(None);
            }
            tracing::debug!("LsmStorage::get_at_seq MATCH found in SSTable");
            // Eine Kopie je Treffer: Aufrufer, die den Wert behalten, dürfen keine
            // (womöglich schon gelöschte) SSTable gemappt halten.
            return Ok(Some(Bytes::copy_from_slice(&val)));
        }
    }

    Ok(None)
}

/// Bündel-Punktzugriff (`D-42`): ein MemTable-Pass, danach je SSTable ein Pass über die
/// noch offenen Schlüssel in Sortierreihenfolge (Bloom → Index → Block). Ergebnis je
/// Schlüssel identisch zu [`get_at_seq`] am selben Snapshot.
pub(super) async fn multi_get_at(
    storage: &LsmStorage,
    keys: &[&[u8]],
    seq_no: u64,
) -> Result<Vec<Option<Bytes>>> {
    for key in keys {
        validate_key(key)?;
    }
    storage.compaction_engine.record_read_op();
    let snapshot_tx = storage.last_committed_tx.load(Ordering::Acquire);
    let (memtable, immutable_memtables) = {
        let state = storage.state.read().await;
        (
            std::sync::Arc::clone(&state.memtable),
            state.immutable_memtables.clone(),
        )
    };
    let gate = storage.erasure.gate_ref();
    let gate_active = gate.is_active();
    // Tombstone oder Löschsperre ⇒ `None`; beides beendet die Suche für den Schlüssel.
    let visible = |key: &[u8], val: &[u8], seq: u64| {
        let blocked = gate_active
            && gate
                .check_version(key, contextra_types::Seq(seq & !TOMBSTONE_BIT))
                .is_blocked();
        ((seq & TOMBSTONE_BIT) == 0 && !blocked).then(|| Bytes::copy_from_slice(val))
    };

    let mut results: Vec<Option<Bytes>> = vec![None; keys.len()];
    let mut pending: Vec<(usize, &[u8])> = keys.iter().copied().enumerate().collect();
    pending.sort_by(|a, b| a.1.cmp(b.1));

    let mut set = |idx: usize, value: Option<Bytes>| {
        if let Some(slot) = results.get_mut(idx) {
            *slot = value;
        }
    };

    pending.retain(|&(idx, key)| {
        let hit = memtable.get_at_seq(key, seq_no, snapshot_tx).or_else(|| {
            immutable_memtables
                .iter()
                .rev()
                .find_map(|mt| mt.get_at_seq(key, seq_no, snapshot_tx))
        });
        match hit {
            Some((val, seq, _tx)) => {
                set(idx, visible(key, &val, seq));
                false
            }
            None => true,
        }
    });

    if !pending.is_empty() {
        let sstables = storage.sstables.read().await.clone();
        for sst in sstables.iter().rev() {
            if pending.is_empty() {
                break;
            }
            if (sst.metadata().min_tx_id < contextra_types::TxId::INTERNAL_BASE
                && snapshot_tx < sst.metadata().min_tx_id)
                || seq_no < sst.metadata().min_seq
            {
                continue;
            }
            let mut still_open = Vec::with_capacity(pending.len());
            for &(idx, key) in &pending {
                match sst.get_at_sync(key, seq_no, snapshot_tx)? {
                    Some((val, seq, _tx)) => set(idx, visible(key, &val, seq)),
                    None => still_open.push((idx, key)),
                }
            }
            pending = still_open;
        }
    }

    Ok(results)
}

pub(super) async fn scan_prefix(storage: &LsmStorage, prefix: &[u8]) -> Result<Vec<KvPair>> {
    storage.scan_prefix_at(prefix, u64::MAX).await
}

pub(super) async fn scan(
    storage: &LsmStorage,
    start: std::ops::Bound<&[u8]>,
    end: std::ops::Bound<&[u8]>,
    limit: Option<usize>,
) -> Result<Vec<KvPair>> {
    scan_bytes(storage, start, end, limit).await
}

pub(super) async fn scan_prefix_bounded(
    storage: &LsmStorage,
    prefix: &[u8],
    limit: usize,
    cursor: Option<&[u8]>,
) -> Result<(Vec<KvPair>, Option<Bytes>)> {
    let page = storage
        .merge_visible(ScanRequest {
            mode: ScanMode::Prefix(prefix),
            cursor,
            max_seq: u64::MAX,
            limit: Some(limit),
            probe_more: true,
            context: "scan_prefix_bounded()",
        })
        .await?;
    Ok(with_next_cursor(page))
}

fn with_next_cursor(page: ScanPage) -> (Vec<KvPair>, Option<Bytes>) {
    let next = page
        .has_more
        .then(|| page.entries.last().map(|(k, _)| k.clone()))
        .flatten();
    (page.entries, next)
}

pub(super) async fn scan_prefix_at(
    storage: &LsmStorage,
    prefix: &[u8],
    seq_no: u64,
) -> Result<Vec<KvPair>> {
    let page = storage
        .merge_visible(ScanRequest {
            mode: ScanMode::Prefix(prefix),
            cursor: None,
            max_seq: seq_no,
            limit: None,
            probe_more: false,
            context: "scan_prefix_at()",
        })
        .await?;
    Ok(page.entries)
}

pub(super) async fn scan_bounded(
    storage: &LsmStorage,
    start: std::ops::Bound<&[u8]>,
    end: std::ops::Bound<&[u8]>,
    limit: usize,
    cursor: Option<&[u8]>,
) -> Result<(Vec<KvPair>, Option<Bytes>)> {
    let page = storage
        .merge_visible(ScanRequest {
            mode: ScanMode::Range(start, end),
            cursor,
            max_seq: u64::MAX,
            limit: Some(limit),
            probe_more: true,
            context: "scan_bounded()",
        })
        .await?;
    Ok(with_next_cursor(page))
}

pub(in crate::lsm) async fn scan_bytes(
    storage: &LsmStorage,
    start: std::ops::Bound<&[u8]>,
    end: std::ops::Bound<&[u8]>,
    limit: Option<usize>,
) -> Result<Vec<KvPair>> {
    let page = storage
        .merge_visible(ScanRequest {
            mode: ScanMode::Range(start, end),
            cursor: None,
            max_seq: u64::MAX,
            limit,
            probe_more: false,
            context: "scan()",
        })
        .await?;
    Ok(page.entries)
}
