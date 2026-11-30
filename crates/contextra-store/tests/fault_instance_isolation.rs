//! WP-1: Fault-Injection ist Instanzzustand, nie Prozesszustand.

#![cfg(feature = "fault-injection")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::{Action, TxMatch, Wal, WalOp};
use contextra_types::TxId;
use std::io::ErrorKind;
use std::sync::Arc;
use tempfile::TempDir;

async fn append(wal: &Wal, id: u64) -> contextra_types::Result<()> {
    let op = WalOp::Put {
        tx_id: TxId::new(id),
        key: format!("k{id}").into_bytes(),
        value: b"v".to_vec(),
    };
    let (batch, _) = wal.prepare_batch(vec![(op, id)]).await?;
    wal.append_batch(batch).await
}

async fn store(dir: &TempDir) -> Arc<LsmStorage> {
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        group_commit_window_micros: 0,
        ..Default::default()
    };
    Arc::new(LsmStorage::new(config).await.expect("create storage"))
}

async fn commit(storage: &LsmStorage, id: u64) -> contextra_types::Result<()> {
    storage
        .put(TxId::new(id), format!("k{id}").as_bytes(), b"v")
        .await
        .expect("put");
    storage.commit(TxId::new(id)).await
}

#[tokio::test]
async fn faults_are_instance_local() {
    let dir = TempDir::new().unwrap();
    let a = Wal::open(dir.path().join("a.wal")).await.unwrap();
    let b = Wal::open(dir.path().join("b.wal")).await.unwrap();

    let _sync = a.faults().fail_next_syncs(1, 5);

    append(&b, 1)
        .await
        .expect("B must not consume A's fsync fault");
    assert!(!b.is_poisoned());
    assert!(append(&a, 1).await.is_err(), "A must consume its own fault");
    assert!(a.is_poisoned());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn any_match_does_not_leak_across_stores() {
    let mut stores = Vec::new();
    for _ in 0..16 {
        let dir = TempDir::new().unwrap();
        let st = store(&dir).await;
        stores.push((dir, st));
    }
    let _fault = stores[7]
        .1
        .faults()
        .arm(TxMatch::Any, Action::Fail(ErrorKind::Other));

    let mut set = tokio::task::JoinSet::new();
    for (idx, (_, st)) in stores.iter().enumerate() {
        let st = Arc::clone(st);
        set.spawn(async move { (idx, commit(&st, 1).await.is_err()) });
    }
    let mut failed = Vec::new();
    while let Some(res) = set.join_next().await {
        let (idx, is_err) = res.unwrap();
        if is_err {
            failed.push(idx);
        }
    }
    assert_eq!(failed, vec![7], "exactly the armed store must fail");
}

#[tokio::test]
async fn faults_survive_wal_rotation() {
    let dir = TempDir::new().unwrap();
    let st = store(&dir).await;
    commit(&st, 1).await.unwrap();

    let _fault = st
        .faults()
        .arm(TxMatch::Tx(2), Action::Fail(ErrorKind::Other));
    let wal_count = || {
        std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with("wal-") && n.ends_with(".log"))
            .collect::<Vec<_>>()
    };
    let before = wal_count();
    st.force_flush().await.unwrap();
    assert_ne!(before, wal_count(), "flush must rotate to a new segment");

    assert!(
        commit(&st, 2).await.is_err(),
        "rule armed on the store must apply to the rotated segment"
    );
}

#[tokio::test]
async fn fault_guard_removes_rule_on_panic() {
    let dir = TempDir::new().unwrap();
    let wal = Wal::open(dir.path().join("a.wal")).await.unwrap();
    let faults = wal.faults().clone();

    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let _fault = faults.arm(TxMatch::Any, Action::Fail(ErrorKind::Other));
        let _sync = faults.fail_next_syncs(1, 5);
        panic!("unwind with armed rules");
    }));
    assert!(unwound.is_err());

    append(&wal, 1)
        .await
        .expect("rules must be gone after unwinding");
}
