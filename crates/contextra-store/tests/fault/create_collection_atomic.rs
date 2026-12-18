//! `B-55` / `D-208` §3.1 (EXP-5): Collection samt Bindung wird atomar angelegt.
//!
//! Für jedes Schreib-/Sync-Präfix der Anlage gilt nach Neustart: Die Collection fehlt
//! oder trägt ihre Bindung `(dim, fp)`, nie eine Collection ohne Bindung. Die
//! Positivkontrolle fährt dieselbe Matrix über die alte Zwei-Commit-Sequenz und muss den
//! Zwischenzustand finden, sonst wäre die Matrix blind.

use std::ops::Bound;
use std::path::Path;
use std::sync::Arc;

use contextra_ports::{CommitOutcome, CommitRequest, Vfs};
use contextra_store::{LsmConfig, LsmStorage, StoreEnv, StoreIo};
use contextra_testkit::crash_vfs::{CrashPolicy, CrashSeed, CrashVfs};
use contextra_types::{CollectionName, TenantId};

const NAME: &str = "docs";
const DIM: u32 = 4;
const FP: &[u8] = b"fp-model-v1";

fn fresh_vfs(seed: u64) -> (CrashVfs, tempfile::TempDir) {
    let real = tempfile::tempdir().expect("tempdir");
    let vfs = CrashVfs::new(CrashSeed(seed));
    vfs.create_dir_all(real.path()).expect("dir");
    vfs.sync_dir(Path::new("/")).expect("sync root");
    (vfs, real)
}

fn cfg(vfs: &CrashVfs, dir: &Path) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        env: StoreEnv::with_io(StoreIo::new(Arc::new(vfs.clone()))),
        ..Default::default()
    }
}

fn name() -> CollectionName {
    CollectionName::try_new(NAME.to_owned()).expect("name")
}

/// Neue Sequenz: ein Commit mit Bindung.
async fn create_atomic(store: &LsmStorage) {
    let out = store
        .submit_commit(CommitRequest::CreateCollection {
            tenant: TenantId::SYSTEM,
            name: name(),
            expected_dim: Some(DIM),
            fingerprint_bytes: Some(FP.to_vec()),
        })
        .await;
    assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
}

/// Alte Sequenz (Positivkontrolle): Anlage, dann Bindung in getrenntem Commit.
async fn create_two_commits(store: &LsmStorage) {
    let out = store
        .submit_commit(CommitRequest::CreateCollection {
            tenant: TenantId::SYSTEM,
            name: name(),
            expected_dim: None,
            fingerprint_bytes: None,
        })
        .await;
    let CommitOutcome::Committed(_) = out else {
        panic!("{out:?}");
    };
    let key = contextra_store::record::catalog_key(TenantId::SYSTEM, NAME);
    let hit = store
        .scan_bytes(Bound::Included(&key), Bound::Included(&key), Some(1))
        .await
        .expect("scan");
    assert_eq!(hit.len(), 1);
    // Die Collection-Id steht im Katalogwert; die erste Collection trägt Id 1.
    let out = store
        .submit_commit(CommitRequest::BindFingerprint {
            tenant: TenantId::SYSTEM,
            col: contextra_types::CatalogColId(1),
            dim: DIM,
            fingerprint_bytes: bytes::Bytes::from_static(FP),
        })
        .await;
    assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
}

/// `(Collection sichtbar, Bindung sichtbar)` nach Neustart.
async fn state(store: &LsmStorage) -> (bool, bool) {
    let key = contextra_store::record::catalog_key(TenantId::SYSTEM, NAME);
    let col = !store
        .scan_bytes(Bound::Included(&key), Bound::Included(&key), Some(1))
        .await
        .expect("scan")
        .is_empty();
    let lo = b"t:0:c:".to_vec();
    let hi = b"t:0:c;".to_vec();
    let fps = store
        .scan_bytes(Bound::Included(&lo), Bound::Excluded(&hi), None)
        .await
        .expect("scan fp")
        .iter()
        .any(|(k, _)| k.ends_with(b":fp"));
    (col, fps)
}

