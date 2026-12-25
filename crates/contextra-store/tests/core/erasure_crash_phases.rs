//! WP-E0 Nr. 5 (`D-34` Rev. 6, SPEC §5 Abs. 2): Crash je Purge-Phase.
//!
//! Für jede Phase der Löschkette (`Planned` → `Gated` → `Purging` (Tick / Fault vor bzw. nach
//! dem `rename` der Ersatz-SSTable) → nach Purge → `Sealed`) wird der Prozess-Crash durch
//! `drop` ohne `close()` simuliert und die Datenbank neu geöffnet. Nach jedem Neustart gilt:
//!
//! * ab `Gated` ist kein Opfer-Schlüssel lesbar („nie halb sichtbar“), der Nachbar-Tenant
//!   (`t:70:` vs. `t:7:`, Präfix-Falle) bleibt bit-identisch;
//! * `erase` lässt sich fortsetzen und erreicht `Sealed`/`Completed`;
//! * am Ende liegen die Canary-Bytes in keiner Datei des Datenverzeichnisses (rekursiv).

use crate::manifest_v3::ManifestFile;
use bytes::Bytes;
use contextra_ports::clock::SystemClock;
use contextra_ports::erasure::{
    Cancel, EraseRequest, EraseTarget, IoBudget, IoClass, KeyPattern, KeyScope, PressureHint,
    ProgressSink, PurgeCx, ResolvedScope, Verdict,
};
use contextra_ports::scanner::ScanTechnique;
use contextra_ports::vfs::{Vfs, VfsFile, VfsOpenOptions};
use contextra_ports::{BoxFuture, StorageEngine};
use contextra_store::sstable::{BlockCache, SstableReader};
use contextra_store::tenant_codec::TenantKeyCodec;
use contextra_store::{LsmConfig, LsmStorage, RealFs, StoreIo};
use contextra_types::{
    CollectionId, ContextraError, DocId, ErasureError, ErasureId, ErasurePolicy, ErasureReason,
    ErasureState, LayerProgress, RequestContext, Result, TargetKind, TenantId, TxId,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tempfile::{tempdir, TempDir};

const CANARY: &[u8] = b"CRASH_PHASE_CANARY_7f3e9a_SECRET";
const NEIGHBOR_VALUE: &[u8] = b"neighbor_intact_value";

struct NoCancel;
impl Cancel for NoCancel {
    fn is_cancelled(&self) -> bool {
        false
    }
    fn cancelled(&self) -> BoxFuture<'_, ()> {
        Box::pin(std::future::pending())
    }
}

struct Unlimited;
impl IoBudget for Unlimited {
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

struct KernelProgress<'a> {
    kernel: &'a dyn contextra_ports::ErasureKernel,
    id: ErasureId,
}
impl ProgressSink for KernelProgress<'_> {
    fn record<'a>(
        &'a self,
        layer: &'a contextra_ports::scanner::WitnessLayer,
        p: &'a LayerProgress,
    ) -> BoxFuture<'a, std::result::Result<(), ErasureError>> {
        self.kernel.record_layer(self.id, layer, p)
    }
}

/// Fault-Stellen innerhalb der Erase-Compaction (fail-stop, danach „Crash“ per `drop`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PurgeFault {
    /// Das Umbenennen der fertigen Ersatz-SSTable scheitert: Sie entsteht nie.
    BeforeEraseSstRename,
    /// Ersatz-SSTable ist umbenannt, lässt sich aber nicht öffnen: verwaiste Ersatzdatei, das
    /// `MANIFEST` nennt weiter die alte SSTable.
    AfterEraseSstRename,
}

/// RealFs-Wrapper mit schaltbaren Fault-Stellen für die Erase-Compaction.
struct PhaseFaultVfs {
    inner: RealFs,
    fail_erase_rename: AtomicBool,
    fail_erase_open: AtomicBool,
    /// Seit `arm` entstandene SSTables.
    renamed: std::sync::Mutex<Vec<PathBuf>>,
    /// Abbruch-Tests: Haltepunkte beim `write_atomic` der Pending-Delete-Liste bzw.
    /// beim `sync` des MANIFEST.
    pending_list: Arc<Hold>,
    manifest_sync: Arc<Hold>,
    /// MANIFEST-Abbild im Moment jeder SSTable-Löschung: (Dateiname, Manifest-Bytes).
    removals: std::sync::Mutex<Vec<(PathBuf, Vec<u8>)>>,
}

#[derive(Default)]
struct Hold {
    armed: AtomicBool,
    reached: AtomicBool,
    /// So viele Aufrufe laufen noch durch, bevor angehalten wird.
    skip: std::sync::atomic::AtomicUsize,
    /// `sync` meldet einen Fehler; die geschriebenen Bytes bleiben in der Datei.
    fail: AtomicBool,
}

impl Hold {
    fn injected_sync_error(&self) -> std::io::Result<()> {
        if self.fail.load(Ordering::SeqCst) {
            return Err(std::io::Error::other("injected fsync failure"));
        }
        Ok(())
    }

