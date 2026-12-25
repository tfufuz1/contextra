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
pub(crate) const VICTIM: u32 = 20;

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

pub(crate) async fn drive_purge(storage: &LsmStorage, id: ErasureId) {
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

pub(crate) fn victim_scope(id: ErasureId) -> (EraseRequest, ResolvedScope) {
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
            } else if contextra_testkit::canary::read_file(&p)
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

/// F1 (`B-594`): Verschlüsselte Text-Segmente tragen den Analyzer-Fingerabdruck im Kopf. Das
/// Neuschreiben im selben Prozess muss sie lesen können, mit und ohne Vektoren.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_purges_encrypted_text_segments_with_analyzer_fingerprint() {
    for with_vectors in [true, false] {
        let dir = tempdir().unwrap();
        let cfg = LsmConfig {
            path: dir.path().to_path_buf(),
            encryption_passphrase: Some(Arc::new(contextra_crypto::SecretString::new(
                "f1-passphrase".into(),
            ))),
            ..Default::default()
        };
        let mut applier = DeltaApplier::default();
        applier.analyzer_fp = Some(0x1234_5678_9abc_def0);
        let applier = Arc::new(applier);
        crate::bestand::uebernommen(cfg.clone()).await;
        let store = LsmStorage::open_with_applier(cfg, applier).await.unwrap();
        setup(&store).await;
        put_chunks(&store, 0, VICTIM).await;
        if with_vectors {
            put_canary(&store).await;
        } else {
            let o = store
                .submit_commit(CommitRequest::SubmitBatch {
                    ops: vec![StagedOp::PutChunk {
                        tenant: TenantId::SYSTEM,
                        col: CatalogColId(1),
                        record_bytes: Bytes::from(format!("{CANARY} geheim")),
                        vector: None,
                    }],
                })
                .await;
            assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
        }
        put_chunks(&store, VICTIM + 1, 5).await;
        store.force_flush().await.unwrap();

        let kernel = store.erasure_kernel();
        let id = ErasureId([0xf1; 16]);
        let (req, scope) = victim_scope(id);
        kernel.accept(&req, &scope).await.unwrap();
        kernel.publish_gate(id).await.unwrap();
        drive_purge(&store, id).await;
        drop(kernel);
        store.close().await.unwrap();
    }
}

// ---------------------------------------------------------------------------
// WPS-06 Crash-Matrix: Neuschreiben → Manifest → Unlink → `sync_dir`, ENOSPC.
// ---------------------------------------------------------------------------

use contextra_ports::vfs::{Vfs, VfsFile, VfsOpenOptions};
use contextra_store::{RealFs, StoreEnv, StoreIo};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::Mutex;

/// Fehlerstelle im G3-Neuschreiben (fail-stop, danach Crash per `drop` ohne `close`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum SegFault {
    Off = 0,
    /// `write_atomic` der Ersatzdatei meldet ENOSPC.
    NoSpaceOnRewrite = 1,
    /// Ersatzdateien liegen vor, der Manifest-Append scheitert.
    BeforeManifest = 2,
    /// Manifest ist durabel, das Löschen der alten Segmente scheitert.
    BeforeUnlink = 3,
    /// Alte Segmente sind gelöscht, `sync_dir` danach scheitert.
    BeforeSyncDir = 4,
    /// Q2: Purge-Flush (Phase 3) hat Segmente geschrieben, der Manifest-Append scheitert.
    PurgeFlushBeforeManifest = 5,
    /// Q2: Manifest des Purge-Flushs ist durabel, das folgende `sync_dir` scheitert.
    PurgeFlushBeforeSyncDir = 6,
    /// Die Quarantäne-Entsorgung in `seal` entfernt die Datei, `sync_dir` scheitert.
    QuarantineSyncDir = 7,
}

/// Segment eines normalen bzw. Purge-Flushs (kein G3-Ersatz).
fn is_flush_segment(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.ends_with(".csg") && !n.contains("-x"))
}

fn is_rewrite(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.ends_with(".csg") && n.contains("-x"))
}

fn injected(kind: std::io::ErrorKind, what: &str) -> contextra_types::ContextraError {
    contextra_types::ContextraError::Io(std::io::Error::new(kind, format!("injected: {what}")))
}

/// RealFs mit Fehlerstellen, die erst nach der ersten Ersatzdatei scharf werden.
#[derive(Default)]
struct SegFaultVfs {
    inner: RealFs,
    fault: AtomicU8,
    /// Eine Ersatzdatei wurde geschrieben (bzw. ihr Schreiben versucht).
    rewrite_seen: Arc<AtomicBool>,
    /// Ein altes Segment wurde gelöscht.
    unlinked: AtomicBool,
    /// Die Fehlerstelle wurde erreicht.
    hit: Arc<AtomicBool>,
    /// Gelesene Segmentdateien und Zahl der geschriebenen Ersatzdateien.
    reads: Mutex<Vec<PathBuf>>,
    rewrites: AtomicUsize,
}

impl SegFaultVfs {
    fn fault(&self) -> u8 {
        self.fault.load(Ordering::SeqCst)
    }
    fn arm(&self, f: SegFault) {
        self.rewrite_seen.store(false, Ordering::SeqCst);
        self.unlinked.store(false, Ordering::SeqCst);
        self.hit.store(false, Ordering::SeqCst);
        self.fault.store(f as u8, Ordering::SeqCst);
    }
    fn after_rewrite(&self, f: SegFault) -> bool {
        self.fault() == f as u8 && self.rewrite_seen.load(Ordering::SeqCst)
    }
}

