//! # Hardlink-Cloner für physische SSTables mit MVCC-Snapshot-Pinning
//!
//! Dieses Modul ermöglicht schnelles Klonen von SSTables auf Dateisystem-Ebene via Hardlinks.
//!
//! ## Ring & Rolle
//! Gehört zu **Ring 1 (Persistenz)**. SSTables (Sorted String Tables) sind die unveränderlichen
//! Datendateien der LSM-Speicherengine. Dieses Modul erlaubt O(1) Copy-on-Write Klone beim
//! Forking von Agenten-Zuständen.
//!
//! ## Architektur & Copy-on-Write
//! Erzeugt einen Hardlink-Klon aller **fertigen** `*.sst`-Dateien des Quellverzeichnisses in ein
//! neues Zielverzeichnis. Während des gesamten Klonvorgangs wird ein aktiver Pin in der
//! `SnapshotRegistry` gehalten, damit Compaction oder GC keine SSTables löschen.
//!
//! ## Quelle der Wahrheit (Annahme, D-08)
//! Die Soll-Quelle für „SSTs zum Stand `seq_no`“ ist der Manifest-Eintrag (`docs/SPEC.md` §6.7,
//! `crates/contextra-store/PLAN.md` `V4`). Dieses Crate kann das Manifest nicht lesen. Bis zum
//! Umzug gilt deshalb ein Verzeichnis-Scan: `seq_no` pinnt nur und **filtert nicht**; später
//! entstandene SSTables werden mitgenommen. `MANIFEST` wird nicht geklont. Fertige SSTables
//! heißen `*.sst`, weil der Store sie unter einem Temp-Namen baut und erst danach umbenennt.
//!
//! ## Atomarität
//! Aufbau in einem Staging-Verzeichnis neben dem Ziel, `fsync` jeder Datei, `sync_dir` des
//! Stagings, `rename` auf den Zielnamen, `sync_dir` des Elternverzeichnisses. Ein Fehler wird
//! gemeldet und nie durch einen zweiten `fsync` wiederholt (SPEC R-4). Nach einem Absturz kann
//! ein Staging-Verzeichnis `.<ziel>.partial-*` liegen bleiben; es ist nie ein Checkpoint.
//!
//! ## Copy-on-Write und Dateikopie-Fallback
//! Hardlinks werden bevorzugt. Schlagen sie fehl (anderes Volume, NTFS-Linklimit,
//! Dateisystem ohne Hardlinks), wird die Datei vollständig kopiert (`fs::copy`).

#![allow(unexpected_cfgs)]

// FILE-CONTEXT
// STAND: 2026-12-05T00:00:00Z
// ZWECK: Hardlink-Cloner für Agent-Forking und SSTable CoW-Klone.
// INVARIANTEN: Zero-Panic, Ziel vollständig oder nicht vorhanden, Pin während des gesamten I/O.

/// Trait zur Abstraktion von Snapshot-Pinning-Mechanismen während des SSTable-Klonens.
pub trait SnapshotPinner: Send + Sync {
    /// Pinnt eine Sequenznummer und liefert einen RAII-Guard zurück.
    fn pin_seq_no(&self, seq_no: u64) -> Box<dyn std::any::Any + Send + Sync>;
}

impl<F> SnapshotPinner for F
where
    F: Fn(u64) -> Box<dyn std::any::Any + Send + Sync> + Send + Sync,
{
    fn pin_seq_no(&self, seq_no: u64) -> Box<dyn std::any::Any + Send + Sync> {
        (self)(seq_no)
    }
}

impl SnapshotPinner for () {
    fn pin_seq_no(&self, _seq_no: u64) -> Box<dyn std::any::Any + Send + Sync> {
        Box::new(())
    }
}

#[cfg(feature = "mvcc")]
impl SnapshotPinner for Arc<contextra_mvcc::SnapshotRegistry> {
    fn pin_seq_no(&self, seq_no: u64) -> Box<dyn std::any::Any + Send + Sync> {
        Box::new(self.register(seq_no))
    }
}
use contextra_types::{ContextraError, Result};
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(feature = "mvcc")]
use std::sync::Arc;

/// Art eines vorhandenen Verzeichniseintrags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EntryKind {
    File,
    Dir,
}

