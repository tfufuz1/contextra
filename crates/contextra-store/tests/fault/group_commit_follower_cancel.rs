//! WP-T2: Das Future eines wartenden Followers wird verworfen (`abort`).
//!
//! Der Auftrag liegt dann bereits in der Queue und wird vom Leader mit ausgeführt. Der
//! Abbrechende kennt das Ergebnis nicht; garantiert ist: alles oder nichts, derselbe Stand
//! nach Reopen, und die Intent-Locks des Followers werden frei.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use std::path::Path;
use std::sync::Arc;
use tempfile::tempdir;

async fn open(path: &Path) -> LsmStorage {
    LsmStorage::new(LsmConfig {
        path: path.to_path_buf(),
        group_commit_window_micros: 60_000_000, // nur der Hold beendet den Linger
        ..Default::default()
    })
    .await
    .expect("open")
}

async fn value(storage: &LsmStorage, key: &[u8]) -> Option<Vec<u8>> {
    storage.get(key).await.expect("get").map(|v| v.to_vec())
}

/// Leader (Tx 1) lingert, Follower (Tx 2, zwei Schlüssel) steht in der Queue und wird
/// abgebrochen. Liefert das Ergebnis des Leaders.
async fn leader_with_cancelled_follower(
    storage: &Arc<LsmStorage>,
    fail_sync: bool,
) -> contextra_types::Result<()> {
    storage.put(TxId::new(1), b"leader", b"l").await.unwrap();
    // `put_if_absent` legt einen Intent-Lock an.
    assert!(storage
        .put_if_absent(TxId::new(2), b"f1", b"v1")
        .await
        .unwrap());
    storage.put(TxId::new(2), b"f2", b"v2").await.unwrap();

    let hold = storage.hold_group_commit_linger();
    let leader = tokio::spawn({
        let storage = Arc::clone(storage);
        async move { storage.commit(TxId::new(1)).await }
    });
    tokio::task::yield_now().await;
    let follower = tokio::spawn({
        let storage = Arc::clone(storage);
        async move { storage.commit(TxId::new(2)).await }
    });
    for _ in 0..1_000 {
        if storage.queued_followers() == 1 {
            break;
        }
        tokio::task::yield_now().await;
    }
    assert_eq!(storage.queued_followers(), 1, "follower not queued");
    // Vor dem Abbruch scharf schalten: Mit dem Abbruch sinkt `in_flight_commits`, während der
    // Auftrag in der Queue bleibt; der Leader kann den Linger dann trotz Hold beenden.
    let _fault = fail_sync.then(|| storage.faults().fail_next_syncs(1, 5));
    follower.abort();
    assert!(follower.await.expect_err("aborted").is_cancelled());
    drop(hold);
    leader.await.expect("leader task")
}

#[tokio::test]
async fn cancelled_follower_is_committed_atomically_and_releases_locks() {
    let dir = tempdir().unwrap();
    let storage = Arc::new(open(dir.path()).await);
    leader_with_cancelled_follower(&storage, false)
        .await
        .expect("leader commit");

    assert_eq!(value(&storage, b"f1").await.as_deref(), Some(&b"v1"[..]));
    assert_eq!(value(&storage, b"f2").await.as_deref(), Some(&b"v2"[..]));
    // Der Intent-Lock ist frei: nach `delete` kann eine neue Transaktion den Schlüssel belegen.
    storage.delete(TxId::new(3), b"f1").await.unwrap();
    storage
        .commit(TxId::new(3))
        .await
        .expect("delete after cancel");
    assert!(storage
        .put_if_absent(TxId::new(4), b"f1", b"v3")
        .await
        .expect("put_if_absent"));
    storage
        .commit(TxId::new(4))
        .await
        .expect("commit after cancel");

    storage.close().await.unwrap();
    drop(storage);
    let reopened = open(dir.path()).await;
    assert_eq!(
        value(&reopened, b"leader").await.as_deref(),
        Some(&b"l"[..])
    );
    assert_eq!(value(&reopened, b"f1").await.as_deref(), Some(&b"v3"[..]));
    assert_eq!(value(&reopened, b"f2").await.as_deref(), Some(&b"v2"[..]));
}

#[tokio::test]
async fn cancelled_follower_of_failed_batch_leaves_no_trace() {
    let dir = tempdir().unwrap();
    let storage = Arc::new(open(dir.path()).await);
    leader_with_cancelled_follower(&storage, true)
        .await
        .expect_err("fsync fails");
    assert_eq!(value(&storage, b"f1").await, None);
    assert_eq!(value(&storage, b"f2").await, None);
    // Ein geleakter Intent-Lock ließe `put_if_absent` hier `false` liefern.
    assert!(storage
        .put_if_absent(TxId::new(3), b"f1", b"v3")
        .await
        .expect("put_if_absent"));
}
