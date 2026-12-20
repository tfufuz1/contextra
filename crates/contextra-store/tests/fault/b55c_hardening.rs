//! `B-55c`: Fault-Injection-Tests für `sync_dir`-Fehler beim Aufräumen veralteter
//! WAL-Segmente sowie `PendingDelete`-Fehlerbehandlung (`failed_parents`).

use std::path::Path;
use std::sync::Arc;

use contextra_ports::{StorageEngine, Vfs};
use contextra_store::{LsmConfig, LsmStorage, StoreEnv, StoreIo};
use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs, ErrKind};
use contextra_types::TxId;

#[tokio::test]
async fn recovery_stale_wal_sync_dir_fehler_zaehlt_in_open_report() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let data_dir = tmp.path();
    let vfs = CrashVfs::new(CrashSeed(5502));
    vfs.create_dir_all(data_dir).expect("create data_dir");
    vfs.sync_dir(Path::new("/")).expect("sync root");

    let env = StoreEnv::with_io(StoreIo::new(Arc::new(vfs.clone())));
    let cfg = LsmConfig {
        path: data_dir.to_path_buf(),
        env,
        allow_volatile_fs: true,
        ..Default::default()
    };

    // Erster Lauf: einen Commit + Flush schreiben, damit ein WalCheckpointV5 im Manifest steht.
    {
        let store = LsmStorage::open(cfg.clone()).await.expect("open 1");
        let tx = TxId::new(1);
        store.put(tx, b"k", b"v").await.expect("put");
        store.commit(tx).await.expect("commit");
        store.force_flush().await.expect("flush");
        store.close().await.expect("close");
    }

    // Künstlich ein veraltetes WAL-Segment (wal_000000.wal) unterhalb von min_replay_seg_id ablegen,
    // falls `wal_000000.wal` schon entfernt wurde.
    let stale_wal = data_dir.join("wal_000000.wal");
    if !vfs.exists(&stale_wal).expect("exists") {
        vfs.write_atomic(&stale_wal, b"stale").expect("write stale");
    }
    vfs.sync_dir(data_dir).expect("sync data_dir");

    // `sync_dir` auf `data_dir` beim Aufräumen fehlschlagen lassen.
    vfs.fail_sync(data_dir, 0, ErrKind::Io);
    let store = LsmStorage::open(cfg).await.expect("open mit stale WAL");
    let rep = store.open_report();
    assert!(
        rep.sync_dir_failed_total >= 1,
        "sync_dir_failed_total muss den Fehler zählen, war {}",
        rep.sync_dir_failed_total
    );
}
