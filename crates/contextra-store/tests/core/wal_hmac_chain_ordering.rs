// FILE-CONTEXT
// ZWECK: Regressionstest — WAL HMAC-Kette enthält keine Gabelungen nach Group-Commit.
// INVARIANT: Jeder Entry hat eindeutigen prev_hmac; Sequenznummern sind strikt monoton.
// ERSTELLT: 2026-09-13 (Audit-Befund P-1, Architektur-Review 2026-09-13)
// ABHÄNGIG VON: prepare_batch → append_batch Aufruf-Reihenfolge in LsmStorage::commit()

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::Wal;
use contextra_types::TxId;
use std::collections::BTreeSet;
use std::sync::Arc;
use tempfile::tempdir;

/// Neue Stores schreiben `MFW4` ohne Kette. Die Ketteninvarianten gelten für `MFW3`
/// (verschlüsselt und Altbestand): ein leeres `MFW3`-Segment wird weitergeschrieben.
async fn seed_v3_segment(config: &LsmConfig) {
    drop(LsmStorage::new(config.clone()).await.expect("init"));
    std::fs::write(config.path.join("wal.log"), b"MFW3").expect("seed MFW3");
}

#[tokio::test]
async fn test_group_commit_hmac_chain_no_bifurcation() {
    let dir = tempdir().expect("tempdir creation failed");
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        group_commit_window_micros: 500,
        ..Default::default()
    };

    seed_v3_segment(&config).await;
    let storage = Arc::new(
        LsmStorage::new(config.clone())
            .await
            .expect("LsmStorage creation failed"),
    );

    let num_tasks = 8;
    let mut set = tokio::task::JoinSet::new();

    for i in 0..num_tasks {
        let storage = Arc::clone(&storage);
        set.spawn(async move {
            let tx_id = TxId::new((i + 1) as u64);
            let key = format!("key-{i}").into_bytes();
            let val = b"val";

            storage.put(tx_id, &key, val).await?;
            storage.commit(tx_id).await
        });
    }

    let mut task_count = 0;
    while let Some(res) = set.join_next().await {
        task_count += 1;
        let commit_res = res.expect("Task panicked during execution");
        assert!(
            commit_res.is_ok(),
            "Group commit failed: {:?}",
            commit_res.err()
        );
    }
    assert_eq!(task_count, num_tasks, "Not all tasks completed");

    let wal_path = config.path.join("wal.log");

    let wal = Wal::open(&wal_path)
        .await
        .expect("Failed to open WAL for replay verification");
    let replayed = wal.replay().await.expect("WAL replay failed");

    // Each committed transaction writes 2 WAL entries: 1 Put/Delete operation + 1 TxEnd marker
    let expected_wal_entries = num_tasks * 2;
    assert_eq!(
        replayed.len(),
        expected_wal_entries,
        "Replayed WAL entry count mismatch (expected {} entries for {} tasks)",
        expected_wal_entries,
        num_tasks
    );

    // Invariant 1: No HMAC chain bifurcation (each entry must have a unique prev_hmac)
    let mut prev_hmacs = BTreeSet::new();
    for (_, entry, _) in &replayed {
        assert!(
            prev_hmacs.insert(entry.prev_hmac),
            "HMAC chain bifurcation detected: two entries share prev_hmac {:?}",
            entry.prev_hmac
        );
    }

    // Invariant 2: Jeder WAL-Eintrag hat eine eigene Sequenznummer, und die Nummern steigen
    // in Replay-Reihenfolge streng monoton (INV-W3). Seit #4126 erhält auch `WalOp::TxEnd`
    // eine eigene Nummer, daher gibt es je Task zwei Nummern (Put/Delete + TxEnd), nicht eine.
    let seq_nos: Vec<u64> = replayed.iter().map(|(seq, _, _)| *seq).collect();
    let mut sorted_seqs = seq_nos.clone();
    sorted_seqs.sort_unstable();
    sorted_seqs.dedup();
    assert_eq!(
        sorted_seqs.len(),
        expected_wal_entries,
        "Sequence numbers must be unique per WAL entry (one Put/Delete and one TxEnd per task)"
    );
    assert!(
        seq_nos.windows(2).all(|w| w[0] < w[1]),
        "Sequence numbers must strictly increase in replay order: {seq_nos:?}"
    );

    // Invariant 3: Unbroken HMAC chain linkage in physical WAL replay order
    for i in 1..replayed.len() {
        let (_, prev_entry, _) = &replayed[i - 1];
        let (_, curr_entry, _) = &replayed[i];
        assert_eq!(
            curr_entry.prev_hmac, prev_entry.checksum,
            "HMAC chain broken between index {} and index {}: prev_hmac {:?} != expected checksum {:?}",
            i - 1, i, curr_entry.prev_hmac, prev_entry.checksum
        );
    }
}

