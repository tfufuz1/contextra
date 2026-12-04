//! # Schreibpfad-Implementierung (Ring 1)
//!
//! Fuehrt Put- und Delete-Befehle ueber Group-Commit, WAL-Append und MemTable-Update aus.

use super::super::commit_stage::{CommitStages, Stage};
use super::super::config::DurabilityMode;
use super::super::engine::LsmStorage;
use super::super::group_commit::{
    execute_group_commit_append, GroupCommitRequest, PendingCommitQueue, StagedCommitOp,
    WalQueueGuard,
};
use super::super::observer::WriteOrigin;
use super::super::validate::{derive_doc_id, validate_key, validate_value};
use super::super::{WalOp, MAX_BATCH_SIZE, MAX_GROUP_COMMIT_BATCH_SIZE};
use crate::wal::error::forward;
use crate::wal::PoisonCause;
use crate::wal::PreparedBatch;
use contextra_mvcc::IndexOp;
use contextra_ports::gate::ReadGate;
use contextra_ports::StorageEngine;
use contextra_types::{ContextraError, Result, TxId, TOMBSTONE_BIT};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

pub(super) async fn put(storage: &LsmStorage, tx_id: TxId, key: &[u8], value: &[u8]) -> Result<()> {
    storage.ensure_open()?;
    validate_key(key)?;
    validate_value(value)?;
    storage.apply_backpressure().await;
    if !storage.budget.has_memory_capacity() {
        return Err(ContextraError::Storage(
            "Memory budget exceeded (95%)".into(),
        ));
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
    storage.apply_backpressure().await;
    if !storage.budget.has_memory_capacity() {
        return Err(ContextraError::Storage(
            "Memory budget exceeded (95%)".into(),
        ));
    }

    // 1. Staged write check across all active transactions
    if let Some(is_insert) = storage.tx_buffer.staged_status(key) {
        if is_insert {
            return Ok(false);
        }
    }

    // 2. Intent Lock check and registration
    {
        let mut locks =
            crate::lsm::lock_order::ranked(crate::lsm::lock_order::RANK_DOCUMENT_INTENT, || {
                storage.intent_locks.lock()
            });
        if let Some(&existing_tx) = locks.get(key) {
            if existing_tx != tx_id {
                return Ok(false);
            }
        } else {
            locks.insert(key.to_vec(), tx_id);
        }
    }

    // 3. Query committed state
    let current_max_seq = storage.next_seq_no.load(Ordering::Acquire);
    let is_present = match storage.get_at_seq(key, current_max_seq).await {
        Ok(opt) => opt.is_some(),
        Err(e) => {
            let mut locks = crate::lsm::lock_order::ranked(
                crate::lsm::lock_order::RANK_DOCUMENT_INTENT,
                || storage.intent_locks.lock(),
            );
            if locks.get(key) == Some(&tx_id) {
                locks.remove(key);
            }
            return Err(e);
        }
    };

    if is_present {
        let mut locks =
            crate::lsm::lock_order::ranked(crate::lsm::lock_order::RANK_DOCUMENT_INTENT, || {
                storage.intent_locks.lock()
            });
        if locks.get(key) == Some(&tx_id) {
            locks.remove(key);
        }
        return Ok(false);
    }

    // 4. Stage operation in tx_buffer
    let doc_id = derive_doc_id(key);

    if let Err(e) = storage.tx_buffer.stage_kv(
        tx_id,
        IndexOp::Insert {
            doc_id,
            data: (key.to_vec(), value.to_vec()),
        },
    ) {
        let mut locks =
            crate::lsm::lock_order::ranked(crate::lsm::lock_order::RANK_DOCUMENT_INTENT, || {
                storage.intent_locks.lock()
            });
        if locks.get(key) == Some(&tx_id) {
            locks.remove(key);
        }
        return Err(e);
    }

    Ok(true)
}

pub(super) async fn delete(storage: &LsmStorage, tx_id: TxId, key: &[u8]) -> Result<()> {
    storage.ensure_open()?;
    validate_key(key)?;
    storage.apply_backpressure().await;
    if !storage.budget.has_memory_capacity() {
        return Err(ContextraError::Storage(
            "Memory budget exceeded (95%) — delete staging rejected".into(),
        ));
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
    storage.apply_backpressure().await;
    if !storage.budget.has_memory_capacity() {
        return Err(ContextraError::Storage(
            "Memory budget exceeded (95%) — delete staging rejected".into(),
        ));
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

/// Commits staged transaction operations to disk and memory.
///
/// Observability Mandate (v17 Teil 11 & Teil 2.2):
/// Emits commit latency histogram `lsm_commit_duration_seconds` and counter `lsm_commit_total`
/// with status label `status: "success" | "failure"`.
/// Scope: Commit-Latenz & Backpressure-Level are covered by Prompt 13 (`contextra-store`);
/// Suchlatenz je Signal is Prompt 14; Rebuild-Dauer is Prompt 15; Checkpoint-Dauer & DLQ-Tiefe are Prompt 25.
///
/// # Lock Hierarchy Invariant
/// To prevent deadlocks and ensure strict durability & ordering:
/// 1. `commit_mutex` (`tokio::sync::Mutex`): Serializes transaction seq_no allocation and group batch preparation.
/// 2. `pending_commit_queue` (`tokio::sync::Mutex`): Synchronizes follower request queuing for group commit.
/// 3. `truncate_lock` (`tokio::sync::Mutex`): Serializes physical WAL append, flush, and truncation.
/// 4. `state` (`tokio::sync::RwLock`): Read guard protects `MemTable` and `immutable_memtables` vector structure.
///
/// Deadlock Analysis: Flush pre-allocates immutable memtables under `state.write()`, and takes `commit_mutex`
/// only during final SST registration. The Leader holding `commit_mutex` never blocks or waits on Flush completion,
/// avoiding circular lock dependencies.
pub(super) async fn commit(storage: &LsmStorage, tx_id: TxId) -> Result<()> {
    crate::lsm::lock_order::operation(async move {
        storage.ensure_open()?;
        let clock = storage.clock();
        let start_nanos = clock.monotonic_nanos();
        let mut stages = CommitStages::start(Arc::clone(&clock));
        let res = commit_internal(storage, tx_id, &mut stages).await;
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
        // WP-S9: je betretene Stufe eine Beobachtung (auch bei Fehlern, die Stufe ist gelaufen).
        stages.emit(sink.as_ref());

        res
    })
    .await
}

/// RAII-Zaehler fuer gleichzeitig laufende Commits (WP-S10, INV-W1).
struct InFlightGuard<'a>(&'a LsmStorage);

impl<'a> InFlightGuard<'a> {
    fn enter(storage: &'a LsmStorage) -> Self {
        // SeqCst: Dekker-Paarung mit `LsmStorage::close` (`closed` ↔ `in_flight_commits`).
        storage.in_flight_commits.fetch_add(1, Ordering::SeqCst);
        Self(storage)
    }
}

impl Drop for InFlightGuard<'_> {
    fn drop(&mut self) {
        self.0.in_flight_commits.fetch_sub(1, Ordering::SeqCst);
        self.0.commit_join_notify.notify_waiters();
    }
}

/// Wartet als Leader hoechstens `window` auf zusteigende Commits und bricht ab, sobald alle
/// gleichzeitig laufenden Commits eingereiht sind (`joined >= in_flight`).
/// Ein einzelner Commit (`in_flight <= 1`) kehrt sofort zurueck, ohne Timer (INV-W1).
///
/// Lost-Wakeup-Schutz: `Notified::enable()` registriert den Waiter **vor** der Pruefung des
/// Zustands; `notify_waiters()` (Follower nach Einreihen, Guard-Drop) trifft ihn dann sicher.
/// Haelt keine Sperre ueber ein `.await` ausser dem kurzen `pending_commit_queue`-Lock (Rang 300),
/// den der Leader hier ohne weitere Locks nimmt.
async fn leader_linger(storage: &LsmStorage, notify_full: &tokio::sync::Notify, window: Duration) {
    let deadline = tokio::time::Instant::now() + window;
    leader_linger_until(storage, notify_full, || tokio::time::sleep_until(deadline)).await;
}

async fn leader_linger_until<F, Fut>(
    storage: &LsmStorage,
    notify_full: &tokio::sync::Notify,
    sleep_until: F,
) where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = ()>,
{
    loop {
        let notified = storage.commit_join_notify.notified();
        tokio::pin!(notified);
        notified.as_mut().enable();

        let in_flight = storage.in_flight_commits.load(Ordering::Acquire);
        if in_flight <= 1 {
            return;
        }
        let joined = {
            let q = crate::lsm::lock_order::ranked(
                crate::lsm::lock_order::RANK_PENDING_COMMIT_QUEUE,
                || storage.pending_commit_queue.lock(),
            );
            q.as_ref().map_or(0, |q| q.requests.len()) + 1
        };
        if joined >= in_flight {
            return;
        }
        tokio::select! {
            _ = &mut notified => {}
            _ = notify_full.notified() => return,
            _ = sleep_until() => return,
        }
    }
}

async fn commit_internal(
    storage: &LsmStorage,
    tx_id: TxId,
    stages: &mut CommitStages,
) -> Result<()> {
    storage.apply_backpressure().await;
    if !storage.budget.has_memory_capacity() {
        stages.lap(Stage::Backpressure);
        return Err(ContextraError::Storage(
            "Memory budget exceeded (95%)".into(),
        ));
    }
    stages.lap(Stage::Backpressure);

    struct IntentLockGuard<'a>(&'a LsmStorage, TxId);
    impl<'a> Drop for IntentLockGuard<'a> {
        fn drop(&mut self) {
            self.0.clear_intent_locks_for_tx(self.1);
        }
    }
    let _intent_guard = IntentLockGuard(storage, tx_id);

    // WP-S10: Zaehler VOR commit_mutex erhoehen, damit ein Leader Commits sieht, die noch
    // auf den Mutex warten. Das Verlassen (jeder Pfad) weckt wartende Leader.
    let _in_flight = InFlightGuard::enter(storage);
    // WP-L1: erst nach dem Zählen prüfen — sonst könnte `close()` diesen Commit übersehen.
    storage.ensure_open()?;

    // LOCK ORDER (SPEC §3.5, INV-LOCK-ORDER-1, see lsm::lock_order::RANK_COMMIT_MUTEX):
    let commit_lock = storage.commit_mutex.lock().await;
    stages.lap(Stage::MutexWait);

    // 1. ReadSet VOR drain_kv
    let read_set = storage.tx_buffer.get_read_set(tx_id);

    // 2. Transaktions-Operationen aus TxBuffer entnehmen
    let ops = storage.tx_buffer.drain_kv(tx_id);
    if ops.is_empty() {
        storage.cleanup_intent_locks_for_tx(tx_id);
        return Ok(());
    }

    // 3. SSI ReadSet Validierung unter commit_mutex
    if let Some(ref rs) = read_set {
        if !rs.is_empty() {
            if let Err(e) = storage.ssi_validator.validate(tx_id, rs) {
                storage.cleanup_intent_locks_for_tx(tx_id);
                return Err(e);
            }
        }
    }

    stages.lap(Stage::Validate);

    let staged_ops = validate_commit_ops(storage, tx_id, &ops)?;

    let wal = storage.wal.read().await.clone();

    if storage.config.group_commit_window_micros == 0 {
        return single_commit_path(storage, tx_id, wal, staged_ops, stages).await;
    }

    // Einreihen bzw. Leader-Queue anlegen in EINER synchronen kritischen Region (Rang 250).
    let role = {
        let mut queue_slot = crate::lsm::lock_order::ranked(
            crate::lsm::lock_order::RANK_PENDING_COMMIT_QUEUE,
            || storage.pending_commit_queue.lock(),
        );
        match queue_slot.as_mut() {
            Some(queue) => Role::Follower(enqueue_follower(
                storage, queue, tx_id, staged_ops, read_set,
            )),
            None => {
                let notify_full = Arc::new(tokio::sync::Notify::new());
                let committed_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
                *queue_slot = Some(PendingCommitQueue {
                    requests: Vec::new(),
                    notify_full: notify_full.clone(),
                    committed_flag: committed_flag.clone(),
                });
                Role::Leader {
                    params: GroupCommitParams {
                        tx_id,
                        staged_ops,
                        read_set,
                    },
                    notify_full,
                    committed_flag,
                }
            }
        }
    };

    match role {
        Role::Follower(ticket) => {
            drop(commit_lock);
            follower_commit_path(storage, ticket, stages).await
        }
        Role::Leader {
            params,
            notify_full,
            committed_flag,
        } => {
            // Bis zum Anlegen des `LeaderCancelGuard` darf kein `.await` liegen.
            leader_commit_path(
                storage,
                wal,
                params,
                notify_full,
                committed_flag,
                commit_lock,
                stages,
            )
            .await
        }
    }
}

enum Role {
    Follower(FollowerTicket),
    Leader {
        params: GroupCommitParams,
        notify_full: Arc<tokio::sync::Notify>,
        committed_flag: Arc<std::sync::atomic::AtomicBool>,
    },
}

fn check_erasure_gate_for_staged_ops(
    storage: &LsmStorage,
    tx_id: TxId,
    ops: &[StagedCommitOp],
) -> Result<()> {
    // H-1: Commit-Ablehnung vor der ersten Sequenzvergabe (§6.3)
    let gate = storage.erasure.gate_ref();
    if gate.is_active() {
        if gate.is_fail_closed() {
            storage.cleanup_intent_locks_for_tx(tx_id);
            return Err(ContextraError::Storage(
                "erasure journal unreadable".to_string(),
            ));
        }
        for op in ops {
            let key = match op {
                StagedCommitOp::Put { key, .. } => key.as_slice(),
                StagedCommitOp::Delete { key } => key.as_slice(),
            };
            if gate.check(key).is_blocked() {
                storage.cleanup_intent_locks_for_tx(tx_id);
                return Err(ContextraError::Erased);
            }
        }
    }
    Ok(())
}

fn validate_commit_ops(
    storage: &LsmStorage,
    tx_id: TxId,
    ops: &[IndexOp<(Vec<u8>, Vec<u8>)>],
) -> Result<Vec<StagedCommitOp>> {
    let mut staged_ops = Vec::with_capacity(ops.len());
    for op in ops {
        match op {
            IndexOp::Insert { doc_id: _, data } => {
                let (key, value) = data;
                staged_ops.push(StagedCommitOp::Put {
                    key: key.clone(),
                    value: value.clone(),
                });
            }
            IndexOp::Delete { doc_id: _, data } => {
                if let Some((key, _)) = data {
                    staged_ops.push(StagedCommitOp::Delete { key: key.clone() });
                }
            }
            _ => {
                storage.cleanup_intent_locks_for_tx(tx_id);
                return Err(ContextraError::InvalidInput(
                    "Unsupported operation type staged in LSM commit".to_string(),
                ));
            }
        }
    }
    check_erasure_gate_for_staged_ops(storage, tx_id, &staged_ops)?;
    Ok(staged_ops)
}

#[allow(clippy::type_complexity)]
fn assign_commit_sequences(
    tx_id: TxId,
    staged_ops: &[StagedCommitOp],
    cursor_seq: &mut u64,
) -> (Vec<(WalOp, u64)>, Vec<(Vec<u8>, Vec<u8>, u64)>, u64) {
    let mut wal_ops = Vec::with_capacity(staged_ops.len() + 1);
    let mut mem_updates = Vec::with_capacity(staged_ops.len());

    for op in staged_ops {
        let seq_no = *cursor_seq;
        *cursor_seq = cursor_seq.saturating_add(1);
        match op {
            StagedCommitOp::Put { key, value } => {
                wal_ops.push((
                    WalOp::Put {
                        tx_id,
                        key: key.clone(),
                        value: value.clone(),
                    },
                    seq_no,
                ));
                mem_updates.push((key.clone(), value.clone(), seq_no));
            }
            StagedCommitOp::Delete { key } => {
                wal_ops.push((
                    WalOp::Delete {
                        tx_id,
                        key: key.clone(),
                    },
                    seq_no,
                ));
                mem_updates.push((key.clone(), Vec::new(), seq_no | TOMBSTONE_BIT));
            }
        }
    }

    let tx_end_seq_no = *cursor_seq;
    *cursor_seq = cursor_seq.saturating_add(1);
    wal_ops.push((
        WalOp::TxEnd {
            tx_id,
            committed: true,
        },
        tx_end_seq_no,
    ));

    let first_seq = mem_updates
        .first()
        .map(|(_, _, seq)| seq & !TOMBSTONE_BIT)
        .unwrap_or(0);

    (wal_ops, mem_updates, first_seq)
}

/// Fehler eines gescheiterten Commit-Appends. Typisierte Persistenzzustände bleiben erhalten.
fn append_failure(e: &ContextraError) -> ContextraError {
    match e {
        ContextraError::Poisoned { .. } | ContextraError::DurabilityOutcomeUnknown { .. } => {
            forward("Commit failed (at WAL append)", e)
        }
        other => ContextraError::Storage(format!(
            "Commit failed (at WAL append): WAL append failed: {other}"
        )),
    }
}

/// `MemoryOnly` berührt das WAL nicht: keine Kette, keine Reparatur, nur die Einträge
/// für Observer und MemTable.
async fn prepare_commit_batch(
    wal: &super::super::Wal,
    durability_mode: DurabilityMode,
    ops: Vec<(WalOp, u64)>,
) -> Result<(PreparedBatch, [u8; 32])> {
    if durability_mode == DurabilityMode::MemoryOnly {
        return Ok((PreparedBatch::unchained(ops), [0u8; 32]));
    }
    wal.prepare_batch(ops).await
}

async fn single_commit_path(
    storage: &LsmStorage,
    tx_id: TxId,
    wal: Arc<super::super::Wal>,
    staged_ops: Vec<StagedCommitOp>,
    stages: &mut CommitStages,
) -> Result<()> {
    let mut cursor_seq = storage.next_seq_no.load(Ordering::Acquire);
    let (wal_ops, mem_updates, _first_seq) =
        assign_commit_sequences(tx_id, &staged_ops, &mut cursor_seq);
    let (wal_entries, prev_hmac) =
        prepare_commit_batch(&wal, storage.config.durability_mode, wal_ops).await?;
    stages.lap(Stage::Prepare);
    let entries_for_observer = if storage.has_observers() {
        wal_entries.entries().to_vec()
    } else {
        Vec::new()
    };
    let durability_mode = storage.config.durability_mode;

    struct SingleCommitGuard<'a> {
        storage: &'a LsmStorage,
        wal: &'a super::super::Wal,
        tx_id: TxId,
        prev_hmac: [u8; 32],
        /// `Some` solange ein übergebener Append unbestätigt ist.
        append_start: Option<u64>,
        committed: bool,
    }

    impl<'a> Drop for SingleCommitGuard<'a> {
        fn drop(&mut self) {
            if !self.committed {
                if let Some(start) = self.append_start {
                    self.wal.mark_append_abandoned(start, self.prev_hmac);
                } else if !self.wal.rollback_hmac_sync(self.prev_hmac) {
                    self.wal.poison_with_cause(PoisonCause::HmacChainDiverged);
                }
                self.storage.cleanup_intent_locks_for_tx(self.tx_id);
            }
        }
    }

    let mut guard = SingleCommitGuard {
        storage,
        wal: &wal,
        tx_id,
        prev_hmac,
        append_start: None,
        committed: false,
    };

    // `state` VOR dem Append nehmen: zwischen bestätigtem `fsync` und MemTable-Apply darf
    // kein abbrechbares `.await` liegen.
    let state = storage.state.read().await;
    let single_append_res = match durability_mode {
        DurabilityMode::MemoryOnly => Ok(()),
        _ => {
            let truncate_guard = wal.lock_truncate().await;
            let start_offset = wal.size();
            guard.append_start = Some(start_offset);
            let append_res = wal.append_batch_locked(wal_entries, &truncate_guard).await;
            if append_res.is_err() {
                if let Err(rb_err) = wal
                    .rollback_failed_append_locked(&truncate_guard, start_offset, prev_hmac)
                    .await
                {
                    tracing::error!(
                        "Failed to roll back WAL after failed single append_batch: {rb_err}"
                    );
                }
                drop(truncate_guard);
            } else {
                drop(truncate_guard);
            }
            guard.append_start = None;
            append_res
        }
    };

    stages.lap(Stage::WalAck);
    if let Err(e) = single_append_res {
        return Err(append_failure(&e));
    }

    guard.committed = true;
    storage.next_seq_no.store(cursor_seq, Ordering::SeqCst);
    if let Some(ref seq_val) = storage.sequence_log_ssi_validator {
        seq_val.record_commit_keys_with_seq(
            mem_updates
                .iter()
                .map(|(key, _, seq_no)| (key.as_slice(), seq_no & !TOMBSTONE_BIT)),
        );
    }

    let is_durable = storage.config.durability_mode != DurabilityMode::MemoryOnly;
    storage.notify_commit_observers(
        &entries_for_observer,
        tx_id,
        WriteOrigin::UserWrite,
        is_durable,
    );

    storage.apply_mem_updates(&state.memtable, &mem_updates, tx_id);
    storage.advance_visibility(tx_id);

    let should_flush = state.memtable.size() > storage.config.memtable_size_limit;
    drop(state);
    if should_flush {
        storage.request_flush();
    }
    stages.lap(Stage::Apply);

    storage.cleanup_intent_locks_for_tx(tx_id);
    Ok(())
}

