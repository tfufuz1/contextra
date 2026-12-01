//! Canary-Matrix fuer den Löschnachweis (WP-S13, INV-D1, ADR A/F).
//!
//! Garantie G3: Nach `erase` (Sealed) findet sich der Canary in **keiner** Datei des
//! Datenverzeichnisses, rekursiv und nach Dateiart. Jede Szenarioprobe beweist vor dem
//! Löschen mindestens einen Treffer in der erwarteten Dateiart (Positivkontrolle); ohne
//! sie wäre ein leeres „grün“ nach dem Löschen wertlos.

use bytes::Bytes;
use contextra_ports::clock::SystemClock;
use contextra_ports::erasure::{
    Cancel, EraseRequest, EraseTarget, IoBudget, IoClass, KeyPattern, KeyScope, PressureHint,
    ProgressSink, PurgeCx, ResolvedScope, Verdict,
};
use contextra_ports::scanner::{ScanTarget, ScanTechnique};
use contextra_ports::{BoxFuture, StorageEngine};
use contextra_store::tenant_codec::TenantKeyCodec;
use contextra_store::{LsmConfig, LsmStorage};
use contextra_testkit::canary::{classify, scan_tree, Canary, FileKind, ScanOpts};
use contextra_types::{
    CollectionId, ErasureError, ErasureId, ErasurePolicy, ErasureReason, LayerProgress,
    RequestContext, TargetKind, TenantId, TxId,
};
use std::path::Path;
use tempfile::tempdir;

struct NoCancel;
impl Cancel for NoCancel {
    fn is_cancelled(&self) -> bool {
        false
    }
    fn cancelled(&self) -> BoxFuture<'_, ()> {
        Box::pin(std::future::pending())
    }
}

struct NoBudget;
impl IoBudget for NoBudget {
    fn acquire(
        &self,
        _class: IoClass,
        _bytes: u64,
    ) -> BoxFuture<'_, std::result::Result<(), ErasureError>> {
        Box::pin(async { Ok(()) })
    }
    fn pressure(&self) -> PressureHint {
        PressureHint::Normal
    }
}

struct Progress<'a> {
    kernel: &'a dyn contextra_ports::ErasureKernel,
    id: ErasureId,
}
impl ProgressSink for Progress<'_> {
    fn record<'a>(
        &'a self,
        layer: &'a contextra_ports::scanner::WitnessLayer,
        p: &'a LayerProgress,
    ) -> BoxFuture<'a, std::result::Result<(), ErasureError>> {
        self.kernel.record_layer(self.id, layer, p)
    }
}

fn tenant_plan(tenant: TenantId, id_byte: u8) -> (EraseRequest, ResolvedScope) {
    let id = ErasureId([id_byte; 16]);
    let prefix = format!("t:{}:", tenant.inner()).into_bytes();
    let keys = KeyScope::new(vec![(KeyPattern::Prefix(prefix), Verdict::In)]).unwrap();
    let req = EraseRequest {
        id,
        target: EraseTarget::Tenant { tenant },
        reason: ErasureReason::UserRequest,
        policy: ErasurePolicy::default(),
    };
    let plan = ResolvedScope {
        id,
        target_kind: TargetKind::Tenant,
        keys,
        docs: vec![],
        plan_hash: [id_byte; 32],
        unprovenanced: 0,
    };
    (req, plan)
}

/// Führt den vollständigen Löschauftrag aus: accept, publish_gate, purge bis Ende, seal, complete.
async fn erase_tenant(storage: &LsmStorage, tenant: TenantId, id_byte: u8) {
    let kernel = storage.erasure_kernel();
    let (req, plan) = tenant_plan(tenant, id_byte);
    kernel.accept(&req, &plan).await.unwrap();
    kernel.publish_gate(req.id).await.unwrap();

    let reader = kernel.privileged_reader(req.id).unwrap();
    let clock = SystemClock::new();
    let progress = Progress {
        kernel: kernel.as_ref(),
        id: req.id,
    };
    let mut cursor = None;
    loop {
        let cx = PurgeCx {
            erasure_id: req.id,
            clock: &clock,
            cancel: &NoCancel,
            budget: &NoBudget,
            cursor: cursor.take(),
            reader: reader.as_ref(),
            progress: &progress,
            max_units: 4,
        };
        let out = kernel.purge_store(req.id, &cx).await.unwrap();
        if out.progress.cursor.is_none() {
            break;
        }
        cursor = out.progress.cursor;
    }

    let ctx = RequestContext::new(tenant, TxId(99));
    let target = ScanTarget::new(format!("t:{}:", tenant.inner()), [id_byte; 32]);
    let witnesses: Vec<_> = kernel
        .store_scanners()
        .into_iter()
        .map(|s| {
            s.scan(&ctx, target.clone(), ScanTechnique::Structural, &clock)
                .unwrap()
        })
        .collect();
    let seal = kernel.seal(req.id, &witnesses).await.unwrap();
    assert!(seal.guarantee.gated && seal.guarantee.purged);
    kernel.complete(req.id).await.unwrap();
}

