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

use crate::dir::DirSyncStatus;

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

/// Fehler der Durable-Write-Sequenz mit Schrittangabe.
#[derive(Debug)]
pub struct DurableError {
    /// Fehlgeschlagener Schritt.
    pub step: DurableStep,
    /// Zugrunde liegender I/O-Fehler.
    pub source: io::Error,
}

/// errno `EIO` (Unix) bzw. `ERROR_IO_DEVICE` (Windows): ein Gerätefehler, dessen Inhalt ungewiss ist.
const EIO_CODE: i32 = if cfg!(windows) { 1117 } else { 5 };

impl DurableError {
    /// Poison-Matrix (SYS-03). Vergiftet wird bei jedem `fsync`-Fehler (`SyncFile`, `DirSync`),
    /// weil ein zweiter `fsync` nach einem Fehler falsch Erfolg melden kann (R-4). Bei allen
    /// anderen Schritten nur bei EIO, weil der Gerätezustand dann ungewiss ist. Alles übrige
    /// (`NotFound`, `EMFILE`, Rechte, `ENOSPC` beim Schreiben) bleibt wiederholbar.
    #[must_use]
    pub fn poisons(&self) -> bool {
        match self.step {
            DurableStep::SyncFile | DurableStep::DirSync => true,
            _ => self.source.raw_os_error() == Some(EIO_CODE),
        }
    }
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

pub(crate) fn err(step: DurableStep) -> impl FnOnce(io::Error) -> DurableError {
    move |source| DurableError { step, source }
}

/// Dateisystem-Naht für Fehlerinjektion (Crash-/Fault-Harness, WP-8).
pub trait FsOps {
    /// Legt die Temp-Datei exklusiv an. Bei `private` hat sie von Anfang an nur den Eigentümer
    /// als Berechtigten (Unix `0600`, Windows Eigentümer-ACL), ohne Fenster mit Standardrechten.
    fn create_new(&self, path: &Path, private: bool) -> io::Result<File>;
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
    /// Ob die Plattform `fsync` auf Verzeichnisse unterstützt (`D-84`). Windows: nein, dort
    /// ist der Verzeichnis-Sync ein planmäßiges `UnsupportedOnPlatform` und kein Fehler.
    fn dir_sync_supported(&self) -> bool {
        !cfg!(windows)
    }
}

/// Echte Dateisystem-Operationen.
#[derive(Debug, Default, Clone, Copy)]
pub struct RealFs;

impl FsOps for RealFs {
    fn create_new(&self, path: &Path, private: bool) -> io::Result<File> {
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        if private {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let file = opts.open(path)?;
        #[cfg(not(unix))]
        if private {
            if let Err(e) = crate::acl_win32::set_restrictive_file_acl(path) {
                #[expect(
                    clippy::let_underscore_must_use,
                    reason = "D-93/none-is-meaning: Aufräumen nach Fehlschlag; der Primärfehler hat Vorrang"
                )]
                let _ = std::fs::remove_file(path);
                return Err(e);
            }
        }
        Ok(file)
    }
    fn before_write(&self) -> io::Result<()> {
        Ok(())
    }
    fn sync_file(&self, file: &File) -> io::Result<()> {
        crate::durability::durable_flush_file(file, true)
    }
    /// Unter Windows `MoveFileExW(REPLACE_EXISTING | WRITE_THROUGH)` (SYS-02), sonst `rename(2)`.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        crate::durability::atomic_rename_durable(from, to)
    }
    fn open_dir(&self, dir: &Path) -> io::Result<File> {
        File::open(dir)
    }
    fn sync_dir(&self, dir: &File) -> io::Result<()> {
        crate::durability::durable_flush_file(dir, true)
    }
    fn remove_file(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_file(path)
    }
}

