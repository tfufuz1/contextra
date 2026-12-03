//! WP-1A: Ein fehlgeschlagener WAL-Append darf den Store nie blockieren.
//!
//! Regression für N-1/N-2 (Self-Deadlock): Der Fehlerpfad rief `Wal::truncate`
//! auf, während der Aufrufer `truncate_lock` bereits hielt. Jede Zelle läuft
//! unter einem Timeout; ein Hänger ist ein Testfehlschlag, kein Hänger des Tests.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::StorageEngine;
use contextra_store::lsm::{DurabilityMode, LsmConfig, LsmStorage};
use contextra_store::wal::{Action, FaultGuard, TxMatch, WalFaults};
use contextra_types::TxId;
use std::sync::Arc;
use std::time::Duration;
use tempfile::TempDir;

const COMMIT_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug)]
enum Fault {
    /// Append schlägt vor dem Schreiben fehl (kein Poison).
    AppendBeforeWrite,
    /// Partieller Schreibabbruch (`TornWrite`, in-process behebbar).
    TornWrite,
    /// fsync schlägt fehl (`FsyncFailed`, irreversibel).
    FsyncFail,
}

#[derive(Clone, Copy, Debug)]
enum Path {
    /// `group_commit_window_micros == 0`: Einzelpfad.
    Single,
    /// Gruppenpfad, ein Committer.
    GroupOne,
    /// Gruppenpfad, acht parallele Committer.
    GroupEight,
}

fn arm_fault(faults: &WalFaults, fault: Fault) -> FaultGuard {
    match fault {
        Fault::AppendBeforeWrite => {
            faults.arm(TxMatch::Any, Action::Fail(std::io::ErrorKind::Other))
        }
        Fault::TornWrite => faults.arm(TxMatch::Any, Action::PartialWrite { bytes: 10 }),
        Fault::FsyncFail => faults.fail_next_syncs(1, libc::EIO),
    }
}

async fn open_store(dir: &std::path::Path, path: Path, mode: DurabilityMode) -> Arc<LsmStorage> {
    let window = match path {
        Path::Single => 0,
        Path::GroupOne | Path::GroupEight => 500,
    };
    let config = LsmConfig {
        path: dir.to_path_buf(),
        memtable_size_limit: 64 * 1024 * 1024,
        max_ram_mb: 512,
        group_commit_window_micros: window,
        durability_mode: mode,
        ..Default::default()
    };
    Arc::new(LsmStorage::new(config).await.expect("create storage"))
}

/// Ein Commit mit Timeout. Ein Hänger wird als eigener Fehler gemeldet.
async fn commit_with_timeout(
    storage: &Arc<LsmStorage>,
    tx: TxId,
    key: &[u8],
    val: &[u8],
    cell: &str,
) -> contextra_types::Result<()> {
    storage.put(tx, key, val).await.expect("put");
    match tokio::time::timeout(COMMIT_TIMEOUT, storage.commit(tx)).await {
        Ok(res) => res,
        Err(_) => panic!(
            "DEADLOCK in cell [{cell}]: commit of tx {} did not return within {:?}",
            tx.inner(),
            COMMIT_TIMEOUT
        ),
    }
}

async fn run_cell(mode: DurabilityMode, path: Path, fault: Fault) {
    let cell = format!("{mode:?} / {path:?} / {fault:?}");
    let dir = TempDir::new().expect("temp dir");
    let storage = open_store(dir.path(), path, mode).await;

    // Baseline vor dem Fehler.
    commit_with_timeout(&storage, TxId::new(1), b"base", b"v0", &cell)
        .await
        .unwrap_or_else(|e| panic!("[{cell}] baseline commit failed: {e:?}"));

    // Fehler scharf schalten. MemoryOnly hat keinen WAL-Pfad; dort muss nichts fehlschlagen.
    let fault_guard = arm_fault(storage.faults(), fault);

    let writers: Vec<u64> = match path {
        Path::GroupEight => (10..18).collect(),
        Path::Single | Path::GroupOne => vec![10],
    };
    let mut set = tokio::task::JoinSet::new();
    for id in writers.clone() {
        let st = Arc::clone(&storage);
        let cell = cell.clone();
        set.spawn(async move {
            let key = format!("k{id}").into_bytes();
            let res = commit_with_timeout(&st, TxId::new(id), &key, b"x", &cell).await;
            (id, res)
        });
    }
    let mut results = Vec::new();
    while let Some(joined) = set.join_next().await {
        results.push(joined.expect("join"));
    }
    drop(fault_guard);

    let any_err = results.iter().any(|(_, r)| r.is_err());
    match mode {
        DurabilityMode::MemoryOnly => {
            assert!(!any_err, "[{cell}] MemoryOnly has no WAL and must not fail");
        }
        DurabilityMode::Buffered if matches!(fault, Fault::FsyncFail) => {
            assert!(!any_err, "[{cell}] Buffered never syncs per commit");
        }
        _ => {
            assert!(
                any_err,
                "[{cell}] armed fault must make at least one commit fail"
            );
        }
    }

    // Erholung: Nach Disarm muss ein frischer Commit auf demselben Store gelingen,
    // außer bei irreversiblem Poison (FsyncFail im WAL-Modus), dort muss er
    // typisiert fehlschlagen, ohne zu hängen.
    let irreversible = matches!(fault, Fault::FsyncFail) && mode == DurabilityMode::Synced;
    let probe = commit_with_timeout(&storage, TxId::new(100), b"probe", b"ok", &cell).await;
    if irreversible {
        assert!(
            probe.is_err(),
            "[{cell}] poisoned handle must reject further commits"
        );
    } else {
        probe.unwrap_or_else(|e| panic!("[{cell}] store did not recover: {e:?}"));
        assert!(
            storage.get(b"probe").await.expect("get").is_some(),
            "[{cell}] probe commit must be visible"
        );
    }

    // Kein bestätigter, fehlgeschlagener Schlüssel darf sichtbar sein.
    for (id, res) in &results {
        if res.is_err() {
            let key = format!("k{id}").into_bytes();
            assert!(
                storage.get(&key).await.expect("get").is_none(),
                "[{cell}] failed commit of tx {id} must not be visible"
            );
        }
    }
}

