//! D-04 (WP-16): Ein einzelner Commit darf das Flusher-Sammelfenster nicht abwarten.
//!
//! Das Fenster ist bewusst auf 5 s gesetzt. Ein Einzel-Writer-Commit muss in 2 s fertig sein,
//! weil der Flusher das Fenster nur betritt, wenn weitere Appends unterwegs sind
//! (`in_flight_appends > guards`, `wal/flusher.rs`). Regressiert D-04 (Timer auf jedem Commit),
//! wartet der Commit die vollen 5 s und der Test scheitert deterministisch.

#![allow(
    clippy::disallowed_methods,
    reason = "Test misst Wanduhr-Latenz; Ablösung durch Clock-Port/`tokio::time::pause` in WP-T2"
)]
use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use std::time::{Duration, Instant};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn single_writer_commit_does_not_wait_for_flusher_window() {
    let dir = tempfile::TempDir::new().expect("tempdir");
    let storage = LsmStorage::new(LsmConfig {
        path: dir.path().to_path_buf(),
        wal_flusher_window_micros: Some(5_000_000),
        ..Default::default()
    })
    .await
    .expect("open storage");

    for i in 1..=3u64 {
        let tx = TxId::new(i);
        let key = format!("k{i}").into_bytes();
        storage.put(tx, &key, b"v").await.expect("put");
        let started = Instant::now();
        tokio::time::timeout(Duration::from_secs(2), storage.commit(tx))
            .await
            .expect("single-writer commit must not wait for the 5 s flusher window (D-04)")
            .expect("commit");
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "commit {i} took {:?}",
            started.elapsed()
        );
    }
}
