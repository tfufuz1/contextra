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

pub(crate) async fn get_tracked(
    storage: &LsmStorage,
    _tx_id: contextra_types::TxId,
    key: &[u8],
) -> Result<Option<Bytes>> {
    validate_key(key)?;
    let snapshot_seq = storage.pipeline.visible_seq_u64();
    get_at_seq(storage, key, snapshot_seq).await
}

pub(crate) async fn get_at_seq_tracked(
    storage: &LsmStorage,
    _tx_id: contextra_types::TxId,
    key: &[u8],
    snapshot_seq: u64,
) -> Result<Option<Bytes>> {
    validate_key(key)?;
    storage.get_at_seq(key, snapshot_seq).await
}

pub(crate) async fn scan_prefix_tracked(
    storage: &LsmStorage,
    _tx_id: contextra_types::TxId,
    prefix: &[u8],
) -> Result<Vec<KvPair>> {
    let snapshot_seq = storage.pipeline.visible_seq_u64();
    storage.scan_prefix_at(prefix, snapshot_seq).await
}

/// ST-00b (`D-103`): Hat eine Tabelle beim Erzeugen Versionen unterhalb von `eff_seq`
/// verworfen, darf ein Leser bei `eff_seq` sie nicht befragen. Er bekäme still eine
/// falsche Antwort; stattdessen `SnapshotExpired`.
pub(in crate::lsm) fn ensure_history(
    sst: &crate::sstable::SstableReader,
    eff_seq: u64,
) -> Result<()> {
    if eff_seq < sst.history_floor() {
        return Err(contextra_types::ContextraError::SnapshotExpired { seq: eff_seq });
    }
    Ok(())
}

pub(super) async fn get(storage: &LsmStorage, key: &[u8]) -> Result<Option<Bytes>> {
    validate_key(key)?;
    let snapshot_seq = storage.pipeline.visible_seq_u64();
    storage.get_at_seq(key, snapshot_seq).await
}

