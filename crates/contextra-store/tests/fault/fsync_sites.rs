//! Jede fsync-relevante Stelle des Schreibwegs einzeln (`B-548`, `R-4`).
//!
//! Muster: quittieren, Stromausfall (`CrashPolicy::DropUnsynced` verwirft alles nicht
//! Synchronisierte), öffnen, alle quittierten Werte müssen da sein. Das Abbild entsteht,
//! solange der Store noch lebt; ein `close` kann nichts nachträglich retten.
//!
//! Grenze des Modells: `CrashVfs` unterscheidet `sync_data` nicht von `sync_all`
//! (`fdatasync` macht laut POSIX auch die Dateigröße dauerhaft).

use bytes::Bytes;
use contextra_ports::{
    CommitOutcome, CommitRequest, StagedOp, StorageEngine, Vfs, VfsFile, VfsOpenOptions,
};
use contextra_store::io_seam::StoreIo;
use contextra_store::wal::{Action, Latch, TxMatch};
use contextra_store::{LsmConfig, LsmStorage, StoreEnv};
use contextra_testkit::crash_vfs::{CrashPolicy, CrashSeed, CrashVfs};
use contextra_types::{CatalogColId, CollectionName, ContextraError, Result, TenantId};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const MIB: usize = 1024 * 1024;