struct GroupCommitParams {
    tx_id: TxId,
    staged_ops: Vec<StagedCommitOp>,
    read_set: Option<contextra_mvcc::ReadSet>,
}

struct FollowerTicket {
    tx_id: TxId,
    rx: tokio::sync::oneshot::Receiver<Result<()>>,
    committed_flag: Arc<std::sync::atomic::AtomicBool>,
    notify_full: Option<Arc<tokio::sync::Notify>>,
    wal_queue_guard: WalQueueGuard,
}

/// Reiht einen Follower ein. Synchron: läuft unter `pending_commit_queue`.
fn enqueue_follower(
    storage: &LsmStorage,
    queue: &mut PendingCommitQueue,
    tx_id: TxId,
    staged_ops: Vec<StagedCommitOp>,
    read_set: Option<contextra_mvcc::ReadSet>,
) -> FollowerTicket {
    let (sender, rx) = tokio::sync::oneshot::channel();
    queue.requests.push(GroupCommitRequest {
        tx_id,
        staged_ops,
        read_set,
        sender,
    });
    FollowerTicket {
        tx_id,
        rx,
        committed_flag: Arc::clone(&queue.committed_flag),
        notify_full: (queue.requests.len() >= MAX_GROUP_COMMIT_BATCH_SIZE)
            .then(|| queue.notify_full.clone()),
        wal_queue_guard: WalQueueGuard::new(Arc::clone(&storage.wal_queue_depth)),
    }
}