/// Interne Dateisystem-Naht des Cloners, damit jeder Schritt crash-getestet werden kann.
trait CloneFs {
    /// Löst einen Pfad für den Überlappungsvergleich auf; er muss nicht existieren.
    fn resolve(&self, path: &Path) -> io::Result<PathBuf>;
    /// `None`, wenn der Pfad nicht existiert.
    fn kind(&self, path: &Path) -> io::Result<Option<EntryKind>>;
    fn list(&self, dir: &Path) -> io::Result<Vec<OsString>>;
    /// Legt genau ein Verzeichnis an; `AlreadyExists`, wenn der Name belegt ist.
    fn create_dir(&self, dir: &Path) -> io::Result<()>;
    fn hard_link(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn copy(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn sync_file(&self, path: &Path) -> io::Result<()>;
    fn sync_dir(&self, dir: &Path) -> io::Result<()>;
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn remove_file(&self, path: &Path) -> io::Result<()>;
    fn remove_dir(&self, dir: &Path) -> io::Result<()>;
}

/// Echtes Dateisystem. Läuft ausschließlich im Blocking-Pool.
struct RealFs;

impl CloneFs for RealFs {
    fn resolve(&self, path: &Path) -> io::Result<PathBuf> {
        let absolute = std::path::absolute(path)?;
        for ancestor in absolute.ancestors() {
            match std::fs::canonicalize(ancestor) {
                Ok(base) => {
                    let rest = absolute.strip_prefix(ancestor).map_err(io::Error::other)?;
                    return Ok(base.join(rest));
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
        Ok(absolute)
    }

    fn kind(&self, path: &Path) -> io::Result<Option<EntryKind>> {
        match std::fs::metadata(path) {
            Ok(meta) if meta.is_dir() => Ok(Some(EntryKind::Dir)),
            Ok(_) => Ok(Some(EntryKind::File)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn list(&self, dir: &Path) -> io::Result<Vec<OsString>> {
        std::fs::read_dir(dir)?
            .map(|entry| entry.map(|e| e.file_name()))
            .collect()
    }

    fn create_dir(&self, dir: &Path) -> io::Result<()> {
        std::fs::create_dir(dir)
    }

    fn hard_link(&self, from: &Path, to: &Path) -> io::Result<()> {
        std::fs::hard_link(from, to)
    }

    fn copy(&self, from: &Path, to: &Path) -> io::Result<()> {
        std::fs::copy(from, to).map(|_| ())
    }

    fn sync_file(&self, path: &Path) -> io::Result<()> {
        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        // Windows verlangt für `FlushFileBuffers` ein Handle mit Schreibrecht.
        #[cfg(windows)]
        options.write(true);
        options.open(path)?.sync_all()
    }

    #[cfg(unix)]
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        std::fs::File::open(dir)?.sync_all()
    }

    #[cfg(not(unix))]
    fn sync_dir(&self, _dir: &Path) -> io::Result<()> {
        // Verzeichnis-Handles sind hier nicht synchronisierbar (wie im Store).
        Ok(())
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        std::fs::rename(from, to)
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_file(path)
    }

    fn remove_dir(&self, dir: &Path) -> io::Result<()> {
        std::fs::remove_dir(dir)
    }
}

fn parent_of(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

/// Namen der fertigen SSTables, sortiert. Temp-Dateien enden nie auf `.sst`.
fn finished_sstables<F: CloneFs>(fs: &F, source: &Path) -> Result<Vec<OsString>> {
    let mut names = Vec::new();
    for name in fs.list(source)? {
        if Path::new(&name).extension().is_some_and(|ext| ext == "sst")
            && fs.kind(&source.join(&name))? == Some(EntryKind::File)
        {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

/// Legt fehlende Verzeichnisse dauerhaft an (je Ebene `sync_dir` des Elternverzeichnisses).
fn create_dirs_durably<F: CloneFs>(fs: &F, dir: &Path) -> Result<()> {
    let mut missing = Vec::new();
    let mut current = dir;
    while current != Path::new(".") && fs.kind(current)?.is_none() {
        missing.push(current);
        current = parent_of(current);
    }
    for path in missing.into_iter().rev() {
        match fs.create_dir(path) {
            Ok(()) => {}
            // Parallel angelegt: das folgende `sync_dir` sichert den Eintrag trotzdem.
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }
        fs.sync_dir(parent_of(path))?;
    }
    Ok(())
}

/// Legt ein exklusives Staging-Verzeichnis neben dem Ziel an.
fn create_staging<F: CloneFs>(fs: &F, target: &Path) -> Result<PathBuf> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    const ATTEMPTS: u32 = 1024;
    let name = target
        .file_name()
        .ok_or_else(|| ContextraError::invalid_input("checkpoint target has no directory name"))?;
    for _ in 0..ATTEMPTS {
        let mut staging_name = OsString::from(".");
        staging_name.push(name);
        staging_name.push(format!(
            ".partial-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let staging = parent_of(target).join(staging_name);
        match fs.create_dir(&staging) {
            Ok(()) => return Ok(staging),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }
    }
    Err(ContextraError::Io(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "no free checkpoint staging directory",
    )))
}

/// Füllt das Staging-Verzeichnis und macht Dateien und Einträge dauerhaft.
fn fill_staging<F: CloneFs>(
    fs: &F,
    source: &Path,
    names: &[OsString],
    staging: &Path,
) -> Result<()> {
    for name in names {
        let from = source.join(name);
        let to = staging.join(name);
        if let Err(link_err) = fs.hard_link(&from, &to) {
            tracing::warn!(
                source = %from.display(),
                target = %to.display(),
                error = %link_err,
                "Hardlink creation failed; falling back to byte-for-byte file copy"
            );
            if let Err(copy_err) = fs.copy(&from, &to) {
                return Err(link_or_copy_error(&from, &to, &link_err, copy_err));
            }
        }
        fs.sync_file(&to)?;
    }
    fs.sync_dir(staging)?;
    Ok(())
}

/// Veröffentlicht das fertige Staging-Verzeichnis unter dem Zielnamen.
fn publish<F: CloneFs>(fs: &F, staging: &Path, target: &Path, replace_empty: bool) -> Result<()> {
    if replace_empty {
        // Schlägt fehl, falls das Ziel inzwischen belegt wurde.
        fs.remove_dir(target)?;
    }
    fs.rename(staging, target)?;
    if let Err(sync_err) = fs.sync_dir(parent_of(target)) {
        // Nicht nachweislich dauerhaft: zurückziehen, ohne den `fsync` zu wiederholen.
        if let Err(undo_err) = fs.rename(target, staging) {
            tracing::error!(
                target = %target.display(),
                error = %undo_err,
                "checkpoint target is complete but not durable and could not be withdrawn"
            );
        }
        return Err(sync_err.into());
    }
    Ok(())
}

/// Entfernt ein verworfenes Staging-Verzeichnis. Der Aufrufer meldet den ursprünglichen Fehler;
/// Fehler beim Aufräumen werden protokolliert.
fn discard_staging<F: CloneFs>(fs: &F, staging: &Path, names: &[OsString]) {
    let cleanup = || -> io::Result<()> {
        if fs.kind(staging)?.is_none() {
            return Ok(());
        }
        for name in names {
            let path = staging.join(name);
            if fs.kind(&path)?.is_some() {
                fs.remove_file(&path)?;
            }
        }
        fs.remove_dir(staging)
    };
    if let Err(error) = cleanup() {
        tracing::error!(
            staging = %staging.display(),
            error = %error,
            "failed to remove checkpoint staging directory"
        );
    }
}

/// Klont synchron: Ziel ist danach vollständig und dauerhaft oder die Funktion liefert `Err`.
fn clone_into<F: CloneFs>(fs: &F, source: &Path, target: &Path) -> Result<Vec<PathBuf>> {
    let real_source = fs.resolve(source)?;
    let real_target = fs.resolve(target)?;
    if real_source.starts_with(&real_target) || real_target.starts_with(&real_source) {
        return Err(ContextraError::invalid_input(
            "checkpoint source and target directories overlap",
        ));
    }
    let names = finished_sstables(fs, source)?;
    let replace_empty = match fs.kind(target)? {
        None => false,
        Some(EntryKind::Dir) if fs.list(target)?.is_empty() => true,
        Some(_) => {
            return Err(ContextraError::invalid_input(
                "checkpoint target already exists and is not an empty directory",
            ))
        }
    };
    create_dirs_durably(fs, parent_of(target))?;
    let staging = create_staging(fs, target)?;
    if let Err(error) = fill_staging(fs, source, &names, &staging)
        .and_then(|()| publish(fs, &staging, target, replace_empty))
    {
        discard_staging(fs, &staging, &names);
        return Err(error);
    }
    Ok(names.iter().map(|name| target.join(name)).collect())
}

fn link_or_copy_error(
    from: &Path,
    to: &Path,
    link_err: &io::Error,
    copy_err: io::Error,
) -> ContextraError {
    if is_cross_device_error(link_err) {
        ContextraError::cross_device_link(from.to_string_lossy(), to.to_string_lossy())
    } else {
        ContextraError::Io(copy_err)
    }
}

#[cfg(not(loom))]
async fn run_blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| ContextraError::Storage(format!("checkpoint clone task failed: {e}")))?
}

#[cfg(loom)]
async fn run_blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    work()
}

// ANCHOR[contextra-checkpoint:CLONE-001]
/// Ergebnisstruktur einer durchgeführten Hardlink-Klon-Operation für SSTables.
///
/// # Zweck
/// Liefert dem Aufrufer die Sequenznummer sowie die Liste aller erfolgreich verknüpften
/// oder kopierten Zieldateien.
///
/// # Felder
/// - `source_seq_no`: Die gepinnte und geklonte Quell-Sequenznummer.
/// - `linked_files`: Liste der im Zielverzeichnis erzeugten Pfade.
///
/// Ein WAL-Tail-Offset wird nicht geliefert: Dieses Crate kann ihn nicht ermitteln.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardlinkCloneResult {
    /// Die gepinnte und geklonte Quell-Sequenznummer.
    pub source_seq_no: u64,
    /// Liste der Zielpfade, die als Hardlinks oder Kopien erzeugt wurden.
    pub linked_files: Vec<PathBuf>,
}

// ANCHOR[contextra-checkpoint:CLONE-002]
/// Trait für die Schnittstelle zum physischen SSTable-Klonen via Hardlinks.
///
/// # Zweck
/// Abstrahiert das Dateisystem-Klonen für Tests und verschiedene Plattformen.
///
/// # Windows NTFS Limit
/// Unter Windows ist `CreateHardLink` NTFS-exklusiv und auf maximal **1023 Links** pro Datei limitiert.
/// Bei Überschreitung oder dateisystemübergreifenden Links wird [`ContextraError::CrossDeviceLink`] gemeldet.
pub trait CheckpointHardlinkCloner: Send + Sync {
    /// Klont alle fertigen `*.sst`-Dateien des Quellverzeichnisses atomar ins Zielverzeichnis.
    /// `seq_no` wird nur gepinnt, nicht gefiltert (siehe Moduldoku).
    ///
    /// Hält während der Operation einen aktiven `SnapshotRegistry`-Pin auf `seq_no`.
    ///
    /// # Parameter
    /// - `seq_no`: Sequenznummer des MVCC-Snapshots.
    /// - `source_dir`: Quellverzeichnis mit bestehenden `.sst`-Dateien.
    /// - `target_dir`: Zielverzeichnis; darf nicht existieren oder muss leer sein.
    /// - `snapshot_registry`: Referenz auf die MVCC-Snapshot-Registry zum Pinning.
    ///
    /// # Fehler
    /// Gibt einen Fehler zurück bei Dateisystemproblemen, belegtem Ziel, überlappenden Pfaden
    /// oder unauflösbaren Link-Konflikten. Nach `Err` existiert kein Teilstand im Ziel.
    fn clone_sstable_hardlinks<'a>(
        &'a self,
        seq_no: u64,
        source_dir: &'a Path,
        target_dir: &'a Path,
        snapshot_pinner: &'a (dyn SnapshotPinner + 'a),
    ) -> contextra_ports::BoxFuture<'a, Result<HardlinkCloneResult>>;
}

// ANCHOR[contextra-checkpoint:CLONE-003]
/// Produktive Implementierung von [`CheckpointHardlinkCloner`].
///
/// Führt die Dateisystem-Operationen im Blocking-Pool aus.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultHardlinkCloner;

impl DefaultHardlinkCloner {
    /// Erzeugt eine neue Instanz von [`DefaultHardlinkCloner`].
    pub fn new() -> Self {
        Self
    }
}

impl CheckpointHardlinkCloner for DefaultHardlinkCloner {
    // ANCHOR[contextra-checkpoint:CLONE-004]
    fn clone_sstable_hardlinks<'a>(
        &'a self,
        seq_no: u64,
        source_dir: &'a Path,
        target_dir: &'a Path,
        snapshot_pinner: &'a (dyn SnapshotPinner + 'a),
    ) -> contextra_ports::BoxFuture<'a, Result<HardlinkCloneResult>> {
        Box::pin(async move {
            let pin = snapshot_pinner.pin_seq_no(seq_no);
            let source = source_dir.to_path_buf();
            let target = target_dir.to_path_buf();
            let linked_files = run_blocking(move || {
                // Der Pin wandert in die Blocking-Task: auch bei abgebrochener Future bleibt er
                // gesetzt, bis das letzte Dateisystem-I/O beendet ist.
                let _pin = pin;
                clone_into(&RealFs, &source, &target)
            })
            .await?;

            Ok(HardlinkCloneResult {
                source_seq_no: seq_no,
                linked_files,
            })
        })
    }
}

// ANCHOR[contextra-checkpoint:CLONE-005]
/// Hilfsfunktion zur Erkennung plattformspezifischer Cross-Device-Link-Fehler (z. B. EXDEV).
///
/// # Ablauf:
/// Prüft sowohl `ErrorKind::CrossesDevices` als auch die systemeigenen Fehlercodes (Unix: 18, Windows: 17).
fn is_cross_device_error(err: &std::io::Error) -> bool {
    if err.kind() == std::io::ErrorKind::CrossesDevices {
        return true;
    }
    if let Some(code) = err.raw_os_error() {
        // NOTE: Unix EXDEV (18), Windows ERROR_NOT_SAME_DEVICE (17)
        return code == 18 || code == 17;
    }
    false
}

#[cfg(test)]
#[cfg(not(loom))]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use contextra_ports::{Vfs, VfsOpenOptions};
    use contextra_testkit::crash_vfs::{
        for_each_crash_point, CrashPolicy, CrashSeed, CrashVfs, ErrKind, Scenario,
    };
    use std::cell::Cell;

    const SOURCE: &str = "/data/source";
    const PARENT: &str = "/data/out";
    const TARGET: &str = "/data/out/cp";
    const FILES: [(&str, &[u8]); 2] = [("a.sst", b"alpha-table"), ("b.sst", b"beta-table")];

    struct VfsFs {
        vfs: CrashVfs,
        links_fail: bool,
        syncs: Cell<u32>,
    }

    impl VfsFs {
        fn new(vfs: CrashVfs, links_fail: bool) -> Self {
            Self {
                vfs,
                links_fail,
                syncs: Cell::new(0),
            }
        }
    }

    fn io_of(error: ContextraError) -> io::Error {
        match error {
            ContextraError::Io(e) => e,
            other => io::Error::other(other.to_string()),
        }
    }

    fn write_file(vfs: &CrashVfs, path: &Path, data: &[u8]) -> io::Result<()> {
        let opts = VfsOpenOptions {
            write: true,
            create_new: true,
            ..VfsOpenOptions::read_only()
        };
        let file = vfs.open(path, &opts).map_err(io_of)?;
        file.write_at(data, 0)?;
        Ok(())
    }

    fn sync_path(vfs: &CrashVfs, path: &Path) -> io::Result<()> {
        vfs.open(path, &VfsOpenOptions::read_only())
            .map_err(io_of)?
            .sync_all()
    }

    impl CloneFs for VfsFs {
        fn resolve(&self, path: &Path) -> io::Result<PathBuf> {
            Ok(path.to_path_buf())
        }
        fn kind(&self, path: &Path) -> io::Result<Option<EntryKind>> {
            if !self.vfs.exists(path).map_err(io_of)? {
                return Ok(None);
            }
            Ok(Some(match self.vfs.list_dir(path) {
                Ok(_) => EntryKind::Dir,
                Err(_) => EntryKind::File,
            }))
        }
        fn list(&self, dir: &Path) -> io::Result<Vec<OsString>> {
            let names = self.vfs.list_dir(dir).map_err(io_of)?;
            Ok(names.into_iter().map(OsString::from).collect())
        }
        fn create_dir(&self, dir: &Path) -> io::Result<()> {
            if self.vfs.exists(dir).map_err(io_of)? {
                return Err(io::ErrorKind::AlreadyExists.into());
            }
            self.vfs.create_dir_all(dir).map_err(io_of)
        }
        fn hard_link(&self, from: &Path, to: &Path) -> io::Result<()> {
            if self.links_fail {
                return Err(io::ErrorKind::Unsupported.into());
            }
            self.vfs.link(from, to)
        }
        fn copy(&self, from: &Path, to: &Path) -> io::Result<()> {
            let data = self.vfs.read(from).map_err(io_of)?;
            write_file(&self.vfs, to, &data)
        }
        fn sync_file(&self, path: &Path) -> io::Result<()> {
            self.syncs.set(self.syncs.get() + 1);
            sync_path(&self.vfs, path)
        }
        fn sync_dir(&self, dir: &Path) -> io::Result<()> {
            self.syncs.set(self.syncs.get() + 1);
            self.vfs.sync_dir(dir).map_err(io_of)
        }
        fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
            self.vfs.rename(from, to).map_err(io_of)
        }
        fn remove_file(&self, path: &Path) -> io::Result<()> {
            self.vfs.remove_file(path).map_err(io_of)
        }
        fn remove_dir(&self, _dir: &Path) -> io::Result<()> {
            // `CrashVfs` kann keine Verzeichnisse entfernen.
            Err(io::ErrorKind::Unsupported.into())
        }
    }