    fn pause(&self) {
        if self.armed.load(Ordering::SeqCst) {
            if self
                .skip
                .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
                .is_ok()
            {
                return;
            }
            self.reached.store(true, Ordering::SeqCst);
            while self.armed.load(Ordering::SeqCst) {
                std::thread::yield_now();
            }
        }
    }
}

struct HoldingManifest {
    inner: Box<dyn VfsFile>,
    hold: Arc<Hold>,
}

impl VfsFile for HoldingManifest {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize> {
        self.inner.read_at(buf, offset)
    }
    fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize> {
        self.inner.write_at(buf, offset)
    }
    fn set_len(&self, len: u64) -> std::io::Result<()> {
        self.inner.set_len(len)
    }
    fn len(&self) -> std::io::Result<u64> {
        self.inner.len()
    }
    fn sync_data(&self) -> std::io::Result<()> {
        self.hold.pause();
        self.hold.injected_sync_error()?;
        self.inner.sync_data()
    }
    fn sync_all(&self) -> std::io::Result<()> {
        self.hold.pause();
        self.hold.injected_sync_error()?;
        self.inner.sync_all()
    }
}

impl PhaseFaultVfs {
    fn new() -> Self {
        Self {
            inner: RealFs,
            fail_erase_rename: AtomicBool::new(false),
            fail_erase_open: AtomicBool::new(false),
            renamed: Default::default(),
            pending_list: Arc::default(),
            manifest_sync: Arc::default(),
            removals: Default::default(),
        }
    }

    fn arm(&self, fault: PurgeFault) {
        match fault {
            PurgeFault::BeforeEraseSstRename => {
                self.fail_erase_rename.store(true, Ordering::SeqCst)
            }
            PurgeFault::AfterEraseSstRename => self.fail_erase_open.store(true, Ordering::SeqCst),
        }
    }

    fn disarm(&self) {
        self.fail_erase_rename.store(false, Ordering::SeqCst);
        self.fail_erase_open.store(false, Ordering::SeqCst);
        self.renamed.lock().unwrap().clear();
    }

    fn is_sst(path: &Path) -> bool {
        path.extension().is_some_and(|e| e == "sst")
    }

    fn injected(what: &str) -> ContextraError {
        ContextraError::Io(std::io::Error::other(format!("injected crash: {what}")))
    }
}

impl Vfs for PhaseFaultVfs {
    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        if !opts.write && self.renamed.lock().unwrap().iter().any(|p| p == path) {
            return Err(Self::injected("open erase sst"));
        }
        let file = self.inner.open(path, opts)?;
        // Geschrieben wird eine Temp-Datei, die danach `MANIFEST` heißt.
        let name = path.file_name().and_then(|n| n.to_str());
        if opts.write && name.is_some_and(|n| n.contains("MANIFEST")) {
            return Ok(Box::new(HoldingManifest {
                inner: file,
                hold: Arc::clone(&self.manifest_sync),
            }));
        }
        Ok(file)
    }
    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        self.inner.read(path)
    }
    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()> {
        if path.ends_with("pending-delete.list") {
            self.pending_list.pause();
        }
        self.inner.write_atomic(path, data)
    }
    fn create_dir_all(&self, path: &Path) -> Result<()> {
        self.inner.create_dir_all(path)
    }
    fn remove_file(&self, path: &Path) -> Result<()> {
        if Self::is_sst(path) {
            if let (Some(dir), Some(name)) = (path.parent(), path.file_name()) {
                if let Ok(manifest) = self.inner.read(&dir.join("MANIFEST")) {
                    self.removals
                        .lock()
                        .unwrap()
                        .push((PathBuf::from(name), manifest));
                }
            }
        }
        self.inner.remove_file(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        if Self::is_sst(to) && self.fail_erase_rename.load(Ordering::SeqCst) {
            return Err(Self::injected("rename erase sst"));
        }
        self.inner.rename(from, to)?;
        if Self::is_sst(to) && self.fail_erase_open.load(Ordering::SeqCst) {
            self.renamed.lock().unwrap().push(to.to_path_buf());
        }
        Ok(())
    }
    fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>> {
        self.inner.read_dir(path)
    }
    fn exists(&self, path: &Path) -> Result<bool> {
        self.inner.exists(path)
    }
    fn len(&self, path: &Path) -> Result<u64> {
        self.inner.len(path)
    }
    fn set_readonly(&self, path: &Path) -> Result<()> {
        self.inner.set_readonly(path)
    }
    fn list_dir(&self, path: &Path) -> Result<Vec<String>> {
        self.inner.list_dir(path)
    }
    fn sync_dir(&self, path: &Path) -> Result<()> {
        self.inner.sync_dir(path)
    }
}

/// Crash-Stelle in der Löschkette.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CrashPoint {
    AfterAccept,
    AfterGate,
    AfterFirstPurgeTick,
    PurgeFault(PurgeFault),
    AfterPurge,
    AfterSeal,
}

struct Fixture {
    dir: TempDir,
    vfs: Arc<PhaseFaultVfs>,
    clock: Arc<contextra_testkit::ManualClock>,
    victim_keys: Vec<Vec<u8>>,
    neighbor_key: Vec<u8>,
    req: EraseRequest,
    plan: ResolvedScope,
}