struct FailingManifest {
    inner: Box<dyn VfsFile>,
    fail: Arc<AtomicBool>,
    hit: Arc<AtomicBool>,
}

impl FailingManifest {
    fn check(&self) -> std::io::Result<()> {
        if self.fail.load(Ordering::SeqCst) {
            self.hit.store(true, Ordering::SeqCst);
            return Err(std::io::Error::other("injected: manifest append"));
        }
        Ok(())
    }
}

impl VfsFile for FailingManifest {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize> {
        self.inner.read_at(buf, offset)
    }
    fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize> {
        self.check()?;
        self.inner.write_at(buf, offset)
    }
    fn set_len(&self, len: u64) -> std::io::Result<()> {
        self.inner.set_len(len)
    }
    fn len(&self) -> std::io::Result<u64> {
        self.inner.len()
    }
    fn sync_data(&self) -> std::io::Result<()> {
        self.check()?;
        self.inner.sync_data()
    }
    fn sync_all(&self) -> std::io::Result<()> {
        self.check()?;
        self.inner.sync_all()
    }
}

/// Teilt „Manifest scharf“ mit den geöffneten Manifest-Handles.
struct SharedVfs {
    vfs: SegFaultVfs,
    manifest_fail: Arc<AtomicBool>,
}

impl Vfs for SharedVfs {
    fn open(
        &self,
        path: &Path,
        opts: &VfsOpenOptions,
    ) -> contextra_types::Result<Box<dyn VfsFile>> {
        let file = self.vfs.inner.open(path, opts)?;
        if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.contains("MANIFEST"))
        {
            return Ok(Box::new(FailingManifest {
                inner: file,
                fail: Arc::clone(&self.manifest_fail),
                hit: Arc::clone(&self.vfs.hit),
            }));
        }
        Ok(file)
    }
    fn read(&self, path: &Path) -> contextra_types::Result<Vec<u8>> {
        if path.extension().is_some_and(|e| e == "csg") {
            self.vfs.reads.lock().unwrap().push(path.to_path_buf());
        }
        self.vfs.inner.read(path)
    }
    fn write_atomic(&self, path: &Path, data: &[u8]) -> contextra_types::Result<()> {
        if is_flush_segment(path)
            && matches!(
                self.vfs.fault(),
                f if f == SegFault::PurgeFlushBeforeManifest as u8
                    || f == SegFault::PurgeFlushBeforeSyncDir as u8
            )
        {
            self.vfs.rewrite_seen.store(true, Ordering::SeqCst);
            if self.vfs.fault() == SegFault::PurgeFlushBeforeManifest as u8 {
                self.manifest_fail.store(true, Ordering::SeqCst);
            }
        }
        if is_rewrite(path) {
            self.vfs.rewrites.fetch_add(1, Ordering::SeqCst);
            self.vfs.rewrite_seen.store(true, Ordering::SeqCst);
            if self.vfs.fault() == SegFault::NoSpaceOnRewrite as u8 {
                self.vfs.hit.store(true, Ordering::SeqCst);
                return Err(injected(std::io::ErrorKind::StorageFull, "rewrite ENOSPC"));
            }
            if self.vfs.fault() == SegFault::BeforeManifest as u8 {
                self.manifest_fail.store(true, Ordering::SeqCst);
            }
        }
        self.vfs.inner.write_atomic(path, data)
    }
    fn create_dir_all(&self, path: &Path) -> contextra_types::Result<()> {
        self.vfs.inner.create_dir_all(path)
    }
    fn remove_file(&self, path: &Path) -> contextra_types::Result<()> {
        if path.extension().is_some_and(|e| e == "csg") {
            if self.vfs.after_rewrite(SegFault::BeforeUnlink) {
                self.vfs.hit.store(true, Ordering::SeqCst);
                return Err(injected(std::io::ErrorKind::Other, "unlink old segment"));
            }
            self.vfs.unlinked.store(true, Ordering::SeqCst);
        }
        self.vfs.inner.remove_file(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> contextra_types::Result<()> {
        self.vfs.inner.rename(from, to)
    }
    fn read_dir(&self, path: &Path) -> contextra_types::Result<Vec<PathBuf>> {
        self.vfs.inner.read_dir(path)
    }
    fn exists(&self, path: &Path) -> contextra_types::Result<bool> {
        self.vfs.inner.exists(path)
    }
    fn len(&self, path: &Path) -> contextra_types::Result<u64> {
        self.vfs.inner.len(path)
    }
    fn set_readonly(&self, path: &Path) -> contextra_types::Result<()> {
        self.vfs.inner.set_readonly(path)
    }
    fn list_dir(&self, path: &Path) -> contextra_types::Result<Vec<String>> {
        self.vfs.inner.list_dir(path)
    }
    fn sync_dir(&self, path: &Path) -> contextra_types::Result<()> {
        if self.vfs.fault() == SegFault::QuarantineSyncDir as u8
            && path.ends_with("wal.quarantine")
            && !self.vfs.hit.swap(true, Ordering::SeqCst)
        {
            return Err(injected(std::io::ErrorKind::Other, "sync_dir quarantine"));
        }
        if self.vfs.after_rewrite(SegFault::PurgeFlushBeforeSyncDir) {
            self.vfs.hit.store(true, Ordering::SeqCst);
            return Err(injected(
                std::io::ErrorKind::Other,
                "sync_dir after purge flush",
            ));
        }
        if self.vfs.after_rewrite(SegFault::BeforeSyncDir)
            && self.vfs.unlinked.load(Ordering::SeqCst)
        {
            self.vfs.hit.store(true, Ordering::SeqCst);
            return Err(injected(std::io::ErrorKind::Other, "sync_dir after unlink"));
        }
        self.vfs.inner.sync_dir(path)
    }
}

/// Wie [`drive_purge`], liefert aber den ersten Fehler statt zu paniken.
async fn try_purge(storage: &LsmStorage, id: ErasureId) -> Result<(), ErasureError> {
    let kernel = storage.erasure_kernel();
    let reader = kernel.privileged_reader(id)?;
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
        let out = kernel.purge_store(id, &cx).await?;
        if out.progress.cursor.is_none() {
            return Ok(());
        }
        cursor = out.progress.cursor;
    }
}