/// Läuft die Matrix und liefert die Zahl der Präfixe mit „Collection ohne Bindung“.
async fn matrix<F, Fut>(create: F) -> (u64, u64)
where
    F: Fn(Arc<LsmStorage>) -> Fut,
    Fut: std::future::Future<Output = ()> + Send + 'static,
{
    // Probelauf: Op-Spanne der Anlage.
    let (vfs, real) = fresh_vfs(7);
    let store = Arc::new(
        LsmStorage::open(cfg(&vfs, real.path()))
            .await
            .expect("open"),
    );
    let base = vfs.op_count();
    create(Arc::clone(&store)).await;
    let total = vfs.op_count();
    drop(store);
    assert!(total > base, "Anlage erzeugt keine VFS-Operationen");

    let policies = [
        CrashPolicy::DropUnsynced,
        CrashPolicy::TornTail { sector: 512 },
        CrashPolicy::PartialNamespace,
    ];
    let (mut points, mut broken) = (0, 0);
    for point in base..=total {
        for policy in &policies {
            let (vfs, real) = fresh_vfs(7);
            let store = Arc::new(
                LsmStorage::open(cfg(&vfs, real.path()))
                    .await
                    .expect("open"),
            );
            vfs.crash_after(point);
            let task = tokio::spawn(create(Arc::clone(&store)));
            // Nach dem Crashpunkt schlagen Operationen fehl; Panics des Szenarios sind erwartet.
            let _ = task.await;
            drop(store);
            let after = vfs.restart(policy.clone());
            let reopened = LsmStorage::open(cfg(&after, real.path()))
                .await
                .expect("reopen");
            let (col, fp) = state(&reopened).await;
            points += 1;
            if col && !fp {
                broken += 1;
            }
        }
    }
    (points, broken)
}

#[tokio::test]
async fn p6_ingest_create_collection_prefix_matrix() {
    let (points, broken) = matrix(|s| async move { create_atomic(&s).await }).await;
    assert!(points > 0);
    assert_eq!(
        broken, 0,
        "Collection ohne Bindung in {broken}/{points} Präfixen"
    );
}

#[tokio::test]
async fn p6_ingest_create_collection_matrix_positive_control() {
    let (points, broken) = matrix(|s| async move { create_two_commits(&s).await }).await;
    assert!(
        broken > 0,
        "Matrix ist blind: alte Zwei-Commit-Sequenz zeigte keinen Zwischenzustand ({points} Präfixe)"
    );
}

#[tokio::test]
async fn create_collection_validates_binding_fields() {
    let (vfs, real) = fresh_vfs(1);
    let store = LsmStorage::open(cfg(&vfs, real.path()))
        .await
        .expect("open");
    let req = |dim, fp: Option<&[u8]>| CommitRequest::CreateCollection {
        tenant: TenantId::SYSTEM,
        name: name(),
        expected_dim: dim,
        fingerprint_bytes: fp.map(<[u8]>::to_vec),
    };
    for r in [
        req(Some(DIM), None),
        req(None, Some(FP)),
        req(Some(0), Some(FP)),
    ] {
        let out = store.submit_commit(r).await;
        assert!(matches!(out, CommitOutcome::Rejected(_)), "{out:?}");
    }
    assert_eq!(
        state(&store).await,
        (false, false),
        "Ablehnung mutiert nicht"
    );
    assert!(matches!(
        store.submit_commit(req(Some(DIM), Some(FP))).await,
        CommitOutcome::Committed(_)
    ));
    // Identische Bindung: idempotent.
    assert!(matches!(
        store.submit_commit(req(Some(DIM), Some(FP))).await,
        CommitOutcome::Committed(_)
    ));
    // Abweichende Bindung: abgelehnt, Zustand unverändert.
    let out = store.submit_commit(req(Some(DIM + 1), Some(FP))).await;
    assert!(matches!(out, CommitOutcome::Rejected(_)), "{out:?}");
    assert_eq!(state(&store).await, (true, true));
}
