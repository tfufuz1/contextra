//! WPS-04: Delta-Flush und Segmentkette.
//!
//! - `T-FLUSH-1`: Ein Flush schreibt nur das Delta seit dem letzten Segmentstand, nicht den
//!   Bestand (`SB-03`, Flush-I/O proportional zum Delta).
//! - `T-FLUSH-2`: Über viele kleine Flushes bleibt die Kette je Collection und Art bei höchstens
//!   8 Segmenten; Zusammenführen ändert die Sichten nicht.
//!
//! Beide Tests prüfen außerdem die Restore-Äquivalenz (`I-STO-8`): Der Vollstand nach Reopen aus
//! der Segmentkette ist gleich dem Vollstand vor dem Schließen, auch mit Retires alter Slots.

use bytes::Bytes;
use contextra_ports::{
    ApplyInvariantViolation, CatalogColId, CommitApplier, CommitOutcome, CommitRequest,
    DurableBatch, FrozenCollectionView, FrozenViews, StagedOp, WalOp,
};
use contextra_store::lsm::StorageHealth;
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{ChunkSlot, CollectionName, CommitSeq, GenerationId, Result, TenantId};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, Mutex};
use tempfile::tempdir;

pub(crate) use crate::delta_applier::{put_chunks, setup, DeltaApplier, DIM};

pub(crate) fn csg_files(dir: &Path) -> BTreeMap<String, u64> {
    std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| {
            let e = e.unwrap();
            let name = e.file_name().to_string_lossy().into_owned();
            name.ends_with(".csg")
                .then(|| (name, e.metadata().unwrap().len()))
        })
        .collect()
}

async fn retire(store: &LsmStorage, slot: u32) {
    let o = store
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![StagedOp::Retire {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                gen: contextra_types::GenerationId(0),
                slot: ChunkSlot(slot),
            }],
        })
        .await;
    assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
}

async fn reopen_full_view(cfg: LsmConfig) -> (FrozenViews, u64) {
    let applier = Arc::new(DeltaApplier::default());
    let store = LsmStorage::open_with_applier(cfg, applier.clone())
        .await
        .unwrap();
    let seq = *applier.applied.lock().unwrap();
    let full = applier.freeze_at(CommitSeq::from_wire(seq)).unwrap();
    let loaded = store.open_report().segments_loaded;
    store.close().await.unwrap();
    (full, loaded)
}

/// T-FLUSH-1: 100 k Bestand, 100 neue Chunks und ein Retire: Der zweite Flush schreibt höchstens
/// das Zehnfache der Delta-Nutzbytes an Segmenten.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t_flush_1_flush_cost_scales_with_delta() {
    const BASE: u32 = 100_000;
    const DELTA: u32 = 100;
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
    for k in 0..BASE / 1000 {
        put_chunks(&store, k * 1000, 1000).await;
    }
    store.force_flush().await.unwrap();
    let before = csg_files(dir.path());

    put_chunks(&store, BASE, DELTA).await;
    retire(&store, 5).await;
    store.force_flush().await.unwrap();
    let after = csg_files(dir.path());
    let written: u64 = after
        .iter()
        .filter(|(n, _)| !before.contains_key(*n))
        .map(|(_, l)| *l)
        .sum();
    let delta_payload = u64::from(DELTA) * u64::from(DIM) * 4;
    assert!(
        written <= 10 * delta_payload,
        "T-FLUSH-1: Delta-Flush schrieb {written} B Segmente, Grenze {} B (Delta-Nutzbytes {delta_payload})",
        10 * delta_payload
    );

    let seq = *applier.applied.lock().unwrap();
    let expected = applier.freeze_at(CommitSeq::from_wire(seq)).unwrap();
    store.close().await.unwrap();
    drop(store);
    let (restored, loaded) = reopen_full_view(cfg).await;
    assert!(loaded > 0, "T-FLUSH-1: Segmente müssen geladen werden");
    assert_eq!(
        restored, expected,
        "I-STO-8: Sichten aus Segmentkette ≠ Sichten vor dem Schließen"
    );
}