/// Zusätzliche Fehler auf einzelnen Handles, die `CrashVfs` (nur je Pfadpräfix, dauerhaft)
/// nicht ausdrücken kann.
#[derive(Debug, Default)]
pub(crate) struct Hooks {
    /// Das erste Öffnen einer Datei mit diesem Namen scheitert (Pre-Warming fällt aus).
    fail_first_open: parking_lot::Mutex<Option<&'static str>>,
    /// `sync` scheitert auf Handles, die zuletzt nur Nullen geschrieben haben (Vornullung).
    fail_zero_sync: AtomicBool,
    /// `sync` scheitert auf Dateien mit diesem Namen.
    fail_sync_of: parking_lot::Mutex<Option<&'static str>>,
    /// Anzahl der tatsächlich ausgelösten Sync-Fehler.
    sync_failures: AtomicUsize,
    /// Das nächste Nullschreiben ins WAL (Vorabfüllung) meldet `ENOSPC`.
    enospc_once: AtomicBool,
    /// Schreiben in die Temp-Kopie eines WAL-Segments meldet `ENOSPC`.
    pub(crate) enospc_on_wal_copy: AtomicBool,
    /// Jeder `sync_dir` scheitert.
    pub(crate) fail_sync_dir: AtomicBool,
    /// Jedes `unlink` einer Datei, deren Name dies enthält, scheitert.
    pub(crate) fail_remove_of: parking_lot::Mutex<Option<&'static str>>,
    /// `preallocate` wie `fallocate` (sonst `Unsupported`).
    preallocate: AtomicBool,
    /// Hält das erste Nullschreiben in die Datei dieses Namens ab diesem Offset an.
    hold_zero_write: parking_lot::Mutex<Option<(&'static str, u64)>>,
    /// Ein Nullschreiber steht in [`Self::hold_zero_write`].
    zero_write_held: AtomicBool,
    /// Gibt den angehaltenen Nullschreiber frei.
    zero_write_released: AtomicBool,
    /// Zahl der Sync-Versuche auf WAL-Dateien, auch der gescheiterten.
    wal_syncs: AtomicUsize,
    /// Haltepunkt vor dem Anlegen oder Beschreiben einer Datei.
    pub(crate) hold_create: Hold,
    /// Haltepunkt vor dem `unlink` einer Datei.
    pub(crate) hold_remove: Hold,
    /// Mit `advise_dontneed` freigegebene Bereiche (Dateiname, Offset, Länge).
    advised: parking_lot::Mutex<Vec<(String, u64, u64)>>,
}

impl Hooks {
    /// Hält genau einen Nullschreiber an; jeder weitere läuft durch.
    fn hold_if_armed(&self, name: &str, offset: u64) {
        let hit = {
            let mut armed = self.hold_zero_write.lock();
            let hit = armed.is_some_and(|(n, from)| n == name && offset >= from);
            if hit {
                *armed = None;
            }
            hit
        };
        if hit {
            self.zero_write_held.store(true, Ordering::SeqCst);
            while !self.zero_write_released.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
}

/// Haltepunkt: Die erste passende Operation bleibt stehen, bis der Test sie freigibt.
#[derive(Debug, Default)]
pub(crate) struct Hold {
    armed: parking_lot::Mutex<Option<&'static str>>,
    held: AtomicBool,
    released: AtomicBool,
}

impl Hold {
    /// Hält die nächste Operation auf einer Datei an, deren Name `part` enthält.
    pub(crate) fn arm(&self, part: &'static str) {
        *self.armed.lock() = Some(part);
    }

    pub(crate) fn release(&self) {
        self.released.store(true, Ordering::SeqCst);
    }

    /// Wartet, bis eine Operation am Haltepunkt steht.
    pub(crate) async fn reached(&self) {
        tokio::time::timeout(Duration::from_secs(10), async {
            while !self.held.load(Ordering::SeqCst) {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        })
        .await
        .expect("Haltepunkt erreicht");
    }

    fn pass(&self, name: &str) {
        let hit = {
            let mut armed = self.armed.lock();
            let hit = armed.is_some_and(|part| name.contains(part));
            if hit {
                *armed = None;
            }
            hit
        };
        if hit {
            self.held.store(true, Ordering::SeqCst);
            while !self.released.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct HookVfs {
    pub(crate) inner: CrashVfs,
    pub(crate) hooks: Arc<Hooks>,
}

struct HookFile {
    inner: Box<dyn VfsFile>,
    hooks: Arc<Hooks>,
    name: String,
    zeros_only: AtomicBool,
}

impl HookFile {
    fn sync_gate(&self) -> io::Result<()> {
        if self.name.ends_with(".wal") {
            self.hooks.wal_syncs.fetch_add(1, Ordering::SeqCst);
        }
        let by_zero = self.hooks.fail_zero_sync.load(Ordering::SeqCst)
            && self.zeros_only.load(Ordering::SeqCst);
        let by_name = self
            .hooks
            .fail_sync_of
            .lock()
            .is_some_and(|n| n == self.name);
        if by_zero || by_name {
            self.hooks.sync_failures.fetch_add(1, Ordering::SeqCst);
            return Err(io::Error::other("injected EIO on sync"));
        }
        Ok(())
    }
}

impl VfsFile for HookFile {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
        self.inner.read_at(buf, offset)
    }
    fn write_at(&self, buf: &[u8], offset: u64) -> io::Result<usize> {
        let zeros = buf.iter().all(|&b| b == 0);
        if self.name.starts_with(".wal_") && self.hooks.enospc_on_wal_copy.load(Ordering::SeqCst) {
            return Err(io::ErrorKind::StorageFull.into());
        }
        if self.name.ends_with(".wal") {
            if zeros && self.hooks.enospc_once.swap(false, Ordering::SeqCst) {
                return Err(io::ErrorKind::StorageFull.into());
            }
            if zeros {
                self.hooks.hold_if_armed(&self.name, offset);
            }
        }
        self.zeros_only.store(zeros, Ordering::SeqCst);
        self.inner.write_at(buf, offset)
    }
    fn sync_data(&self) -> io::Result<()> {
        self.sync_gate()?;
        self.inner.sync_data()
    }
    fn sync_all(&self) -> io::Result<()> {
        self.sync_gate()?;
        self.inner.sync_all()
    }
    fn advise_dontneed(&self, offset: u64, len: u64) -> io::Result<()> {
        let mut advised = self.hooks.advised.lock();
        advised.push((self.name.clone(), offset, len));
        Ok(())
    }
    fn len(&self) -> io::Result<u64> {
        self.inner.len()
    }
    fn set_len(&self, len: u64) -> io::Result<()> {
        self.inner.set_len(len)
    }
    fn preallocate(&self, offset: u64, len: u64) -> io::Result<()> {
        if self.hooks.preallocate.load(Ordering::SeqCst) {
            self.inner.set_len(offset + len)
        } else {
            Err(io::ErrorKind::Unsupported.into())
        }
    }
}

impl Vfs for HookVfs {
    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        {
            let mut first = self.hooks.fail_first_open.lock();
            if first.is_some_and(|n| n == name) {
                *first = None;
                return Err(ContextraError::Io(io::Error::other("injected open")));
            }
        }
        if opts.write {
            self.hooks.hold_create.pass(&name);
        }
        Ok(Box::new(HookFile {
            inner: self.inner.open(path, opts)?,
            hooks: Arc::clone(&self.hooks),
            name,
            zeros_only: AtomicBool::new(false),
        }))
    }
    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        self.inner.read(path)
    }
    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()> {
        self.inner.write_atomic(path, data)
    }
    fn exists(&self, path: &Path) -> Result<bool> {
        self.inner.exists(path)
    }
    fn len(&self, path: &Path) -> Result<u64> {
        Vfs::len(&self.inner, path)
    }
    fn create_dir_all(&self, path: &Path) -> Result<()> {
        self.inner.create_dir_all(path)
    }
    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> Result<()> {
        self.inner.write_atomic_private(path, data)
    }
    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        self.inner.rename(from, to)
    }
    fn remove_file(&self, path: &Path) -> Result<()> {
        let fail = *self.hooks.fail_remove_of.lock();
        if fail.is_some_and(|part| path.to_string_lossy().contains(part)) {
            return Err(ContextraError::Io(io::Error::other("injected unlink")));
        }
        self.hooks.hold_remove.pass(&path.to_string_lossy());
        self.inner.remove_file(path)
    }
    fn list_dir(&self, dir: &Path) -> Result<Vec<String>> {
        self.inner.list_dir(dir)
    }
    fn set_readonly(&self, path: &Path) -> Result<()> {
        self.inner.set_readonly(path)
    }
    fn sync_dir(&self, path: &Path) -> Result<()> {
        if self.hooks.fail_sync_dir.load(Ordering::SeqCst) {
            return Err(ContextraError::Io(io::Error::other("injected sync_dir")));
        }
        self.inner.sync_dir(path)
    }
}

/// Ein Datenverzeichnis: echt für die Verzeichnissperre, Inhalt im `CrashVfs`.
pub(crate) struct Disk {
    real: tempfile::TempDir,
    pub(crate) vfs: HookVfs,
}

impl Disk {
    pub(crate) fn new() -> Self {
        Self::seeded(0xF5_1C)
    }

    pub(crate) fn seeded(seed: u64) -> Self {
        let real = tempfile::tempdir().expect("tempdir");
        let inner = CrashVfs::new(CrashSeed(seed));
        inner.create_dir_all(real.path()).expect("mkdir");
        for ancestor in real.path().ancestors().skip(1) {
            inner.sync_dir(ancestor).expect("sync ancestors");
        }
        Self {
            real,
            vfs: HookVfs {
                inner,
                hooks: Arc::default(),
            },
        }
    }

    pub(crate) fn dir(&self) -> &Path {
        self.real.path()
    }

    pub(crate) fn cfg(&self) -> LsmConfig {
        LsmConfig {
            path: self.dir().to_path_buf(),
            env: StoreEnv::with_io(StoreIo::new(Arc::new(self.vfs.clone()))),
            ..LsmConfig::default()
        }
    }

    pub(crate) async fn open(&self, cfg: LsmConfig) -> LsmStorage {
        LsmStorage::open(cfg).await.expect("open")
    }

    /// Stromausfall: Der bisherige Store kann danach nichts mehr schreiben.
    pub(crate) fn power_loss(&mut self) {
        let after = self.vfs.inner.restart(CrashPolicy::DropUnsynced);
        self.vfs.inner.crash_after(0);
        self.vfs = HookVfs {
            inner: after,
            hooks: Arc::default(),
        };
    }

    /// Dauerhafte Länge einer Datei (`None`: Name nicht dauerhaft).
    fn durable_len(&self, name: &str) -> Option<usize> {
        self.vfs
            .inner
            .snapshot_tree()
            .files
            .get(&self.dir().join(name))
            .and_then(|f| f.durable.as_ref().map(Vec::len))
    }

    pub(crate) fn files(&self, suffix: &str) -> Vec<String> {
        let mut names = self.vfs.inner.list_dir(self.dir()).expect("list");
        names.retain(|n| n.ends_with(suffix));
        names.sort();
        names
    }
}

#[allow(clippy::disallowed_methods)] // Echtes Zeitlimit des Tests, keine Kernlogik.
pub(crate) async fn wait_until(what: &str, cond: impl Fn() -> bool) {
    let start = Instant::now();
    while !cond() {
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "Zeitlimit: {what}"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

pub(crate) fn put_req(key: &str, len: usize) -> CommitRequest {
    CommitRequest::SubmitBatch {
        ops: vec![StagedOp::KvPut {
            key: Bytes::from(key.to_owned()),
            value: Bytes::from(vec![0x5Au8; len]),
        }],
    }
}

pub(crate) async fn ack(s: &LsmStorage, key: &str, len: usize) {
    let out = s.submit_commit(put_req(key, len)).await;
    assert!(matches!(out, CommitOutcome::Committed(_)), "{key}: {out:?}");
}

pub(crate) async fn value_len(s: &LsmStorage, key: &str) -> Option<usize> {
    s.get(key.as_bytes()).await.expect("get").map(|v| v.len())
}

pub(crate) async fn assert_all(s: &LsmStorage, acked: &[(String, usize)]) {
    for (key, len) in acked {
        assert_eq!(value_len(s, key).await, Some(*len), "{key} verloren");
    }
}

/// Nach dem Stromausfall: öffnen und jeden quittierten Wert lesen.
pub(crate) async fn survive(
    mut disk: Disk,
    store: LsmStorage,
    cfg_of: fn(&mut LsmConfig),
    acked: &[(String, usize)],
) {
    disk.power_loss();
    drop(store);
    let mut cfg = disk.cfg();
    cfg_of(&mut cfg);
    let s = disk.open(cfg).await;
    assert_all(&s, acked).await;
    s.close().await.expect("close");
}

pub(crate) fn keys(prefix: &str, n: usize, len: usize) -> Vec<(String, usize)> {
    (0..n).map(|i| (format!("{prefix}{i:04}"), len)).collect()
}

/// Einzelcommit: `sync` der WAL-Datei und `sync_dir` des ersten Segments.
#[tokio::test]
async fn einzelcommit_ueberlebt_stromausfall() {
    let disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    let acked = keys("e", 3, 100);
    for (k, l) in &acked {
        ack(&s, k, *l).await;
    }
    survive(disk, s, |_| {}, &acked).await;
}

/// Gruppencommit: ein `write` + `fsync` für viele Quittungen.
#[tokio::test]
async fn gruppencommit_ueberlebt_stromausfall() {
    let disk = Disk::new();
    let s = Arc::new(disk.open(disk.cfg()).await);
    ack(&s, "basis", 8).await;

    let latch = Latch::new();
    let _hold = s
        .faults()
        .arm(TxMatch::Nth(1), Action::Block(latch.clone()));
    let first = tokio::spawn({
        let s = Arc::clone(&s);
        async move { ack(&s, "erster", 8).await }
    });
    latch.entered().await;
    let acked = keys("g", 32, 64);
    let mut set = tokio::task::JoinSet::new();
    for (k, l) in acked.clone() {
        let s = Arc::clone(&s);
        set.spawn(async move { ack(&s, &k, l).await });
    }
    tokio::time::sleep(Duration::from_millis(20)).await;
    latch.release();
    first.await.expect("join");
    while let Some(r) = set.join_next().await {
        r.expect("join");
    }
    let s = Arc::into_inner(s).expect("einzige Referenz");
    survive(disk, s, |_| {}, &acked).await;
}

/// Segmentwechsel durch Flush ohne Pre-Warming: Nur der `sync_dir` beim ersten Commit macht den
/// Namen des neuen Segments dauerhaft.
#[tokio::test]
async fn neues_segment_nach_flush_ueberlebt_stromausfall() {
    let disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    ack(&s, "vor", 32).await;
    s.flush().await.expect("flush");
    ack(&s, "nach", 32).await;
    let acked = vec![("vor".to_string(), 32), ("nach".to_string(), 32)];
    survive(disk, s, |_| {}, &acked).await;
}

/// WAL-Kürzung nach dem Flush: SSTable, Verzeichnis und Manifest sind dauerhaft, bevor die
/// alten Segmente verschwinden.
#[tokio::test]
async fn wal_kuerzung_nach_flush_verliert_nichts() {
    let disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    let mut acked = Vec::new();
    for runde in 0..3 {
        for (k, l) in keys(&format!("f{runde}-"), 4, 200) {
            ack(&s, &k, l).await;
            acked.push((k, l));
        }
        s.flush().await.expect("flush");
    }
    assert!(!disk.files(".sst").is_empty(), "Vorbedingung: SSTables");
    assert_eq!(disk.files(".wal").len(), 0, "Vorbedingung: WAL gekürzt");
    survive(disk, s, |_| {}, &acked).await;
}

/// Segmentwechsel durch Größe im Modus `Synced`.
#[tokio::test]
async fn groessenwechsel_synced_ueberlebt_stromausfall() {
    let small = |c: &mut LsmConfig| c.memtable_size_limit = 64 * 1024;
    let disk = Disk::new();
    let mut cfg = disk.cfg();
    small(&mut cfg);
    let s = disk.open(cfg).await;
    let acked = keys("s", 12, 8 * 1024);
    for (k, l) in &acked {
        ack(&s, k, *l).await;
    }
    survive(disk, s, small, &acked).await;
}

fn buffered_small(c: &mut LsmConfig) {
    c.memtable_size_limit = 4 * MIB;
    c.durability_mode = contextra_store::lsm::DurabilityMode::Buffered;
}

/// Legt eine Collection mit gebundenem Fingerprint an.
async fn vector_collection(s: &LsmStorage, dim: u32) {
    let out = s
        .submit_commit(CommitRequest::CreateCollection {
            tenant: TenantId::SYSTEM,
            name: CollectionName::try_new("vec".to_owned()).expect("name"),
            expected_dim: Some(dim),
            fingerprint_bytes: Some(vec![7; 16]),
        })
        .await;
    assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
}

/// Ein Commit mit `n` Vektoren.
async fn ack_vectors(s: &LsmStorage, n: usize, dim: u32) {
    let ops = vec![
        StagedOp::PutChunk {
            tenant: TenantId::SYSTEM,
            col: CatalogColId(1),
            record_bytes: Bytes::from_static(b"r"),
            vector: Some((dim, vec![0.5; dim as usize])),
        };
        n
    ];
    let out = s.submit_commit(CommitRequest::SubmitBatch { ops }).await;
    assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
}

/// `Buffered` (`B-526`): Ein abgelöstes Segment ist dauerhaft (Inhalt und Name), auch wenn das
/// Pre-Warming ausfiel und kein anderer `sync_dir` den Namen abdeckt.
///
/// Die Segmentgrenze ist zugleich die Flush-Schwelle der MemTable, und seit `B-545` stehen auch
/// Vektoren in ihr. Der Test hält den Flush deshalb an, sonst verdeckten dessen Syncs den
/// geprüften.
#[tokio::test]
async fn buffered_abgeloestes_segment_ist_dauerhaft() {
    const DIM: u32 = 1024;
    let mut disk = Disk::new();
    let mut cfg = disk.cfg();
    buffered_small(&mut cfg);
    let s = disk.open(cfg).await;
    ack(&s, "alt", 16).await;
    let first = disk.files(".wal").pop().expect("Segment");
    let next: &'static str = "wal_000002.wal";
    assert_ne!(first, next);
    *disk.vfs.hooks.fail_first_open.lock() = Some(next);
    let no_flush = s.hold_flush().await;
    // Füllt das erste Segment über die Grenze (4 MiB); der folgende Commit rotiert.
    vector_collection(&s, DIM).await;
    ack_vectors(&s, 700, DIM).await;
    ack(&s, "mitte", 16).await;
    ack_vectors(&s, 400, DIM).await;
    wait_until("Pre-Warming versucht", || {
        disk.vfs.hooks.fail_first_open.lock().is_none()
    })
    .await;
    assert_eq!(disk.durable_len(&first), None, "Vorbedingung: ungesynct");
    ack(&s, "neu", 16).await;
    assert_eq!(disk.files(".wal").len(), 2, "Vorbedingung: rotiert");
    assert!(disk.files(".sst").is_empty(), "Vorbedingung: kein Flush");
    let visible = s.last_applied_seq();

    disk.power_loss();
    drop(s);
    drop(no_flush);
    let mut cfg = disk.cfg();
    buffered_small(&mut cfg);
    let s = disk.open(cfg).await;
    assert_eq!(value_len(&s, "alt").await, Some(16));
    assert_eq!(value_len(&s, "mitte").await, Some(16));
    // Alles vor „neu“ stand im abgelösten Segment.
    assert_eq!(s.open_report().frames_replayed, visible - 1);
}

/// `Buffered`: `flush()` macht alles Quittierte dauerhaft.
#[tokio::test]
async fn buffered_flush_macht_dauerhaft() {
    let disk = Disk::new();
    let mut cfg = disk.cfg();
    cfg.durability_mode = contextra_store::lsm::DurabilityMode::Buffered;
    let s = disk.open(cfg).await;
    let acked = keys("b", 5, 64);
    for (k, l) in &acked {
        ack(&s, k, *l).await;
    }
    s.flush().await.expect("flush");
    survive(
        disk,
        s,
        |c| c.durability_mode = contextra_store::lsm::DurabilityMode::Buffered,
        &acked,
    )
    .await;
}

/// Hintergrund-Vornullung: Der Block ist dauerhaft, bevor ein Commit sich auf `sync_data` stützt.
#[tokio::test]
async fn hintergrund_vornullung_ist_dauerhaft() {
    let disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    ack(&s, "k", 600 * 1024).await;
    let seg = disk.files(".wal").pop().expect("Segment");
    wait_until("zweiter Block dauerhaft", || {
        disk.durable_len(&seg) == Some(2 * MIB)
    })
    .await;
    s.close().await.expect("close");
}

/// Pre-Warming: Das nächste Segment ist samt Name und Länge dauerhaft angelegt.
#[tokio::test]
async fn pre_warming_ist_dauerhaft() {
    let disk = Disk::new();
    let mut cfg = disk.cfg();
    cfg.memtable_size_limit = 4 * MIB;
    let s = disk.open(cfg).await;
    ack(&s, "k", 2 * MIB + 1024).await;
    wait_until("Pre-Warm-Segment dauerhaft", || {
        disk.durable_len("wal_000002.wal") == Some(MIB)
    })
    .await;
    s.close().await.expect("close");
}

fn with_reserve(c: &mut LsmConfig) {
    c.erase_reserve_bytes = 8 * MIB as u64;
}

/// Die Reserve ist nach dem Öffnen in voller Größe dauerhaft (Nullfüllung).
#[tokio::test]
async fn reserve_nullgefuellt_ist_dauerhaft() {
    let disk = Disk::new();
    let mut cfg = disk.cfg();
    with_reserve(&mut cfg);
    let s = disk.open(cfg).await;
    assert_eq!(disk.durable_len("RESERVE"), Some(8 * MIB));
    s.close().await.expect("close");
}

/// Dasselbe auf dem `fallocate`-Pfad.
#[tokio::test]
async fn reserve_vorbelegt_ist_dauerhaft() {
    let disk = Disk::new();
    disk.vfs.hooks.preallocate.store(true, Ordering::SeqCst);
    let mut cfg = disk.cfg();
    with_reserve(&mut cfg);
    let s = disk.open(cfg).await;
    assert_eq!(disk.durable_len("RESERVE"), Some(8 * MIB));
    s.close().await.expect("close");
}

/// Die freigegebene Reserve darf nach Stromausfall nicht wieder auftauchen.
#[tokio::test]
async fn reserve_freigabe_ist_dauerhaft() {
    let disk = Disk::new();
    let mut cfg = disk.cfg();
    with_reserve(&mut cfg);
    let s = disk.open(cfg).await;
    ack(&s, "a", 16).await;
    // `ENOSPC` in der Vorabfüllung gibt die Reserve frei, der zweite Versuch gelingt.
    disk.vfs.hooks.enospc_once.store(true, Ordering::SeqCst);
    let out = s
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![
                StagedOp::KvDelete {
                    key: Bytes::from(vec![b'x'; 60 * 1024]),
                };
                20
            ],
        })
        .await;
    assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    assert!(
        !disk.vfs.hooks.enospc_once.load(Ordering::SeqCst),
        "Vorbedingung: ENOSPC ausgelöst"
    );
    assert_eq!(disk.durable_len("RESERVE"), None);
}

/// Mit Reserve füllt der Commit-Pfad selbst vor (`D-176`); auch das ist dauerhaft.
#[tokio::test]
async fn reserve_vorabfuellung_und_commit_ueberleben_stromausfall() {
    let disk = Disk::new();
    let mut cfg = disk.cfg();
    with_reserve(&mut cfg);
    let s = disk.open(cfg).await;
    let acked = vec![("a".to_string(), 700 * 1024), ("b".to_string(), 900 * 1024)];
    for (k, l) in &acked {
        ack(&s, k, *l).await;
    }
    survive(disk, s, with_reserve, &acked).await;
}

/// Schreibt, bis die Hintergrund-Vornullung des zweiten Blocks läuft und in ihrem ersten
/// Nullschreiben steht. Die Vorabfüllung im Commit-Pfad (doppelte Anfragegröße) bleibt dabei
/// unter 1 MiB und trifft die Falle nicht.
async fn hold_background_prezero(disk: &Disk, s: &LsmStorage) -> Vec<(String, usize)> {
    let hooks = &disk.vfs.hooks;
    *hooks.hold_zero_write.lock() = Some(("wal_000001.wal", MIB as u64));
    let acked = vec![("a".to_string(), 400 * 1024), ("b".to_string(), 150 * 1024)];
    for (k, l) in &acked {
        ack(s, k, *l).await;
    }
    wait_until("Vornullung angehalten", || {
        hooks.zero_write_held.load(Ordering::SeqCst)
    })
    .await;
    acked
}

/// Die Vorabfüllung des Commit-Pfads darf nicht mit einer laufenden Hintergrund-Vornullung um
/// denselben Bereich konkurrieren: Deren Nullen überschrieben sonst quittierte Frames.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn hintergrund_vornullung_ueberschreibt_keine_quittierten_frames() {
    let disk = Disk::new();
    let mut cfg = disk.cfg();
    with_reserve(&mut cfg);
    let s = disk.open(cfg).await;
    let mut acked = hold_background_prezero(&disk, &s).await;
    // Gibt den Nullschreiber erst frei, wenn die folgenden Commits Zeit hatten.
    let release = std::thread::spawn({
        let hooks = Arc::clone(&disk.vfs.hooks);
        move || {
            std::thread::sleep(Duration::from_millis(400));
            hooks.zero_write_released.store(true, Ordering::SeqCst);
        }
    });
    for (k, l) in [("c", 300 * 1024), ("d", 700 * 1024)] {
        ack(&s, k, l).await;
        acked.push((k.to_string(), l));
    }
    release.join().expect("join");
    tokio::time::sleep(Duration::from_millis(100)).await;
    survive(disk, s, with_reserve, &acked).await;
}

/// `drop` während einer laufenden Vornullung: Der nächste Öffner bekommt das Verzeichnis erst,
/// wenn der alte Nullschreiber fertig ist. Sonst nullte dieser später quittierte Frames.
async fn drop_wartet_auf_nullschreiber(hold: (&'static str, u64), len: usize) {
    let small = |c: &mut LsmConfig| {
        c.memtable_size_limit = 4 * MIB;
        c.dir_lock_wait = Duration::from_millis(50);
    };
    let disk = Disk::new();
    let mut cfg = disk.cfg();
    small(&mut cfg);
    let s = disk.open(cfg).await;
    let hooks = Arc::clone(&disk.vfs.hooks);
    *hooks.hold_zero_write.lock() = Some(hold);
    let mut acked = vec![("alt".to_string(), len)];
    ack(&s, "alt", len).await;
    wait_until("Nullschreiber angehalten", || {
        hooks.zero_write_held.load(Ordering::SeqCst)
    })
    .await;
    drop(s);

    let mut cfg = disk.cfg();
    small(&mut cfg);
    let early = LsmStorage::open(cfg.clone()).await;
    let locked = matches!(early, Err(ContextraError::AlreadyLocked { .. }));
    let write = |s: LsmStorage| async move {
        for i in 0..4 {
            ack(&s, &format!("neu{i}"), 700 * 1024).await;
        }
        s
    };
    acked.extend((0..4).map(|i| (format!("neu{i}"), 700 * 1024)));
    let release = || hooks.zero_write_released.store(true, Ordering::SeqCst);
    let s = match early {
        Ok(s) => {
            let s = write(s).await;
            release();
            tokio::time::sleep(Duration::from_millis(100)).await;
            s
        }
        Err(_) => {
            release();
            cfg.dir_lock_wait = Duration::from_secs(5);
            write(disk.open(cfg).await).await
        }
    };
    survive(disk, s, small, &acked).await;
    assert!(locked, "Verzeichnis frei, obwohl ein Nullschreiber läuft");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn drop_wartet_auf_hintergrund_vornullung() {
    drop_wartet_auf_nullschreiber(("wal_000001.wal", MIB as u64), 600 * 1024).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn drop_wartet_auf_pre_warming() {
    drop_wartet_auf_nullschreiber(("wal_000002.wal", 0), 2 * MIB + 1024).await;
}

/// Die Vorabfüllung des Commit-Pfads zählt als WAL-Schreiben und gibt ihre Seiten nach dem Sync
/// frei; die Seite mit dem Frame-Ende bleibt außen vor.
#[tokio::test]
async fn vorabfuellung_zaehlt_und_gibt_seiten_frei() {
    for reserve in [false, true] {
        let disk = Disk::new();
        let mut cfg = disk.cfg();
        if reserve {
            with_reserve(&mut cfg);
        }
        let s = disk.open(cfg).await;
        ack(&s, "a", 1024).await;
        let stats = s.io_write_stats();
        assert!(
            stats.wal_bytes >= (MIB + 1024) as u64,
            "Reserve {reserve}: {} Byte gezählt",
            stats.wal_bytes
        );
        assert_eq!(stats.wal_inline_prezero_total, 1, "Reserve {reserve}");
        // Das `MANIFEST` gibt seine Seiten ebenfalls frei, hier zählt nur das WAL.
        let mut advised = disk.vfs.hooks.advised.lock().clone();
        advised.retain(|(name, ..)| name.ends_with(".wal"));
        assert!(
            matches!(advised.as_slice(), [(name, from, len)]
                if name == "wal_000001.wal"
                    && (1024..8192).contains(from)
                    && from + len == MIB as u64),
            "Reserve {reserve}: {advised:?}"
        );
        s.close().await.expect("close");
    }
}

/// Prozessabsturz nach gescheitertem `fsync`, Neustart, weitere Quittung, Stromausfall: Was der
/// zweite Lauf quittiert hat, bleibt lesbar.
#[tokio::test]
async fn quittung_nach_neustart_auf_unsynchronisiertem_wal_bleibt_lesbar() {
    let disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    ack(&s, "a", 32).await;
    *disk.vfs.hooks.fail_sync_of.lock() = Some("wal_000001.wal");
    let out = s.submit_commit(put_req("unbestaetigt", 32)).await;
    assert!(!matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    drop(s);
    *disk.vfs.hooks.fail_sync_of.lock() = None;

    let s = disk.open(disk.cfg()).await;
    ack(&s, "c", 32).await;
    let acked = vec![("a".to_string(), 32), ("c".to_string(), 32)];
    survive(disk, s, |_| {}, &acked).await;
}

/// Die Kürzung eines abgerissenen Endes beim Öffnen ist dauerhaft.
#[tokio::test]
async fn abgerissenes_ende_bleibt_nach_weiterem_stromausfall_gekuerzt() {
    let mut disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    ack(&s, "a", 32).await;
    let _torn = s
        .faults()
        .arm(TxMatch::Any, Action::PartialWrite { bytes: 20 });
    let out = s.submit_commit(put_req("torn", 4096)).await;
    assert!(!matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    // Der abgerissene Anfang erreicht die Platte (Prozessabbruch, Seiten werden zurückgeschrieben).
    let after = disk.vfs.inner.restart(CrashPolicy::KeepAll);
    disk.vfs.inner.crash_after(0);
    drop(s);
    disk.vfs.inner = after;

    let s = disk.open(disk.cfg()).await;
    ack(&s, "b", 32).await;
    let acked = vec![("a".to_string(), 32), ("b".to_string(), 32)];
    survive(disk, s, |_| {}, &acked).await;
}

// --- fsyncgate: Nach einem gescheiterten `sync` meldet der Store nie wieder Erfolg. ---

pub(crate) async fn assert_poisoned(s: &LsmStorage) {
    let out = s.submit_commit(put_req("spaeter", 8)).await;
    assert!(
        matches!(
            out,
            CommitOutcome::Rejected(ContextraError::Poisoned { .. })
        ),
        "{out:?}"
    );
    assert!(s.flush().await.is_err(), "flush meldet Erfolg");
    assert!(s.close().await.is_err(), "close meldet Erfolg");
}

#[tokio::test]
async fn gescheiterter_wal_sync_vergiftet_dauerhaft() {
    let disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    ack(&s, "a", 8).await;
    *disk.vfs.hooks.fail_sync_of.lock() = Some("wal_000001.wal");
    let out = s.submit_commit(put_req("b", 8)).await;
    assert!(
        matches!(out, CommitOutcome::DurabilityOutcomeUnknown { .. }),
        "{out:?}"
    );
    // Auch wenn das Gerät sich erholt: kein zweiter `fsync`, kein Erfolg.
    *disk.vfs.hooks.fail_sync_of.lock() = None;
    assert_eq!(value_len(&s, "b").await, None);
    assert_poisoned(&s).await;
}

#[tokio::test]
async fn gescheiterter_verzeichnis_sync_vergiftet() {
    let disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    disk.vfs
        .inner
        .fail_sync(disk.dir(), 1, contextra_testkit::crash_vfs::ErrKind::Io);
    // Erster Sync (Datei) gelingt, der `sync_dir` des neuen Segments nicht.
    let out = s.submit_commit(put_req("a", 8)).await;
    assert!(
        matches!(out, CommitOutcome::DurabilityOutcomeUnknown { .. }),
        "{out:?}"
    );
    assert_poisoned(&s).await;
}

#[tokio::test]
async fn gescheiterter_sync_der_vornullung_vergiftet() {
    let disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    ack(&s, "klein", 8).await;
    disk.vfs.hooks.fail_zero_sync.store(true, Ordering::SeqCst);
    ack(&s, "a", 600 * 1024).await;
    wait_until("Vornullung gescheitert", || {
        disk.vfs.hooks.sync_failures.load(Ordering::SeqCst) > 0
    })
    .await;
    disk.vfs.hooks.fail_zero_sync.store(false, Ordering::SeqCst);
    // Spätestens der Commit, der den Block braucht, erfährt vom Fehler.
    let out = s.submit_commit(put_req("b", 700 * 1024)).await;
    assert!(!matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    assert_poisoned(&s).await;
}

/// `Buffered`: Erfährt der Segmentwechsel vom gescheiterten `fsync` einer Vornullung, folgt kein
/// weiterer. Er meldete Erfolg für Seiten, die der Kernel schon verworfen hat.
#[tokio::test]
async fn kein_sync_nach_gescheiterter_vornullung() {
    let disk = Disk::new();
    let mut cfg = disk.cfg();
    cfg.durability_mode = contextra_store::lsm::DurabilityMode::Buffered;
    let s = disk.open(cfg).await;
    let hooks = &disk.vfs.hooks;
    hooks.fail_zero_sync.store(true, Ordering::SeqCst);
    ack(&s, "a", 600 * 1024).await;
    wait_until("Vornullung gescheitert", || {
        hooks.sync_failures.load(Ordering::SeqCst) > 0
    })
    .await;
    let before = hooks.wal_syncs.load(Ordering::SeqCst);
    assert!(s.flush().await.is_err(), "flush meldet Erfolg");
    assert_eq!(hooks.wal_syncs.load(Ordering::SeqCst), before);
    assert_poisoned(&s).await;
    assert_eq!(hooks.wal_syncs.load(Ordering::SeqCst), before);
}

#[tokio::test]
async fn gescheiterter_sync_beim_pre_warming_vergiftet() {
    let disk = Disk::new();
    let mut cfg = disk.cfg();
    cfg.memtable_size_limit = 4 * MIB;
    let s = disk.open(cfg).await;
    *disk.vfs.hooks.fail_sync_of.lock() = Some("wal_000002.wal");
    ack(&s, "a", 2 * MIB + 1024).await;
    wait_until("Pre-Warming gescheitert", || {
        disk.vfs.hooks.sync_failures.load(Ordering::SeqCst) > 0
    })
    .await;
    *disk.vfs.hooks.fail_sync_of.lock() = None;
    // Der Wechsel auf das nächste Segment übernimmt das Ergebnis.
    ack_or_poisoned(&s, "b", 2 * MIB).await;
    let out = s.submit_commit(put_req("c", 8)).await;
    assert!(!matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    assert_poisoned(&s).await;
}

async fn ack_or_poisoned(s: &LsmStorage, key: &str, len: usize) {
    let out = s.submit_commit(put_req(key, len)).await;
    assert!(
        matches!(
            out,
            CommitOutcome::Committed(_) | CommitOutcome::Rejected(ContextraError::Poisoned { .. })
        ),
        "{out:?}"
    );
}

/// `Buffered`: Scheitert der Sync beim Segmentwechsel eines Flushs, meldet `flush` keinen Erfolg.
#[tokio::test]
async fn buffered_gescheiterter_rotations_sync_meldet_keinen_erfolg() {
    let disk = Disk::new();
    let mut cfg = disk.cfg();
    cfg.durability_mode = contextra_store::lsm::DurabilityMode::Buffered;
    let s = disk.open(cfg).await;
    ack(&s, "a", 8).await;
    *disk.vfs.hooks.fail_sync_of.lock() = Some("wal_000001.wal");
    assert!(s.flush().await.is_err(), "flush meldet Erfolg");
    *disk.vfs.hooks.fail_sync_of.lock() = None;
    assert_poisoned(&s).await;
}