async fn follower_commit_path(
    storage: &LsmStorage,
    ticket: FollowerTicket,
    stages: &mut CommitStages,
) -> Result<()> {
    stages.lap(Stage::Prepare);
    let FollowerTicket {
        tx_id,
        mut rx,
        committed_flag,
        notify_full,
        wal_queue_guard: _wal_queue_guard,
    } = ticket;

    if let Some(notify) = notify_full {
        notify.notify_one();
    }
    // WP-S10: Leader im Linger ueber das Zusteigen informieren.
    storage.commit_join_notify.notify_waiters();

    let res = match tokio::time::timeout(storage.config.tx_timeout, &mut rx).await {
        Ok(Ok(res)) => res,
        Ok(Err(_)) => {
            if committed_flag.load(Ordering::Acquire) {
                Ok(())
            } else {
                storage.cleanup_intent_locks_for_tx(tx_id);
                Err(ContextraError::Storage(
                    "Commit failed at WAL append after leader cancellation".into(),
                ))
            }
        }
        Err(_) => {
            // Synchron entscheiden; der Guard endet vor dem nächsten `.await`.
            let withdrawn = {
                let mut queue_slot = crate::lsm::lock_order::ranked(
                    crate::lsm::lock_order::RANK_PENDING_COMMIT_QUEUE,
                    || storage.pending_commit_queue.lock(),
                );
                match queue_slot.as_mut() {
                    Some(queue) if queue.requests.iter().any(|r| r.tx_id == tx_id) => {
                        queue.requests.retain(|r| r.tx_id != tx_id);
                        true
                    }
                    _ => false,
                }
            };

            if withdrawn {
                storage.cleanup_intent_locks_for_tx(tx_id);
                Err(ContextraError::CommitTimeout {
                    tx_id: tx_id.inner(),
                })
            } else {
                match rx.await {
                    Ok(res) => res,
                    Err(_) => {
                        if committed_flag.load(Ordering::Acquire) {
                            Ok(())
                        } else {
                            storage.cleanup_intent_locks_for_tx(tx_id);
                            Err(ContextraError::Storage(
                                "Commit failed at WAL append after leader cancellation".into(),
                            ))
                        }
                    }
                }
            }
        }
    };
    // Der Follower wartet Linger, Append und Apply des Leaders ab; die Zeit zaehlt als `wal_ack`.
    stages.lap(Stage::WalAck);
    storage.cleanup_intent_locks_for_tx(tx_id);
    res
}