async fn run_seg_crash_case(fault: SegFault) {
    let dir = tempdir().unwrap();
    let shared = Arc::new(SharedVfs {
        vfs: SegFaultVfs::default(),
        manifest_fail: Arc::default(),
    });
    let clock = Arc::new(contextra_testkit::ManualClock::new(
        1_700_000_000_000_000_000,
    ));
    let mut env = StoreEnv::with_io(StoreIo::new(Arc::clone(&shared) as Arc<dyn Vfs>));
    env.clock = Arc::clone(&clock) as Arc<dyn contextra_ports::Clock>;
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        env,
        ..Default::default()
    };
    let store = LsmStorage::open_with_applier(cfg.clone(), Arc::new(DeltaApplier::default()))
        .await
        .unwrap();
    setup(&store).await;
    put_chunks(&store, 0, VICTIM).await;
    put_canary(&store).await;
    store.force_flush().await.unwrap();
    put_chunks(&store, VICTIM + 1, 10).await;
    store.force_flush().await.unwrap();

    let kernel = store.erasure_kernel();
    let id = ErasureId([0x16; 16]);
    let (req, scope) = victim_scope(id);
    kernel.accept(&req, &scope).await.unwrap();
    kernel.publish_gate(id).await.unwrap();

    shared.vfs.arm(fault);
    let res = try_purge(&store, id).await;
    assert!(
        shared.vfs.hit.load(Ordering::SeqCst),
        "{fault:?}: Fehlerstelle nicht erreicht"
    );
    let err = res.expect_err("Purge muss am Fehler scheitern");
    if fault == SegFault::NoSpaceOnRewrite {
        assert!(
            matches!(err, ErasureError::InsufficientSpace { .. }),
            "ENOSPC muss als InsufficientSpace (Pending NoSpace) melden: {err:?}"
        );
    }
    let state = kernel.status(id).unwrap().state;
    assert!(
        !matches!(
            state,
            contextra_types::ErasureState::Sealed | contextra_types::ErasureState::Completed
        ),
        "{fault:?}: Job darf nach dem Fehler nicht versiegelt sein ({state:?})"
    );
    // Crash: drop ohne close.
    drop(kernel);
    drop(store);
    shared.vfs.arm(SegFault::Off);
    shared.manifest_fail.store(false, Ordering::SeqCst);

    let retention = cfg.quarantine_retention;
    let applier = Arc::new(DeltaApplier::default());
    let store = LsmStorage::open_with_applier(cfg, applier.clone())
        .await
        .unwrap();
    let kernel = store.erasure_kernel();
    let receipt = kernel.accept(&req, &scope).await.unwrap();
    assert!(receipt.existing);
    try_purge(&store, id).await.unwrap();
    let ctx = RequestContext::new(TenantId::SYSTEM, TxId(99));
    let witnesses: Vec<_> = kernel
        .store_scanners()
        .into_iter()
        .map(|s| {
            let w = s
                .scan(&ctx, &scope, ScanTechnique::Structural, clock.as_ref())
                .unwrap();
            assert_eq!(w.remaining(), 0, "{fault:?}: Rest in {}", w.layer());
            w
        })
        .collect();
    // B-521 (FB-05): Bei noch laufender Quarantäne-Retention blockiert `seal` bewusst
    // mit `Busy`; nach Ablauf der Frist (`ManualClock::advance`) gelingt `seal`.
    let seal = match kernel.seal(id, &witnesses).await {
        Ok(s) => s,
        Err(ErasureError::Busy { active }) if active > 0 => {
            clock.advance(retention.saturating_add(std::time::Duration::from_secs(1)));
            kernel.seal(id, &witnesses).await.unwrap()
        }
        Err(other) => panic!("unerwarteter Fehler bei seal: {other:?}"),
    };
    assert!(seal.guarantee.purged);
    kernel.complete(id).await.unwrap();

    // Sichten nach Reopen: Nachbar unverändert.
    let seq = *applier.applied.lock().unwrap();
    let full = applier.freeze_at(CommitSeq::from_wire(seq)).unwrap();
    let col = full.collections.first().unwrap();
    let neighbor = col
        .vectors
        .iter()
        .find(|(s, _, _)| *s == ChunkSlot(VICTIM + 1))
        .expect("Nachbar-Vektor fehlt");
    assert_eq!(
        neighbor.2.first().copied(),
        Some(((VICTIM + 1) * DIM) as f32)
    );
    drop(kernel);
    store.close().await.unwrap();
    drop(store);

    let hits = files_containing(dir.path(), CANARY.as_bytes());
    assert!(hits.is_empty(), "{fault:?}: Canary nach Purged in {hits:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seg_rewrite_enospc_is_pending_never_sealed() {
    run_seg_crash_case(SegFault::NoSpaceOnRewrite).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seg_crash_between_rewrite_and_manifest_resumes() {
    run_seg_crash_case(SegFault::BeforeManifest).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seg_crash_between_manifest_and_unlink_resumes() {
    run_seg_crash_case(SegFault::BeforeUnlink).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seg_crash_between_unlink_and_sync_dir_resumes() {
    run_seg_crash_case(SegFault::BeforeSyncDir).await;
}

/// WPS-06 Lease-Kopplung (`W-90`): Hält eine Sicherung ein Lease auf ein altes Segment,
/// bleibt die Löschung ausstehend und der Auftrag wird nicht versiegelt; nach Freigabe des
/// Leases läuft er durch und kein Canary-Byte bleibt zurück.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seg_lease_blocks_unlink_until_released() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let store = LsmStorage::open_with_applier(cfg, Arc::new(DeltaApplier::default()))
        .await
        .unwrap();
    setup(&store).await;
    put_chunks(&store, 0, VICTIM).await;
    put_canary(&store).await;
    store.force_flush().await.unwrap();

    // Sicherung hält alle aktuellen Segmentdateien.
    let held: Vec<PathBuf> = csg_files(dir.path())
        .keys()
        .map(|n| dir.path().join(n))
        .collect();
    assert!(!held.is_empty());
    let guard = store.file_leases().acquire(held);

    let kernel = store.erasure_kernel();
    let id = ErasureId([0x26; 16]);
    let (req, scope) = victim_scope(id);
    kernel.accept(&req, &scope).await.unwrap();
    kernel.publish_gate(id).await.unwrap();
    let err = try_purge(&store, id)
        .await
        .expect_err("Lease muss die Phase offen halten");
    // Seit `E-02` wird eine durch Leases offen gehaltene Datei als `PendingUnlink` gemeldet
    // und nicht mehr mit einem echten I/O-Fehler (`IoStage::Unlink`) vermischt.
    assert!(
        matches!(
            err,
            ErasureError::PendingUnlink { outstanding_files } if outstanding_files >= 1
        ),
        "{err:?}"
    );
    assert!(
        files_containing(dir.path(), CANARY.as_bytes())
            .iter()
            .any(|f| f.ends_with(".csg")),
        "geleaste Datei darf nicht gelöscht sein"
    );
    let clock = SystemClock::new();
    let ctx = RequestContext::new(TenantId::SYSTEM, TxId(99));
    let witnesses: Vec<_> = kernel
        .store_scanners()
        .into_iter()
        .map(|s| {
            s.scan(&ctx, &scope, ScanTechnique::Structural, &clock)
                .unwrap()
        })
        .collect();
    assert!(
        kernel.seal(id, &witnesses).await.is_err(),
        "seal muss bei ausstehender Löschung verweigern"
    );

    drop(guard);
    try_purge(&store, id).await.unwrap();
    let witnesses: Vec<_> = kernel
        .store_scanners()
        .into_iter()
        .map(|s| {
            s.scan(&ctx, &scope, ScanTechnique::Structural, &clock)
                .unwrap()
        })
        .collect();
    assert!(kernel.seal(id, &witnesses).await.unwrap().guarantee.purged);
    kernel.complete(id).await.unwrap();
    drop(kernel);
    store.close().await.unwrap();
    drop(store);
    let hits = files_containing(dir.path(), CANARY.as_bytes());
    assert!(hits.is_empty(), "Canary nach Purged in {hits:?}");
}

fn slot_scope(id: ErasureId, slot: u32, name: &str) -> (EraseRequest, ResolvedScope) {
    let key = contextra_store::record::record_key(
        TenantId::SYSTEM,
        CatalogColId(1),
        GenerationId(0),
        ChunkSlot(slot),
    );
    let target = EraseTarget::Document {
        tenant: TenantId::SYSTEM,
        collection: "delta".to_string(),
        key: name.to_string(),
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

fn segment_remaining(kernel: &dyn contextra_ports::ErasureKernel, scope: &ResolvedScope) -> u64 {
    let clock = SystemClock::new();
    let ctx = RequestContext::new(TenantId::SYSTEM, TxId(99));
    kernel
        .store_scanners()
        .into_iter()
        .filter(|s| segment_layers().contains(&s.layer()))
        .map(|s| {
            s.scan(&ctx, scope, ScanTechnique::Structural, &clock)
                .unwrap()
                .remaining()
        })
        .sum()
}

/// `D-99` Nr. 2: Ein Segment-Neuschreiben erledigt alle Jobs mit begonnenem Purge mit;
/// der spätere Lauf des mitbedienten Jobs schreibt keine Datei erneut. Ein nur gesperrter
/// (`Restricted`, abbrechbarer) Job wird nicht mitbedient.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seg_rewrite_bundles_jobs_with_started_purge() {
    let dir = tempdir().unwrap();
    let shared = Arc::new(SharedVfs {
        vfs: SegFaultVfs::default(),
        manifest_fail: Arc::default(),
    });
    let clock = Arc::new(contextra_testkit::ManualClock::new(
        1_700_000_000_000_000_000,
    ));
    let mut env = StoreEnv::with_io(StoreIo::new(Arc::clone(&shared) as Arc<dyn Vfs>));
    env.clock = Arc::clone(&clock) as Arc<dyn contextra_ports::Clock>;
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        env,
        ..Default::default()
    };
    let store = LsmStorage::open_with_applier(cfg, Arc::new(DeltaApplier::default()))
        .await
        .unwrap();
    setup(&store).await;
    put_chunks(&store, 0, VICTIM).await;
    put_canary(&store).await;
    store.force_flush().await.unwrap();
    put_chunks(&store, VICTIM + 1, 10).await;
    store.force_flush().await.unwrap();

    let kernel = store.erasure_kernel();
    let (req_a, scope_a) = slot_scope(ErasureId([0xA1; 16]), VICTIM, "a");
    let (req_b, scope_b) = slot_scope(ErasureId([0xB2; 16]), 3, "b");
    let (req_c, scope_c) = slot_scope(ErasureId([0xC3; 16]), VICTIM + 2, "c");
    for (req, scope) in [(&req_a, &scope_a), (&req_b, &scope_b), (&req_c, &scope_c)] {
        kernel.accept(req, scope).await.unwrap();
        kernel.publish_gate(req.id).await.unwrap();
    }

    // A beginnt den Purge und scheitert erst im Neuschreiben (ENOSPC): Phase `Erased`.
    shared.vfs.arm(SegFault::NoSpaceOnRewrite);
    assert!(try_purge(&store, req_a.id).await.is_err());
    shared.vfs.arm(SegFault::Off);
    assert!(segment_remaining(kernel.as_ref(), &scope_a) > 0);

    // B schreibt neu und nimmt A mit, nicht aber das nur gesperrte C.
    try_purge(&store, req_b.id).await.unwrap();
    assert_eq!(segment_remaining(kernel.as_ref(), &scope_b), 0);
    assert_eq!(
        segment_remaining(kernel.as_ref(), &scope_a),
        0,
        "A muss im Neuschreiben von B mitbedient sein"
    );
    assert!(
        segment_remaining(kernel.as_ref(), &scope_c) > 0,
        "Restricted-Job C darf nicht mitbedient werden"
    );

    // A danach: keine weitere Segmentdatei neu geschrieben.
    let before = csg_files(dir.path());
    shared.vfs.rewrite_seen.store(false, Ordering::SeqCst);
    try_purge(&store, req_a.id).await.unwrap();
    assert!(
        !shared.vfs.rewrite_seen.load(Ordering::SeqCst),
        "A hat erneut neu geschrieben"
    );
    assert_eq!(before, csg_files(dir.path()));
    drop(kernel);
    store.close().await.unwrap();
}

// ---------------------------------------------------------------------------
// Q2: Restore nach Purge (`I-STO-8`, §6.9).
// ---------------------------------------------------------------------------

/// Sichten ohne Nutzdaten von `victim` (Vektor, Postings, Länge); Sichtbarkeit bleibt.
fn strip_slot(
    mut v: contextra_ports::FrozenViews,
    victim: ChunkSlot,
) -> contextra_ports::FrozenViews {
    for c in &mut v.collections {
        c.vectors
            .retain(|(s, _, vals)| *s != victim && !vals.is_empty());
        for (_, list) in &mut c.text_postings {
            list.retain(|(s, _)| *s != victim);
        }
        c.text_postings.retain(|(_, list)| !list.is_empty());
        c.doc_lengths.retain(|(s, _)| *s != victim);
        c.hnsw_snapshot = None;
    }
    v
}

/// T-SEG-4: Nach `erase(…, Purged)` und Reopen sind die Sichten gleich dem Stand vor dem Purge
/// ohne die Nutzdaten des Opfers, einschließlich Commits nach dem Purge. Nie still unvollständig.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t_seg_4_restore_after_erase_equals_replay() {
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
    // Unflushter Rest vor dem Purge: landet im WAL, das der Purge-Flush abschneidet.
    put_chunks(&store, VICTIM + 11, 5).await;

    let kernel = store.erasure_kernel();
    let id = ErasureId([0x44; 16]);
    let (req, scope) = victim_scope(id);
    kernel.accept(&req, &scope).await.unwrap();
    kernel.publish_gate(id).await.unwrap();
    drive_purge(&store, id).await;
    let clock = SystemClock::new();
    let ctx = RequestContext::new(TenantId::SYSTEM, TxId(99));
    let witnesses: Vec<_> = kernel
        .store_scanners()
        .into_iter()
        .map(|s| {
            s.scan(&ctx, &scope, ScanTechnique::Structural, &clock)
                .unwrap()
        })
        .collect();
    kernel.seal(id, &witnesses).await.unwrap();
    kernel.complete(id).await.unwrap();
    drop(kernel);

    // Commit nach dem Purge, dann Absturz ohne `close` (kein abschließender Vollflush): Der
    // Stand bis zum Purge-Schnitt existiert nur noch in Segmenten, das WAL davor ist entfernt.
    put_chunks(&store, VICTIM + 16, 3).await;
    let seq = *applier.applied.lock().unwrap();
    let expected = strip_slot(
        applier.freeze_at(CommitSeq::from_wire(seq)).unwrap(),
        ChunkSlot(VICTIM),
    );
    drop(store);

    let reopened = Arc::new(DeltaApplier::default());
    let store = LsmStorage::open_with_applier(cfg, reopened.clone())
        .await
        .unwrap();
    assert!(
        store.open_report().segments_loaded > 0,
        "T-SEG-4: Restore aus Segmenten erwartet, nicht Replay ab 0"
    );
    let got_seq = *reopened.applied.lock().unwrap();
    assert_eq!(got_seq, seq, "T-SEG-4: applied_seq nach Reopen");
    let got = strip_slot(
        reopened.freeze_at(CommitSeq::from_wire(seq)).unwrap(),
        ChunkSlot(VICTIM),
    );
    store.close().await.unwrap();
    assert_eq!(got, expected, "T-SEG-4: Sichten nach Reopen ≠ Replay-Stand");
}

/// T-SEG-5 (`D-99`-Folge): Ein `Restricted`-Auftrag (Gate gesetzt, Purge nicht begonnen) bricht
/// durch Absturz ab, nachdem ein Flush den gesperrten Slot ohne Nutzdaten geschrieben hat. Nach
/// Reopen behält der Slot seinen Sichtbarkeitseintrag, der Auftrag sperrt weiter (`Gated` ist
/// gate-aktiv; `Gated → Failed` ist kein zulässiger Übergang), Nachbarn sind vollständig, und
/// der Auftrag lässt sich zu Ende führen.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t_seg_5_restricted_job_keeps_view_after_crash() {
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
    put_chunks(&store, VICTIM + 1, 5).await;

    let kernel = store.erasure_kernel();
    let id = ErasureId([0x55; 16]);
    let (req, scope) = victim_scope(id);
    kernel.accept(&req, &scope).await.unwrap();
    kernel.publish_gate(id).await.unwrap();
    drop(kernel);
    // Flush unter Sperre: Opfer ohne Nutzdaten (`D-99`), danach Absturz ohne Purge.
    store.force_flush().await.unwrap();
    let seq = *applier.applied.lock().unwrap();
    let before = applier.freeze_at(CommitSeq::from_wire(seq)).unwrap();
    let victim_vis = before
        .collections
        .first()
        .and_then(|c| {
            c.vis_entries
                .iter()
                .find(|(s, _, _)| *s == ChunkSlot(VICTIM))
        })
        .copied()
        .expect("Vorbedingung: Opfer hat einen vis-Eintrag");
    drop(store);

    let reopened = Arc::new(DeltaApplier::default());
    let store = LsmStorage::open_with_applier(cfg, reopened.clone())
        .await
        .unwrap();
    assert!(store.open_report().segments_loaded > 0, "T-SEG-5: Restore");
    let got = reopened.freeze_at(CommitSeq::from_wire(seq)).unwrap();
    let col = got.collections.first().unwrap();
    assert!(
        col.vis_entries.contains(&victim_vis),
        "T-SEG-5: Opfer verliert seinen vis-Eintrag"
    );
    assert_eq!(
        strip_slot(got.clone(), ChunkSlot(VICTIM)),
        strip_slot(before, ChunkSlot(VICTIM)),
        "T-SEG-5: Nachbarn nach Reopen unvollständig"
    );
    let kernel = store.erasure_kernel();
    let job = kernel
        .open_jobs()
        .into_iter()
        .find(|j| j.id == id)
        .expect("T-SEG-5: Auftrag nach Reopen verschwunden");
    assert!(
        job.state.gate_active(),
        "T-SEG-5: Sperre nach Reopen weg: {:?}",
        job.state
    );

    let key_of = |slot: u32| {
        contextra_store::record::record_key(
            TenantId::SYSTEM,
            CatalogColId(1),
            GenerationId(0),
            ChunkSlot(slot),
        )
    };
    assert!(
        !matches!(
            store.get_tracked(TxId(1), &key_of(VICTIM)).await,
            Ok(Some(_))
        ),
        "T-SEG-5: Opfer nach Reopen lesbar, Sperre fehlt"
    );
    assert!(
        matches!(
            store.get_tracked(TxId(1), &key_of(VICTIM + 1)).await,
            Ok(Some(_))
        ),
        "T-SEG-5: Nachbar nach Reopen nicht lesbar"
    );

    // Der abgebrochene Auftrag lässt sich fortsetzen und abschließen.
    drive_purge(&store, id).await;
    let clock = SystemClock::new();
    let ctx = RequestContext::new(TenantId::SYSTEM, TxId(99));
    let witnesses: Vec<_> = kernel
        .store_scanners()
        .into_iter()
        .map(|s| {
            s.scan(&ctx, &scope, ScanTechnique::Structural, &clock)
                .unwrap()
        })
        .collect();
    assert!(kernel.seal(id, &witnesses).await.unwrap().guarantee.purged);
    kernel.complete(id).await.unwrap();
    drop(kernel);
    store.close().await.unwrap();
    let hits = files_containing(dir.path(), CANARY.as_bytes());
    assert!(hits.is_empty(), "T-SEG-5: Canary nach Purged in {hits:?}");
}