/// T-FLUSH-2 (Q8): Der Flush führt nie zusammen. Mit pausiertem Job wächst die Kette über 8
/// (Zähler bleibt 0); der Job (`force_segment_merge`, derselbe Pfad wie die Schleife) bringt sie
/// auf höchstens 8, die Sichten nach Reopen bleiben unverändert.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t_flush_2_chain_merge_keeps_chain_le_8() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let applier = Arc::new(DeltaApplier::default());
    let store = LsmStorage::open_with_applier(cfg.clone(), applier.clone())
        .await
        .unwrap();
    store.set_segment_merge_paused(true);
    setup(&store).await;
    let mut next = 0u32;
    for round in 0..24u32 {
        put_chunks(&store, next, 10).await;
        next += 10;
        if round > 0 {
            // Retire eines Slots aus einem früheren Flush: muss die ältere Sicht überschreiben.
            retire(&store, round * 3).await;
        }
        store.force_flush().await.unwrap();
    }
    let files = csg_files(dir.path());
    for tag in ["vec-", "txt-", "vis-"] {
        let n = files.keys().filter(|f| f.starts_with(tag)).count();
        assert!(
            n > 8,
            "T-FLUSH-2: Flush darf nicht zusammenführen, {tag} hat nur {n}"
        );
    }
    assert_eq!(
        store.merged_segment_windows(),
        0,
        "kein Merge im Flush-Pfad"
    );

    // `SB-34`: Ein fehlgeschlagener Merge ist in `health()` sichtbar, bis er wieder gelingt.
    let originals: Vec<_> = csg_files(dir.path())
        .into_keys()
        .map(|name| {
            let path = dir.path().join(name);
            let bytes = std::fs::read(&path).unwrap();
            std::fs::write(&path, b"kaputt").unwrap();
            (path, bytes)
        })
        .collect();
    // Erst jetzt freigeben (`PS-F13`): Solange gelistet und überschrieben wird, darf der
    // Hintergrund-Job keine Segmentdatei löschen.
    store.set_segment_merge_paused(false);
    assert!(store.force_segment_merge().await.is_err());
    assert_eq!(store.health(), StorageHealth::FlushFailing);
    for (path, bytes) in originals {
        std::fs::write(path, bytes).unwrap();
    }
    assert!(store.force_segment_merge().await.unwrap() > 0);
    assert_eq!(store.health(), StorageHealth::Healthy);
    assert_eq!(store.failed_segment_merges(), 0);
    let files = csg_files(dir.path());
    for tag in ["vec-", "txt-", "vis-"] {
        let n = files.keys().filter(|f| f.starts_with(tag)).count();
        assert!(
            n <= 8,
            "T-FLUSH-2: Kette {tag} hat nach dem Merge {n} Segmente: {:?}",
            files.keys().collect::<BTreeSet<_>>()
        );
    }
    let seq = *applier.applied.lock().unwrap();
    let expected = applier.freeze_at(CommitSeq::from_wire(seq)).unwrap();
    store.close().await.unwrap();
    drop(store);
    let (restored, _) = reopen_full_view(cfg).await;
    assert_eq!(
        restored, expected,
        "I-STO-8: Sichten aus zusammengeführter Kette ≠ Sichten vor dem Schließen"
    );
}

// ---------------------------------------------------------------------------------------------
// Crash-Zeilen WPS-04: Absturz nach Segmentschreiben vor Manifest, nach Manifest vor `sync_dir`.
// ---------------------------------------------------------------------------------------------

use contextra_ports::{Vfs, VfsFile, VfsOpenOptions};
use contextra_store::io_seam::{RealFs, StoreIo};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, PartialEq)]
enum CrashPoint {
    /// Manifest-Schreiben scheitert: Segmente liegen auf der Platte, das Manifest kennt sie nicht.
    BeforeManifest,
    /// Manifest ist durabel, jedes folgende `sync_dir` scheitert.
    AfterManifestBeforeSyncDir,
}

struct CrashVfs {
    point: CrashPoint,
    armed: Arc<AtomicBool>,
    manifest_written: Arc<AtomicBool>,
}

fn injected() -> std::io::Error {
    std::io::Error::other("injizierter Absturz")
}

struct ManifestFile {
    inner: Box<dyn VfsFile>,
    point: CrashPoint,
    armed: Arc<AtomicBool>,
    manifest_written: Arc<AtomicBool>,
}

impl VfsFile for ManifestFile {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize> {
        self.inner.read_at(buf, offset)
    }
    fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize> {
        if self.armed.load(Ordering::SeqCst) && self.point == CrashPoint::BeforeManifest {
            return Err(injected());
        }
        self.inner.write_at(buf, offset)
    }
    fn set_len(&self, len: u64) -> std::io::Result<()> {
        self.inner.set_len(len)
    }
    fn len(&self) -> std::io::Result<u64> {
        self.inner.len()
    }
    fn sync_data(&self) -> std::io::Result<()> {
        self.inner.sync_data()?;
        if self.armed.load(Ordering::SeqCst) {
            self.manifest_written.store(true, Ordering::SeqCst);
        }
        Ok(())
    }
    fn sync_all(&self) -> std::io::Result<()> {
        self.inner.sync_all()?;
        if self.armed.load(Ordering::SeqCst) {
            self.manifest_written.store(true, Ordering::SeqCst);
        }
        Ok(())
    }
}