/// Folgenummer der Temp-Namen. `Relaxed` genügt: Es zählt nur die Eindeutigkeit, die Zahl ordnet
/// keine anderen Speicherzugriffe.
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Namensschema der Temp-Datei neben dem Ziel. Die Namen sind Format auf der Platte (`I-21`):
/// Recovery erkennt verwaiste Reste daran.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TmpScheme {
    /// `.{ziel}.{pid}.{seq}.tmp` (Standard; Vector-Index, Store-`RealFs`).
    #[default]
    Hidden,
    /// `{ziel}.new.{pid}.{seq}` (Manifest: `MANIFEST.new.<pid>.<seq>`).
    NewSuffix,
}

impl TmpScheme {
    /// Erzeugt einen prozess- und aufrufeindeutigen Temp-Pfad neben `dest`.
    #[must_use]
    pub fn tmp_path(self, dest: &Path) -> PathBuf {
        let parent = dest.parent().filter(|p| !p.as_os_str().is_empty());
        let name = dest
            .file_name()
            .map_or_else(|| "index".to_string(), |s| s.to_string_lossy().into_owned());
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let tmp = match self {
            Self::Hidden => format!(".{name}.{pid}.{seq}.tmp"),
            Self::NewSuffix => format!("{name}.new.{pid}.{seq}"),
        };
        parent.map_or_else(|| PathBuf::from(&tmp), |p| p.join(&tmp))
    }

    /// PID des Schreibers, falls `file_name` eine Temp-Datei dieses Schemas genau für das Ziel
    /// `stem` ist. Hinter dem Zielnamen stehen nur PID und Folgenummer, beide rein numerisch.
    fn writer_pid(self, file_name: &str, stem: &str) -> Option<u32> {
        let ids = match self {
            Self::Hidden => file_name
                .strip_prefix('.')
                .and_then(|r| r.strip_prefix(stem))
                .and_then(|r| r.strip_prefix('.'))
                .and_then(|r| r.strip_suffix(".tmp")),
            Self::NewSuffix => file_name
                .strip_prefix(stem)
                .and_then(|r| r.strip_prefix(".new.")),
        };
        let is_number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        ids.and_then(|ids| ids.split_once('.'))
            .filter(|(pid, seq)| is_number(pid) && is_number(seq))
            // Überlange Ziffernfolgen gehören zu keinem Prozess.
            .map(|(pid, _)| pid.parse().unwrap_or(u32::MAX))
    }

    /// Entfernt verwaiste Temp-Dateien dieses Schemas zum Ziel `stem` nach einem Crash (nur reguläre
    /// Dateien). Gibt die Anzahl zurück.
    ///
    /// Unix: Dateien laufender Prozesse (auch des eigenen) bleiben, weil sie gerade geschrieben
    /// werden können. Wird eine PID wiederverwendet, bleibt der Rest bis zum nächsten Lauf liegen.
    /// Prozesse in anderen PID-Namensräumen oder auf anderen Hosts sind nicht erkennbar.
    pub fn sweep(self, dir: &Path, stem: &str) -> io::Result<usize> {
        let mut removed = 0;
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let Some(pid) = self.writer_pid(&entry.file_name().to_string_lossy(), stem) else {
                continue;
            };
            if crate::posix::process_is_alive(pid) {
                continue;
            }
            if !entry.file_type()?.is_file() {
                continue;
            }
            std::fs::remove_file(entry.path())?;
            removed += 1;
        }
        Ok(removed)
    }
}

/// Optionen für atomares Schreiben ([`write_atomic_with`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AtomicWriteOptions {
    /// Nur der Eigentümer darf lesen und schreiben (Unix `0600`, Windows Eigentümer-ACL);
    /// gilt schon für die Temp-Datei und bleibt über `rename` erhalten (`D-123`).
    pub private: bool,
    /// Namensschema der Temp-Datei.
    pub tmp_scheme: TmpScheme,
}

/// Erzeugt einen prozess- und aufrufeindeutigen Temp-Pfad neben `dest` im Standardschema
/// [`TmpScheme::Hidden`]: `.{name}.{pid}.{seq}.tmp`.
#[must_use]
pub fn unique_tmp_path(dest: &Path) -> PathBuf {
    TmpScheme::Hidden.tmp_path(dest)
}