/// Q2 Crash-Zeilen des Purge-Flushs: Absturz nach den Segmenten des WAL-Schnitts vor dem
/// Manifest bzw. nach dem Manifest vor `sync_dir`. Nach Reopen gleichen die Sichten dem
/// Replay-Stand ohne Opfer (keine Teil-Sichten), der Auftrag läuft zu Ende, kein Canary bleibt.
async fn run_purge_flush_crash_case(fault: SegFault) {
    let dir = tempdir().unwrap();
    let shared = Arc::new(SharedVfs {
        vfs: SegFaultVfs::default(),
        manifest_fail: Arc::default(),
    });
    let clock = Arc::new(contextra_testkit::ManualClock::new(
        1_700_000_000_000_000_000,
    ));
    let mut env = StoreEnv::with_io(StoreIo::new(Arc::clone(&shared) as Arc<dyn Vfs>));
    env.clock = Arc::clone(&clock) as Arc<dyn contextra_ports::Clock>;
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        env,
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
    // Unflushter Rest: Der Purge-Flush muss ihn als Segment-Delta schreiben.
    put_chunks(&store, VICTIM + 1, 10).await;
    let seq = *applier.applied.lock().unwrap();
    let expected = strip_slot(
        applier.freeze_at(CommitSeq::from_wire(seq)).unwrap(),
        ChunkSlot(VICTIM),
    );

    let kernel = store.erasure_kernel();
    let id = ErasureId([0x62; 16]);
    let (req, scope) = victim_scope(id);
    kernel.accept(&req, &scope).await.unwrap();
    kernel.publish_gate(id).await.unwrap();

    shared.vfs.arm(fault);
    let res = try_purge(&store, id).await;
    assert!(
        shared.vfs.hit.load(Ordering::SeqCst),
        "{fault:?}: Fehlerstelle nicht erreicht"
    );
    assert!(res.is_err(), "{fault:?}: Purge muss am Fehler scheitern");
    drop(kernel);
    drop(store);
    shared.vfs.arm(SegFault::Off);
    shared.manifest_fail.store(false, Ordering::SeqCst);

    // Eine SST-Waise des abgebrochenen Schnitts landet in `quarantine/` und blockiert `Sealed`
    // bis zum Fristablauf (`D-91`); Frist 0, damit der Test den Abschluss prüfen kann.
    let cfg = LsmConfig {
        quarantine_retention: std::time::Duration::ZERO,
        ..cfg
    };
    let reopened = Arc::new(DeltaApplier::default());
    let store = LsmStorage::open_with_applier(cfg, reopened.clone())
        .await
        .unwrap();
    assert_eq!(
        *reopened.applied.lock().unwrap(),
        seq,
        "{fault:?}: applied_seq"
    );
    let got = strip_slot(
        reopened.freeze_at(CommitSeq::from_wire(seq)).unwrap(),
        ChunkSlot(VICTIM),
    );
    assert_eq!(
        got, expected,
        "{fault:?}: Sichten nach Reopen ≠ Replay-Stand"
    );

    let kernel = store.erasure_kernel();
    assert!(kernel.accept(&req, &scope).await.unwrap().existing);
    try_purge(&store, id).await.unwrap();
    let clock = SystemClock::new();
    let ctx = RequestContext::new(TenantId::SYSTEM, TxId(99));
    let witnesses: Vec<_> = kernel
        .store_scanners()
        .into_iter()
        .map(|s| {
            let w = s
                .scan(&ctx, &scope, ScanTechnique::Structural, &clock)
                .unwrap();
            assert_eq!(w.remaining(), 0, "{fault:?}: Rest in {}", w.layer());
            w
        })
        .collect();
    assert!(kernel.seal(id, &witnesses).await.unwrap().guarantee.purged);
    kernel.complete(id).await.unwrap();
    drop(kernel);
    drop(store);

    // Zweiter Absturz nach Abschluss: Restore aus Segmenten bleibt vollständig.
    let again = Arc::new(DeltaApplier::default());
    let store = LsmStorage::open_with_applier(
        LsmConfig {
            path: dir.path().to_path_buf(),
            ..Default::default()
        },
        again.clone(),
    )
    .await
    .unwrap();
    let got = strip_slot(
        again.freeze_at(CommitSeq::from_wire(seq)).unwrap(),
        ChunkSlot(VICTIM),
    );
    assert_eq!(got, expected, "{fault:?}: Sichten nach zweitem Reopen");
    store.close().await.unwrap();
    drop(store);
    let hits = files_containing(dir.path(), CANARY.as_bytes());
    assert!(hits.is_empty(), "{fault:?}: Canary nach Purged in {hits:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn purge_flush_crash_after_segments_before_manifest() {
    run_purge_flush_crash_case(SegFault::PurgeFlushBeforeManifest).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn purge_flush_crash_after_manifest_before_sync_dir() {
    run_purge_flush_crash_case(SegFault::PurgeFlushBeforeSyncDir).await;
}

// ---------------------------------------------------------------------------
// F-04: Sammelauftrag und Quarantäne.
// ---------------------------------------------------------------------------

fn slots_scope(id: ErasureId, slots: std::ops::Range<u32>) -> (EraseRequest, ResolvedScope) {
    let (req, base) = victim_scope(id);
    let keys = slots
        .map(|s| {
            let key = contextra_store::record::record_key(
                TenantId::SYSTEM,
                CatalogColId(1),
                GenerationId(0),
                ChunkSlot(s),
            );
            (KeyPattern::Exact(key.to_vec()), Verdict::In)
        })
        .collect();
    let scope = ResolvedScope::new(
        id,
        TargetKind::Document,
        &req.target,
        KeyScope::new(keys).unwrap(),
        vec![],
        0,
    );
    drop(base);
    (req, scope)
}

fn shared_config(dir: &Path, shared: &Arc<SharedVfs>) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        env: StoreEnv::with_io(StoreIo::new(Arc::clone(shared) as Arc<dyn Vfs>)),
        ..Default::default()
    }
}

