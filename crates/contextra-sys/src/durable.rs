// FILE-CONTEXT
// ZWECK: Einzige Stelle des Crates, die `create -> write -> fsync -> rename -> fsync(dir)` ausführt.
// INVARIANTEN: INV-VEC-ATOMIC-1 (alt oder neu, nie gemischt), INV-VEC-FSYNC-1 (jeder Fehler wird
//   propagiert, kein stiller Retry, Poisoning nach Sync-Fehler).
// NICHT-OFFENSICHTLICH: Nach einem fehlgeschlagenen fsync kann der Kernel Dirty-Pages verwerfen;
//   ein zweiter fsync meldet dann fälschlich Erfolg. Darum setzt der Aufrufer `DurabilityState`
//   auf poisoned und verweigert weitere Saves bis zum Neuladen.
// HOTSPOTS: AtomicFileWriter::commit, publish, sweep_stale_tmp

//! Durable atomic file replacement (Fail-closed, fault-injectable).
//!
//! Plattformvertrag: Auf Unix ist der Verzeichnis-Sync **fatal** (Fehler werden propagiert). Auf
//! Windows kann ein Verzeichnis nicht geöffnet und synchronisiert werden; dort ist der
//! Verzeichnis-Sync ein dokumentiertes No-op (Tier 2, siehe ENTSCHEIDUNGEN D-10).

use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Schritt der Durable-Write-Sequenz, in dem ein Fehler auftrat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurableStep {
    /// Anlegen der Temp-Datei.
    Create,
    /// Schreiben in die Temp-Datei.
    Write,
    /// `fsync` der Temp-Datei.
    SyncFile,
    /// Atomares `rename` auf das Ziel.
    Rename,
    /// Öffnen des Elternverzeichnisses.
    DirOpen,
    /// `fsync` des Elternverzeichnisses.
    DirSync,
    /// Entfernen der Zieldatei (`unlink_durable`).
    Remove,
}

impl DurableStep {
    /// `true`, wenn nach einem Fehler in diesem Schritt der Persistenzzustand ungewiss ist
    /// (Retry unsicher) und der Index auf poisoned gesetzt werden muss.
    #[must_use]
    pub fn poisons(self) -> bool {
        matches!(
            self,
            Self::SyncFile | Self::Rename | Self::DirOpen | Self::DirSync | Self::Remove
        )
    }
}

/// Fehler der Durable-Write-Sequenz mit Schrittangabe.
#[derive(Debug)]
pub struct DurableError {
    /// Fehlgeschlagener Schritt.
    pub step: DurableStep,
    /// Zugrunde liegender I/O-Fehler.
    pub source: io::Error,
}

impl fmt::Display for DurableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "durable write failed at {:?}: {}",
            self.step, self.source
        )
    }
}

impl std::error::Error for DurableError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

impl From<DurableError> for io::Error {
    fn from(e: DurableError) -> Self {
        io::Error::new(e.source.kind(), e.to_string())
    }
}

fn err(step: DurableStep) -> impl FnOnce(io::Error) -> DurableError {
    move |source| DurableError { step, source }
}

/// Dateisystem-Naht für Fehlerinjektion (Crash-/Fault-Harness, WP-8).
pub trait FsOps {
    /// Legt die Temp-Datei exklusiv an.
    fn create_new(&self, path: &Path) -> io::Result<File>;
    /// Hook vor jedem Schreibzugriff.
    fn before_write(&self) -> io::Result<()>;
    /// `fsync` einer Datei.
    fn sync_file(&self, file: &File) -> io::Result<()>;
    /// `rename`.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    /// Öffnet ein Verzeichnis für den Sync.
    fn open_dir(&self, dir: &Path) -> io::Result<File>;
    /// `fsync` eines Verzeichnisses.
    fn sync_dir(&self, dir: &File) -> io::Result<()>;
    /// Entfernt eine Datei.
    fn remove_file(&self, path: &Path) -> io::Result<()>;
}

/// Echte Dateisystem-Operationen.
#[derive(Debug, Default, Clone, Copy)]
pub struct RealFs;