/// `fsync` einer Datei; einziger erlaubter Einstieg für Appends (WAL) außerhalb des Writers.
pub fn sync_file(file: &File) -> io::Result<()> {
    RealFs.sync_file(file)
}

/// `File::sync_all` für Adapter oberhalb von `sys` (`D-109`): Inhalt und Metadaten.
///
/// # Errors
/// Reicht den Fehler des Betriebssystems unverändert weiter.
pub fn sync_file_all(file: &File) -> io::Result<()> {
    file.sync_all()
}

/// `File::sync_data` für Adapter oberhalb von `sys` (`D-109`); genügt nur ohne Dateiwachstum.
///
/// # Errors
/// Reicht den Fehler des Betriebssystems unverändert weiter.
pub fn sync_file_data(file: &File) -> io::Result<()> {
    file.sync_data()
}

/// Schreibt alle ausstehenden Daten des Dateisystems, auf dem das Verzeichnis `dir` liegt
/// (`syncfs`), zum Beispiel vor dem Ablesen von Gerätezählern.
///
/// Kein Ersatz für [`sync_file`]: Vor Linux 5.8 meldet `syncfs` Schreibfehler nicht, und danach
/// bezieht sich ein Fehler auf irgendeine Datei des Dateisystems.
///
/// # Errors
/// Fehler beim Öffnen oder von `syncfs`; ohne Wiederholung (`R-4`). Außerhalb von Linux
/// [`io::ErrorKind::Unsupported`].
#[cfg(target_os = "linux")]
pub fn syncfs_dir(dir: &Path) -> io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    use std::os::unix::io::AsRawFd;

    let dir = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY)
        .open(dir)?;
    // SAFETY: `dir` hält den Deskriptor für die Dauer des Aufrufs offen; `syncfs` greift auf
    // keinen Speicher dieses Prozesses zu.
    if unsafe { libc::syncfs(dir.as_raw_fd()) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// Fallback auf Nicht-Linux-Plattformen.
#[cfg(not(target_os = "linux"))]
pub fn syncfs_dir(_dir: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "syncfs_dir is only supported on Linux",
    ))
}

/// Verzeichnis-Sync nach einer Veröffentlichung. Ohne Unterstützung der Plattform wird nichts
/// aufgerufen; das ist kein Fehler und vergiftet nichts (SYS-01, `D-84`).
fn sync_parent<F: FsOps>(fs: &F, dest: &Path) -> Result<DirSyncStatus, DurableError> {
    if !fs.dir_sync_supported() {
        return Ok(DirSyncStatus::UnsupportedOnPlatform);
    }
    let parent = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let dir = fs.open_dir(parent).map_err(err(DurableStep::DirOpen))?;
    fs.sync_dir(&dir).map_err(err(DurableStep::DirSync))?;
    Ok(DirSyncStatus::Synced)
}