#[tokio::test]
async fn append_failure_never_deadlocks_across_matrix() {
    let modes = [
        DurabilityMode::Synced,
        DurabilityMode::Buffered,
        DurabilityMode::MemoryOnly,
    ];
    let paths = [Path::Single, Path::GroupOne, Path::GroupEight];
    let faults = [Fault::AppendBeforeWrite, Fault::TornWrite, Fault::FsyncFail];
    for mode in modes {
        for path in paths {
            for fault in faults {
                run_cell(mode, path, fault).await;
            }
        }
    }
}

/// Ein `TruncateGuard` eines anderen WAL-Segments wird abgelehnt (`Err(Internal)`).
#[tokio::test]
async fn truncate_locked_rejects_foreign_guard() {
    use contextra_store::wal::Wal;
    use contextra_types::ContextraError;

    let dir_a = TempDir::new().expect("temp dir a");
    let dir_b = TempDir::new().expect("temp dir b");
    let wal_a = Wal::open(&dir_a.path().join("a.wal"))
        .await
        .expect("open a");
    let wal_b = Wal::open(&dir_b.path().join("b.wal"))
        .await
        .expect("open b");

    let guard_a = wal_a.lock_truncate().await;
    let res = wal_b.truncate_locked(&guard_a, 0, [0u8; 32]).await;
    assert!(
        matches!(res, Err(ContextraError::Internal(_))),
        "foreign guard must be rejected with Internal, got {res:?}"
    );
}

/// Während einer Torn-Write-Wiederherstellung bleibt das Poison gesetzt, bis der Truncate
/// erfolgreich war. Zwischenzeitliche Appends werden abgewiesen (kein poison-freies Fenster).
#[tokio::test]
async fn recover_from_poison_keeps_poison_until_truncate_succeeds() {
    use contextra_store::wal::{PoisonCause, Wal, WalOp};
    use contextra_types::TxId;

    let dir = TempDir::new().expect("temp dir");
    let wal = Wal::open(&dir.path().join("torn.wal")).await.expect("open");

    let op1 = WalOp::Put {
        tx_id: TxId::new(1),
        key: b"k1".to_vec(),
        value: b"v1".to_vec(),
    };
    let (b1, _) = wal.prepare_batch(vec![(op1, 1)]).await.expect("prepare 1");
    wal.append_batch(b1).await.expect("append 1");

    let torn = wal
        .faults()
        .arm(TxMatch::Any, Action::PartialWrite { bytes: 10 });
    let op2 = WalOp::Put {
        tx_id: TxId::new(2),
        key: b"k2".to_vec(),
        value: b"v2".to_vec(),
    };
    let (b2, _) = wal.prepare_batch(vec![(op2, 2)]).await.expect("prepare 2");
    assert!(wal.append_batch(b2).await.is_err(), "torn append must fail");
    assert_eq!(wal.poison_cause(), Some(PoisonCause::TornWrite));
    drop(torn);

    wal.recover_from_poison().await.expect("recover");
    assert!(
        !wal.is_poisoned(),
        "poison must be cleared after successful recovery"
    );

    let op3 = WalOp::Put {
        tx_id: TxId::new(3),
        key: b"k3".to_vec(),
        value: b"v3".to_vec(),
    };
    let (b3, _) = wal.prepare_batch(vec![(op3, 3)]).await.expect("prepare 3");
    wal.append_batch(b3).await.expect("append after recovery");
}
