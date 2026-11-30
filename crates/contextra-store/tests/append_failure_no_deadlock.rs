//! WP-1A: Ein fehlgeschlagener WAL-Append darf den Store nie blockieren.
//!
//! Regression für N-1/N-2 (Self-Deadlock): Der Fehlerpfad rief `Wal::truncate`
//! auf, während der Aufrufer `truncate_lock` bereits hielt. Jede Zelle läuft
//! unter einem Timeout; ein Hänger ist ein Testfehlschlag, kein Hänger des Tests.
//!
//! Alle Zellen laufen sequenziell in einem Test, weil die Fault-Statics
//! prozessweit sind (siehe WP-1: Fault-Injection pro Instanz).

#![cfg(feature = "fault-injection")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::StorageEngine;
use contextra_store::lsm::{DurabilityMode, LsmConfig, LsmStorage};
use contextra_store::wal::{
    FAIL_APPEND_AFTER_PARTIAL_BYTES, FAIL_APPEND_FOR_TX, FAIL_APPEND_PARTIAL_ONCE, FAIL_SYNC_ONCE,
};
use contextra_types::TxId;
use std::sync::atomic::Ordering;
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

fn disarm_all_faults() {
    FAIL_APPEND_FOR_TX.store(0, Ordering::SeqCst);
    FAIL_APPEND_PARTIAL_ONCE.store(false, Ordering::SeqCst);
    FAIL_APPEND_AFTER_PARTIAL_BYTES.store(0, Ordering::SeqCst);
    FAIL_SYNC_ONCE.store(false, Ordering::SeqCst);
}

fn arm_fault(fault: Fault) {
    match fault {
        Fault::AppendBeforeWrite => FAIL_APPEND_FOR_TX.store(u64::MAX, Ordering::SeqCst),
        Fault::TornWrite => {
            FAIL_APPEND_AFTER_PARTIAL_BYTES.store(10, Ordering::SeqCst);
            FAIL_APPEND_PARTIAL_ONCE.store(true, Ordering::SeqCst);
        }
        Fault::FsyncFail => FAIL_SYNC_ONCE.store(true, Ordering::SeqCst),
    }
}

async fn open_store(
    dir: &std::path::Path,
    path: Path,
    mode: DurabilityMode,
) -> Arc<LsmStorage> {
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
    disarm_all_faults();
    let dir = TempDir::new().expect("temp dir");
    let storage = open_store(dir.path(), path, mode).await;

    // Baseline vor dem Fehler.
    commit_with_timeout(&storage, TxId::new(1), b"base", b"v0", &cell)
        .await
        .unwrap_or_else(|e| panic!("[{cell}] baseline commit failed: {e:?}"));

    // Fehler scharf schalten. MemoryOnly hat keinen WAL-Pfad; dort muss nichts fehlschlagen.
    arm_fault(fault);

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
    disarm_all_faults();

    let any_err = results.iter().any(|(_, r)| r.is_err());
    match mode {
        DurabilityMode::MemoryOnly => {
            assert!(!any_err, "[{cell}] MemoryOnly has no WAL and must not fail");
        }
        _ => {
            assert!(any_err, "[{cell}] armed fault must make at least one commit fail");
        }
    }

    // Erholung: Nach Disarm muss ein frischer Commit auf demselben Store gelingen,
    // außer bei irreversiblem Poison (FsyncFail im WAL-Modus), dort muss er
    // typisiert fehlschlagen, ohne zu hängen.
    let irreversible = matches!(fault, Fault::FsyncFail)
        && matches!(mode, DurabilityMode::Full | DurabilityMode::WalNoHmac);
    let probe = commit_with_timeout(&storage, TxId::new(100), b"probe", b"ok", &cell).await;
    if irreversible {
        assert!(probe.is_err(), "[{cell}] poisoned handle must reject further commits");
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
    let modes = [DurabilityMode::Full, DurabilityMode::WalNoHmac, DurabilityMode::MemoryOnly];
    let paths = [Path::Single, Path::GroupOne, Path::GroupEight];
    let faults = [Fault::AppendBeforeWrite, Fault::TornWrite, Fault::FsyncFail];
    for mode in modes {
        for path in paths {
            for fault in faults {
                run_cell(mode, path, fault).await;
            }
        }
    }
    disarm_all_faults();
}