impl Fixture {
    async fn open(&self) -> LsmStorage {
        let mut env =
            contextra_store::StoreEnv::with_io(StoreIo::new(Arc::clone(&self.vfs) as Arc<dyn Vfs>));
        env.clock = Arc::clone(&self.clock) as Arc<dyn contextra_ports::Clock>;
        LsmStorage::open(LsmConfig {
            path: self.dir.path().to_path_buf(),
            env,
            ..Default::default()
        })
        .await
        .expect("open")
    }

    fn id(&self) -> ErasureId {
        self.req.id
    }
}

/// Legt Opferdaten in SSTable (zwei Generationen) und aktiver MemTable/WAL an.
async fn setup() -> (Fixture, LsmStorage) {
    let victim = TenantId::try_new(7).unwrap();
    let neighbor = TenantId::try_new(70).unwrap();
    let cv = TenantKeyCodec::new(victim);
    let cn = TenantKeyCodec::new(neighbor);
    let kv_sst_a = cv.encode_chunk_key(&CollectionId(1), DocId(1));
    let kv_sst_b = cv.encode_chunk_key(&CollectionId(1), DocId(2));
    let kv_wal = cv.encode_chunk_key(&CollectionId(1), DocId(3));
    let kn = cn.encode_chunk_key(&CollectionId(1), DocId(1));

    let id = ErasureId([0xE0; 16]);
    let keys = KeyScope::new(vec![(KeyPattern::Prefix(b"t:7:".to_vec()), Verdict::In)]).unwrap();
    let req = EraseRequest {
        id,
        target: EraseTarget::Tenant { tenant: victim },
        reason: ErasureReason::UserRequest,
        policy: ErasurePolicy::default(),
    };
    let plan = ResolvedScope {
        id,
        target_kind: TargetKind::Tenant,
        keys,
        docs: vec![],
        plan_hash: [0xE0; 32],
        unprovenanced: 0,
        expected_layers: Vec::new(),
    };

    let fx = Fixture {
        dir: tempdir().unwrap(),
        vfs: Arc::new(PhaseFaultVfs::new()),
        clock: Arc::new(contextra_testkit::ManualClock::new(
            1_700_000_000_000_000_000,
        )),
        victim_keys: vec![kv_sst_a.clone(), kv_sst_b.clone(), kv_wal.clone()],
        neighbor_key: kn.clone(),
        req,
        plan,
    };

    let storage = fx.open().await;
    // SSTable 1: Opfer + Nachbar
    storage.put(TxId(1), &kv_sst_a, CANARY).await.unwrap();
    storage.put(TxId(1), &kn, NEIGHBOR_VALUE).await.unwrap();
    storage.commit(TxId(1)).await.unwrap();
    storage.flush().await.unwrap();
    // SSTable 2: nur Opfer ⇒ Erase-Compaction entfernt sie vollständig (`Remove`-Pfad)
    storage.put(TxId(2), &kv_sst_b, CANARY).await.unwrap();
    storage.commit(TxId(2)).await.unwrap();
    storage.flush().await.unwrap();
    // aktive MemTable + WAL
    storage.put(TxId(3), &kv_wal, CANARY).await.unwrap();
    storage.commit(TxId(3)).await.unwrap();

    (fx, storage)
}

fn state_of(storage: &LsmStorage, id: ErasureId) -> ErasureState {
    storage
        .erasure_kernel()
        .status(id)
        .expect("Job muss nach Neustart aus dem Journal rekonstruiert sein")
        .state
}

fn is_gated_or_later(state: &ErasureState) -> bool {
    !matches!(
        state,
        ErasureState::Requested | ErasureState::Planned | ErasureState::Gating
    )
}

/// Invarianten nach einem Neustart: Job bekannt, ab `Gated` kein Opfer lesbar, Nachbar intakt.
async fn assert_never_half_visible(fx: &Fixture, storage: &LsmStorage, point: CrashPoint) {
    let state = state_of(storage, fx.id());
    assert!(
        !matches!(state, ErasureState::Failed { .. }),
        "{point:?}: Job nach Neustart im Fehlerzustand: {state:?}"
    );
    if is_gated_or_later(&state) {
        for k in &fx.victim_keys {
            assert_eq!(
                storage.get(k).await.unwrap(),
                None,
                "{point:?}: Opfer-Schlüssel nach Neustart im Zustand {state:?} sichtbar"
            );
        }
    }
    assert_eq!(
        storage.get(&fx.neighbor_key).await.unwrap(),
        Some(Bytes::from_static(NEIGHBOR_VALUE)),
        "{point:?}: Nachbar-Tenant verändert"
    );
}

/// Ein `purge_store`-Tick; `Err` wird für Fault-Szenarien zurückgegeben.
async fn purge_tick(
    storage: &LsmStorage,
    id: ErasureId,
    cursor: Option<contextra_types::Cursor>,
    max_units: usize,
) -> std::result::Result<Option<contextra_types::Cursor>, ErasureError> {
    let kernel = storage.erasure_kernel();
    let reader = kernel.privileged_reader(id)?;
    let clock = SystemClock::new();
    let progress = KernelProgress {
        kernel: kernel.as_ref(),
        id,
    };
    let cx = PurgeCx {
        erasure_id: id,
        clock: &clock,
        cancel: &NoCancel,
        budget: &Unlimited,
        cursor,
        reader: reader.as_ref(),
        progress: &progress,
        max_units,
    };
    Ok(kernel.purge_store(id, &cx).await?.progress.cursor)
}