pub(super) async fn get_at_seq(
    storage: &LsmStorage,
    key: &[u8],
    seq_no: u64,
) -> Result<Option<Bytes>> {
    validate_key(key)?;
    storage.compaction_engine.record_read_op();
    let visible = storage.pipeline.visible_seq_u64();
    let eff_seq = (seq_no & !TOMBSTONE_BIT).min(visible);
    let snapshot_tx = visible;
    let (memtable, immutable_memtables) = {
        let state = storage.state.read().await;
        (
            std::sync::Arc::clone(&state.memtable),
            state.immutable_memtables.clone(),
        )
    };

    let gate = storage.erasure.gate_ref();
    let gate_active = gate.is_active();

    if let Some((val, seq, _tx)) = memtable.get_at_seq(key, eff_seq, snapshot_tx) {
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

    for mt in immutable_memtables.iter().rev() {
        if let Some((val, seq, _tx)) = mt.get_at_seq(key, eff_seq, snapshot_tx) {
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

    let sstables = storage.sstables.read().await.clone();
    for sst in sstables.iter().rev() {
        // Vor dem `min_seq`-Sprung: eine Tabelle, die nur neuere Versionen behielt, verdeckt sonst den Verlust.
        ensure_history(sst, eff_seq)?;
        if (sst.metadata().min_tx_id < contextra_types::TxId::INTERNAL_BASE
            && snapshot_tx < sst.metadata().min_tx_id)
            || eff_seq < sst.metadata().min_seq
        {
            continue;
        }
        if let Some((val, seq, _tx)) = sst.get_at(key, eff_seq, snapshot_tx).await? {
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
            return Ok(Some(Bytes::copy_from_slice(&val)));
        }
    }

    Ok(None)
}

pub(super) async fn multi_get_at(
    storage: &LsmStorage,
    keys: &[&[u8]],
    seq_no: u64,
) -> Result<Vec<Option<Bytes>>> {
    for key in keys {
        validate_key(key)?;
    }
    storage.compaction_engine.record_read_op();
    let visible = storage.pipeline.visible_seq_u64();
    let eff_seq = (seq_no & !TOMBSTONE_BIT).min(visible);
    let snapshot_tx = visible;
    let (memtable, immutable_memtables) = {
        let state = storage.state.read().await;
        (
            std::sync::Arc::clone(&state.memtable),
            state.immutable_memtables.clone(),
        )
    };
    let gate = storage.erasure.gate_ref();
    let gate_active = gate.is_active();
    let visible_val = |key: &[u8], val: &[u8], seq: u64| {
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
        let hit = memtable.get_at_seq(key, eff_seq, snapshot_tx).or_else(|| {
            immutable_memtables
                .iter()
                .rev()
                .find_map(|mt| mt.get_at_seq(key, eff_seq, snapshot_tx))
        });
        match hit {
            Some((val, seq, _tx)) => {
                set(idx, visible_val(key, &val, seq));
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
            ensure_history(sst, eff_seq)?;
            if (sst.metadata().min_tx_id < contextra_types::TxId::INTERNAL_BASE
                && snapshot_tx < sst.metadata().min_tx_id)
                || eff_seq < sst.metadata().min_seq
            {
                continue;
            }
            let mut still_open = Vec::with_capacity(pending.len());
            for &(idx, key) in &pending {
                match sst.get_at_sync(key, eff_seq, snapshot_tx)? {
                    Some((val, seq, _tx)) => set(idx, visible_val(key, &val, seq)),
                    None => still_open.push((idx, key)),
                }
            }
            pending = still_open;
        }
    }

    Ok(results)
}

pub(super) async fn scan_prefix(storage: &LsmStorage, prefix: &[u8]) -> Result<Vec<KvPair>> {
    let visible = storage.pipeline.visible_seq_u64();
    storage.scan_prefix_at(prefix, visible).await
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
    let max_seq = storage.pipeline.visible_seq_u64();
    let page = storage
        .merge_visible(ScanRequest {
            mode: ScanMode::Prefix(prefix),
            cursor,
            max_seq,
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

const SCAN_BLOCK_SIZE: usize = 2_048;

pub(crate) async fn scan_prefix_blocks<F>(
    storage: &LsmStorage,
    prefix: &[u8],
    mut on_block: F,
) -> Result<()>
where
    F: FnMut(&[KvPair]) -> Result<()>,
{
    let max_seq = storage.pipeline.visible_seq_u64();
    let mut cursor: Option<Bytes> = None;
    loop {
        let page = storage
            .merge_visible(ScanRequest {
                mode: ScanMode::Prefix(prefix),
                cursor: cursor.as_deref(),
                max_seq,
                limit: Some(SCAN_BLOCK_SIZE),
                probe_more: true,
                context: "scan_prefix_blocks()",
            })
            .await?;
        let (entries, next) = with_next_cursor(page);
        if !entries.is_empty() {
            on_block(&entries)?;
        }
        let Some(next_cursor) = next else {
            break;
        };
        cursor = Some(next_cursor);
    }
    Ok(())
}

pub(super) async fn scan_prefix_at(
    storage: &LsmStorage,
    prefix: &[u8],
    seq_no: u64,
) -> Result<Vec<KvPair>> {
    let max_seq = seq_no.min(storage.pipeline.visible_seq_u64());
    let page = storage
        .merge_visible(ScanRequest {
            mode: ScanMode::Prefix(prefix),
            cursor: None,
            max_seq,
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
    let max_seq = storage.pipeline.visible_seq_u64();
    let page = storage
        .merge_visible(ScanRequest {
            mode: ScanMode::Range(start, end),
            cursor,
            max_seq,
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
    let max_seq = storage.pipeline.visible_seq_u64();
    let page = storage
        .merge_visible(ScanRequest {
            mode: ScanMode::Range(start, end),
            cursor: None,
            max_seq,
            limit,
            probe_more: false,
            context: "scan()",
        })
        .await?;
    Ok(page.entries)
}
