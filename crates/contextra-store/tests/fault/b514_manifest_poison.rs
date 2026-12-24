//! `B-514`: Ein Nicht-`ENOSPC`-Schreibfehler (`PartialWrite`/`WriteZero`) auf `MANIFEST`
//! muss `Manifest`, `LsmStorage::health()`, Schreibpfade und `close()` vergiften.

use std::path::Path;
use std::sync::Arc;

use contextra_ports::{StorageEngine, Vfs};
use contextra_store::lsm::StorageHealth;
use contextra_store::{LsmConfig, LsmStorage, StoreEnv, StoreIo};
use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs, ErrKind};
use contextra_types::{ContextraError, TxId};

#[tokio::test]
async fn b514_manifest_partial_write_poisons_manifest_and_health() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let data_dir = tmp.path();
    let vfs = CrashVfs::new(CrashSeed(5140));
    vfs.create_dir_all(data_dir).expect("create data_dir");
    vfs.sync_dir(Path::new("/")).expect("sync root");

    let env = StoreEnv::with_io(StoreIo::new(Arc::new(vfs.clone())));
    let cfg = LsmConfig {
        path: data_dir.to_path_buf(),
        env,
        allow_volatile_fs: true,
        ..Default::default()
    };

    let store = LsmStorage::open(cfg).await.expect("open");
    let tx1 = TxId::new(1);
    store.put(tx1, b"k1", b"v1").await.expect("put 1");
    store.commit(tx1).await.expect("commit 1");

    // Nächsten Schreibvorgang auf MANIFEST mit EIO (PartialWrite) fehlschlagen lassen.
    // Die Temp-Datei entsteht noch (1), erst ihr Inhalt scheitert: Nur dann ist offen, was auf der
    // Platte steht.
    vfs.fail_write(&data_dir.join("MANIFEST"), 1, ErrKind::Io);

    let flush_res = store.force_flush().await;
    assert!(flush_res.is_err(), "Flush muss bei MANIFEST-EIO scheitern");

    assert_eq!(
        store.health(),
        StorageHealth::JournalPoisoned,
        "Store-Health muss nach MANIFEST-EIO JournalPoisoned sein"
    );

    let tx2 = TxId::new(2);
    let put_err = store
        .put(tx2, b"k2", b"v2")
        .await
        .expect_err("Schreibpfad muss vergiftet sein");
    assert!(
        matches!(put_err, ContextraError::Poisoned { .. }),
        "erwartet Poisoned, war {put_err:?}"
    );

    let close_err = store
        .close()
        .await
        .expect_err("close() muss bei vergiftetem Manifest Poisoned liefern");
    assert!(
        matches!(close_err, ContextraError::Poisoned { .. }),
        "erwartet Poisoned beim close, war {close_err:?}"
    );
}
