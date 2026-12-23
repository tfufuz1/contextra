//! Integrationstests für den Pending-Delete-Hintergrundarbeiter der Engine (`B-55d`).
#![allow(clippy::unwrap_used)]

use std::time::Duration;

use contextra_engine::{Engine, EngineConfig};
use contextra_store::LsmConfig;
use tempfile::TempDir;

#[tokio::test(start_paused = true)]
async fn b55d_close_stoppt_pending_delete_worker_sauber() {
    let dir = TempDir::new().unwrap();
    let cfg = EngineConfig::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..LsmConfig::default()
    });
    let engine = Engine::open(cfg).await.unwrap();
    assert!(!engine.health().degraded);
    assert_eq!(engine.health().pending_worker_failures, 0);

    // Pausierte Zeit voranschreiten lassen, um sicherzustellen, dass ein Backoff-Lauf
    // nicht blockiert oder leckt.
    tokio::time::advance(Duration::from_millis(200)).await;
    tokio::task::yield_now().await;

    let close_res = tokio::time::timeout(Duration::from_secs(2), engine.close()).await;
    assert!(close_res.is_ok(), "engine.close() lief in Timeout");
    assert!(close_res.unwrap().is_ok());
}

#[tokio::test]
async fn b55d_pending_delete_notify_und_close_ohne_leak() {
    let dir = TempDir::new().unwrap();
    let cfg = EngineConfig::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..LsmConfig::default()
    });
    let engine = Engine::open(cfg).await.unwrap();
    // Signalisiert dem laufenden Hintergrundarbeiter; nach close() darf kein Task hängen bleiben.
    let notify = engine.storage().erasure_pending_delete_notify();
    notify.notify_one();
    tokio::time::sleep(Duration::from_millis(10)).await;

    let health = engine.health();
    assert!(!health.degraded);
    assert_eq!(health.pending_worker_failures, 0);

    let close_res = tokio::time::timeout(Duration::from_secs(2), engine.close()).await;
    assert!(close_res.is_ok(), "engine.close() lief in Timeout");
    assert!(close_res.unwrap().is_ok());
}
