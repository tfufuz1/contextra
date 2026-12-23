//! `B-583` (`D-222` Nr. 3): `segment-loss/` hält nur leere Vermerke. Alles andere dort
//! könnte gelöschte Daten tragen und verweigert das Siegel.

use crate::wps_erase_segments::{drive_purge, victim_scope, VICTIM};
use crate::wps_flush_delta::{put_chunks, setup, DeltaApplier};
use contextra_ports::scanner::ScanTechnique;
use contextra_ports::{ErasureId, RequestContext, SystemClock};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{TenantId, TxId};
use std::sync::Arc;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn inhalt_in_segment_loss_verhindert_das_siegel() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let storage = LsmStorage::open_with_applier(cfg, Arc::new(DeltaApplier::default()))
        .await
        .unwrap();
    setup(&storage).await;
    put_chunks(&storage, 0, VICTIM + 1).await;
    storage.force_flush().await.unwrap();

    let id = ErasureId([0x83; 16]);
    let (request, scope) = victim_scope(id);
    let kernel = storage.erasure_kernel();
    kernel.accept(&request, &scope).await.unwrap();
    kernel.publish_gate(id).await.unwrap();
    drive_purge(&storage, id).await;

    let loss = dir.path().join("segment-loss");
    std::fs::create_dir_all(&loss).unwrap();
    // Der Vermerk des Stores selbst: leer, Endung `.csg`.
    std::fs::write(loss.join("1.0.1.1.0.seg.csg"), b"").unwrap();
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

    for (name, content) in [
        ("rest.bin", b"Nutzdaten".as_slice()),
        ("leer.bin", b""),
        ("2.0.1.1.0.voll.csg", b"Nutzdaten"),
    ] {
        let path = loss.join(name);
        std::fs::write(&path, content).unwrap();
        let err = kernel
            .seal(id, &witnesses)
            .await
            .expect_err("Siegel trotz fremdem Inhalt in segment-loss/");
        assert!(err.to_string().contains(name), "{err}");
        std::fs::remove_file(path).unwrap();
    }
    assert!(kernel.seal(id, &witnesses).await.unwrap().guarantee.purged);
}
