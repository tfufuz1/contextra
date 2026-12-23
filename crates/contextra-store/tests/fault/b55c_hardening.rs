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
    // Die ersten zwei Syncs härten das MANIFEST (Temp-Datei, Verzeichnis) und brechen bei
    // Fehlern das Öffnen ab, der dritte schreibt `pending-delete.list` (`B-571`); gemeint
    // ist der Sync nach dem Entfernen.
    vfs.fail_sync(data_dir, 3, ErrKind::Io);
    let store = LsmStorage::open(cfg).await.expect("open mit stale WAL");
    let rep = store.open_report();
    assert!(
        rep.sync_dir_failed_total >= 1,
        "sync_dir_failed_total muss den Fehler zählen, war {}",
        rep.sync_dir_failed_total
    );
}

#[tokio::test]
async fn b55c_recovery_cleanup_syncs_dir_and_counts_failure() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let data_dir = tmp.path();
    let vfs = CrashVfs::new(CrashSeed(5504));
    vfs.create_dir_all(data_dir).expect("create data_dir");
    vfs.sync_dir(Path::new("/")).expect("sync root");

    let env = StoreEnv::with_io(StoreIo::new(Arc::new(vfs.clone())));
    let cfg = LsmConfig {
        path: data_dir.to_path_buf(),
        env,
        allow_volatile_fs: true,
        ..Default::default()
    };

    {
        let store = LsmStorage::open(cfg.clone()).await.expect("open 1");
        store.close().await.expect("close");
    }

    // Verwaiste `.tmp`-Datei anlegen; `recovery` löscht sie und muss `sync_dir` rufen.
    let tmp_file = data_dir.join("orphan.tmp");
    vfs.write_atomic(&tmp_file, b"tmp").expect("write tmp");
    vfs.sync_dir(data_dir).expect("sync data_dir");

    // Die ersten zwei Syncs härten das MANIFEST (Temp-Datei, Verzeichnis) und brechen bei
    // Fehlern das Öffnen ab; gemeint ist der Sync nach dem Aufräumen.
    vfs.fail_sync(data_dir, 2, ErrKind::Io);
    let store = LsmStorage::open(cfg).await.expect("open mit orphan.tmp");
    let rep = store.open_report();
    assert!(
        rep.sync_dir_failed_total >= 1,
        "sync_dir_failed_total muss fehlgeschlagenen sync_dir nach Cleanup zählen, war {}",
        rep.sync_dir_failed_total
    );
}

#[tokio::test]
async fn b55c_sstable_finish_wraps_post_rename_sync_dir_as_replaced_sync_open() {
    use contextra_store::is_replaced_sync_open;
    use contextra_store::sstable::SstableBuilder;

    let tmp = tempfile::tempdir().expect("tempdir");
    let data_dir = tmp.path();
    let vfs = CrashVfs::new(CrashSeed(5505));
    vfs.create_dir_all(data_dir).expect("create data_dir");
    vfs.sync_dir(Path::new("/")).expect("sync root");

    let sst_path = data_dir.join("test.sst");
    let mut builder = SstableBuilder::create_with_vfs(&sst_path, None, Arc::new(vfs.clone()))
        .await
        .expect("create builder");
    builder.add(b"k", b"v", 1, 1).await.expect("add");

    // Temp-Datei darf ihr sync_all (1 Erfolg) beenden, danach scheitert sync_dir nach rename.
    vfs.fail_sync(data_dir, 1, ErrKind::Io);
    let err = builder
        .finish()
        .await
        .expect_err("sync_dir nach rename muss scheitern");
    assert!(
        is_replaced_sync_open(&err),
        "SstableBuilder::finish muss post-rename sync_dir als ReplacedSyncOpen markieren: {err}"
    );
}
