//! WPS-06: Löschschichten für Segmente.
//!
//! - `T-ERASE-SEG-1`: Ein Dokument-Erase entfernt Vektor und Terme des Opfer-Slots aus allen
//!   Segmenten der Kette; kein Datei-Byte im Verzeichnis enthält danach den Canary, die
//!   Segment-Scanner melden 0 Reste, der Nachbar-Slot bleibt unverändert.
//! - `T-SCAN-1` (Segmentschichten): Vor dem Purge sehen die Segment-Scanner den Rest.

use crate::wps_flush_delta::{csg_files, put_chunks, setup, DeltaApplier, DIM};
use bytes::Bytes;
use contextra_ports::clock::SystemClock;
use contextra_ports::erasure::{
    Cancel, EraseRequest, EraseTarget, ErasureError, ErasurePolicy, ErasureReason, IoBudget,
    IoClass, KeyPattern, KeyScope, LayerProgress, PressureHint, ProgressSink, PurgeCx,
    ResolvedScope, TargetKind, Verdict,
};
use contextra_ports::scanner::{ScanTechnique, WitnessLayer};
use contextra_ports::{
    BoxFuture, CatalogColId, CommitApplier, CommitOutcome, CommitRequest, ErasureId,
    RequestContext, StagedOp,
};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{ChunkSlot, CommitSeq, GenerationId, TenantId, TxId};
use std::sync::Arc;
use tempfile::tempdir;

const CANARY: &str = "zzcanaryterm4711";
const VICTIM: u32 = 20;

struct NoCancel;
impl Cancel for NoCancel {
    fn is_cancelled(&self) -> bool {
        false
    }
    fn cancelled(&self) -> BoxFuture<'_, ()> {
        Box::pin(std::future::pending())
    }
}

struct FreeBudget;
impl IoBudget for FreeBudget {
    fn acquire(&self, _: IoClass, _: u64) -> BoxFuture<'_, Result<(), ErasureError>> {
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
        layer: &'a WitnessLayer,
        p: &'a LayerProgress,
    ) -> BoxFuture<'a, Result<(), ErasureError>> {
        self.kernel.record_layer(self.id, layer, p)
    }
}

async fn drive_purge(storage: &LsmStorage, id: ErasureId) {
    let kernel = storage.erasure_kernel();
    let reader = kernel.privileged_reader(id).unwrap();
    let clock = SystemClock::new();
    let progress = Progress {
        kernel: kernel.as_ref(),
        id,
    };
    let mut cursor = None;
    loop {
        let cx = PurgeCx {
            erasure_id: id,
            clock: &clock,
            cancel: &NoCancel,
            budget: &FreeBudget,
            cursor: cursor.take(),
            reader: reader.as_ref(),
            progress: &progress,
            max_units: 4,
        };
        let out = kernel.purge_store(id, &cx).await.unwrap();
        if out.progress.cursor.is_none() {
            break;
        }
        cursor = out.progress.cursor;
    }
}

async fn put_canary(store: &LsmStorage) {
    let o = store
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![StagedOp::PutChunk {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                record_bytes: Bytes::from(format!("{CANARY} geheim")),
                vector: Some((DIM, vec![4711.0; DIM as usize])),
            }],
        })
        .await;
    assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
}

fn victim_scope(id: ErasureId) -> (EraseRequest, ResolvedScope) {
    let key = contextra_store::record::record_key(
        TenantId::SYSTEM,
        CatalogColId(1),
        GenerationId(0),
        ChunkSlot(VICTIM),
    );
    let target = EraseTarget::Document {
        tenant: TenantId::SYSTEM,
        collection: "delta".to_string(),
        key: "victim".to_string(),
    };
    let scope = ResolvedScope::new(
        id,
        TargetKind::Document,
        &target,
        KeyScope::new(vec![(KeyPattern::Exact(key.to_vec()), Verdict::In)]).unwrap(),
        vec![],
        0,
    );
    let req = EraseRequest {
        id,
        target,
        reason: ErasureReason::UserRequest,
        policy: ErasurePolicy::default(),
    };
    (req, scope)
}