impl FsOps for RealFs {
    fn create_new(&self, path: &Path) -> io::Result<File> {
        OpenOptions::new().write(true).create_new(true).open(path)
    }
    fn before_write(&self) -> io::Result<()> {
        Ok(())
    }
    fn sync_file(&self, file: &File) -> io::Result<()> {
        file.sync_all()
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        std::fs::rename(from, to)
    }
    fn open_dir(&self, dir: &Path) -> io::Result<File> {
        File::open(dir)
    }
    fn sync_dir(&self, dir: &File) -> io::Result<()> {
        dir.sync_all()
    }
    fn remove_file(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_file(path)
    }
}

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Erzeugt einen prozess-, thread- und aufrufeindeutigen Temp-Pfad neben `dest`:
/// `.{name}.{pid}.{seq}.{rand}.tmp`.
#[must_use]
pub fn unique_tmp_path(dest: &Path) -> PathBuf {
    let parent = dest.parent().filter(|p| !p.as_os_str().is_empty());
    let name = dest
        .file_name()
        .map_or_else(|| "index".to_string(), |s| s.to_string_lossy().into_owned());
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = format!(".{name}.{}.{seq}.tmp", std::process::id());
    parent.map_or_else(|| PathBuf::from(&tmp), |p| p.join(&tmp))
}

/// `fsync` einer Datei; einziger erlaubter Einstieg für Appends (WAL) außerhalb des Writers.
pub fn sync_file(file: &File) -> io::Result<()> {
    RealFs.sync_file(file)
}

fn sync_parent<F: FsOps>(fs: &F, dest: &Path) -> Result<(), DurableError> {
    #[cfg(windows)]
    {
        // Tier 2 (D-10): Verzeichnis-Sync unter Windows nicht verlässlich verfügbar -> typisierter Fehler.
        let _ = (fs, dest);
        Err(DurableError {
            step: DurableStep::DirSync,
            source: io::Error::new(
                io::ErrorKind::Unsupported,
                "directory sync unavailable on Windows (Tier 2, D-10)",
            ),
        })
    }
    #[cfg(not(windows))]
    {
        let parent = dest
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let dir = fs.open_dir(parent).map_err(err(DurableStep::DirOpen))?;
        fs.sync_dir(&dir).map_err(err(DurableStep::DirSync))
    }
}

/// Veröffentlicht eine bereits vollständig geschriebene und synchronisierte Temp-Datei:
/// `rename -> fsync(dir)`. Bei Rename-Fehler wird die Temp-Datei entfernt.
pub fn publish_with<F: FsOps>(fs: &F, tmp: &Path, dest: &Path) -> Result<(), DurableError> {
    if let Err(e) = fs.rename(tmp, dest) {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "D-93/none-is-meaning: Aufräumen nach Fehlschlag; der Primärfehler hat Vorrang, eine verwaiste Temp-Datei wird nie gelesen"
        )]
        let _ = fs.remove_file(tmp);
        return Err(DurableError {
            step: DurableStep::Rename,
            source: e,
        });
    }
    sync_parent(fs, dest)
}

/// [`publish_with`] auf dem echten Dateisystem.
pub fn publish(tmp: &Path, dest: &Path) -> Result<(), DurableError> {
    publish_with(&RealFs, tmp, dest)
}

/// Entfernt `path` durable: `unlink -> fsync(dir)`. Jeder Fehler wird propagiert
/// (INV-VEC-FSYNC-1); der Aufrufer vergiftet seinen `DurabilityState` per `observe`.
pub fn unlink_with<F: FsOps>(fs: &F, path: &Path) -> Result<(), DurableError> {
    fs.remove_file(path).map_err(err(DurableStep::Remove))?;
    sync_parent(fs, path)
}

/// [`unlink_with`] auf dem echten Dateisystem.
pub fn unlink_durable(path: &Path) -> Result<(), DurableError> {
    unlink_with(&RealFs, path)
}

/// Synchronisiert `tmp` (fsync) und veröffentlicht sie anschließend.
pub fn sync_and_publish(tmp: &Path, dest: &Path) -> Result<(), DurableError> {
    let file = File::open(tmp).map_err(err(DurableStep::SyncFile))?;
    RealFs
        .sync_file(&file)
        .map_err(err(DurableStep::SyncFile))?;
    drop(file);
    publish(tmp, dest)
}

/// Quittung eines erfolgreichen Commits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitReceipt {
    /// Ziel der Veröffentlichung.
    pub dest: PathBuf,
    /// Geschriebene Bytes.
    pub bytes: u64,
}

