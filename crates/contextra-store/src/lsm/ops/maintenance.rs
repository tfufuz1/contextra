//! # Wartungsoperationen (Ring 1)
//!
//! Behandelt periodische Dateisystembereinigungen und Metadaten-Updates.

use super::super::engine::LsmStorage;
use contextra_ports::StorageStats;
use contextra_types::{ContextraError, Result, TxId};
use std::sync::Arc;

pub(super) async fn rollback(storage: &LsmStorage, tx_id: TxId) -> Result<()> {
    storage.tx_buffer.discard_kv(tx_id);
    Ok(())
}

pub(super) async fn rollback_to_tx(storage: &LsmStorage, tx_id: TxId) -> Result<()> {
    let cur = storage.pipeline.visible_seq_u64();
    if tx_id.inner() >= cur {
        return Ok(());
    }
    Err(ContextraError::Transaction(format!(
        "rollback_to_tx({tx_id}) below current CommitSeq({cur}) is unsupported on append-only MFW5 WAL"
    ).into()))
}

pub(super) async fn pin_checkpoint(storage: &LsmStorage, seq_no: u64) -> Result<()> {
    storage.ensure_open()?;
    let pins = Arc::clone(&storage.pins);
    storage
        .lifetime
        .spawner()
        .run_to_completion(async move { pins.pin(seq_no).await })
        .await
        .map_err(|e| ContextraError::Storage(format!("pin task failed: {e}").into()))?
}

pub(super) async fn unpin_checkpoint(storage: &LsmStorage, seq_no: u64) -> Result<()> {
    storage.ensure_open()?;
    let pins = Arc::clone(&storage.pins);
    storage
        .lifetime
        .spawner()
        .run_to_completion(async move { pins.unpin(seq_no).await })
        .await
        .map_err(|e| ContextraError::Storage(format!("unpin task failed: {e}").into()))?
}

pub(super) async fn stats(storage: &LsmStorage) -> Result<StorageStats> {
    let state = storage.state.read().await;
    let sstables = storage.sstables.read().await;
    let num_segments = sstables.len();
    let mut total_size_bytes = 0;
    for sst in sstables.iter() {
        total_size_bytes += sst.metadata().file_size;
    }

    let mut memtable_size_bytes = state.memtable.size() as u64;
    for m in &state.immutable_memtables {
        memtable_size_bytes += m.size() as u64;
    }

    Ok(StorageStats {
        num_segments,
        total_size_bytes,
        memtable_size_bytes,
    })
}

pub(super) async fn last_seq_no(storage: &LsmStorage) -> Result<u64> {
    Ok(storage.pipeline.visible_seq_u64())
}

pub(super) async fn last_tx_id(storage: &LsmStorage) -> Result<TxId> {
    Ok(TxId::new(storage.pipeline.visible_seq_u64()))
}
