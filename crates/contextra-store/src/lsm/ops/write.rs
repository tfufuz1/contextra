//! # Schreibpfad-Implementierung (Ring 1)
//!
//! Übergibt staged Transaktionsoperationen slot-los an die `MFW5`-Pipeline (`SPEC §6.9`).

use super::super::engine::LsmStorage;
use super::super::validate::{derive_doc_id, validate_key, validate_value};
use super::super::MAX_BATCH_SIZE;
use crate::txn::IndexOp;
use bytes::Bytes;
use contextra_ports::gate::ReadGate;
use contextra_ports::{CommitRequest, StagedOp, StorageEngine};
use contextra_types::{ContextraError, Result, TxId};

async fn apply_backpressure(storage: &LsmStorage) {
    if storage.pipeline.budget().write_used()
        >= crate::util::saturating_f64_to_u64(
            storage.config.max_ram_mb as f64 * 1024.0 * 1024.0 * 0.24,
        )
    {
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
}

pub(super) async fn put(storage: &LsmStorage, tx_id: TxId, key: &[u8], value: &[u8]) -> Result<()> {
    storage.ensure_open()?;
    validate_key(key)?;
    validate_value(value)?;
    apply_backpressure(storage).await;
    if !storage.budget.has_memory_capacity() {
        return Err(ContextraError::Overloaded {
            retry_after_ms: 25,
        });
    }
    let doc_id = derive_doc_id(key);
    storage.tx_buffer.stage_kv(
        tx_id,
        IndexOp::Insert {
            doc_id,
            data: (key.to_vec(), value.to_vec()),
        },
    )?;
    Ok(())
}

pub(super) async fn put_if_absent(
    storage: &LsmStorage,
    tx_id: TxId,
    key: &[u8],
    value: &[u8],
) -> Result<bool> {
    storage.ensure_open()?;
    validate_key(key)?;
    validate_value(value)?;
    apply_backpressure(storage).await;
    if !storage.budget.has_memory_capacity() {
        return Err(ContextraError::Overloaded {
            retry_after_ms: 25,
        });
    }
    if storage.get(key).await?.is_some() {
        return Ok(false);
    }
    if let Some(true) = storage.tx_buffer.staged_status(key) {
        return Ok(false);
    }
    let doc_id = derive_doc_id(key);
    storage.tx_buffer.stage_kv(
        tx_id,
        IndexOp::Insert {
            doc_id,
            data: (key.to_vec(), value.to_vec()),
        },
    )?;
    Ok(true)
}

pub(super) async fn delete(storage: &LsmStorage, tx_id: TxId, key: &[u8]) -> Result<()> {
    storage.ensure_open()?;
    validate_key(key)?;
    apply_backpressure(storage).await;
    if !storage.budget.has_memory_capacity() {
        return Err(ContextraError::Overloaded {
            retry_after_ms: 25,
        });
    }
    let doc_id = derive_doc_id(key);
    storage.tx_buffer.stage_kv(
        tx_id,
        IndexOp::Delete {
            doc_id,
            data: Some((key.to_vec(), Vec::new())),
        },
    )?;
    Ok(())
}

pub(super) async fn delete_many(
    storage: &LsmStorage,
    tx_id: TxId,
    keys: Vec<Vec<u8>>,
) -> Result<u64> {
    storage.ensure_open()?;
    if keys.len() > MAX_BATCH_SIZE {
        return Err(ContextraError::InvalidInput(format!(
            "Batch size ({} items) exceeds limit of {} items",
            keys.len(),
            MAX_BATCH_SIZE
        )));
    }
    for key in &keys {
        validate_key(key)?;
    }
    apply_backpressure(storage).await;
    if !storage.budget.has_memory_capacity() {
        return Err(ContextraError::Overloaded {
            retry_after_ms: 25,
        });
    }
    let count = keys.len() as u64;
    if count == 0 {
        return Ok(0);
    }
    let ops: Vec<IndexOp<(Vec<u8>, Vec<u8>)>> = keys
        .into_iter()
        .map(|key| {
            let doc_id = derive_doc_id(&key);
            IndexOp::Delete {
                doc_id,
                data: Some((key, Vec::new())),
            }
        })
        .collect();
    storage.tx_buffer.stage_many(tx_id, ops)?;
    Ok(count)
}

pub(super) async fn delete_prefix(storage: &LsmStorage, tx_id: TxId, prefix: &[u8]) -> Result<u64> {
    storage.ensure_open()?;
    let gate = storage.erasure.gate_ref();
    let gate_active = gate.is_active();
    let matching_keys: Vec<Vec<u8>> = storage
        .scan_prefix(prefix)
        .await?
        .into_iter()
        .map(|(key, _)| key.to_vec())
        .filter(|key| !gate_active || !gate.check(key).is_blocked())
        .collect();
    storage.delete_many(tx_id, matching_keys).await
}

fn check_erasure_gate(storage: &LsmStorage, staged: &[StagedOp]) -> Result<()> {
    let gate = storage.erasure.gate_ref();
    if !gate.is_active() {
        return Ok(());
    }
    if gate.is_fail_closed() {
        return Err(ContextraError::Storage(
            "erasure journal unreadable".to_string(),
        ));
    }
    for op in staged {
        let key: &[u8] = match op {
            StagedOp::KvPut { key, .. } | StagedOp::KvDelete { key } => key.as_ref(),
            _ => continue,
        };
        if gate.check(key).is_blocked() {
            return Err(ContextraError::Erased);
        }
    }
    Ok(())
}

pub(super) async fn commit(storage: &LsmStorage, tx_id: TxId) -> Result<()> {
    crate::lsm::lock_order::operation(async move {
        storage.ensure_open()?;
        let clock = storage.clock();
        let start_nanos = clock.monotonic_nanos();
        let res = commit_internal(storage, tx_id).await;
        let end_nanos = clock.monotonic_nanos();
        let elapsed_secs = (end_nanos.saturating_sub(start_nanos)) as f64 / 1_000_000_000.0;
        let status_label = if res.is_ok() { "success" } else { "failure" };
        let sink = storage.metrics_sink();
        sink.record_histogram(
            "lsm_commit_duration_seconds",
            elapsed_secs,
            &[("status", status_label)],
        );
        sink.record_counter("lsm_commit_total", 1, &[("status", status_label)]);
        res
    })
    .await
}

async fn commit_internal(storage: &LsmStorage, tx_id: TxId) -> Result<()> {
    apply_backpressure(storage).await;
    if !storage.budget.has_memory_capacity() {
        return Err(ContextraError::Overloaded {
            retry_after_ms: 25,
        });
    }

    let ops = storage.tx_buffer.drain_kv(tx_id);
    if ops.is_empty() {
        return Ok(());
    }

    let mut staged_ops = Vec::with_capacity(ops.len());
    for op in ops {
        match op {
            IndexOp::Insert { doc_id: _, data } => {
                let (key, value) = data;
                staged_ops.push(StagedOp::KvPut {
                    key: Bytes::from(key),
                    value: Bytes::from(value),
                });
            }
            IndexOp::Delete { doc_id: _, data } => {
                if let Some((key, _)) = data {
                    staged_ops.push(StagedOp::KvDelete {
                        key: Bytes::from(key),
                    });
                }
            }
        }
    }

    check_erasure_gate(storage, &staged_ops)?;

    let outcome = storage
        .pipeline
        .submit(CommitRequest::SubmitBatch { ops: staged_ops })
        .await;
    outcome.into_result()?;

    let needs_flush = {
        let state = storage.state.read().await;
        state.memtable.size() > storage.config.memtable_size_limit
    };
    if needs_flush {
        storage.request_flush();
    }

    Ok(())
}
