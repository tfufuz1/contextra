//! `SPEC §9.2.1` `L-2`/`L-3` (mit `L-1`): Nach einem Stromausfall an jeder Schreib- und
//! Entfernungsstelle der Löschkette ist der Auftrag fortsetzbar, und am Ende trägt keine Datei
//! mehr einen Rest, weder dauerhaft noch im Seitencache. Verschlüsselt und unverschlüsselt.

use crate::delta_applier::{put_chunks, setup, DeltaApplier, DIM};
use crate::fsync_sites::Disk;
use bytes::Bytes;
use contextra_ports::clock::SystemClock;
use contextra_ports::erasure::{
    Cancel, EraseRequest, EraseTarget, ErasureError, ErasurePolicy, ErasureReason, ErasureState,
    IoBudget, IoClass, KeyPattern, KeyScope, LayerProgress, PressureHint, ProgressSink, PurgeCx,
    ResolvedScope, TargetKind, Verdict,
};
use contextra_ports::scanner::{ScanTechnique, WitnessLayer};
use contextra_ports::{
    BoxFuture, CatalogColId, CommitOutcome, CommitRequest, ErasureId, RequestContext, StagedOp,
    StorageEngine,
};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_testkit::crash_vfs::CrashPolicy;
use contextra_types::{ChunkSlot, GenerationId, TenantId, TxId};
use std::sync::Arc;

const NEEDLE: &[u8] = b"zzcanaryterm4711";
const VICTIM: u32 = 6;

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

fn victim_key() -> Vec<u8> {
    contextra_store::record::record_key(
        TenantId::SYSTEM,
        CatalogColId(1),
        GenerationId(0),
        ChunkSlot(VICTIM),
    )
    .to_vec()
}

fn order() -> (EraseRequest, ResolvedScope) {
    let id = ErasureId([0x92; 16]);
    let target = EraseTarget::Document {
        tenant: TenantId::SYSTEM,
        collection: "delta".to_string(),
        key: "victim".to_string(),
    };
    let scope = ResolvedScope::new(
        id,
        TargetKind::Document,
        &target,
        KeyScope::new(vec![(KeyPattern::Exact(victim_key()), Verdict::In)]).expect("scope"),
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

fn config(disk: &Disk, encrypted: bool) -> LsmConfig {
    LsmConfig {
        encryption_passphrase: encrypted
            .then(|| Arc::new(contextra_crypto::SecretString::new("l2-passphrase".into()))),
        ..disk.cfg()
    }
}

async fn open(disk: &Disk, encrypted: bool) -> Result<LsmStorage, contextra_types::ContextraError> {
    LsmStorage::open_with_applier(config(disk, encrypted), Arc::new(DeltaApplier::default())).await
}

/// Dateien, die `NEEDLE` tragen: im Seitencache oder dauerhaft.
fn residue(disk: &Disk) -> Vec<String> {
    let holds = |b: &[u8]| b.windows(NEEDLE.len()).any(|w| w == NEEDLE);
    disk.vfs
        .inner
        .snapshot_tree()
        .files
        .iter()
        .filter(|(_, f)| {
            f.volatile.as_deref().is_some_and(holds) || f.durable.as_deref().is_some_and(holds)
        })
        .map(|(path, _)| path.display().to_string())
        .collect()
}

/// Opfer in Tabelle und Segment, dazu eine ältere Fassung davor und Nachbarn danach im WAL.
async fn filled(disk: &Disk, encrypted: bool) -> LsmStorage {
    let store = open(disk, encrypted).await.expect("open");
    setup(&store).await;
    put_chunks(&store, 0, VICTIM).await;
    let out = store
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![StagedOp::PutChunk {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                record_bytes: Bytes::from_static(b"zzcanaryterm4711 geheim"),
                vector: Some((DIM, vec![4711.0; DIM as usize])),
            }],
        })
        .await;
    assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    store.force_flush().await.expect("flush");
    put_chunks(&store, VICTIM + 1, 3).await;
    store
}