struct AcceptedFollower {
    tx_id: TxId,
    mem_updates: Vec<(Vec<u8>, Vec<u8>, u64)>,
    wal_entry_count: usize,
    sender: tokio::sync::oneshot::Sender<Result<()>>,
}

async fn leader_commit_path(
    storage: &LsmStorage,
    wal: Arc<super::super::Wal>,
    params: GroupCommitParams,
    notify_full: Arc<tokio::sync::Notify>,
    committed_flag: Arc<std::sync::atomic::AtomicBool>,
    commit_lock: crate::lsm::lock_order::Ranked<tokio::sync::MutexGuard<'_, ()>>,
    stages: &mut CommitStages,
) -> Result<()> {
    let leader_tx_id = params.tx_id;
    let leader_staged_ops = params.staged_ops;
    let leader_read_set = params.read_set;

    struct LeaderCancelGuard<'a> {
        storage: &'a LsmStorage,
        wal: Arc<super::super::Wal>,
        leader_tx_id: TxId,
        pending_queue: Option<PendingCommitQueue>,
        accepted_followers: Vec<AcceptedFollower>,
        /// Bereich `[first, last]` der SSI-Commit-Seqs, die dieser Batch registriert hat.
        ssi_recorded_range: Option<(u64, u64)>,
        prev_hmac: Option<[u8; 32]>,
        /// `Some` solange ein übergebener Append unbestätigt ist.
        append_start: Option<u64>,
        /// Ab Übernahme gehört die gemeinsame Queue ggf. schon einem neuen Leader.
        queue_claimed: bool,
        committed: bool,
        /// Als Feld, damit `commit_mutex` erst NACH dem Aufräumen in `drop` frei wird
        /// (Vormerkung des WAL-Rests, SSI-Rücknahme `S-12`).
        commit_lock: Option<crate::lsm::lock_order::Ranked<tokio::sync::MutexGuard<'a, ()>>>,
    }

    impl LeaderCancelGuard<'_> {
        /// Erweitert den SSI-Bereich um die Seqs eines soeben registrierten Batches.
        fn note_ssi_range(&mut self, m_updates: &[(Vec<u8>, Vec<u8>, u64)]) {
            let seqs = m_updates.iter().map(|(_, _, s)| *s & !TOMBSTONE_BIT);
            let (Some(lo), Some(hi)) = (seqs.clone().min(), seqs.max()) else {
                return;
            };
            self.ssi_recorded_range = Some(match self.ssi_recorded_range {
                Some((a, b)) => (a.min(lo), b.max(hi)),
                None => (lo, hi),
            });
        }
    }

    impl<'a> Drop for LeaderCancelGuard<'a> {
        fn drop(&mut self) {
            if !self.committed {
                let mut hmac_diverged = false;
                if let Some(prev) = self.prev_hmac {
                    if let Some(start) = self.append_start {
                        self.wal.mark_append_abandoned(start, prev);
                    } else if !self.wal.rollback_hmac_sync(prev) {
                        self.wal.poison_with_cause(PoisonCause::HmacChainDiverged);
                        hmac_diverged = true;
                    }
                }
                let cancelled = || {
                    if hmac_diverged {
                        crate::wal::error::poisoned(PoisonCause::HmacChainDiverged)
                    } else {
                        ContextraError::Storage("Leader cancelled group commit".into())
                    }
                };
                for f in std::mem::take(&mut self.accepted_followers) {
                    self.storage.cleanup_intent_locks_for_tx(f.tx_id);
                    let _ = f.sender.send(Err(cancelled()));
                }
                if let Some(pending_queue) = self.pending_queue.take() {
                    for r in pending_queue.requests {
                        self.storage.cleanup_intent_locks_for_tx(r.tx_id);
                        let _ = r.sender.send(Err(cancelled()));
                    }
                } else if !self.queue_claimed {
                    let orphaned = crate::lsm::lock_order::ranked(
                        crate::lsm::lock_order::RANK_PENDING_COMMIT_QUEUE,
                        || self.storage.pending_commit_queue.lock(),
                    )
                    .take();
                    if let Some(pending_queue) = orphaned {
                        for r in pending_queue.requests {
                            self.storage.cleanup_intent_locks_for_tx(r.tx_id);
                            let _ = r.sender.send(Err(cancelled()));
                        }
                    }
                }
                // Nur die eigenen Registrierungen zurücknehmen (`forget_from` räumte
                // alles ab dem ersten Seq auf, also auch spätere fremde Einträge).
                if let Some((first_seq, last_seq)) = self.ssi_recorded_range {
                    if let Some(ref seq_val) = self.storage.sequence_log_ssi_validator {
                        seq_val.forget_range(first_seq, last_seq);
                    }
                }
                self.storage.cleanup_intent_locks_for_tx(self.leader_tx_id);
            }
        }
    }

    let mut leader_guard = LeaderCancelGuard {
        storage,
        wal: Arc::clone(&wal),
        leader_tx_id,
        pending_queue: None,
        accepted_followers: Vec::new(),
        ssi_recorded_range: None,
        prev_hmac: None,
        append_start: None,
        queue_claimed: false,
        committed: false,
        commit_lock: None,
    };

    drop(commit_lock);
    stages.lap(Stage::Prepare);

    leader_linger(
        storage,
        &notify_full,
        Duration::from_micros(storage.config.group_commit_window_micros),
    )
    .await;

    leader_guard.commit_lock = Some(storage.commit_mutex.lock().await);
    stages.lap(Stage::Linger);

    let claimed =
        crate::lsm::lock_order::ranked(crate::lsm::lock_order::RANK_PENDING_COMMIT_QUEUE, || {
            storage.pending_commit_queue.lock()
        })
        .take();
    leader_guard.queue_claimed = true;
    let pending_queue = match claimed {
        Some(q) => q,
        None => {
            tracing::error!("Group commit leader: pending_commit_queue unexpectedly missing.");
            return Err(ContextraError::Internal(
                "Group commit queue invariant violated".into(),
            ));
        }
    };

    leader_guard.pending_queue = Some(pending_queue);

    // K-15: Nach Re-Akquisition von `commit_mutex` aktuelles WAL neu lesen,
    // falls während des Group-Commit-Fensters eine Rotation stattfand.
    let active_wal = storage.wal.read().await.clone();
    leader_guard.wal = Arc::clone(&active_wal);

    type MemUpdates = Vec<(Vec<u8>, Vec<u8>, u64)>;

    // Sequenzen erst unter `commit_mutex` unmittelbar beim Batch-Zusammenbau vergeben (WP-2B).
    let mut cursor_seq = storage.next_seq_no.load(Ordering::Acquire);
    let mut all_wal_ops = Vec::new();
    let mut leader_mem_updates: Option<MemUpdates> = None;
    let mut leader_wal_entry_count: usize = 0;
    let mut leader_rejected: Option<ContextraError> = None;

    let leader_valid = check_erasure_gate_for_staged_ops(storage, leader_tx_id, &leader_staged_ops)
        .and_then(|()| {
            if let Some(ref rs) = leader_read_set {
                if !rs.is_empty() {
                    storage.ssi_validator.validate(leader_tx_id, rs)?;
                }
            }
            Ok(())
        });

    match leader_valid {
        Ok(()) => {
            let (w_ops, m_updates, first_seq) =
                assign_commit_sequences(leader_tx_id, &leader_staged_ops, &mut cursor_seq);
            if let Some(ref seq_val) = storage.sequence_log_ssi_validator {
                if first_seq > 0 {
                    leader_guard.note_ssi_range(&m_updates);
                }
                seq_val.record_commit_keys_with_seq(
                    m_updates
                        .iter()
                        .map(|(key, _, seq_no)| (key.as_slice(), seq_no & !TOMBSTONE_BIT)),
                );
            }
            leader_wal_entry_count = w_ops.len();
            all_wal_ops.extend(w_ops);
            leader_mem_updates = Some(m_updates);
        }
        Err(e) => {
            storage.cleanup_intent_locks_for_tx(leader_tx_id);
            leader_rejected = Some(e);
        }
    }

    if let Some(pq) = leader_guard.pending_queue.take() {
        for r in pq.requests {
            let follower_valid = check_erasure_gate_for_staged_ops(storage, r.tx_id, &r.staged_ops)
                .and_then(|()| {
                    if let Some(ref rs) = r.read_set {
                        if !rs.is_empty() {
                            storage.ssi_validator.validate(r.tx_id, rs)?;
                        }
                    }
                    Ok(())
                });

            match follower_valid {
                Ok(()) => {
                    let (w_ops, m_updates, first_seq) =
                        assign_commit_sequences(r.tx_id, &r.staged_ops, &mut cursor_seq);
                    if let Some(ref seq_val) = storage.sequence_log_ssi_validator {
                        if first_seq > 0 {
                            leader_guard.note_ssi_range(&m_updates);
                        }
                        seq_val.record_commit_keys_with_seq(
                            m_updates
                                .iter()
                                .map(|(key, _, seq_no)| (key.as_slice(), seq_no & !TOMBSTONE_BIT)),
                        );
                    }
                    let wal_entry_count = w_ops.len();
                    all_wal_ops.extend(w_ops);
                    leader_guard.accepted_followers.push(AcceptedFollower {
                        tx_id: r.tx_id,
                        mem_updates: m_updates,
                        wal_entry_count,
                        sender: r.sender,
                    });
                }
                Err(e) => {
                    storage.cleanup_intent_locks_for_tx(r.tx_id);
                    let _ = r.sender.send(Err(e));
                }
            }
        }
    }

    if all_wal_ops.is_empty() {
        leader_guard.committed = true;
        drop(leader_guard.commit_lock.take());
        return Err(leader_rejected
            .unwrap_or_else(|| ContextraError::Internal("Empty group commit batch".into())));
    }

    let (all_wal_entries, prev_hmac) = match prepare_commit_batch(
        &active_wal,
        storage.config.durability_mode,
        all_wal_ops,
    )
    .await
    {
        Ok(res) => res,
        Err(e) => {
            return Err(e);
        }
    };
    leader_guard.prev_hmac = Some(prev_hmac);
    stages.lap(Stage::Prepare);

    let leader_entries_for_observer = if leader_mem_updates.is_some() && storage.has_observers() {
        all_wal_entries
            .entries()
            .get(..leader_wal_entry_count)
            .map(|s| s.to_vec())
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let durability_mode = storage.config.durability_mode;
    // Kopie nur, wenn nach dem Append noch jemand die Einträge liest (`S-04`).
    let (batch_for_append, entries_for_followers) = if storage.has_observers() {
        (all_wal_entries.clone(), Some(all_wal_entries))
    } else {
        (all_wal_entries, None)
    };
    // Siehe `single_commit_path`: nach bestätigtem Append kein abbrechbares `.await` mehr.
    let state = storage.state.read().await;
    let truncate_guard = active_wal.lock_truncate().await;
    if durability_mode != DurabilityMode::MemoryOnly {
        leader_guard.append_start = Some(active_wal.size());
    }
    let append_res = execute_group_commit_append(
        &active_wal,
        durability_mode,
        batch_for_append,
        prev_hmac,
        truncate_guard,
        &committed_flag,
    )
    .await;
    leader_guard.append_start = None;

    stages.lap(Stage::WalAck);

    if let Err(e) = append_res {
        let err = append_failure(&e);
        for f in std::mem::take(&mut leader_guard.accepted_followers) {
            storage.cleanup_intent_locks_for_tx(f.tx_id);
            let _ = f.sender.send(Err(forward("", &err)));
        }
        return Err(err);
    }

    storage.next_seq_no.store(cursor_seq, Ordering::SeqCst);
    leader_guard.committed = true;
    let accepted_followers = std::mem::take(&mut leader_guard.accepted_followers);

    let is_durable = storage.config.durability_mode != DurabilityMode::MemoryOnly;
    if leader_mem_updates.is_some() {
        storage.notify_commit_observers(
            &leader_entries_for_observer,
            leader_tx_id,
            WriteOrigin::UserWrite,
            is_durable,
        );
    }

    let mut current_idx = leader_wal_entry_count;
    for f in &accepted_followers {
        if let Some(entries) = entries_for_followers.as_ref().and_then(|all| {
            all.entries()
                .get(current_idx..current_idx + f.wal_entry_count)
        }) {
            storage.notify_commit_observers(entries, f.tx_id, WriteOrigin::UserWrite, is_durable);
        }
        current_idx += f.wal_entry_count;
    }

    type MemUpdateBatch<'a> = (TxId, &'a [(Vec<u8>, Vec<u8>, u64)]);
    let mut all_updates: Vec<MemUpdateBatch> =
        Vec::with_capacity(usize::from(leader_mem_updates.is_some()) + accepted_followers.len());
    if let Some(ref m_updates) = leader_mem_updates {
        all_updates.push((leader_tx_id, m_updates));
    }
    for f in &accepted_followers {
        all_updates.push((f.tx_id, &f.mem_updates));
    }

    for (req_tx_id, mem_updates) in all_updates {
        storage.apply_mem_updates(&state.memtable, mem_updates, req_tx_id);
        storage.advance_visibility(req_tx_id);
    }

    let needs_flush = state.memtable.size() > storage.config.memtable_size_limit;
    drop(state);
    if needs_flush {
        storage.request_flush();
    }
    stages.lap(Stage::Apply);

    let mut batch_txs = Vec::with_capacity(1 + accepted_followers.len());
    if leader_mem_updates.is_some() {
        batch_txs.push(leader_tx_id);
    }
    batch_txs.extend(accepted_followers.iter().map(|f| f.tx_id));
    storage.cleanup_intent_locks_for_txs(&batch_txs);

    for f in accepted_followers {
        if f.sender.send(Ok(())).is_err() {
            tracing::warn!(follower_tx = ?f.tx_id, "Follower dropped receiver before group commit notification");
        }
    }

    drop(leader_guard.commit_lock.take());

    match leader_rejected {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

#[cfg(test)]
mod linger_tests {
    use super::super::config::LsmConfig;
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tempfile::TempDir;

    #[tokio::test]
    async fn lone_commit_does_not_construct_a_timer() {
        let dir = TempDir::new().unwrap();
        let storage = LsmStorage::new(LsmConfig {
            path: dir.path().to_path_buf(),
            ..Default::default()
        })
        .await
        .unwrap();
        storage.in_flight_commits.store(1, Ordering::Release);
        let sleep_calls = AtomicUsize::new(0);

        leader_linger_until(&storage, &tokio::sync::Notify::new(), || {
            sleep_calls.fetch_add(1, Ordering::Relaxed);
            std::future::pending()
        })
        .await;

        assert_eq!(sleep_calls.load(Ordering::Relaxed), 0);
        // Künstlichen Zähler zurücksetzen: `close()` wartet auf laufende Commits (WP-L1).
        storage.in_flight_commits.store(0, Ordering::Release);
        storage.close().await.unwrap();
    }
}