fn shared_vfs() -> Arc<SharedVfs> {
    Arc::new(SharedVfs {
        vfs: SegFaultVfs::default(),
        manifest_fail: Arc::default(),
    })
}

fn witnesses_clean(
    store: &LsmStorage,
    scope: &ResolvedScope,
) -> Vec<contextra_ports::scanner::LayerWitness> {
    let ctx = RequestContext::new(TenantId::SYSTEM, TxId(99));
    let clock = SystemClock::new();
    store
        .erasure_kernel()
        .store_scanners()
        .into_iter()
        .map(|s| {
            let w = s
                .scan(&ctx, scope, ScanTechnique::Structural, &clock)
                .unwrap();
            assert_eq!(w.remaining(), 0, "Rest in {}", w.layer());
            w
        })
        .collect()
}

/// Ein Auftrag über 1.100 Schlüssel schreibt jedes betroffene Segment genau einmal neu und
/// liest unbetroffene Segmente gar nicht erst.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_1100_keys_rewrites_each_affected_segment_once() {
    let dir = tempdir().unwrap();
    let shared = shared_vfs();
    let store = LsmStorage::open_with_applier(
        shared_config(dir.path(), &shared),
        Arc::new(DeltaApplier::default()),
    )
    .await
    .unwrap();
    setup(&store).await;
    put_chunks(&store, 0, 1200).await;
    store.force_flush().await.unwrap();
    let first = csg_files(dir.path());
    put_chunks(&store, 1200, 100).await;
    store.force_flush().await.unwrap();
    let unaffected: Vec<String> = csg_files(dir.path())
        .into_keys()
        .filter(|f| !first.contains_key(f) && !f.starts_with("vis-"))
        .collect();
    assert_eq!(unaffected.len(), 2, "{unaffected:?}");

    let kernel = store.erasure_kernel();
    let id = ErasureId([0x21; 16]);
    let (req, scope) = slots_scope(id, 0..1100);
    kernel.accept(&req, &scope).await.unwrap();
    kernel.publish_gate(id).await.unwrap();
    shared.vfs.reads.lock().unwrap().clear();
    try_purge(&store, id).await.unwrap();

    assert_eq!(shared.vfs.rewrites.load(Ordering::SeqCst), 2);
    let reads = shared.vfs.reads.lock().unwrap().clone();
    assert!(
        reads
            .iter()
            .all(|p| !unaffected.iter().any(|f| p.ends_with(f))),
        "unbetroffene Segmente gelesen: {reads:?}"
    );
    let witnesses = witnesses_clean(&store, &scope);
    assert!(kernel.seal(id, &witnesses).await.unwrap().guarantee.purged);
    // Zweiter Purge-Lauf wäre unzulässig; die Dateien bleiben bei genau zwei Neuschreibungen.
    assert_eq!(shared.vfs.rewrites.load(Ordering::SeqCst), 2);
    drop(kernel);
    store.close().await.unwrap();
}