fn hits_summary(hits: &[contextra_testkit::canary::Hit], root: &Path) -> Vec<(FileKind, String)> {
    hits.iter()
        .map(|h| {
            let rel = h.path.strip_prefix(root).unwrap_or(&h.path);
            (classify(rel), rel.display().to_string())
        })
        .collect()
}

/// Positivkontrolle (vor dem Löschen) und G3-Prüfung (nach Sealed, nach Schliessen).
///
/// `expected_kind`: die Dateiart, in der der Canary **vor** dem Löschen nachweislich liegt.
async fn assert_erased(
    storage: LsmStorage,
    dir: &Path,
    tenant: TenantId,
    id_byte: u8,
    needle: &[u8],
    expected_kind: FileKind,
) {
    // Positivkontrolle: ohne Treffer hier ist die Prüfung nach dem Löschen wertlos.
    let pre = scan_tree(dir, &[needle], ScanOpts::default()).unwrap();
    let pre_kinds: Vec<FileKind> = pre
        .iter()
        .map(|h| classify(h.path.strip_prefix(dir).unwrap_or(&h.path)))
        .collect();
    assert!(
        pre_kinds.contains(&expected_kind),
        "positive control failed: expected canary in {expected_kind:?}, found {:?}",
        hits_summary(&pre, dir)
    );

    erase_tenant(&storage, tenant, id_byte).await;
    drop(storage);

    let post = scan_tree(dir, &[needle], ScanOpts::default()).unwrap();
    assert!(
        post.is_empty(),
        "G3 violated: canary remains after erase: {:?}",
        hits_summary(&post, dir)
    );
}

fn lsm_config(dir: &Path) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        ..Default::default()
    }
}

fn victim() -> (TenantId, TenantKeyCodec) {
    let t = TenantId::try_new(7).unwrap();
    (t, TenantKeyCodec::new(t))
}

async fn put_victim(storage: &LsmStorage, codec: &TenantKeyCodec, tx: u64, doc: u64, v: &[u8]) {
    let key = codec.encode_chunk_key(&CollectionId(1), contextra_types::DocId(doc));
    storage.put(TxId(tx), &key, v).await.unwrap();
    storage.commit(TxId(tx)).await.unwrap();
}

/// Nachbar (`t:70:`) bleibt nach dem Löschen unverändert (Prefix-Falle `t:7:` vs `t:70:`).
async fn put_neighbor(storage: &LsmStorage, tx: u64) {
    let t_neighbor = TenantId::try_new(70).unwrap();
    let codec = TenantKeyCodec::new(t_neighbor);
    let key = codec.encode_chunk_key(&CollectionId(1), contextra_types::DocId(1));
    storage
        .put(TxId(tx), &key, b"neighbor_intact")
        .await
        .unwrap();
    storage.commit(TxId(tx)).await.unwrap();
}

async fn assert_neighbor_intact(storage: &LsmStorage) {
    let t_neighbor = TenantId::try_new(70).unwrap();
    let codec = TenantKeyCodec::new(t_neighbor);
    let key = codec.encode_chunk_key(&CollectionId(1), contextra_types::DocId(1));
    assert_eq!(
        storage.get(&key).await.unwrap(),
        Some(Bytes::from_static(b"neighbor_intact"))
    );
}

#[tokio::test]
async fn canary_in_active_wal_only_is_erased() {
    let dir = tempdir().unwrap();
    let canary = Canary::from_seed(1, 900_001);
    let (tenant, codec) = victim();
    let storage = LsmStorage::open(lsm_config(dir.path())).await.unwrap();
    put_victim(&storage, &codec, 1, 1, &canary.value_needle).await;
    put_neighbor(&storage, 2).await;
    assert_neighbor_intact(&storage).await;

    assert_erased(
        storage,
        dir.path(),
        tenant,
        0xA1,
        &canary.value_needle,
        FileKind::Wal,
    )
    .await;
}

#[tokio::test]
async fn canary_in_single_sstable_is_erased() {
    let dir = tempdir().unwrap();
    let canary = Canary::from_seed(2, 900_002);
    let (tenant, codec) = victim();
    let storage = LsmStorage::open(lsm_config(dir.path())).await.unwrap();
    put_victim(&storage, &codec, 1, 1, &canary.value_needle).await;
    put_neighbor(&storage, 2).await;
    storage.flush().await.unwrap();

    assert_erased(
        storage,
        dir.path(),
        tenant,
        0xA2,
        &canary.value_needle,
        FileKind::Sst,
    )
    .await;
}