/// Veröffentlicht eine bereits vollständig geschriebene und synchronisierte Temp-Datei:
/// `rename -> fsync(dir)`. Bei Rename-Fehler wird die Temp-Datei entfernt.
pub fn publish_with<F: FsOps>(
    fs: &F,
    tmp: &Path,
    dest: &Path,
) -> Result<DirSyncStatus, DurableError> {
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
pub fn publish(tmp: &Path, dest: &Path) -> Result<DirSyncStatus, DurableError> {
    publish_with(&RealFs, tmp, dest)
}

/// Entfernt `path` durable: `unlink -> fsync(dir)`. Jeder Fehler wird propagiert
/// (INV-VEC-FSYNC-1); der Aufrufer vergiftet seinen `DurabilityState` per `observe`.
pub fn unlink_with<F: FsOps>(fs: &F, path: &Path) -> Result<(), DurableError> {
    fs.remove_file(path).map_err(err(DurableStep::Remove))?;
    sync_parent(fs, path).map(|_| ())
}

/// [`unlink_with`] auf dem echten Dateisystem.
pub fn unlink_durable(path: &Path) -> Result<(), DurableError> {
    unlink_with(&RealFs, path)
}

/// Quittung eines erfolgreichen Commits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitReceipt {
    /// Ziel der Veröffentlichung.
    pub dest: PathBuf,
    /// Geschriebene Bytes.
    pub bytes: u64,
    /// Ergebnis des Verzeichnis-Syncs. `UnsupportedOnPlatform` heißt: Die Plattform kann es nicht
    /// beweisen (Windows); der Store setzt daraufhin `Health.dir_sync = Unproven`.
    pub dir_sync: DirSyncStatus,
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
    /// Erster Schreibfehler (`write`, `flush`, `seek`); `commit` verweigert dann (I-SYS-2).
    write_failed: Option<(io::ErrorKind, Option<i32>)>,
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
        Self::create_with_opts(fs, dest, &AtomicWriteOptions::default())
    }

    /// Wie [`Self::create_with`], mit Rechte- und Namensoptionen.
    pub fn create_with_opts(
        fs: F,
        dest: &Path,
        opts: &AtomicWriteOptions,
    ) -> Result<Self, DurableError> {
        let tmp = opts.tmp_scheme.tmp_path(dest);
        let file = fs
            .create_new(&tmp, opts.private)
            .map_err(err(DurableStep::Create))?;
        Ok(Self {
            fs,
            tmp,
            dest: dest.to_path_buf(),
            file: Some(file),
            bytes: 0,
            write_failed: None,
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
        let res = match self.file.as_mut() {
            Some(f) => f.seek(pos),
            None => Err(io::Error::other("writer already committed")),
        };
        res.inspect_err(|e| self.remember_failure(e))
    }

    /// Merkt den ersten Fehler, der den Inhalt der Temp-Datei ungewiss macht. `Interrupted`
    /// zählt nicht: `write_all` wiederholt den Aufruf.
    fn remember_failure(&mut self, e: &io::Error) {
        if e.kind() != io::ErrorKind::Interrupted {
            self.write_failed
                .get_or_insert((e.kind(), e.raw_os_error()));
        }
    }

    fn write_counted(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.fs.before_write()?;
        let f = self
            .file
            .as_mut()
            .ok_or_else(|| io::Error::other("writer already committed"))?;
        let n = f.write(buf)?;
        if n == 0 && !buf.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "write returned 0 bytes",
            ));
        }
        self.bytes = self.bytes.checked_add(n as u64).ok_or_else(|| {
            io::Error::new(io::ErrorKind::WriteZero, "durable byte count overflow")
        })?;
        Ok(n)
    }

    /// `fsync(file) -> rename -> fsync(dir)`; jeder Fehler wird propagiert. Schlug vorher ein
    /// Schreibzugriff fehl, wird nichts veröffentlicht und die Temp-Datei entfernt.
    pub fn commit(mut self) -> Result<CommitReceipt, DurableError> {
        let file = self.file.take().ok_or_else(|| DurableError {
            step: DurableStep::Write,
            source: io::Error::other("writer already committed"),
        })?;
        if let Some((kind, errno)) = self.write_failed {
            let source = errno.map_or_else(
                || io::Error::new(kind, "commit nach fehlgeschlagenem Schreibzugriff"),
                io::Error::from_raw_os_error,
            );
            return Err(DurableError {
                step: DurableStep::Write,
                source,
            });
        }
        let r = (|| {
            self.fs
                .sync_file(&file)
                .map_err(err(DurableStep::SyncFile))?;
            drop(file);
            publish_with(&self.fs, &self.tmp, &self.dest)
        })();
        match r {
            Ok(dir_sync) => {
                self.committed = true;
                Ok(CommitReceipt {
                    dest: self.dest.clone(),
                    bytes: self.bytes,
                    dir_sync,
                })
            }
            Err(e) => Err(e), // Drop entfernt die Temp-Datei, falls noch vorhanden
        }
    }
}

impl<F: FsOps> Write for AtomicFileWriter<F> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.write_counted(buf)
            .inspect_err(|e| self.remember_failure(e))
    }
    fn flush(&mut self) -> io::Result<()> {
        let res = match self.file.as_mut() {
            Some(f) => f.flush(),
            None => Ok(()),
        };
        res.inspect_err(|e| self.remember_failure(e))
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
    write_atomic_with(dest, data, &AtomicWriteOptions::default())
}