/// Schreibt eine Datei atomar: Temp-Datei → fsync → rename → fsync(dir).
///
/// Ohne `commit` wird die Temp-Datei beim Drop entfernt (Best Effort).
pub struct AtomicFileWriter<F: FsOps = RealFs> {
    fs: F,
    tmp: PathBuf,
    dest: PathBuf,
    file: Option<File>,
    bytes: u64,
    committed: bool,
}

impl AtomicFileWriter<RealFs> {
    /// Legt den Writer auf dem echten Dateisystem an.
    pub fn create(dest: &Path) -> Result<Self, DurableError> {
        Self::create_with(RealFs, dest)
    }
}

impl<F: FsOps> AtomicFileWriter<F> {
    /// Legt den Writer mit austauschbarer Dateisystem-Naht an (`create_new`).
    pub fn create_with(fs: F, dest: &Path) -> Result<Self, DurableError> {
        let tmp = unique_tmp_path(dest);
        let file = fs.create_new(&tmp).map_err(err(DurableStep::Create))?;
        Ok(Self {
            fs,
            tmp,
            dest: dest.to_path_buf(),
            file: Some(file),
            bytes: 0,
            committed: false,
        })
    }

    /// Pfad der Temp-Datei (für Diagnose und Tests).
    #[must_use]
    pub fn tmp_path(&self) -> &Path {
        &self.tmp
    }

    /// Positioniert die Temp-Datei neu (Header-Backpatch).
    pub fn seek(&mut self, pos: io::SeekFrom) -> io::Result<u64> {
        use std::io::Seek;
        match self.file.as_mut() {
            Some(f) => f.seek(pos),
            None => Err(io::Error::other("writer already committed")),
        }
    }

    /// `fsync(file) -> rename -> fsync(dir)`; jeder Fehler wird propagiert.
    pub fn commit(mut self) -> Result<CommitReceipt, DurableError> {
        let file = self.file.take().ok_or_else(|| DurableError {
            step: DurableStep::Write,
            source: io::Error::other("writer already committed"),
        })?;
        let r = (|| {
            self.fs
                .sync_file(&file)
                .map_err(err(DurableStep::SyncFile))?;
            drop(file);
            publish_with(&self.fs, &self.tmp, &self.dest)
        })();
        match r {
            Ok(()) => {
                self.committed = true;
                Ok(CommitReceipt {
                    dest: self.dest.clone(),
                    bytes: self.bytes,
                })
            }
            Err(e) => Err(e), // Drop entfernt die Temp-Datei, falls noch vorhanden
        }
    }
}

impl<F: FsOps> Write for AtomicFileWriter<F> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.fs.before_write()?;
        let f = self
            .file
            .as_mut()
            .ok_or_else(|| io::Error::other("writer already committed"))?;
        let n = f.write(buf)?;
        self.bytes = self.bytes.checked_add(n as u64).ok_or_else(|| {
            io::Error::new(io::ErrorKind::WriteZero, "durable byte count overflow")
        })?;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        match self.file.as_mut() {
            Some(f) => f.flush(),
            None => Ok(()),
        }
    }
}

impl<F: FsOps> Drop for AtomicFileWriter<F> {
    fn drop(&mut self) {
        if !self.committed {
            self.file.take();
            if let Err(e) = std::fs::remove_file(&self.tmp) {
                if e.kind() != io::ErrorKind::NotFound {
                    tracing::warn!(path = %self.tmp.display(), error = %e, "stale tmp not removed");
                }
            }
        }
    }
}

/// Schreibt `data` atomar nach `dest` (Wrapper um [`AtomicFileWriter`]).
pub fn write_atomic_bytes(dest: &Path, data: &[u8]) -> Result<CommitReceipt, DurableError> {
    let mut w = AtomicFileWriter::create(dest)?;
    w.write_all(data).map_err(err(DurableStep::Write))?;
    w.commit()
}

