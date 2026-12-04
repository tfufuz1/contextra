#![allow(clippy::expect_used)] // Testcode
//! # PID-Kandidatenpool-Regulierung im Produktivpfad
//!
//! Testet das dynamische Einschwingen der Kandidatenpoolgröße über den PID-Regler.
//!
// FILE-CONTEXT
// ZWECK: Prüft die PID-regulatorische Einbindung in den Multi-Step Candidate Pool und Grenzwerte [50, 200].

use contextra_db::multistep::{MultiStepConfig, MultiStepEngine, PidController};
use contextra_db::Collection;
use contextra_graph::CsrGraph;
use contextra_ports::Clock;
use contextra_store::{LsmConfig, LsmStorage};
use contextra_vector::{HnswConfig, HnswIndex};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tempfile::tempdir;

// ANCHOR[contextra-db:TEST-PID_POOL_PRODUCTION_CALLER-01-CREATE_TEST_COLLECTION]
// Testet die Funktionalität von `create_test_collection`.
async fn create_test_collection() -> Arc<Collection<LsmStorage>> {
    let dir = tempdir().expect("tempdir");
    let lsm_config = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let storage = Arc::new(LsmStorage::new(lsm_config).await.expect("lsm storage"));
    let hnsw_config = HnswConfig {
        dimension: 4,
        ..Default::default()
    };
    let index = Arc::new(HnswIndex::try_new(hnsw_config).expect("hnsw index"));
    let graph = Arc::new(CsrGraph::new());
    let next_tx = Arc::new(AtomicU64::new(1));

    let col = Collection::new(
        "default".to_string(),
        storage,
        index,
        graph,
        next_tx,
        4,
        contextra_text::Language::English,
    );

    Arc::new(col)
}

// ANCHOR[contextra-db:TEST-PID_POOL_PRODUCTION_CALLER-02-TEST_PID_CANDIDATE_POOL_UPDATE_AND_BOUNDS]
// Testet die Funktionalität von `test_pid_candidate_pool_update_and_bounds`.
#[test]
fn test_pid_candidate_pool_update_and_bounds() {
    let mut pid = PidController::new(100.0, 50, 200, Some(100));
    let dt = Duration::from_millis(100);

    // Initial value is 100
    assert_eq!(pid.current_pool_size(), Some(100));

    // Severe latency spike (500 ms vs 100 ms target) -> pool size contracts
    let new_pool_high = pid.update(dt, 500.0);
    assert!(new_pool_high < 100);
    assert!(new_pool_high >= 50);

    // Continuous high latency -> settles at hard floor 50
    for _ in 0..20 {
        pid.update(dt, 1000.0);
    }
    assert_eq!(pid.current_pool_size(), Some(50));

    // Continuous low latency (10 ms vs 100 ms target) -> pool size expands up to 200
    for _ in 0..30 {
        pid.update(dt, 10.0);
    }
    assert_eq!(pid.current_pool_size(), Some(200));
}

struct FastForwardClock {
    nanos: AtomicU64,
    advance_per_call: u64,
}

impl FastForwardClock {
    // ANCHOR[contextra-db:TEST-PID_POOL_PRODUCTION_CALLER-03-NEW]
    // Testet die Funktionalität von `new`.
    fn new(advance_ms: u64) -> Self {
        Self {
            nanos: AtomicU64::new(0),
            advance_per_call: advance_ms * 1_000_000,
        }
    }
}

impl Clock for FastForwardClock {
    // ANCHOR[contextra-db:TEST-PID_POOL_PRODUCTION_CALLER-04-NOW_UNIX_NANOS]
    // Testet die Funktionalität von `now_unix_nanos`.
    fn now_unix_nanos(&self) -> u64 {
        0
    }

    // ANCHOR[contextra-db:TEST-PID_POOL_PRODUCTION_CALLER-05-MONOTONIC_NANOS]
    // Testet die Funktionalität von `monotonic_nanos`.
    fn monotonic_nanos(&self) -> u64 {
        self.nanos
            .fetch_add(self.advance_per_call, Ordering::SeqCst)
    }
}

// ANCHOR[contextra-db:TEST-PID_POOL_PRODUCTION_CALLER-06-TEST_MULTISTEP_ENGINE_USES_PID_CANDIDATE_POOL]
// Testet die Funktionalität von `test_multistep_engine_uses_pid_candidate_pool`.
#[tokio::test]
async fn test_multistep_engine_uses_pid_candidate_pool() {
    let col = create_test_collection().await;
    col.insert(
        "doc1",
        &[1.0, 0.0, 0.0, 0.0],
        Some(serde_json::json!({"text": "test doc"})),
    )
    .await
    .expect("insert");

    let config = MultiStepConfig {
        max_rounds: 1,
        quality_threshold: 0.0,
        min_quality_hits: 1,
        latency_budget_ms: 100.0,
        ..Default::default()
    };

    let clock = Arc::new(FastForwardClock::new(500)); // 500ms per clock call
    let engine = MultiStepEngine::new(col, config).with_clock(clock);

    let res = engine
        .search("test", &[1.0, 0.0, 0.0, 0.0], 10, None)
        .await
        .expect("search");

    assert_eq!(res.rounds_executed, 1);
    assert!(!res.results.is_empty());
}