/// Ein `Purged`-Auftrag hängt nicht an der Quarantänefrist: Nicht prüfbare Dateien und
/// Segmente mit Resten werden entsorgt, nachweislich unbetroffene bleiben. Ein
/// `sync_dir`-Fehler versiegelt nicht; nach Absturz gelingt der nächste Lauf.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seal_disposes_quarantine_files_that_may_hold_erased_data() {
    let dir = tempdir().unwrap();
    let shared = shared_vfs();
    let cfg = shared_config(dir.path(), &shared);
    let store = LsmStorage::open_with_applier(cfg.clone(), Arc::new(DeltaApplier::default()))
        .await
        .unwrap();
    setup(&store).await;
    put_chunks(&store, 0, VICTIM).await;
    put_canary(&store).await;
    store.force_flush().await.unwrap();
    let with_victim = csg_files(dir.path());
    put_chunks(&store, VICTIM + 1, 10).await;
    store.force_flush().await.unwrap();
    let residue = with_victim.keys().find(|f| f.starts_with("vec-")).unwrap();
    let clean = csg_files(dir.path())
        .into_keys()
        .find(|f| f.starts_with("vec-") && !with_victim.contains_key(f))
        .unwrap();

    let orphan = dir.path().join("orphan");
    std::fs::create_dir_all(&orphan).unwrap();
    let residue_copy = orphan.join(format!("g00000000000000000001-{residue}"));
    let clean_copy = orphan.join(format!("g00000000000000000001-{clean}"));
    std::fs::copy(dir.path().join(residue), &residue_copy).unwrap();
    std::fs::copy(dir.path().join(&clean), &clean_copy).unwrap();
    let mut opaque = Vec::new();
    for sub in ["wal.quarantine", "quarantine"] {
        std::fs::create_dir_all(dir.path().join(sub)).unwrap();
        let file = dir.path().join(sub).join("rest.bin");
        std::fs::write(&file, CANARY).unwrap();
        opaque.push(file);
    }

    let kernel = store.erasure_kernel();
    let id = ErasureId([0x22; 16]);
    let (req, scope) = victim_scope(id);
    kernel.accept(&req, &scope).await.unwrap();
    kernel.publish_gate(id).await.unwrap();
    try_purge(&store, id).await.unwrap();
    let witnesses = witnesses_clean(&store, &scope);

    shared.vfs.arm(SegFault::QuarantineSyncDir);
    let err = kernel.seal(id, &witnesses).await.unwrap_err();
    assert!(matches!(err, ErasureError::Io(_)), "{err:?}");
    assert!(shared.vfs.hit.load(Ordering::SeqCst));
    // Crash: drop ohne close.
    drop(kernel);
    drop(store);
    shared.vfs.arm(SegFault::Off);

    let store = LsmStorage::open_with_applier(cfg, Arc::new(DeltaApplier::default()))
        .await
        .unwrap();
    let kernel = store.erasure_kernel();
    try_purge(&store, id).await.unwrap();
    let witnesses = witnesses_clean(&store, &scope);
    let seal = kernel.seal(id, &witnesses).await.unwrap();
    assert!(seal.guarantee.purged);
    assert!(!residue_copy.exists(), "Segment mit Rest muss weg sein");
    assert!(opaque.iter().all(|f| !f.exists()), "{opaque:?}");
    assert!(clean_copy.exists(), "unbetroffenes Segment bleibt");
    drop(kernel);
    store.close().await.unwrap();
    assert!(files_containing(dir.path(), CANARY.as_bytes()).is_empty());
}