/// Entfernt verwaiste Temp-Dateien (`.{stem}*.tmp`) nach einem Crash. Gibt die Anzahl zurück.
pub fn sweep_stale_tmp(dir: &Path, stem: &str) -> io::Result<usize> {
    let prefix = format!(".{stem}");
    let mut removed = 0;
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(&prefix) && name.ends_with(".tmp") {
            let is_regular_file = entry.file_type().map(|ft| ft.is_file()).unwrap_or(false);
            if !is_regular_file {
                continue;
            }
            std::fs::remove_file(entry.path())?;
            removed += 1;
        }
    }
    Ok(removed)
}

/// Durability-Zustand eines Index. Nach einem Sync-Fehler `poisoned` bis zum Neuladen.
#[derive(Debug, Default)]
pub struct DurabilityState {
    poisoned: AtomicBool,
}

impl DurabilityState {
    /// Neuer, gesunder Zustand.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            poisoned: AtomicBool::new(false),
        }
    }
    /// `true`, wenn Saves verweigert werden.
    #[must_use]
    pub fn is_poisoned(&self) -> bool {
        self.poisoned.load(Ordering::Acquire)
    }
    /// Markiert den Zustand als vergiftet, wenn der Schritt dies verlangt.
    pub fn observe(&self, e: &DurableError) {
        if e.step.poisons() {
            self.poisoned.store(true, Ordering::Release);
        }
    }
    /// Zurücksetzen nach erfolgreichem Neuladen.
    pub fn clear(&self) {
        self.poisoned.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// Injiziert einen Fehler an genau einem Schritt.
    struct Fault {
        at: DurableStep,
        hit: Cell<bool>,
        kind: io::ErrorKind,
    }
    impl Fault {
        fn new(at: DurableStep) -> Self {
            Self {
                at,
                hit: Cell::new(false),
                kind: io::ErrorKind::Other,
            }
        }
        /// Wie `new`, aber mit dem Fehler `ENOSPC` (`StorageFull`).
        fn enospc(at: DurableStep) -> Self {
            Self {
                kind: io::ErrorKind::StorageFull,
                ..Self::new(at)
            }
        }
        fn trip(&self, s: DurableStep) -> io::Result<()> {
            if self.at == s {
                self.hit.set(true);
                Err(io::Error::new(self.kind, "injected"))
            } else {
                Ok(())
            }
        }
    }
    impl FsOps for Fault {
        fn create_new(&self, p: &Path) -> io::Result<File> {
            self.trip(DurableStep::Create)?;
            RealFs.create_new(p)
        }
        fn before_write(&self) -> io::Result<()> {
            self.trip(DurableStep::Write)
        }
        fn sync_file(&self, f: &File) -> io::Result<()> {
            self.trip(DurableStep::SyncFile)?;
            RealFs.sync_file(f)
        }
        fn rename(&self, a: &Path, b: &Path) -> io::Result<()> {
            self.trip(DurableStep::Rename)?;
            RealFs.rename(a, b)
        }
        fn open_dir(&self, d: &Path) -> io::Result<File> {
            self.trip(DurableStep::DirOpen)?;
            RealFs.open_dir(d)
        }
        fn sync_dir(&self, d: &File) -> io::Result<()> {
            self.trip(DurableStep::DirSync)?;
            RealFs.sync_dir(d)
        }
        fn remove_file(&self, p: &Path) -> io::Result<()> {
            self.trip(DurableStep::Remove)?;
            RealFs.remove_file(p)
        }
    }

    /// F1.4: `ENOSPC` beim Schreiben oder `fsync` lässt das Ziel unverändert und hinterlässt
    /// keine Temp-Datei (INV-VEC-ATOMIC-1). Schreibfehler vergiften nicht, `fsync`-Fehler schon.
    #[test]
    fn enospc_leaves_target_unchanged_and_removes_tmp() {
        for step in [DurableStep::Write, DurableStep::SyncFile] {
            let d = tempfile::tempdir().unwrap();
            let dest = d.path().join("x.hnsw");
            std::fs::write(&dest, b"OLD").unwrap();
            let res = (|| -> Result<(), DurableError> {
                let mut w = AtomicFileWriter::create_with(Fault::enospc(step), &dest)?;
                w.write_all(b"NEW").map_err(err(DurableStep::Write))?;
                w.commit().map(|_| ())
            })();
            let e = res.expect_err("ENOSPC must surface");
            assert_eq!(e.step, step);
            assert_eq!(e.source.kind(), io::ErrorKind::StorageFull);
            assert_eq!(e.step.poisons(), step == DurableStep::SyncFile);
            assert_eq!(std::fs::read(&dest).unwrap(), b"OLD");
            assert_eq!(tmp_files(d.path()), 0, "temp left behind at {step:?}");
        }
    }

    #[test]
    fn unlink_fault_at_every_step_surfaces_and_poisons() {
        for step in [
            DurableStep::Remove,
            DurableStep::DirOpen,
            DurableStep::DirSync,
        ] {
            let d = tempfile::tempdir().unwrap();
            let dest = d.path().join("u.hnsw");
            std::fs::write(&dest, b"OLD").unwrap();
            let e = unlink_with(&Fault::new(step), &dest).expect_err("fault must surface");
            #[cfg(windows)]
            if step == DurableStep::DirOpen {
                assert_eq!(e.step, DurableStep::DirSync);
                continue;
            }
            assert_eq!(e.step, step);
            assert!(e.step.poisons(), "{step:?} must poison");
            if step == DurableStep::Remove {
                assert_eq!(
                    std::fs::read(&dest).unwrap(),
                    b"OLD",
                    "old file must stay readable"
                );
            } else {
                assert!(!dest.exists(), "unlink happened before {step:?}");
            }
            let state = DurabilityState::new();
            state.observe(&e);
            assert!(state.is_poisoned());
        }
    }

    #[test]
    fn unlink_success_removes_file() {
        let d = tempfile::tempdir().unwrap();
        let dest = d.path().join("ok.hnsw");
        std::fs::write(&dest, b"X").unwrap();
        unlink_durable(&dest).unwrap();
        assert!(!dest.exists());
    }

    fn tmp_files(dir: &Path) -> usize {
        std::fs::read_dir(dir)
            .unwrap()
            .filter(|e| {
                e.as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .ends_with(".tmp")
            })
            .count()
    }

    #[test]
    fn fault_at_every_step_yields_err_and_old_or_no_tmp() {
        let steps = [
            DurableStep::Create,
            DurableStep::Write,
            DurableStep::SyncFile,
            DurableStep::Rename,
            DurableStep::DirOpen,
            DurableStep::DirSync,
        ];
        for step in steps {
            let d = tempfile::tempdir().unwrap();
            let dest = d.path().join("x.hnsw");
            std::fs::write(&dest, b"OLD").unwrap();
            let res = (|| -> Result<(), DurableError> {
                let mut w = AtomicFileWriter::create_with(Fault::new(step), &dest)?;
                w.write_all(b"NEW").map_err(err(DurableStep::Write))?;
                w.commit().map(|_| ())
            })();
            #[cfg(windows)]
            if step == DurableStep::DirOpen {
                // Auf Windows wird bereits sync_parent mit DurableStep::DirSync abgebrochen.
                let e = res.expect_err("fault must surface");
                assert_eq!(e.step, DurableStep::DirSync);
                continue;
            }
            let e = res.expect_err("fault must surface");
            assert_eq!(e.step, step);
            assert_eq!(tmp_files(d.path()), 0, "temp left behind at {step:?}");
            let content = std::fs::read(&dest).unwrap();
            if matches!(step, DurableStep::DirOpen | DurableStep::DirSync) {
                // rename ist erfolgt: neue Generation, nur Durability ungewiss
                assert_eq!(content, b"NEW");
            } else {
                assert_eq!(content, b"OLD", "old generation must survive at {step:?}");
            }
            assert_eq!(
                e.step.poisons(),
                step != DurableStep::Create && step != DurableStep::Write
            );
        }
    }

    #[test]
    fn success_replaces_and_leaves_no_tmp() {
        let d = tempfile::tempdir().unwrap();
        let dest = d.path().join("a.hnsw");
        write_atomic_bytes(&dest, b"one").unwrap();
        write_atomic_bytes(&dest, b"two").unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"two");
        assert_eq!(tmp_files(d.path()), 0);
    }

    #[test]
    fn parallel_writers_do_not_collide() {
        let d = tempfile::tempdir().unwrap();
        let dest = d.path().join("p.hnsw");
        let hs: Vec<_> = (0..8u8)
            .map(|i| {
                let dest = dest.clone();
                std::thread::spawn(move || {
                    for _ in 0..20 {
                        write_atomic_bytes(&dest, &[i; 4096]).unwrap();
                    }
                })
            })
            .collect();
        for h in hs {
            h.join().unwrap();
        }
        let data = std::fs::read(&dest).unwrap();
        assert_eq!(data.len(), 4096);
        assert!(data.iter().all(|b| *b == data[0]), "mixed generation");
        assert_eq!(tmp_files(d.path()), 0);
    }

    #[test]
    fn sweep_removes_only_matching_stale_tmp() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join(".idx.hnsw.1.0.aa.tmp"), b"x").unwrap();
        std::fs::write(d.path().join(".other.1.0.aa.tmp"), b"x").unwrap();
        std::fs::write(d.path().join("idx.hnsw"), b"x").unwrap();
        assert_eq!(sweep_stale_tmp(d.path(), "idx.hnsw").unwrap(), 1);
        assert!(d.path().join("idx.hnsw").exists());
        assert!(d.path().join(".other.1.0.aa.tmp").exists());
    }

    #[test]
    fn poisoning_only_on_sync_class_errors() {
        let s = DurabilityState::new();
        s.observe(&DurableError {
            step: DurableStep::Write,
            source: io::Error::other("x"),
        });
        assert!(!s.is_poisoned());
        s.observe(&DurableError {
            step: DurableStep::SyncFile,
            source: io::Error::other("x"),
        });
        assert!(s.is_poisoned());
        s.clear();
        assert!(!s.is_poisoned());
    }

    #[test]
    fn simulated_dir_sync_unsupported_maps_to_dir_sync_unavailable() {
        struct UnsupportedDirSyncFs(DurableStep);
        impl FsOps for UnsupportedDirSyncFs {
            fn create_new(&self, p: &Path) -> io::Result<File> {
                RealFs.create_new(p)
            }
            fn before_write(&self) -> io::Result<()> {
                Ok(())
            }
            fn sync_file(&self, f: &File) -> io::Result<()> {
                RealFs.sync_file(f)
            }
            fn rename(&self, a: &Path, b: &Path) -> io::Result<()> {
                RealFs.rename(a, b)
            }
            fn open_dir(&self, d: &Path) -> io::Result<File> {
                if self.0 == DurableStep::DirOpen {
                    return Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "dir open unsupported",
                    ));
                }
                RealFs.open_dir(d)
            }
            fn sync_dir(&self, d: &File) -> io::Result<()> {
                if self.0 == DurableStep::DirSync {
                    return Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "dir sync unsupported",
                    ));
                }
                RealFs.sync_dir(d)
            }
            fn remove_file(&self, p: &Path) -> io::Result<()> {
                RealFs.remove_file(p)
            }
        }

        for step in [DurableStep::DirOpen, DurableStep::DirSync] {
            let d = tempfile::tempdir().unwrap();
            let dest = d.path().join("d10.hnsw");
            let mut w = AtomicFileWriter::create_with(UnsupportedDirSyncFs(step), &dest).unwrap();
            w.write_all(b"DATA").unwrap();
            let err = w.commit().expect_err("dir sync failure must surface");
            assert_eq!(err.step, step);
            assert!(err.step.poisons());
        }
    }

    #[cfg(windows)]
    #[test]
    fn windows_dir_sync_returns_dir_sync_unavailable() {
        let d = tempfile::tempdir().unwrap();
        let dest = d.path().join("win.hnsw");
        let err = write_atomic_bytes(&dest, b"WIN").expect_err("Windows dir sync must fail");
        assert_eq!(err.step, DurableStep::DirSync);
        assert!(err.step.poisons());
    }

    #[test]
    fn sweep_skips_directories_and_symlinks() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join(".idx.hnsw.dir.tmp")).unwrap();
        #[cfg(unix)]
        {
            let target = d.path().join("real_target");
            std::fs::write(&target, b"keep").unwrap();
            std::os::unix::fs::symlink(&target, d.path().join(".idx.hnsw.link.tmp")).unwrap();
        }
        assert_eq!(sweep_stale_tmp(d.path(), "idx.hnsw").unwrap(), 0);
        assert!(d.path().join(".idx.hnsw.dir.tmp").is_dir());
        #[cfg(unix)]
        assert!(d.path().join(".idx.hnsw.link.tmp").is_symlink());
    }
}