    fn prepare(vfs: &CrashVfs) -> io::Result<()> {
        for dir in [SOURCE, PARENT] {
            vfs.create_dir_all(Path::new(dir)).map_err(io_of)?;
        }
        for dir in ["/", "/data"] {
            vfs.sync_dir(Path::new(dir)).map_err(io_of)?;
        }
        for (name, data) in FILES {
            let path = Path::new(SOURCE).join(name);
            write_file(vfs, &path, data)?;
            sync_path(vfs, &path)?;
        }
        vfs.sync_dir(Path::new(SOURCE)).map_err(io_of)
    }

    fn target_is_complete(vfs: &CrashVfs) -> std::result::Result<(), String> {
        let target = Path::new(TARGET);
        let names = vfs.list_dir(target).map_err(|e| e.to_string())?;
        if names != ["a.sst", "b.sst"] {
            return Err(format!("incomplete target: {names:?}"));
        }
        for (name, data) in FILES {
            let read = vfs.read(&target.join(name)).map_err(|e| e.to_string())?;
            if read != data {
                return Err(format!("{name} has wrong content: {read:?}"));
            }
        }
        Ok(())
    }

    fn crash_matrix(links_fail: bool) {
        let report = for_each_crash_point(
            |vfs| {
                let vfs = vfs.clone();
                Scenario::new(move || {
                    prepare(&vfs).map_err(|e| e.to_string())?;
                    let fs = VfsFs::new(vfs.clone(), links_fail);
                    clone_into(&fs, Path::new(SOURCE), Path::new(TARGET))
                        .map(|_| ())
                        .map_err(|e| e.to_string())
                })
            },
            &[
                CrashPolicy::DropUnsynced,
                CrashPolicy::TornTail { sector: 1 },
                CrashPolicy::PartialNamespace,
                CrashPolicy::KeepAll,
            ],
            |vfs, _point| {
                if vfs.exists(Path::new(TARGET)).map_err(|e| e.to_string())? {
                    target_is_complete(vfs)?;
                }
                Ok(())
            },
        );
        let report = report.unwrap_or_else(|failure| panic!("{failure}"));
        assert!(!report.sampled && report.total_ops > 0);
    }