fn files_containing(dir: &std::path::Path, needle: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if std::fs::read(&p)
                .unwrap()
                .windows(needle.len())
                .any(|w| w == needle)
            {
                out.push(p.display().to_string());
            }
        }
    }
    out
}

fn segment_layers() -> [WitnessLayer; 2] {
    [WitnessLayer::VectorSegments, WitnessLayer::TextSegments]
}

/// T-ERASE-SEG-1 und T-SCAN-1 (Segmentschichten).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_document_purges_vector_and_text_segments() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let applier = Arc::new(DeltaApplier::default());
    let store = LsmStorage::open_with_applier(cfg.clone(), applier.clone())
        .await
        .unwrap();
    setup(&store).await;
    put_chunks(&store, 0, VICTIM).await;
    put_canary(&store).await;
    store.force_flush().await.unwrap();
    put_chunks(&store, VICTIM + 1, 10).await;
    store.force_flush().await.unwrap();
    assert!(
        files_containing(dir.path(), CANARY.as_bytes())
            .iter()
            .any(|f| f.ends_with(".csg")),
        "Vorbedingung: Canary-Term liegt in einem Text-Segment"
    );

    let kernel = store.erasure_kernel();
    let id = ErasureId([0x06; 16]);
    let (req, scope) = victim_scope(id);
    let clock = SystemClock::new();
    let ctx = RequestContext::new(TenantId::SYSTEM, TxId(99));
    let scanners = kernel.store_scanners();
    for s in &scanners {
        if segment_layers().contains(&s.layer()) {
            let w = s
                .scan(&ctx, &scope, ScanTechnique::Structural, &clock)
                .unwrap();
            assert!(
                w.remaining() > 0,
                "T-SCAN-1: {} muss den Rest sehen",
                w.layer()
            );
        }
    }

    kernel.accept(&req, &scope).await.unwrap();
    kernel.publish_gate(id).await.unwrap();
    drive_purge(&store, id).await;

    let witnesses: Vec<_> = kernel
        .store_scanners()
        .into_iter()
        .map(|s| {
            let w = s
                .scan(&ctx, &scope, ScanTechnique::Structural, &clock)
                .unwrap();
            assert_eq!(w.remaining(), 0, "Rest in {} nach Purge", w.layer());
            w
        })
        .collect();
    let layers: Vec<_> = witnesses.iter().map(|w| w.layer()).collect();
    for l in segment_layers() {
        assert!(layers.contains(&l.as_str()), "Nachweis für {l:?} fehlt");
    }
    let seal = kernel.seal(id, &witnesses).await.unwrap();
    assert!(seal.guarantee.purged);
    kernel.complete(id).await.unwrap();
    drop((kernel, scanners));
    store.close().await.unwrap();
    drop(store);

    let hits = files_containing(dir.path(), CANARY.as_bytes());
    assert!(hits.is_empty(), "Canary nach Purged in {hits:?}");

    // Sichten nach Reopen: Opfer ohne Nutzdaten, Nachbar unverändert.
    let applier = Arc::new(DeltaApplier::default());
    let store = LsmStorage::open_with_applier(cfg, applier.clone())
        .await
        .unwrap();
    let seq = *applier.applied.lock().unwrap();
    let full = applier.freeze_at(CommitSeq::from_wire(seq)).unwrap();
    store.close().await.unwrap();
    let col = full.collections.first().unwrap();
    assert!(
        col.vectors
            .iter()
            .all(|(s, _, v)| *s != ChunkSlot(VICTIM) || v.is_empty()),
        "Opfer-Vektor nach Reopen sichtbar"
    );
    assert!(col.text_postings.iter().all(|(t, _)| t != CANARY));
    let neighbor = col
        .vectors
        .iter()
        .find(|(s, _, _)| *s == ChunkSlot(VICTIM + 1))
        .expect("Nachbar-Vektor fehlt");
    assert_eq!(
        neighbor.2.first().copied(),
        Some(((VICTIM + 1) * DIM) as f32)
    );
}