async fn purge_to_end(storage: &LsmStorage, id: ErasureId) {
    let mut cursor = None;
    for _ in 0..1_000 {
        cursor = purge_tick(storage, id, cursor, 4)
            .await
            .expect("purge_store");
        if cursor.is_none() {
            return;
        }
    }
    panic!("purge_store terminiert nicht deterministisch (1000 Ticks)");
}

async fn scan_and_seal(fx: &Fixture, storage: &LsmStorage, plan: &ResolvedScope) {
    let kernel = storage.erasure_kernel();
    let ctx = RequestContext::new(TenantId::try_new(7).unwrap(), TxId(999));
    let witnesses: Vec<_> = kernel
        .store_scanners()
        .into_iter()
        .map(|s| {
            s.scan(&ctx, plan, ScanTechnique::Structural, fx.clock.as_ref())
                .unwrap()
        })
        .collect();
    // B-521 (FB-05): Bei noch laufender Quarantäne-Retention blockiert `seal` bewusst
    // mit `Busy`; nach Ablauf der Frist (`ManualClock::advance`) gelingt `seal`.
    let seal = match kernel.seal(plan.id, &witnesses).await {
        Ok(s) => s,
        Err(ErasureError::Busy { active }) if active > 0 => {
            let retention = LsmConfig::default().quarantine_retention;
            fx.clock
                .advance(retention.saturating_add(std::time::Duration::from_secs(1)));
            kernel.seal(plan.id, &witnesses).await.expect("seal")
        }
        Err(other) => panic!("seal: {other:?}"),
    };
    assert!(seal.guarantee.gated && seal.guarantee.purged);
}

/// Setzt die Löschkette ab dem rekonstruierten Zustand fort bis `Completed`.
async fn resume_to_completion(fx: &Fixture, storage: &LsmStorage) {
    let kernel = storage.erasure_kernel();
    let id = fx.id();
    // Idempotentes Wieder-Annehmen ist erlaubt und darf den Job nicht verändern.
    let receipt = kernel.accept(&fx.req, &fx.plan).await.expect("re-accept");
    assert!(receipt.existing, "Job muss aus dem Journal bekannt sein");

    let state = state_of(storage, id);
    if !is_gated_or_later(&state) {
        kernel.publish_gate(id).await.expect("publish_gate");
    }
    let state = state_of(storage, id);
    if !matches!(state, ErasureState::Sealed | ErasureState::Completed) {
        purge_to_end(storage, id).await;
        scan_and_seal(fx, storage, &fx.plan).await;
    }
    if !matches!(state_of(storage, id), ErasureState::Completed) {
        kernel.complete(id).await.expect("complete");
    }
}

fn canary_hits(dir: &Path) -> Vec<PathBuf> {
    let mut hits = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if contextra_testkit::canary::read_file(&path)
                .unwrap()
                .windows(CANARY.len())
                .any(|w| w == CANARY)
            {
                hits.push(path);
            }
        }
    }
    hits
}

/// Läuft die Löschkette bis `point`, simuliert dort den Crash und setzt nach Neustart fort.
async fn run_crash_case(point: CrashPoint) {
    let (fx, storage) = setup().await;
    assert!(
        !canary_hits(fx.dir.path()).is_empty(),
        "Gegenprobe: Canary muss vor erase auf der Platte liegen"
    );
    let kernel = storage.erasure_kernel();
    let id = fx.id();

    kernel.accept(&fx.req, &fx.plan).await.expect("accept");
    if point != CrashPoint::AfterAccept {
        kernel.publish_gate(id).await.expect("publish_gate");
        match point {
            CrashPoint::AfterGate => {}
            CrashPoint::AfterFirstPurgeTick => {
                let cursor = purge_tick(&storage, id, None, 1).await.expect("tick");
                assert!(
                    cursor.is_some(),
                    "ein Tick mit max_units=1 darf nicht alles erledigen"
                );
            }
            CrashPoint::PurgeFault(fault) => {
                fx.vfs.arm(fault);
                let mut cursor = None;
                let mut failed = false;
                for _ in 0..100 {
                    match purge_tick(&storage, id, cursor, 4).await {
                        Ok(None) => break,
                        Ok(next) => cursor = next,
                        Err(_) => {
                            failed = true;
                            break;
                        }
                    }
                }
                assert!(failed, "{fault:?}: Fault-Stelle wurde nicht erreicht");
            }
            CrashPoint::AfterPurge => purge_to_end(&storage, id).await,
            CrashPoint::AfterSeal => {
                purge_to_end(&storage, id).await;
                scan_and_seal(&fx, &storage, &fx.plan).await;
            }
            CrashPoint::AfterAccept => {}
        }
    }

    // Crash: kein `close()`, Hintergrund-Tasks und Handles werden hart fallengelassen.
    drop(kernel);
    drop(storage);
    fx.vfs.disarm();

    let storage = fx.open().await;
    assert_never_half_visible(&fx, &storage, point).await;
    resume_to_completion(&fx, &storage).await;
    assert_never_half_visible(&fx, &storage, point).await;
    assert!(matches!(state_of(&storage, id), ErasureState::Completed));
    storage.close().await.expect("close");
    drop(storage);

    // Zweiter Neustart: Zustand bleibt stabil, keine Reste, Canary physisch entfernt.
    let storage = fx.open().await;
    assert_never_half_visible(&fx, &storage, point).await;
    storage.close().await.expect("close");
    drop(storage);

    let hits = canary_hits(fx.dir.path());
    assert!(
        hits.is_empty(),
        "{point:?}: Canary nach Completed gefunden: {hits:#?}"
    );
}

