//! Sync-Wahl des WAL-Schreibpfads (`D-109`): `sync_all` bei Dateiwachstum, sonst `sync_data`;
//! bei einem neuen Segment danach `sync_dir`.

use contextra_ports::{CommitOutcome, CommitRequest, Vfs};
use contextra_store::io_seam::StoreIo;
use contextra_store::{LsmConfig, LsmStorage, StoreEnv};
use contextra_testkit::crash_vfs::{path_hash, CrashSeed, CrashVfs, OpKind, OpRecord};
use contextra_types::{CollectionName, TenantId};
use std::path::Path;
use std::sync::Arc;

async fn create_collection(store: &LsmStorage, name: &str) {
    let outcome = store
        .submit_commit(CommitRequest::CreateCollection {
            tenant: TenantId(1),
            name: CollectionName::try_new(name).expect("name"),
            expected_dim: None,
            fingerprint_bytes: None,
        })
        .await;
    assert!(
        matches!(outcome, CommitOutcome::Committed(_)),
        "{outcome:?}"
    );
}

/// Sync-Operationen auf dem WAL-Segment und seinem Verzeichnis ab Protokollposition `from`.
fn wal_syncs(vfs: &CrashVfs, dir: &Path, from: usize) -> Vec<OpKind> {
    let segments: Vec<u64> = vfs
        .snapshot_tree()
        .files
        .keys()
        .filter(|p| p.extension().is_some_and(|e| e == "wal"))
        .map(|p| path_hash(p))
        .collect();
    assert_eq!(segments.len(), 1, "Test erwartet genau ein WAL-Segment");
    let relevant = |r: &OpRecord| match r.kind {
        OpKind::SyncData | OpKind::SyncAll => segments.contains(&r.path_hash),
        OpKind::SyncDir => r.path_hash == path_hash(dir),
        _ => false,
    };
    vfs.last_ops()
        .iter()
        .skip(from)
        .filter(|r| relevant(r))
        .map(|r| r.kind)
        .collect()
}

#[tokio::test]
async fn wal_sync_waehlt_nach_dateiwachstum() {
    // Reales Verzeichnis, weil die Verzeichnissperre am VFS vorbei läuft.
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path().to_path_buf();
    let vfs = CrashVfs::new(CrashSeed(0x0109));
    vfs.create_dir_all(&dir).expect("mkdir");
    let config = LsmConfig {
        path: dir.clone(),
        env: StoreEnv::with_io(StoreIo::new(Arc::new(vfs.clone()))),
        ..LsmConfig::default()
    };
    let store = LsmStorage::open(config).await.expect("open");

    let before_first = vfs.last_ops().len();
    create_collection(&store, "erste").await;
    assert_eq!(
        wal_syncs(&vfs, &dir, before_first),
        [OpKind::SyncAll, OpKind::SyncDir],
        "neues Segment mit Vorabfüllung"
    );

    let before_second = vfs.last_ops().len();
    create_collection(&store, "zweite").await;
    assert_eq!(
        wal_syncs(&vfs, &dir, before_second),
        [OpKind::SyncData],
        "Schreiben im vorab gefüllten Bereich"
    );
}