/// Schreibt `data` atomar nach `dest` mit [`AtomicWriteOptions`] (Rechte, Temp-Namensschema).
pub fn write_atomic_with(
    dest: &Path,
    data: &[u8],
    opts: &AtomicWriteOptions,
) -> Result<CommitReceipt, DurableError> {
    let mut w = AtomicFileWriter::create_with_opts(RealFs, dest, opts)?;
    w.write_all(data).map_err(err(DurableStep::Write))?;
    w.commit()
}

/// Entfernt verwaiste Temp-Dateien (`.{stem}.{pid}.{seq}.tmp`) nach einem Crash. Gibt die Anzahl zurück.
pub fn sweep_stale_tmp(dir: &Path, stem: &str) -> io::Result<usize> {
    TmpScheme::Hidden.sweep(dir, stem)
}

/// Der Zustand ist vergiftet (SYS-15): nach einem `fsync`-Fehler wird nicht erneut synchronisiert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Poisoned;

impl fmt::Display for Poisoned {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Durability-Zustand vergiftet: kein zweiter fsync nach Fehler (R-4)")
    }
}

impl std::error::Error for Poisoned {}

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
        if e.poisons() {
            self.poisoned.store(true, Ordering::Release);
        }
    }
    /// Zurücksetzen, nachdem der Index neu geladen wurde. Öffentlich, weil nur der Besitzer des
    /// Zustands (`contextra-vector`) weiß, wann das geschehen ist.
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
        fn create_new(&self, p: &Path, private: bool) -> io::Result<File> {
            self.trip(DurableStep::Create)?;
            RealFs.create_new(p, private)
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

    #[cfg(target_os = "linux")]
    #[test]
    #[cfg_attr(miri, ignore = "requires OS syncfs")]
    fn syncfs_nur_auf_verzeichnissen() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("a"), b"x").unwrap();
        syncfs_dir(d.path()).unwrap();
        let datei = syncfs_dir(&d.path().join("a")).unwrap_err();
        assert_eq!(datei.kind(), io::ErrorKind::NotADirectory);
        let fehlt = syncfs_dir(&d.path().join("fehlt")).unwrap_err();
        assert_eq!(fehlt.kind(), io::ErrorKind::NotFound);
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
            assert_eq!(e.poisons(), step == DurableStep::SyncFile);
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
            // SYS-03: Nur der fsync-Schritt vergiftet bei einer Fehlerart ohne EIO.
            assert_eq!(e.poisons(), step == DurableStep::DirSync, "{step:?}");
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
            assert_eq!(
                state.is_poisoned(),
                step == DurableStep::DirSync,
                "{step:?}"
            );
        }
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync on directory")]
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
                e.poisons(),
                step == DurableStep::SyncFile || step == DurableStep::DirSync
            );
        }
    }

    /// F-1 / I-SYS-2: Ignoriert der Aufrufer einen Schreibfehler, darf `commit` die unvollständige
    /// Datei nicht veröffentlichen.
    #[test]
    fn commit_after_failed_write_is_refused() {
        let d = tempfile::tempdir().unwrap();
        let dest = d.path().join("x.hnsw");
        std::fs::write(&dest, b"OLD").unwrap();
        let mut w =
            AtomicFileWriter::create_with(Fault::enospc(DurableStep::Write), &dest).unwrap();
        assert!(w.write_all(b"NEW").is_err());
        let e = w.commit().expect_err("commit muss verweigern");
        assert_eq!(e.step, DurableStep::Write);
        assert_eq!(e.source.kind(), io::ErrorKind::StorageFull);
        assert_eq!(std::fs::read(&dest).unwrap(), b"OLD");
        assert_eq!(tmp_files(d.path()), 0);
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync on directory")]
    fn success_replaces_and_leaves_no_tmp() {
        let d = tempfile::tempdir().unwrap();
        let dest = d.path().join("a.hnsw");
        write_atomic_bytes(&dest, b"one").unwrap();
        write_atomic_bytes(&dest, b"two").unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"two");
        assert_eq!(tmp_files(d.path()), 0);
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync on directory")]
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
    #[cfg_attr(miri, ignore = "requires OS kill(pid, 0)")]
    fn sweep_removes_only_matching_stale_tmp() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join(".idx.hnsw.2147483647.0.tmp"), b"x").unwrap();
        std::fs::write(d.path().join(".other.2147483647.0.tmp"), b"x").unwrap();
        std::fs::write(d.path().join("idx.hnsw"), b"x").unwrap();
        assert_eq!(sweep_stale_tmp(d.path(), "idx.hnsw").unwrap(), 1);
        assert!(d.path().join("idx.hnsw").exists());
        assert!(d.path().join(".other.2147483647.0.tmp").exists());
    }

    /// F-6: Temp-Dateien eines längeren Zielnamens gehören nicht zum kürzeren.
    #[test]
    fn sweep_spares_longer_target_names() {
        let d = tempfile::tempdir().unwrap();
        let fremd = [
            ".idx.hnswlonger.2147483647.2.tmp",
            ".idx.hnsw.bak.2147483647.2.tmp",
            ".idx.hnsw.2147483647.2.3.tmp",
            ".idx.hnsw.2147483647.tmp",
            ".idx.hnsw..2.tmp",
            ".idx.hnsw.a.2.tmp",
        ];
        for name in fremd {
            std::fs::write(d.path().join(name), b"x").unwrap();
        }
        assert_eq!(sweep_stale_tmp(d.path(), "idx.hnsw").unwrap(), 0);
    }

    /// Jeder erzeugte Name wird von seinem Schema für genau sein Ziel erkannt.
    #[test]
    fn tmp_names_match_exactly_their_target() {
        let ziele = ["a", "a.1", "a.new", ".a", "a.tmp", "ab"];
        for scheme in [TmpScheme::Hidden, TmpScheme::NewSuffix] {
            for ziel in ziele {
                let tmp = scheme.tmp_path(Path::new(ziel));
                let name = tmp.to_str().unwrap();
                for stem in ziele {
                    assert_eq!(
                        scheme.writer_pid(name, stem).is_some(),
                        stem == ziel,
                        "{name} / {stem}"
                    );
                }
            }
        }
    }

    /// PIDs oberhalb von `pid_max` gehören nie zu einem Prozess.
    const TOTE_PID: i32 = i32::MAX;

    /// Temp-Dateien laufender Prozesse sind womöglich mitten im Schreiben und bleiben liegen.
    #[cfg(unix)]
    #[cfg_attr(miri, ignore = "requires OS kill(pid, 0)")]
    #[test]
    fn sweep_spares_live_writers() {
        let d = tempfile::tempdir().unwrap();
        let eigene = format!(".idx.{}.0.tmp", std::process::id());
        // PID 1 gehört einem fremden Benutzer (`EPERM`), lebt aber.
        let init = ".idx.1.0.tmp".to_string();
        let tot = format!(".idx.{TOTE_PID}.0.tmp");
        for name in [&eigene, &init, &tot] {
            std::fs::write(d.path().join(name), b"x").unwrap();
        }
        assert_eq!(sweep_stale_tmp(d.path(), "idx").unwrap(), 1);
        assert!(d.path().join(eigene).exists());
        assert!(d.path().join(init).exists());
        assert!(!d.path().join(tot).exists());
    }

    /// Jeder erzeugte Temp-Name gehört zu genau seinem Ziel, auch wenn Zielnamen Präfixe
    /// voneinander sind oder selbst Punkte, Ziffern und Suffixe des Schemas enthalten.
    #[test]
    fn tmp_names_belong_to_exactly_one_target() {
        let ziele = [
            "a",
            "a.1",
            "a.1.2",
            "a.new",
            "a.new.1",
            "a.tmp",
            ".a",
            "a.1.2.tmp",
            "ab",
            "1",
        ];
        for schema in [TmpScheme::Hidden, TmpScheme::NewSuffix] {
            for ziel in ziele {
                let tmp = schema.tmp_path(Path::new(ziel));
                let name = tmp.to_string_lossy();
                for stem in ziele {
                    assert_eq!(
                        schema.writer_pid(&name, stem),
                        (stem == ziel).then(std::process::id),
                        "{schema:?}: {name} gegen {stem}"
                    );
                }
            }
        }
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
            fn create_new(&self, p: &Path, private: bool) -> io::Result<File> {
                RealFs.create_new(p, private)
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
            assert_eq!(err.poisons(), step == DurableStep::DirSync);
        }
    }

    /// Simuliert eine Plattform ohne Verzeichnis-`fsync` (Windows, D-84). Zählt Aufrufe von
    /// `sync_dir`; die sollen dort nie passieren, und ein Aufruf schlägt absichtlich fehl.
    struct NoDirSyncFs {
        dir_sync_calls: std::cell::Cell<u32>,
    }

    impl FsOps for NoDirSyncFs {
        fn create_new(&self, p: &Path, private: bool) -> io::Result<File> {
            RealFs.create_new(p, private)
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
            RealFs.open_dir(d)
        }
        fn sync_dir(&self, _d: &File) -> io::Result<()> {
            self.dir_sync_calls.set(self.dir_sync_calls.get() + 1);
            Err(io::Error::other(
                "sync_dir darf auf dieser Plattform nicht laufen",
            ))
        }
        fn remove_file(&self, p: &Path) -> io::Result<()> {
            RealFs.remove_file(p)
        }
        fn dir_sync_supported(&self) -> bool {
            false
        }
    }

    /// SYS-01: Ohne Verzeichnis-Sync (Windows) ist die Veröffentlichung erfolgreich und
    /// meldet `UnsupportedOnPlatform`. Ein Fehler oder eine Vergiftung entsteht dadurch nicht.
    #[test]
    fn publish_without_dir_sync_support_is_ok_and_reports_unsupported() {
        let d = tempfile::tempdir().unwrap();
        let tmp = d.path().join(".win.hnsw.tmp");
        let dest = d.path().join("win.hnsw");
        std::fs::write(&tmp, b"WIN").unwrap();
        let fs = NoDirSyncFs {
            dir_sync_calls: std::cell::Cell::new(0),
        };
        let status = publish_with(&fs, &tmp, &dest).expect("publish muss ohne Dir-Sync gelingen");
        assert_eq!(status, DirSyncStatus::UnsupportedOnPlatform);
        assert_eq!(
            fs.dir_sync_calls.get(),
            0,
            "sync_dir darf nicht aufgerufen werden"
        );
        assert_eq!(std::fs::read(&dest).unwrap(), b"WIN");
    }

    /// Der Commit-Pfad reicht den Status in die Quittung durch.
    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync on directory")]
    fn commit_receipt_carries_dir_sync_status() {
        let d = tempfile::tempdir().unwrap();
        let receipt = write_atomic_bytes(&d.path().join("r.hnsw"), b"R").unwrap();
        assert_eq!(receipt.dir_sync, DirSyncStatus::Synced);
    }

    /// SYS-03: Poison-Matrix (Schritt × Fehlerart). `fsync`-Fehler vergiften immer (R-4, kein
    /// zweiter `fsync`). EIO vergiftet in jedem Schritt. Alles andere bleibt wiederholbar.
    #[test]
    fn poison_matrix_by_step_and_error_kind() {
        const EIO: i32 = if cfg!(windows) { 1117 } else { 5 };
        let eio = || io::Error::from_raw_os_error(EIO);
        let other = || io::Error::other("x");
        let notfound = || io::Error::new(io::ErrorKind::NotFound, "x");
        let denied = || io::Error::new(io::ErrorKind::PermissionDenied, "x");
        let full = || io::Error::new(io::ErrorKind::StorageFull, "x");
        let cases: [(DurableStep, io::Error, bool); 12] = [
            (DurableStep::SyncFile, other(), true),
            (DurableStep::SyncFile, notfound(), true),
            (DurableStep::DirSync, denied(), true),
            (DurableStep::DirSync, full(), true),
            (DurableStep::Rename, eio(), true),
            (DurableStep::Rename, notfound(), false),
            (DurableStep::Rename, denied(), false),
            (DurableStep::DirOpen, notfound(), false),
            (DurableStep::Remove, eio(), true),
            (DurableStep::Remove, notfound(), false),
            (DurableStep::Write, full(), false),
            (DurableStep::Create, eio(), true),
        ];
        for (step, source, expect) in cases {
            let state = DurabilityState::new();
            state.observe(&DurableError { step, source });
            assert_eq!(state.is_poisoned(), expect, "Schritt {step:?}");
        }
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS kill(pid, 0)")]
    fn sweep_skips_directories_and_symlinks() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join(".idx.hnsw.2147483647.1.tmp")).unwrap();
        #[cfg(unix)]
        {
            let target = d.path().join("real_target");
            std::fs::write(&target, b"keep").unwrap();
            std::os::unix::fs::symlink(&target, d.path().join(".idx.hnsw.2147483647.2.tmp"))
                .unwrap();
        }
        assert_eq!(sweep_stale_tmp(d.path(), "idx.hnsw").unwrap(), 0);
        assert!(d.path().join(".idx.hnsw.2147483647.1.tmp").is_dir());
        #[cfg(unix)]
        assert!(d.path().join(".idx.hnsw.2147483647.2.tmp").is_symlink());
    }

    /// Golden (I-21): beide Temp-Schemata bleiben bytegleich; `private` setzt 0600 schon an der
    /// Temp-Datei; das Aufräumen erfasst je Schema nur die eigenen Reste.
    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync on directory")]
    fn write_atomic_private_sets_0600_and_scheme() {
        let d = tempfile::tempdir().unwrap();
        let pid = std::process::id();

        let hidden = TmpScheme::Hidden.tmp_path(&d.path().join("idx.hnsw"));
        let name = hidden.file_name().unwrap().to_string_lossy().into_owned();
        let prefix = format!(".idx.hnsw.{pid}.");
        assert!(
            name.starts_with(&prefix) && name.ends_with(".tmp"),
            "{name}"
        );
        let seq = &name[prefix.len()..name.len() - ".tmp".len()];
        assert!(seq.parse::<u64>().is_ok(), "{name}");

        let manifest = TmpScheme::NewSuffix.tmp_path(&d.path().join("MANIFEST"));
        let name = manifest.file_name().unwrap().to_string_lossy().into_owned();
        let prefix = format!("MANIFEST.new.{pid}.");
        assert!(name.starts_with(&prefix), "{name}");
        assert!(name[prefix.len()..].parse::<u64>().is_ok(), "{name}");

        let opts = AtomicWriteOptions {
            private: true,
            tmp_scheme: TmpScheme::NewSuffix,
        };
        let dest = d.path().join("MANIFEST");
        let receipt = write_atomic_with(&dest, b"geheim", &opts).unwrap();
        assert_eq!(receipt.bytes, 6);
        assert_eq!(std::fs::read(&dest).unwrap(), b"geheim");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&dest).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }

        // Standard bleibt das bisherige Verhalten (Hidden, ohne Rechteeinschränkung).
        assert_eq!(AtomicWriteOptions::default().tmp_scheme, TmpScheme::Hidden);
        assert!(!AtomicWriteOptions::default().private);

        std::fs::write(d.path().join(format!("MANIFEST.new.{TOTE_PID}.7")), b"x").unwrap();
        std::fs::write(d.path().join(".MANIFEST.2147483647.2.tmp"), b"x").unwrap();
        std::fs::write(d.path().join("MANIFEST.newer"), b"x").unwrap();
        assert_eq!(TmpScheme::NewSuffix.sweep(d.path(), "MANIFEST").unwrap(), 1);
        assert_eq!(TmpScheme::Hidden.sweep(d.path(), "MANIFEST").unwrap(), 1);
        assert!(dest.exists());
        assert!(d.path().join("MANIFEST.newer").exists());
    }
}
