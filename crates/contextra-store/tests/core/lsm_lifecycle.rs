//! WP-L1 (`R-4`, `D-27`, `DEC-25`, `DEC-43`): Lebenszyklus von `LsmStorage`.
//!
//! - `close()` ist idempotent (sequenziell und parallel) und fail-closed.
//! - Nach `close()` lehnen alle Schreib-APIs ab.
//! - `close()` wartet laufende Commits ab.
//! - Die Verzeichnissperre fällt erst, wenn alle internen Tasks beendet sind; `open()` wartet
//!   gebunden (`dir_lock_wait`) und schlägt bei lebendem Halter typisiert fehl.
//! - Die Sperrdatei wird beim Drop nicht gelöscht.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage, STORE_CLOSED_MSG};
use contextra_types::TxId;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tempfile::TempDir;

const DIR_LOCK_BUSY: &str = "Datenverzeichnis bereits in Benutzung";

fn config(path: &Path, wait: Duration) -> LsmConfig {
    LsmConfig {
        path: path.to_path_buf(),
        dir_lock_wait: wait,
        ..Default::default()
    }
}

async fn put_commit(storage: &LsmStorage, tx: u64, key: &[u8], value: &[u8]) {
    let tx = TxId::new(tx);
    storage.put(tx, key, value).await.unwrap();
    storage.commit(tx).await.unwrap();
}

fn assert_closed_err<T: std::fmt::Debug>(res: contextra_types::Result<T>, op: &str) {
    let err = res.expect_err(op);
    assert!(
        err.to_string().contains(STORE_CLOSED_MSG),
        "{op}: erwartet Closed-Fehler, erhalten: {err}"
    );
}

