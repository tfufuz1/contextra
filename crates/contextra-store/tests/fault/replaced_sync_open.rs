//! `B-55c`: Schlägt `sync_dir` nach dem `rename` fehl, trägt der Fehler die Klasse
//! „ersetzt, Sync offen“; ein Fehler vor dem `rename` trägt sie nicht.

use std::path::Path;
use std::sync::Arc;

use contextra_ports::Vfs;
use contextra_store::{is_replaced_sync_open, StoreIo};
use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs, ErrKind};

fn setup() -> (CrashVfs, StoreIo) {
    let vfs = CrashVfs::new(CrashSeed(55));
    vfs.create_dir_all(Path::new("/d")).expect("dir");
    vfs.sync_dir(Path::new("/")).expect("sync root");
    let io = StoreIo::new(Arc::new(vfs.clone()));
    (vfs, io)
}

#[tokio::test]
async fn copy_durable_sync_dir_fehler_ist_ersetzt_sync_offen() {
    let (vfs, io) = setup();
    vfs.write_atomic(Path::new("/d/quelle"), b"abc")
        .expect("quelle");
    // Die Temp-Datei übersteht ihr `sync_all` (1 Erfolg), danach scheitert `sync_dir`.
    vfs.fail_sync(Path::new("/d"), 1, ErrKind::Io);
    let err = io
        .copy_durable(Path::new("/d/quelle"), Path::new("/d/ziel"))
        .await
        .expect_err("sync_dir muss scheitern");
    assert!(is_replaced_sync_open(&err), "Klasse fehlt: {err}");
    assert_eq!(io.write_stats().replaced_sync_open_total(), 1);
}

#[tokio::test]
async fn copy_durable_fehler_vor_rename_ist_nicht_ersetzt() {
    let (vfs, io) = setup();
    vfs.write_atomic(Path::new("/d/quelle"), b"abc")
        .expect("quelle");
    vfs.fail_sync(Path::new("/d"), 0, ErrKind::Io);
    let err = io
        .copy_durable(Path::new("/d/quelle"), Path::new("/d/ziel"))
        .await
        .expect_err("sync_all muss scheitern");
    assert!(!is_replaced_sync_open(&err), "fälschlich markiert: {err}");
    assert_eq!(io.write_stats().replaced_sync_open_total(), 0);
}