#[tokio::test]
async fn crash_after_accept_resumes_erase() {
    run_crash_case(CrashPoint::AfterAccept).await;
}

#[tokio::test]
async fn crash_after_gate_resumes_erase_and_keeps_gate() {
    run_crash_case(CrashPoint::AfterGate).await;
}

#[tokio::test]
async fn crash_after_first_purge_tick_resumes_erase() {
    run_crash_case(CrashPoint::AfterFirstPurgeTick).await;
}

#[tokio::test]
async fn crash_before_erase_sst_rename_resumes_erase() {
    run_crash_case(CrashPoint::PurgeFault(PurgeFault::BeforeEraseSstRename)).await;
}

#[tokio::test]
async fn crash_after_erase_sst_rename_before_manifest_resumes_erase() {
    run_crash_case(CrashPoint::PurgeFault(PurgeFault::AfterEraseSstRename)).await;
}

#[tokio::test]
async fn crash_after_purge_before_seal_resumes_erase() {
    run_crash_case(CrashPoint::AfterPurge).await;
}

#[tokio::test]
async fn crash_after_seal_completes_erase() {
    run_crash_case(CrashPoint::AfterSeal).await;
}

/// WP-T2: Wird das Purge-Future während des Tauschs verworfen, darf die alte SSTable mit
/// Opferdaten nicht liegen bleiben. Kein Neustart: derselbe Prozess setzt die Kette fort.
async fn run_cancel_case(units_before: usize, pick: fn(&PhaseFaultVfs) -> &Arc<Hold>) {
    let (fx, storage) = setup().await;
    let storage = Arc::new(storage);
    let id = fx.id();
    let kernel = storage.erasure_kernel();
    kernel.accept(&fx.req, &fx.plan).await.expect("accept");
    kernel.publish_gate(id).await.expect("publish_gate");

    let mut cursor = None;
    for _ in 0..units_before {
        cursor = purge_tick(&storage, id, cursor, 1).await.expect("tick");
        assert!(cursor.is_some());
    }
    let hold = Arc::clone(pick(&fx.vfs));
    hold.armed.store(true, Ordering::SeqCst);
    let task = tokio::spawn({
        let storage = Arc::clone(&storage);
        async move { purge_tick(&storage, id, cursor, 1).await }
    });
    tokio::time::timeout(std::time::Duration::from_secs(10), async {
        while !hold.reached.load(Ordering::SeqCst) {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("Abbruchstelle nicht erreicht");
    task.abort();
    assert!(task.await.expect_err("abgebrochen").is_cancelled());
    hold.armed.store(false, Ordering::SeqCst);

    resume_to_completion(&fx, &storage).await;
    assert_never_half_visible(&fx, &storage, CrashPoint::AfterPurge).await;
    let hits = canary_hits(fx.dir.path());
    assert!(hits.is_empty(), "Canary nach Completed gefunden: {hits:#?}");
    storage.close().await.expect("close");
    drop(kernel);
    drop(storage);
    let reopened = fx.open().await;
    assert_never_half_visible(&fx, &reopened, CrashPoint::AfterPurge).await;
    reopened.close().await.expect("close");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelled_purge_in_manifest_commit_of_first_unit() {
    run_cancel_case(0, |v| &v.manifest_sync).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelled_purge_in_manifest_commit_of_last_unit() {
    run_cancel_case(1, |v| &v.manifest_sync).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelled_purge_in_pending_list_of_first_unit() {
    run_cancel_case(0, |v| &v.pending_list).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelled_purge_in_pending_list_of_last_unit() {
    run_cancel_case(1, |v| &v.pending_list).await;
}

/// WP-T2: Der WAL-Schnitt (neues Segment, Flush, Manifest-`Add`, Entsorgung der alten
/// WALs) läuft nach Abbruch des Aufrufers selbstständig zu Ende.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelled_purge_in_wal_cut_finishes_on_its_own() {
    let (fx, storage) = setup().await;
    // Nachbardaten in der MemTable, damit der WAL-Schnitt eine SSTable schreibt.
    storage
        .put(TxId(4), b"t:70:late", NEIGHBOR_VALUE)
        .await
        .unwrap();
    storage.commit(TxId(4)).await.unwrap();
    let storage = Arc::new(storage);
    let id = fx.id();
    let kernel = storage.erasure_kernel();
    kernel.accept(&fx.req, &fx.plan).await.expect("accept");
    kernel.publish_gate(id).await.expect("publish_gate");

    // Die ersten beiden Manifest-Syncs gehören zu den beiden SSTable-Einheiten.
    let hold = Arc::clone(&fx.vfs.manifest_sync);
    hold.skip.store(2, Ordering::SeqCst);
    hold.armed.store(true, Ordering::SeqCst);
    let task = tokio::spawn({
        let storage = Arc::clone(&storage);
        async move { purge_tick(&storage, id, None, 4).await }
    });
    tokio::time::timeout(std::time::Duration::from_secs(10), async {
        while !hold.reached.load(Ordering::SeqCst) {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("Abbruchstelle nicht erreicht");
    task.abort();
    assert!(task.await.expect_err("abgebrochen").is_cancelled());
    hold.armed.store(false, Ordering::SeqCst);

    // Derselbe Prozess setzt fort. Danach darf das Manifest keine SSTable führen, die der
    // laufende Store nicht kennt: sie wäre für jede Kompaktierung unerreichbar und könnte
    // alte Werte nach einem Neustart wiederbeleben.
    resume_to_completion(&fx, &storage).await;
    let live_ssts = ManifestFile::read(fx.dir.path()).sst_names();
    let mut copies = Vec::new();
    for path in live_ssts {
        let path = fx.dir.path().join(path);
        let reader = SstableReader::open(&path, Arc::new(BlockCache::new(10)))
            .await
            .expect("open sst");
        if reader.get(b"t:70:late").await.expect("get").is_some() {
            copies.push(path);
        }
    }
    assert_eq!(copies.len(), 1, "verwaiste Kopie im Manifest: {copies:#?}");
    storage.close().await.expect("close");
    let hits = canary_hits(fx.dir.path());
    assert!(
        hits.is_empty(),
        "Canary nach abgebrochenem Schnitt: {hits:#?}"
    );
}

/// Startet `task`, wartet auf den Haltepunkt, bricht ab und gibt ihn frei.
async fn abort_at<T: Send + 'static>(hold: &Hold, task: tokio::task::JoinHandle<T>) {
    tokio::time::timeout(std::time::Duration::from_secs(10), async {
        while !hold.reached.load(Ordering::SeqCst) {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("Abbruchstelle nicht erreicht");
    task.abort();
    assert!(task.await.is_err_and(|e| e.is_cancelled()));
    hold.armed.store(false, Ordering::SeqCst);
}

/// WP-T2: Ein im Manifest-Commit abgebrochener `flush` hinterlässt keine SSTable, die nur
/// das Manifest kennt (sie wäre für Kompaktierung und `erase` unerreichbar).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelled_flush_in_manifest_commit_leaves_no_unknown_sstable() {
    let (fx, storage) = setup().await;
    storage
        .put(TxId(4), b"t:70:late", NEIGHBOR_VALUE)
        .await
        .unwrap();
    storage.commit(TxId(4)).await.unwrap();
    let storage = Arc::new(storage);
    let hold = Arc::clone(&fx.vfs.manifest_sync);
    hold.armed.store(true, Ordering::SeqCst);
    let task = tokio::spawn({
        let storage = Arc::clone(&storage);
        async move { storage.flush().await }
    });
    abort_at(&hold, task).await;

    storage.flush().await.expect("flush nach Abbruch");
    storage.close().await.expect("close");
    let live_ssts = ManifestFile::read(fx.dir.path()).sst_names();
    let mut copies = Vec::new();
    for path in live_ssts {
        let path = fx.dir.path().join(path);
        let reader = SstableReader::open(&path, Arc::new(BlockCache::new(10)))
            .await
            .expect("open sst");
        if reader.get(b"t:70:late").await.expect("get").is_some() {
            copies.push(path);
        }
    }
    assert_eq!(copies.len(), 1, "verwaiste Kopie im Manifest: {copies:#?}");
}

/// WP-T2: Eine im Manifest-Commit abgebrochene Kompaktierung darf ihre Ausgabedatei nicht
/// löschen, während das Manifest sie einträgt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelled_compaction_in_manifest_commit_keeps_store_openable() {
    let (fx, storage) = setup().await;
    for i in 0..6u64 {
        let key = format!("t:70:c{i}");
        storage
            .put(TxId(10 + i), key.as_bytes(), NEIGHBOR_VALUE)
            .await
            .unwrap();
        storage.commit(TxId(10 + i)).await.unwrap();
        storage.flush().await.unwrap();
    }
    let storage = Arc::new(storage);
    let hold = Arc::clone(&fx.vfs.manifest_sync);
    hold.armed.store(true, Ordering::SeqCst);
    let task = tokio::spawn({
        let storage = Arc::clone(&storage);
        async move { storage.maybe_compact().await }
    });
    abort_at(&hold, task).await;

    storage.close().await.expect("close");
    drop(storage);
    let reopened = fx.open().await;
    for i in 0..6u64 {
        let key = format!("t:70:c{i}");
        assert_eq!(
            reopened.get(key.as_bytes()).await.unwrap().as_deref(),
            Some(NEIGHBOR_VALUE)
        );
    }
    reopened.close().await.expect("close");
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Sechs bestätigte, einzeln geflushte Schlüssel als Kompaktierungs-Eingaben.
async fn put_flushed_neighbors(storage: &LsmStorage) {
    for i in 0..6u64 {
        let key = format!("t:70:c{i}");
        storage
            .put(TxId(10 + i), key.as_bytes(), NEIGHBOR_VALUE)
            .await
            .unwrap();
        storage.commit(TxId(10 + i)).await.unwrap();
        storage.flush().await.unwrap();
    }
}

async fn assert_manifest_files_exist(dir: &Path) {
    let live_ssts = ManifestFile::read(dir).sst_names();
    for path in live_ssts {
        assert!(
            dir.join(&path).exists(),
            "Manifest führt {path:?}, die Datei fehlt"
        );
    }
}

/// WP-T2: Scheitert der `fsync` des `MANIFEST`, ist der Store vergiftet. Eingaben und Ausgabe
/// der Verdichtung bleiben liegen, bis das nächste Öffnen entscheidet.
#[tokio::test]
async fn failed_manifest_sync_in_compaction_loses_no_data() {
    let (fx, storage) = setup().await;
    put_flushed_neighbors(&storage).await;

    fx.vfs.manifest_sync.fail.store(true, Ordering::SeqCst);
    assert!(storage.maybe_compact().await.is_err());
    fx.vfs.manifest_sync.fail.store(false, Ordering::SeqCst);
    drop(storage);

    assert_manifest_files_exist(fx.dir.path()).await;
    let reopened = fx.open().await;
    for i in 0..6u64 {
        let key = format!("t:70:c{i}");
        assert_eq!(
            reopened.get(key.as_bytes()).await.unwrap().as_deref(),
            Some(NEIGHBOR_VALUE),
            "bestätigter Schlüssel {key} fehlt"
        );
    }
    reopened.close().await.expect("close");
}

/// WP-T2: Wie oben für `flush`; das Manifest darf keine fehlende Datei führen.
#[tokio::test]
async fn failed_manifest_sync_in_flush_keeps_listed_sstable() {
    let (fx, storage) = setup().await;
    storage
        .put(TxId(4), b"t:70:late", NEIGHBOR_VALUE)
        .await
        .unwrap();
    storage.commit(TxId(4)).await.unwrap();

    fx.vfs.manifest_sync.fail.store(true, Ordering::SeqCst);
    assert!(storage.flush().await.is_err());
    fx.vfs.manifest_sync.fail.store(false, Ordering::SeqCst);
    drop(storage);

    assert_manifest_files_exist(fx.dir.path()).await;
    let reopened = fx.open().await;
    assert_eq!(
        reopened.get(b"t:70:late").await.unwrap().as_deref(),
        Some(NEIGHBOR_VALUE)
    );
    reopened.close().await.expect("close");
}

/// WP-T2: Fehlt eine laut Manifest lebende SSTable, darf der Store nicht still öffnen.
#[tokio::test]
async fn open_fails_when_manifest_listed_sstable_is_missing() {
    let (fx, storage) = setup().await;
    put_flushed_neighbors(&storage).await;
    storage.close().await.expect("close");
    drop(storage);

    let live_ssts = ManifestFile::read(fx.dir.path()).sst_names();
    let victim = live_ssts.first().expect("lebende SSTable");
    std::fs::remove_file(fx.dir.path().join(victim)).unwrap();

    let reopened = LsmStorage::open(LsmConfig {
        path: fx.dir.path().to_path_buf(),
        ..Default::default()
    })
    .await;
    let error = reopened.err().expect("Open trotz fehlender SSTable");
    assert!(
        matches!(error, ContextraError::SegmentCorrupt(_)),
        "{error:?}"
    );
    assert!(error.to_string().contains(victim.as_str()), "{error}");
}

/// WP-T2: Crash zwischen Manifest-Commit des Tauschs und Vormerkung der Löschung. Die aus
/// dem Manifest entfernte SSTable mit Opferdaten darf nach `Sealed` nicht liegen bleiben.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crash_between_swap_commit_and_pending_entry_leaves_no_orphan() {
    let (fx, storage) = setup().await;
    let storage = Arc::new(storage);
    let id = fx.id();
    let kernel = storage.erasure_kernel();
    kernel.accept(&fx.req, &fx.plan).await.expect("accept");
    kernel.publish_gate(id).await.expect("publish_gate");
    // Der Flush vor der Bereinigung trägt schon WAL-Segmente vor; gemeint ist der Tausch.
    kernel.begin_purge(id).await.expect("begin_purge");

    let hold = Arc::clone(&fx.vfs.pending_list);
    hold.armed.store(true, Ordering::SeqCst);
    let task = tokio::spawn({
        let storage = Arc::clone(&storage);
        async move { purge_tick(&storage, id, None, 1).await }
    });
    tokio::time::timeout(std::time::Duration::from_secs(10), async {
        while !hold.reached.load(Ordering::SeqCst) {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("Abbruchstelle nicht erreicht");
    // Crash-Abbild: genau der Plattenzustand an der Haltestelle.
    let image = tempdir().unwrap();
    copy_tree(fx.dir.path(), image.path());
    hold.armed.store(false, Ordering::SeqCst);
    task.await.expect("join").expect("tick");

    // Vorbedingung: das Abbild enthält eine ausgetragene SSTable mit Opferdaten.
    let live_ssts = ManifestFile::read(image.path()).sst_names();
    let live: Vec<PathBuf> = live_ssts
        .iter()
        .map(|name| image.path().join(name))
        .collect();
    let orphaned = canary_hits(image.path())
        .iter()
        .map(|hit| PathBuf::from(format!("{hit:?}").trim_matches('"')))
        .filter(|p| p.extension().is_some_and(|e| e == "sst") && !live.contains(p))
        .count();
    assert!(
        orphaned > 0,
        "Abbild ohne ausgetragene SSTable: Test wäre leer"
    );

    let crashed = Fixture {
        dir: image,
        vfs: Arc::new(PhaseFaultVfs::new()),
        clock: Arc::new(contextra_testkit::ManualClock::new(
            1_700_000_000_000_000_000,
        )),
        victim_keys: fx.victim_keys.clone(),
        neighbor_key: fx.neighbor_key.clone(),
        req: fx.req.clone(),
        plan: fx.plan.clone(),
    };
    let reopened = crashed.open().await;
    resume_to_completion(&crashed, &reopened).await;
    assert_never_half_visible(&crashed, &reopened, CrashPoint::AfterPurge).await;
    reopened.close().await.expect("close");
    let hits = canary_hits(crashed.dir.path());
    assert!(hits.is_empty(), "Canary nach Completed gefunden: {hits:#?}");
}

/// `B-595`: Eine Verdichtung, die gerade veröffentlicht, hat schon eine SSTable, die noch kein
/// `MANIFEST` nennt. Das Siegel wartet sie ab, statt die Datei als unbekannt zu melden.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn seal_waits_for_a_running_compaction() {
    let (fx, storage) = setup().await;
    let storage = Arc::new(storage);
    let id = fx.id();
    let kernel = storage.erasure_kernel();
    kernel.accept(&fx.req, &fx.plan).await.expect("accept");
    kernel.publish_gate(id).await.expect("publish_gate");
    purge_to_end(&storage, id).await;
    put_flushed_neighbors(&storage).await;

    let hold = Arc::clone(&fx.vfs.manifest_sync);
    hold.armed.store(true, Ordering::SeqCst);
    let compaction = tokio::spawn({
        let storage = Arc::clone(&storage);
        async move { storage.maybe_compact().await }
    });
    tokio::time::timeout(std::time::Duration::from_secs(10), async {
        while !hold.reached.load(Ordering::SeqCst) {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("Verdichtung erreicht das MANIFEST nicht");

    let ctx = RequestContext::new(TenantId::try_new(7).unwrap(), TxId(999));
    let witnesses: Vec<_> = kernel
        .store_scanners()
        .into_iter()
        .map(|s| {
            s.scan(&ctx, &fx.plan, ScanTechnique::Structural, fx.clock.as_ref())
                .expect("scan")
        })
        .collect();
    let seal = tokio::spawn({
        let storage = Arc::clone(&storage);
        async move { storage.erasure_kernel().seal(id, &witnesses).await }
    });
    // Das Siegel darf nicht entscheiden, solange die Verdichtung offen ist.
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let decided_early = seal.is_finished();
    hold.armed.store(false, Ordering::SeqCst);
    assert!(compaction.await.expect("join").expect("compact"));
    let sealed = seal.await.expect("join");
    assert!(
        !decided_early,
        "Siegel vor Ende der Verdichtung: {sealed:?}"
    );
    let sealed = sealed.expect("seal");
    assert!(sealed.guarantee.gated && sealed.guarantee.purged);
}

/// `B-17` (`D-34`): Ein gescheiterter Auftrag bleibt über den Neustart hinweg gesperrt.
/// `Failed` ist nicht terminal; die Recovery muss sein Gate wieder installieren.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn b17_failed_auftrag_behaelt_gate_nach_reopen() {
    let (fx, storage) = setup().await;
    let id = fx.id();
    let kernel = storage.erasure_kernel();
    kernel.accept(&fx.req, &fx.plan).await.expect("accept");
    kernel.publish_gate(id).await.expect("publish_gate");
    // Scheitern ist erst ab `Purging` zulässig: ein Tick, dann der Fehler.
    purge_tick(&storage, id, None, 1).await.expect("purge_tick");
    let state = kernel
        .fail(id, None, contextra_types::LayerErrorKind::Permanent)
        .await
        .expect("fail");
    assert!(matches!(state, ErasureState::Failed { .. }), "{state:?}");
    drop(kernel);
    storage.close().await.expect("close");
    drop(storage);

    let reopened = fx.open().await;
    assert!(
        matches!(state_of(&reopened, id), ErasureState::Failed { .. }),
        "Zustand nach Neustart: {:?}",
        state_of(&reopened, id)
    );
    for k in &fx.victim_keys {
        assert_eq!(
            reopened.get(k).await.expect("get"),
            None,
            "Opfer-Schlüssel nach Neustart eines gescheiterten Auftrags sichtbar"
        );
    }
    assert_eq!(
        reopened.get(&fx.neighbor_key).await.expect("get"),
        Some(Bytes::from_static(NEIGHBOR_VALUE))
    );
}