impl Vfs for CrashVfs {
    fn open(&self, p: &Path, o: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        let inner = RealFs.open(p, o)?;
        let name = p.file_name().and_then(|n| n.to_str());
        if o.write && name.is_some_and(|n| n.contains("MANIFEST")) {
            return Ok(Box::new(ManifestFile {
                inner,
                point: self.point,
                armed: Arc::clone(&self.armed),
                manifest_written: Arc::clone(&self.manifest_written),
            }));
        }
        Ok(inner)
    }
    fn read(&self, p: &Path) -> Result<Vec<u8>> {
        RealFs.read(p)
    }
    fn write_atomic(&self, p: &Path, d: &[u8]) -> Result<()> {
        RealFs.write_atomic(p, d)
    }
    fn create_dir_all(&self, p: &Path) -> Result<()> {
        RealFs.create_dir_all(p)
    }
    fn remove_file(&self, p: &Path) -> Result<()> {
        RealFs.remove_file(p)
    }
    fn rename(&self, f: &Path, t: &Path) -> Result<()> {
        RealFs.rename(f, t)
    }
    fn read_dir(&self, p: &Path) -> Result<Vec<PathBuf>> {
        RealFs.read_dir(p)
    }
    fn exists(&self, p: &Path) -> Result<bool> {
        RealFs.exists(p)
    }
    fn len(&self, p: &Path) -> Result<u64> {
        RealFs.len(p)
    }
    fn set_readonly(&self, p: &Path) -> Result<()> {
        RealFs.set_readonly(p)
    }
    fn list_dir(&self, p: &Path) -> Result<Vec<String>> {
        RealFs.list_dir(p)
    }
    fn sync_dir(&self, p: &Path) -> Result<()> {
        if self.manifest_written.load(Ordering::SeqCst)
            && self.point == CrashPoint::AfterManifestBeforeSyncDir
        {
            return Err(injected().into());
        }
        RealFs.sync_dir(p)
    }
}

/// Erster Flush (Kette mit Vollstand), dann Delta mit neuen Chunks und Retire; der zweite Flush
/// „stürzt“ an `point` ab. Nach abruptem Drop und Reopen müssen die Sichten dem Stand vor dem
/// Absturz entsprechen, und keine unreferenzierte Segmentdatei darf übrig bleiben (`I-STO-7`).
async fn crash_row(point: CrashPoint) {
    let dir = tempdir().unwrap();
    let armed = Arc::new(AtomicBool::new(false));
    let vfs = Arc::new(CrashVfs {
        point,
        armed: Arc::clone(&armed),
        manifest_written: Arc::new(AtomicBool::new(false)),
    });
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        env: contextra_store::StoreEnv::with_io(StoreIo::new(vfs)),
        ..Default::default()
    };
    let applier = Arc::new(DeltaApplier::default());
    let store = LsmStorage::open_with_applier(cfg, applier.clone())
        .await
        .unwrap();
    setup(&store).await;
    put_chunks(&store, 0, 50).await;
    store.force_flush().await.unwrap();
    put_chunks(&store, 50, 20).await;
    retire(&store, 7).await;
    let seq = *applier.applied.lock().unwrap();
    let expected = applier.freeze_at(CommitSeq::from_wire(seq)).unwrap();

    armed.store(true, Ordering::SeqCst);
    let flushed = store.force_flush().await;
    if point == CrashPoint::BeforeManifest {
        assert!(
            flushed.is_err(),
            "Manifest-Fehler muss den Flush scheitern lassen"
        );
    }
    drop(store); // abrupt, ohne close

    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let (restored, loaded) = reopen_full_view(cfg.clone()).await;
    assert!(loaded > 0);
    assert_eq!(
        restored,
        expected,
        "Sichten nach Absturz ({}) ≠ Stand vor dem Absturz",
        if point == CrashPoint::BeforeManifest {
            "vor Manifest"
        } else {
            "nach Manifest"
        }
    );
    // Datei-Inventur: Jede verbliebene Segmentdatei ist vom Manifest referenziert.
    let store = LsmStorage::open_with_applier(cfg, Arc::new(DeltaApplier::default()))
        .await
        .unwrap();
    let referenced: BTreeSet<String> = store
        .latest_fused_artifacts()
        .await
        .segments
        .into_iter()
        .map(|s| s.file)
        .collect();
    let on_disk: BTreeSet<String> = csg_files(dir.path()).into_keys().collect();
    store.close().await.unwrap();
    assert_eq!(
        on_disk, referenced,
        "I-STO-7: verwaiste oder fehlende Segmente"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crash_flush_after_segments_before_manifest() {
    crash_row(CrashPoint::BeforeManifest).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crash_flush_after_manifest_before_sync_dir() {
    crash_row(CrashPoint::AfterManifestBeforeSyncDir).await;
}