#[tokio::test]
async fn close_is_idempotent_and_persists_data() {
    let dir = TempDir::new().unwrap();
    let storage = LsmStorage::new(config(dir.path(), Duration::from_secs(5)))
        .await
        .unwrap();
    put_commit(&storage, 1, b"k1", b"v1").await;

    assert!(!storage.is_closed());
    storage.close().await.unwrap();
    assert!(storage.is_closed());
    storage
        .close()
        .await
        .expect("zweites close() ist ein No-op");
    storage
        .close()
        .await
        .expect("drittes close() ist ein No-op");
    drop(storage);

    let reopened = LsmStorage::new(config(dir.path(), Duration::from_secs(5)))
        .await
        .unwrap();
    assert_eq!(
        reopened.get(b"k1").await.unwrap().as_deref(),
        Some(&b"v1"[..])
    );
    reopened.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_close_calls_all_succeed() {
    let dir = TempDir::new().unwrap();
    let storage = Arc::new(
        LsmStorage::new(config(dir.path(), Duration::from_secs(5)))
            .await
            .unwrap(),
    );
    put_commit(&storage, 1, b"k", b"v").await;

    let mut handles = Vec::new();
    for _ in 0..8 {
        let s = Arc::clone(&storage);
        handles.push(tokio::spawn(async move { s.close().await }));
    }
    for h in handles {
        h.await
            .unwrap()
            .expect("paralleles close() muss Ok liefern");
    }
}

#[tokio::test]
async fn writes_are_rejected_after_close() {
    let dir = TempDir::new().unwrap();
    let storage = LsmStorage::new(config(dir.path(), Duration::from_secs(5)))
        .await
        .unwrap();
    put_commit(&storage, 1, b"k1", b"v1").await;

    // Vor close() gestagte Transaktion: ihr Commit muss nach close() abgewiesen werden.
    storage.put(TxId::new(2), b"staged", b"x").await.unwrap();
    storage.close().await.unwrap();

    assert_closed_err(storage.put(TxId::new(3), b"k", b"v").await, "put");
    assert_closed_err(
        storage.put_if_absent(TxId::new(3), b"k", b"v").await,
        "put_if_absent",
    );
    assert_closed_err(storage.delete(TxId::new(3), b"k1").await, "delete");
    assert_closed_err(
        storage
            .delete_many(TxId::new(3), vec![b"k1".to_vec()])
            .await,
        "delete_many",
    );
    assert_closed_err(
        storage.delete_prefix(TxId::new(3), b"k").await,
        "delete_prefix",
    );
    assert_closed_err(storage.commit(TxId::new(2)).await, "commit");
    drop(storage);

    let reopened = LsmStorage::new(config(dir.path(), Duration::from_secs(5)))
        .await
        .unwrap();
    assert_eq!(
        reopened.get(b"k1").await.unwrap().as_deref(),
        Some(&b"v1"[..])
    );
    assert_eq!(reopened.get(b"staged").await.unwrap(), None);
    reopened.close().await.unwrap();
}

#[tokio::test]
async fn live_holder_blocks_open_until_bounded_wait_expires() {
    let dir = TempDir::new().unwrap();
    let first = LsmStorage::new(config(dir.path(), Duration::from_secs(5)))
        .await
        .unwrap();

    let err = LsmStorage::new(config(dir.path(), Duration::from_millis(50)))
        .await
        .err()
        .expect("zweiter open() bei lebendem Halter muss scheitern");
    assert!(err.to_string().contains(DIR_LOCK_BUSY), "{err}");

    let zero = LsmStorage::new(config(dir.path(), Duration::ZERO))
        .await
        .err()
        .expect("dir_lock_wait = 0: genau ein Versuch");
    assert!(zero.to_string().contains(DIR_LOCK_BUSY), "{zero}");

    first.close().await.unwrap();
    drop(first);
    let second = LsmStorage::new(config(dir.path(), Duration::from_secs(5)))
        .await
        .expect("nach close()+drop ist die Sperre frei");
    second.close().await.unwrap();
}

#[tokio::test]
async fn lock_file_survives_drop() {
    let dir = TempDir::new().unwrap();
    let storage = LsmStorage::new(config(dir.path(), Duration::from_secs(5)))
        .await
        .unwrap();
    storage.close().await.unwrap();
    drop(storage);
    assert!(
        dir.path().join("LOCK").exists(),
        "Sperrdatei darf beim Drop nicht gelöscht werden (R-4)"
    );
}

/// Drop ohne `close()` und sofortiges Wiederöffnen (Muster der Differential-Proptests,
/// Rot-Symptom „Datenverzeichnis bereits in Benutzung“): `open()` wartet gebunden, bis die
/// Hintergrund-Tasks der alten Instanz beendet sind.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn drop_then_immediate_reopen_succeeds_repeatedly() {
    let dir = TempDir::new().unwrap();
    for i in 0..50u64 {
        let storage = LsmStorage::new(config(dir.path(), Duration::from_secs(10)))
            .await
            .unwrap_or_else(|e| panic!("Reopen {i} gescheitert: {e}"));
        put_commit(&storage, i + 1, format!("k{i}").as_bytes(), b"v").await;
        drop(storage);
    }
    let storage = LsmStorage::new(config(dir.path(), Duration::from_secs(10)))
        .await
        .unwrap();
    for i in 0..50u64 {
        assert!(
            storage
                .get(format!("k{i}").as_bytes())
                .await
                .unwrap()
                .is_some(),
            "k{i} fehlt nach Drop-Zyklen"
        );
    }
    storage.close().await.unwrap();
}

/// 50 parallele Open/Drop-Zyklen auf demselben Verzeichnis: nie zwei lebende Instanzen.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn parallel_open_drop_never_overlaps() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().to_path_buf();
    let live = Arc::new(AtomicUsize::new(0));
    let max_live = Arc::new(AtomicUsize::new(0));

    let mut handles = Vec::new();
    for i in 0..50u64 {
        let path = path.clone();
        let live = Arc::clone(&live);
        let max_live = Arc::clone(&max_live);
        handles.push(tokio::spawn(async move {
            let storage = LsmStorage::new(config(&path, Duration::from_secs(60)))
                .await
                .unwrap_or_else(|e| panic!("Open {i} gescheitert: {e}"));
            let now = live.fetch_add(1, Ordering::SeqCst) + 1;
            max_live.fetch_max(now, Ordering::SeqCst);
            put_commit(&storage, i + 1, format!("p{i}").as_bytes(), b"v").await;
            tokio::task::yield_now().await;
            live.fetch_sub(1, Ordering::SeqCst);
            if i % 2 == 0 {
                storage.close().await.unwrap();
            }
            drop(storage);
        }));
    }
    for h in handles {
        h.await.unwrap();
    }
    assert_eq!(
        max_live.load(Ordering::SeqCst),
        1,
        "DirLock-Exklusivität verletzt"
    );

    let storage = LsmStorage::new(config(&path, Duration::from_secs(10)))
        .await
        .unwrap();
    for i in 0..50u64 {
        assert!(storage
            .get(format!("p{i}").as_bytes())
            .await
            .unwrap()
            .is_some());
    }
    storage.close().await.unwrap();
}