/// Vertrag `delete` = Retire (ADR A, D-01): Nach `delete` und Flush liefert `get` `None`.
/// Der Test trifft bewusst **keine** Aussage über den Dateiinhalt. Physisches Entfernen gilt
/// nur nach `erase`, siehe die übrigen Szenarien dieser Datei.
#[tokio::test]
async fn plain_delete_is_logical_only() {
    let dir = tempdir().unwrap();
    let canary = Canary::from_seed(9, 900_009);
    let (_tenant, codec) = victim();
    let storage = LsmStorage::open(lsm_config(dir.path())).await.unwrap();
    let key = codec.encode_chunk_key(&CollectionId(1), contextra_types::DocId(1));

    put_victim(&storage, &codec, 1, 1, &canary.value_needle).await;
    put_neighbor(&storage, 1_000).await;
    storage.flush().await.unwrap();
    assert_eq!(
        storage.get(&key).await.unwrap(),
        Some(Bytes::copy_from_slice(&canary.value_needle)),
        "Positivkontrolle: vor dem Delete ist der Wert lesbar"
    );

    storage.delete(TxId(2), &key).await.unwrap();
    storage.commit(TxId(2)).await.unwrap();
    storage.flush().await.unwrap();

    assert_eq!(
        storage.get(&key).await.unwrap(),
        None,
        "delete muss den Schluessel logisch entfernen"
    );
    assert_neighbor_intact(&storage).await;
}

#[tokio::test]
async fn older_version_of_same_key_in_sstable_is_erased() {
    let dir = tempdir().unwrap();
    let canary = Canary::from_seed(3, 900_003);
    let (tenant, codec) = victim();
    let storage = LsmStorage::open(lsm_config(dir.path())).await.unwrap();
    put_victim(&storage, &codec, 1, 1, &canary.value_needle).await;
    storage.flush().await.unwrap();
    // Zweite Version desselben Schlüssels ohne Canary; die alte Version bleibt in der ersten SST.
    put_victim(&storage, &codec, 2, 1, b"replacement_without_secret").await;
    storage.flush().await.unwrap();
    put_neighbor(&storage, 3).await;

    assert_erased(
        storage,
        dir.path(),
        tenant,
        0xA3,
        &canary.value_needle,
        FileKind::Sst,
    )
    .await;
}

#[tokio::test]
async fn tombstone_does_not_hide_canary_in_older_sstable() {
    let dir = tempdir().unwrap();
    let canary = Canary::from_seed(4, 900_004);
    let (tenant, codec) = victim();
    let storage = LsmStorage::open(lsm_config(dir.path())).await.unwrap();
    put_victim(&storage, &codec, 1, 1, &canary.value_needle).await;
    storage.flush().await.unwrap();
    let key = codec.encode_chunk_key(&CollectionId(1), contextra_types::DocId(1));
    storage.delete(TxId(2), &key).await.unwrap();
    storage.commit(TxId(2)).await.unwrap();
    storage.flush().await.unwrap();
    put_neighbor(&storage, 3).await;

    assert_erased(
        storage,
        dir.path(),
        tenant,
        0xA4,
        &canary.value_needle,
        FileKind::Sst,
    )
    .await;
}

#[tokio::test]
async fn canary_across_several_ssts_is_erased() {
    let dir = tempdir().unwrap();
    let canary = Canary::from_seed(5, 900_005);
    let (tenant, codec) = victim();
    let storage = LsmStorage::open(lsm_config(dir.path())).await.unwrap();
    for doc in 1..=3u64 {
        put_victim(&storage, &codec, doc, doc, &canary.value_needle).await;
        storage.flush().await.unwrap();
    }
    // Compaction darf Versionen nicht vor der Löschung „wiederbeleben“ oder verstecken.
    let _ = storage.maybe_compact().await.unwrap();
    put_neighbor(&storage, 10).await;

    assert_erased(
        storage,
        dir.path(),
        tenant,
        0xA5,
        &canary.value_needle,
        FileKind::Sst,
    )
    .await;
}

/// Reine Dateiart-Prüfung: Der Scanner muss Treffer in Quarantäne und Temp-Dateien
/// als eigene Art melden, nicht als SST. (Negativprobe für `classify`.)
#[test]
fn hits_in_quarantine_and_tmp_are_classified_separately() {
    let dir = tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("quarantine")).unwrap();
    std::fs::write(dir.path().join("quarantine/x.sst.1"), b"PROBE_NEEDLE_XYZ").unwrap();
    std::fs::write(dir.path().join("MANIFEST.new.1.2"), b"PROBE_NEEDLE_XYZ").unwrap();
    let hits = scan_tree(dir.path(), &[b"PROBE_NEEDLE_XYZ"], ScanOpts::default()).unwrap();
    let kinds: Vec<FileKind> = hits
        .iter()
        .map(|h| classify(h.path.strip_prefix(dir.path()).unwrap()))
        .collect();
    assert!(kinds.contains(&FileKind::Quarantine));
    assert!(kinds.contains(&FileKind::Manifest));
}
