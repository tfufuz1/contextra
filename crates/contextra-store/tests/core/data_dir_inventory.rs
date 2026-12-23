//! `B-571` (`D-222`): Vor dem Siegel muss jede Datei im Datenverzeichnis bekannt und
//! referenziert sein. Die Läufe hier erzeugen die Dateiarten; schlägt ein Siegel mit
//! „Siegel verweigert“ fehl, fehlt ein Name in `src/erasure/inventory.rs`.

use crate::wps_erase_segments::{drive_purge, victim_scope, VICTIM};
use crate::wps_flush_delta::{put_chunks, setup, DeltaApplier};
use contextra_ports::erasure::SealReceipt;
use contextra_ports::scanner::ScanTechnique;
use contextra_ports::{ErasureId, RequestContext, SystemClock};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{ErasureError, ErasureException, TenantId, TxId};
use std::path::Path;
use std::sync::Arc;

fn cfg(path: &Path) -> LsmConfig {
    LsmConfig {
        path: path.to_path_buf(),
        ..Default::default()
    }
}

async fn accept_and_purge(storage: &LsmStorage, id: ErasureId) {
    let (request, scope) = victim_scope(id);
    let kernel = storage.erasure_kernel();
    kernel.accept(&request, &scope).await.unwrap();
    kernel.publish_gate(id).await.unwrap();
    drive_purge(storage, id).await;
}

async fn seal(storage: &LsmStorage, id: ErasureId) -> Result<SealReceipt, ErasureError> {
    let kernel = storage.erasure_kernel();
    let (_, scope) = victim_scope(id);
    let ctx = RequestContext::new(TenantId::SYSTEM, TxId(99));
    let clock = SystemClock::new();
    let witnesses: Vec<_> = kernel
        .store_scanners()
        .iter()
        .map(|s| {
            s.scan(&ctx, &scope, ScanTechnique::Structural, &clock)
                .unwrap()
        })
        .collect();
    kernel.seal(id, &witnesses).await
}

async fn filled(dir: &Path) -> LsmStorage {
    let s = LsmStorage::open_with_applier(cfg(dir), Arc::new(DeltaApplier::default()))
        .await
        .unwrap();
    setup(&s).await;
    put_chunks(&s, 0, VICTIM + 1).await;
    s.force_flush().await.unwrap();
    put_chunks(&s, VICTIM + 1, 5).await;
    s.force_flush().await.unwrap();
    s
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fremde_datei_verhindert_nur_das_siegel() {
    let dir = tempfile::tempdir().unwrap();
    let s = filled(dir.path()).await;
    let foreign = dir.path().join("notiz.txt");
    std::fs::write(&foreign, b"fremd").unwrap();
    let id = ErasureId([0x71; 16]);
    accept_and_purge(&s, id).await;

    let err = seal(&s, id).await.unwrap_err();
    assert!(err.to_string().contains("notiz.txt"), "{err}");

    std::fs::remove_file(&foreign).unwrap();
    assert!(seal(&s, id).await.unwrap().guarantee.purged);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nach_dem_schnitt_bleibt_ein_katalogstand() {
    let dir = tempfile::tempdir().unwrap();
    let s = filled(dir.path()).await;
    let id = ErasureId([0x72; 16]);
    // Ungeflushter Commit: Der Schnitt schreibt die Stände unter neuer `cut_seq`.
    put_chunks(&s, VICTIM + 6, 1).await;
    accept_and_purge(&s, id).await;
    for prefix in ["actor_state-", "time_index-"] {
        let n = std::fs::read_dir(dir.path())
            .unwrap()
            .filter(|e| {
                e.as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with(prefix)
            })
            .count();
        assert_eq!(n, 1, "{prefix}");
    }
    assert!(seal(&s, id).await.unwrap().guarantee.purged);
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn hardlink_einer_entfernten_datei_steht_im_siegel() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let s = filled(dir.path()).await;
    for entry in std::fs::read_dir(dir.path()).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name.ends_with(".csg") {
            std::fs::hard_link(&path, outside.path().join(&name)).unwrap();
        }
    }
    let id = ErasureId([0x73; 16]);
    accept_and_purge(&s, id).await;

    let receipt = seal(&s, id).await.unwrap();
    assert!(
        receipt
            .exceptions
            .iter()
            .any(|e| matches!(e, ErasureException::ExternalHardlink { files } if *files >= 1)),
        "{:?}",
        receipt.exceptions
    );
}