#[tokio::test]
#[cfg(feature = "fault-injection")]
async fn test_out_of_order_append_hmac_chain_ordering() {
    use contextra_store::wal::{Action, Latch, TxMatch};
    use std::time::Duration;

    let dir = tempdir().expect("tempdir creation failed");
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        group_commit_window_micros: 0,
        ..Default::default()
    };

    seed_v3_segment(&config).await;
    let storage = Arc::new(
        LsmStorage::new(config.clone())
            .await
            .expect("LsmStorage creation failed"),
    );

    let tx_a = TxId::new(1);
    let tx_b = TxId::new(2);

    storage
        .put(tx_a, b"key-a", b"val-a")
        .await
        .expect("put tx_a failed");
    storage
        .put(tx_b, b"key-b", b"val-b")
        .await
        .expect("put tx_b failed");

    // Configure fault injection delay: Task A (tx_a = 1) is delayed by 500ms in append_batch after prepare_batch
    let latch = Latch::new();
    latch.release_after(Duration::from_millis(500));
    let _delay_fault = storage
        .faults()
        .arm(TxMatch::Tx(tx_a.inner()), Action::Block(latch));

    let storage_a = Arc::clone(&storage);
    let task_a = tokio::spawn(async move { storage_a.commit(tx_a).await });

    // Short sleep to ensure Task A calls prepare_batch first and enters append_batch delay
    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

    let storage_b = Arc::clone(&storage);
    let task_b = tokio::spawn(async move { storage_b.commit(tx_b).await });

    let (res_a, res_b) = tokio::join!(task_a, task_b);
    let commit_res_a = res_a.expect("Task A panicked");
    assert!(
        commit_res_a.is_ok(),
        "Task A commit failed: {:?}",
        commit_res_a.err()
    );

    let commit_res_b = res_b.expect("Task B panicked");
    assert!(
        commit_res_b.is_ok(),
        "Task B commit failed: {:?}",
        commit_res_b.err()
    );

    let wal_path = config.path.join("wal.log");

    let wal = Wal::open(&wal_path)
        .await
        .expect("Failed to open WAL for replay verification");
    let replayed = wal.replay().await.expect("WAL replay failed");

    // Each committed transaction writes 2 WAL entries: 1 Put operation + 1 TxEnd marker
    assert_eq!(replayed.len(), 4, "Replayed WAL entry count mismatch");

    // Invariant 1: No HMAC chain bifurcation (each entry must have a unique prev_hmac)
    let mut prev_hmacs = BTreeSet::new();
    for (_, entry, _) in &replayed {
        assert!(
            prev_hmacs.insert(entry.prev_hmac),
            "HMAC chain bifurcation detected: two entries share prev_hmac {:?}",
            entry.prev_hmac
        );
    }

    // Invariant 2: jeder WAL-Eintrag (auch `TxEnd`) trägt eine eigene Sequenznummer
    let seq_nos: Vec<u64> = replayed.iter().map(|(seq, _, _)| *seq).collect();
    let mut sorted_seqs = seq_nos.clone();
    sorted_seqs.sort_unstable();
    sorted_seqs.dedup();
    assert_eq!(
        sorted_seqs.len(),
        4,
        "Unique WAL sequence number count mismatch"
    );

    // Invariant 3: Unbroken HMAC chain linkage in physical WAL replay order
    for i in 1..replayed.len() {
        let (_, prev_entry, _) = &replayed[i - 1];
        let (_, curr_entry, _) = &replayed[i];
        assert_eq!(
            curr_entry.prev_hmac, prev_entry.checksum,
            "HMAC chain broken between index {} and index {}: prev_hmac {:?} != expected checksum {:?}",
            i - 1, i, curr_entry.prev_hmac, prev_entry.checksum
        );
    }
}