    #[test]
    fn crash_at_every_step_leaves_target_absent_or_complete_with_links() {
        crash_matrix(false);
    }

    #[test]
    fn crash_at_every_step_leaves_target_absent_or_complete_with_copies() {
        crash_matrix(true);
    }

    #[test]
    fn successful_clone_survives_power_loss() {
        for links_fail in [false, true] {
            let vfs = CrashVfs::new(CrashSeed(7));
            prepare(&vfs).unwrap();
            let fs = VfsFs::new(vfs.clone(), links_fail);
            clone_into(&fs, Path::new(SOURCE), Path::new(TARGET)).unwrap();
            target_is_complete(&vfs.restart(CrashPolicy::DropUnsynced)).unwrap();
        }
    }

    #[test]
    fn failed_fsync_is_reported_once_and_publishes_nothing() {
        // `after` = erfolgreiche Syncs vor dem Fehler: 2 Dateien, Staging, Elternverzeichnis.
        for after in 0..4 {
            let vfs = CrashVfs::new(CrashSeed(11));
            prepare(&vfs).unwrap();
            vfs.fail_sync(Path::new(PARENT), u64::from(after), ErrKind::Io);
            let fs = VfsFs::new(vfs.clone(), false);

            let result = clone_into(&fs, Path::new(SOURCE), Path::new(TARGET));

            assert!(result.is_err(), "sync fault {after} swallowed");
            assert_eq!(fs.syncs.get(), after + 1, "sync after failed fsync");
            assert!(!vfs.exists(Path::new(TARGET)).unwrap());
        }
    }
}