/// `close()` wartet einen laufenden Commit ab (hier am WAL-Append angehalten).
#[cfg(feature = "fault-injection")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_waits_for_in_flight_commit() {
    use contextra_store::wal::{Action, Latch, TxMatch};

    let dir = TempDir::new().unwrap();
    let storage = Arc::new(
        LsmStorage::new(config(dir.path(), Duration::from_secs(5)))
            .await
            .unwrap(),
    );
    let latch = Latch::new();
    // Im Aktorpfad vergleicht `TxMatch::Tx` mit der `CommitSeq`, nicht mit der `TxId`;
    // gemeint ist der nächste Append.
    let _guard = storage
        .faults()
        .arm(TxMatch::Any, Action::Block(latch.clone()));

    storage.put(TxId::new(7), b"inflight", b"v").await.unwrap();
    let committer = {
        let s = Arc::clone(&storage);
        tokio::spawn(async move { s.commit(TxId::new(7)).await })
    };
    tokio::time::timeout(Duration::from_secs(10), latch.entered())
        .await
        .expect("Commit muss den Haltepunkt erreichen");

    let closer = {
        let s = Arc::clone(&storage);
        tokio::spawn(async move { s.close().await })
    };
    // Gebunden warten, bis close() begonnen hat (multi_thread: kein Yield-Zählen).
    tokio::time::timeout(Duration::from_secs(10), async {
        while !storage.is_closed() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("close() muss `closed` setzen");
    // Solange der Commit hängt, darf close() nicht fertig werden.
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
    assert!(
        !closer.is_finished(),
        "close() darf laufende Commits nicht überholen"
    );

    latch.release();
    committer
        .await
        .unwrap()
        .expect("laufender Commit wird zu Ende geführt");
    closer
        .await
        .unwrap()
        .expect("close() nach Commit-Ende erfolgreich");
    drop(storage);

    let reopened = LsmStorage::new(config(dir.path(), Duration::from_secs(5)))
        .await
        .unwrap();
    assert_eq!(
        reopened.get(b"inflight").await.unwrap().as_deref(),
        Some(&b"v"[..])
    );
    reopened.close().await.unwrap();
}

/// Nach fehlgeschlagenem fsync bleibt das WAL vergiftet; `close()` meldet fail-closed (auch
/// beim zweiten Aufruf), Replay liefert mindestens den bestätigten Präfix.
#[cfg(feature = "fault-injection")]
#[tokio::test]
async fn close_after_fsync_poison_is_fail_closed() {
    let dir = TempDir::new().unwrap();
    let storage = LsmStorage::new(config(dir.path(), Duration::from_secs(5)))
        .await
        .unwrap();
    put_commit(&storage, 1, b"acked", b"v1").await;

    let _sync = storage.faults().fail_next_syncs(1, libc::EIO);
    storage.put(TxId::new(2), b"lost", b"v2").await.unwrap();
    storage
        .commit(TxId::new(2))
        .await
        .expect_err("fsync-Fehler muss den Commit scheitern lassen");

    let first = storage
        .close()
        .await
        .expect_err("close() muss fail-closed melden");
    assert!(
        matches!(
            first,
            contextra_types::ContextraError::Poisoned {
                cause: contextra_types::PoisonCauseKind::FsyncFailed
            }
        ),
        "{first:?}"
    );
    let second = storage
        .close()
        .await
        .expect_err("auch das zweite close() bleibt fail-closed");
    assert!(second.to_string().contains("fail-closed"), "{second}");
    drop(storage);

    let reopened = LsmStorage::new(config(dir.path(), Duration::from_secs(5)))
        .await
        .unwrap();
    assert_eq!(
        reopened.get(b"acked").await.unwrap().as_deref(),
        Some(&b"v1"[..])
    );
    // fsync schlug **nach** dem Write fehl: der Ausgang ist ungewiss (fsyncgate). Der Frame
    // darf nach Replay sichtbar sein oder fehlen, aber nie verfälscht.
    let lost = reopened.get(b"lost").await.unwrap();
    assert!(
        lost.as_deref().is_none_or(|v| v == b"v2"),
        "ungewisser Commit darf nur fehlen oder vollständig sein: {lost:?}"
    );
    reopened.close().await.unwrap();
}
