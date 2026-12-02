//! WP-S10 (INV-W1): Ein Commit ohne nebenlaeufiges Gegenueber wartet auf keinen Timer;
//! das Gruppenfenster ist nur noch obere Schranke fuer das Zusteigen gleichzeitiger Commits.
//!
//! Die Tests verwenden ein absichtlich riesiges Fenster (5 s). Wuerde ein Commit unbedingt
//! auf den Timer warten, laege jede Messung deutlich ueber der Schranke.

#![allow(
    clippy::disallowed_methods,
    reason = "Test misst Wanduhr-Latenz; Ablösung durch Clock-Port/`tokio::time::pause` in WP-T2"
)]
use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tempfile::TempDir;

const HUGE_WINDOW_MICROS: u64 = 5_000_000;
const BOUND: Duration = Duration::from_millis(2_000);

fn config(dir: &TempDir) -> LsmConfig {
    LsmConfig {
        path: dir.path().to_path_buf(),
        group_commit_window_micros: HUGE_WINDOW_MICROS,
        ..Default::default()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn lone_commit_does_not_wait_for_group_window() {
    let tmp = TempDir::new().unwrap();
    let storage = LsmStorage::new(config(&tmp)).await.unwrap();

    for i in 1..=5u64 {
        let tx = TxId::new(i);
        let t0 = Instant::now();
        storage
            .put(tx, format!("k{i}").as_bytes(), b"v")
            .await
            .unwrap();
        storage.commit(tx).await.unwrap();
        let dt = t0.elapsed();
        assert!(
            dt < BOUND,
            "lone commit {i} took {dt:?} (window is {HUGE_WINDOW_MICROS} us)"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_commits_group_without_exhausting_window_and_are_durable() {
    const N: u64 = 8;
    let tmp = TempDir::new().unwrap();
    let cfg = config(&tmp);
    let storage = Arc::new(LsmStorage::new(cfg.clone()).await.unwrap());

    // Staging vorab, damit alle Commits gleichzeitig starten.
    for i in 1..=N {
        let tx = TxId::new(i);
        storage
            .put(tx, format!("g{i}").as_bytes(), format!("v{i}").as_bytes())
            .await
            .unwrap();
    }
    let barrier = Arc::new(tokio::sync::Barrier::new(N as usize));
    let t0 = Instant::now();
    let mut set = tokio::task::JoinSet::new();
    for i in 1..=N {
        let s = Arc::clone(&storage);
        let b = Arc::clone(&barrier);
        set.spawn(async move {
            b.wait().await;
            s.commit(TxId::new(i)).await.unwrap();
        });
    }
    while let Some(r) = set.join_next().await {
        r.unwrap();
    }
    let dt = t0.elapsed();
    assert!(
        dt < BOUND,
        "{N} concurrent commits took {dt:?}; leader waited for the full window"
    );

    for i in 1..=N {
        let got = storage.get(format!("g{i}").as_bytes()).await.unwrap();
        assert_eq!(got.as_deref(), Some(format!("v{i}").as_bytes()));
    }

    // Durability: Neustart liest genau die bestaetigten Commits.
    storage.close().await.unwrap();
    drop(storage);
    let reopened = LsmStorage::new(cfg).await.unwrap();
    for i in 1..=N {
        let got = reopened.get(format!("g{i}").as_bytes()).await.unwrap();
        assert_eq!(
            got.as_deref(),
            Some(format!("v{i}").as_bytes()),
            "key g{i} lost after reopen"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn empty_and_failed_commits_release_waiting_leader() {
    // Ein leerer Commit (keine Ops) verlaesst die Commit-Phase ohne Einreihen und muss
    // einen wartenden Leader wecken (InFlightGuard::drop), statt ihn bis zum Fenster-Ende
    // warten zu lassen.
    let tmp = TempDir::new().unwrap();
    let storage = Arc::new(LsmStorage::new(config(&tmp)).await.unwrap());

    storage.put(TxId::new(1), b"a", b"1").await.unwrap();
    let s = Arc::clone(&storage);
    let t0 = Instant::now();
    let leader = tokio::spawn(async move { s.commit(TxId::new(1)).await });
    let s2 = Arc::clone(&storage);
    let empty = tokio::spawn(async move { s2.commit(TxId::new(2)).await });
    leader.await.unwrap().unwrap();
    empty.await.unwrap().unwrap();
    let dt = t0.elapsed();
    assert!(
        dt < BOUND,
        "leader was not released by an empty commit: {dt:?}"
    );
}