/// Führt den Auftrag von seinem jetzigen Stand bis `Completed`.
async fn erase(store: &LsmStorage) -> Result<(), ErasureError> {
    let kernel = store.erasure_kernel();
    let (req, scope) = order();
    kernel.accept(&req, &scope).await?;
    let state = kernel.status(req.id).map(|s| s.state);
    // Nach dem Neustart steht der Auftrag irgendwo in der Kette: nur die offenen Schritte.
    if matches!(
        state,
        None | Some(
            ErasureState::Requested
                | ErasureState::Planned
                | ErasureState::Gating
                | ErasureState::Failed { gated: false, .. }
        )
    ) {
        kernel.publish_gate(req.id).await?;
    }
    if state == Some(ErasureState::Sealed) {
        return kernel.complete(req.id).await;
    }
    let reader = kernel.privileged_reader(req.id)?;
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
            budget: &FreeBudget,
            cursor: cursor.take(),
            reader: reader.as_ref(),
            progress: &progress,
            max_units: 4,
        };
        let out = kernel.purge_store(req.id, &cx).await?;
        if out.progress.cursor.is_none() {
            break;
        }
        cursor = out.progress.cursor;
    }
    let ctx = RequestContext::new(TenantId::SYSTEM, TxId(99));
    let mut witnesses = Vec::new();
    for scanner in kernel.store_scanners() {
        witnesses.push(
            scanner
                .scan(&ctx, &scope, ScanTechnique::Structural, &clock)
                .map_err(|e| ErasureError::Io(format!("scan: {e}")))?,
        );
    }
    kernel.seal(req.id, &witnesses).await?;
    kernel.complete(req.id).await
}

/// Ob der Auftrag bereits abgeschlossen ist: Dann weist der Kern jeden weiteren Schritt ab.
fn completed(store: &LsmStorage) -> bool {
    matches!(
        store.erasure_kernel().status(order().0.id).map(|s| s.state),
        Some(ErasureState::Completed)
    )
}

async fn sweep(encrypted: bool) {
    let ops = {
        let disk = Disk::new();
        let store = filled(&disk, encrypted).await;
        if !encrypted {
            let before = residue(&disk);
            for suffix in [".sst", ".csg"] {
                assert!(
                    before.iter().any(|f| f.ends_with(suffix)),
                    "Positivkontrolle {suffix}: {before:?}"
                );
            }
        }
        let start = disk.vfs.inner.op_count();
        erase(&store).await.expect("erase");
        let ops = disk.vfs.inner.op_count() - start;
        store.close().await.expect("close");
        assert_eq!(residue(&disk), Vec::<String>::new(), "ohne Absturz");
        ops
    };
    assert!(ops > 10, "Vorbedingung: {ops} Operationen");

    let mut interrupted = 0u64;
    for at in 0..=ops {
        for policy in [CrashPolicy::DropUnsynced, CrashPolicy::PartialNamespace] {
            let case = format!("verschlüsselt {encrypted}, Op {at}/{ops}, {policy:?}");
            let mut disk = Disk::seeded(at);
            let store = filled(&disk, encrypted).await;
            let start = disk.vfs.inner.op_count();
            disk.vfs.inner.crash_after(start + at);
            let first = erase(&store).await;
            interrupted += u64::from(first.is_err());
            let after = disk.vfs.inner.restart(policy.clone());
            disk.vfs.inner.crash_after(0);
            drop(store);
            disk.vfs.inner = after;

            let store = open(&disk, encrypted)
                .await
                .unwrap_or_else(|e| panic!("{case}, {first:?}: Öffnen: {e}"));
            if !completed(&store) {
                erase(&store)
                    .await
                    .unwrap_or_else(|e| panic!("{case}, {first:?}: Fortsetzen: {e}"));
            }
            assert_eq!(store.get(&victim_key()).await.expect("get"), None, "{case}");
            store.close().await.expect("close");
            assert_eq!(residue(&disk), Vec::<String>::new(), "{case}");
        }
    }
    assert!(interrupted > ops, "Absturz traf zu selten: {interrupted}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crash_at_every_step_of_purge_leaves_no_residue() {
    sweep(false).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crash_at_every_step_of_encrypted_purge_stays_resumable() {
    sweep(true).await;
}
