//! # Virtuelles Dateisystem mit deterministischer Fehlerinjektion (`fault_vfs`)
//!
//! Dieses Modul stellt mit [`FaultVfs`] ein In-Memory-Dateisystem bereit, das I/O-Fehler,
//! Abstürze und `fsync`-Verweigerungen gezielt nach einer konfigurierbaren Anzahl von
//! Operationen injizieren kann.
//!
//! ## Ring & Architektur-Einordnung
//! - **Ring:** Werkzeug / Tooling
//! - **Regel 5 (SPEC §3.2):** I/O nur über Vfs; `fsync`-Fehler müssen strikt propagiert werden.
//! - **Regel 10 (SPEC §3.2):** Fail-Closed: Schlägt ein I/O- oder sync-Aufruf fehl, darf das
//!   System keinen Teilerfolg vortäuschen oder in einen inkonsistenten Zustand verfallen.
//!
//! ## Funktionsweise der Fehlerinjektion
//! Über [`FaultConfig`] wird konfiguriert, nach wie vielen erfolgreichen Schreib-,
//! Lese- oder Sync-Operationen ein synthetischer I/O-Fehler ausgelöst wird:
//! - `fail_writes_after`: Gibt nach N erfolgreichen Schreibvorgängen einen Fehler zurück.
//! - `fail_syncs_after`: Simuliert fehlschlagende `fsync`-Befehle des Betriebssystems.
//! - `fail_reads_after`: Simuliert Lesefehler von defekten Blöcken.
//! - `crashed`: Simuliert einen sofortigen Systemabsturz (Power-Cut).
//!
//! ## Treue und Grenzen
//! - Ein offenes Handle hängt am Inhalt (Inode), nicht am Namen: Nach `remove_file` oder
//!   `rename` legt ein Schreibvorgang darüber den alten Namen **nicht** wieder an.
//! - Zugriffsmodi, `append`, `create_new`, Schreibschutz und Fehlerarten folgen dem echten
//!   Dateisystem.
//! - **Nicht** modelliert: Dauerhaftigkeit (nichts geht ungesynct verloren; dafür `CrashVfs`)
//!   und die Pflicht zum Elternverzeichnis (`B-913`).

// FILE-CONTEXT
// STAND: 2026-09-19T20:12:00Z (SESSION: 01c5be8b)
// ZWECK: Deterministic I/O error injector and Virtual File System test utility.
// INVARIANTEN: Zero real data corruption, deterministic fault triggers based on operation count.

use contextra_ports::{VfsFile, VfsOpenOptions};
use parking_lot::RwLock;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

/// Obergrenze der modellierten Dateigröße; ein defekter Offset darf den Testlauf nicht sprengen.
const MAX_FILE: u64 = 1 << 30;

/// Inhalt einer Datei, unabhängig von ihren Namen.
#[derive(Debug, Default)]
struct Node {
    data: Vec<u8>,
    readonly: bool,
}

type NodeRef = Arc<RwLock<Node>>;

fn new_node(data: Vec<u8>) -> NodeRef {
    Arc::new(RwLock::new(Node {
        data,
        readonly: false,
    }))
}

fn io_err(kind: ErrorKind, msg: &'static str) -> io::Error {
    io::Error::new(kind, msg)
}

fn lift(e: io::Error) -> contextra_types::ContextraError {
    contextra_types::ContextraError::Io(e)
}

fn not_found(path: &Path) -> contextra_types::ContextraError {
    contextra_types::ContextraError::NotFound(path.display().to_string().into())
}

fn checked_end(offset: u64, len: usize) -> io::Result<usize> {
    offset
        .checked_add(len as u64)
        .filter(|end| *end <= MAX_FILE)
        .and_then(contextra_types::try_narrow::<u64, usize>)
        .ok_or_else(|| io_err(ErrorKind::InvalidInput, "file size exceeds FaultVfs limit"))
}

// ANCHOR[contextra-testkit:FAULT-CONFIG-STRUCT-001]
/// Konfiguration für deterministische Fehlerinjektion in [`FaultVfs`].
///
/// **Zweck:** Ermöglicht Test-Cases die exakte Vorgabe von Fehlerbedingungen,
/// beispielsweise um Crash-Recovery nach dem N-ten WAL-Schreibvorgang zu validieren.
#[derive(Debug, Clone, Default)]
pub struct FaultConfig {
    /// Schreiboperationen nach dieser Anzahl erfolgreicher Schreibvorgänge fehlschlagen lassen.
    pub fail_writes_after: Option<usize>,
    /// Sync- bzw. Flush-Operationen (`fsync`) nach dieser Anzahl erfolgreicher Aufrufe fehlschlagen lassen.
    pub fail_syncs_after: Option<usize>,
    /// Leseoperationen nach dieser Anzahl erfolgreicher Lesevorgänge fehlschlagen lassen.
    pub fail_reads_after: Option<usize>,
    /// Globaler Notschalter: Alle Operationen schlagen sofort fehl.
    pub fail_all: bool,
}

// ANCHOR[contextra-testkit:FAULT-VFS-STRUCT-001]
/// Simuliertes In-Memory-Dateisystem mit deterministischer Fehlerinjektion.
///
/// **Zweck:** Dient als I/O-Testunterlage für Speichermodule (z. B. WAL und LSM-Storage),
/// um Fehlertoleranz und Absturzsicherheit ohne reale Festplattenfehler zu testen.
///
/// **Nebenläufigkeit:**
/// - Namen liegen geschützt in einer `BTreeMap`; jeder Inhalt hat eine eigene Sperre.
/// - Die Operationszähler (`read_count`, `write_count`, `sync_count`) sind atomare [`AtomicUsize`],
///   sodass auch nebenläufige Schreibversuche präzise gezählt werden.
#[derive(Debug, Clone, Default)]
pub struct FaultVfs {
    /// In-Memory Dateispeicher: Pfad -> Inhalt.
    files: Arc<RwLock<BTreeMap<PathBuf, NodeRef>>>,
    /// Ausdrücklich angelegte Verzeichnisse.
    dirs: Arc<RwLock<BTreeSet<PathBuf>>>,
    /// Vorgetäuschte Namenszahlen für [`contextra_ports::Vfs::link_count`].
    link_counts: Arc<RwLock<BTreeMap<PathBuf, Option<u64>>>>,
    /// Anzahl der versuchten Leseoperationen.
    read_count: Arc<AtomicUsize>,
    /// Anzahl der versuchten Schreiboperationen.
    write_count: Arc<AtomicUsize>,
    /// Anzahl der versuchten Sync-Operationen.
    sync_count: Arc<AtomicUsize>,
    /// Aktuelle Injektionskonfiguration.
    config: Arc<RwLock<FaultConfig>>,
    /// Flag für simulierten Totalabsturz.
    crashed: Arc<AtomicBool>,
}

impl FaultVfs {
    // ANCHOR[contextra-testkit:FAULT-VFS-NEW-001]
    /// Erstellt eine neue, leere [`FaultVfs`]-Instanz ohne aktive Fehlerregeln.
    pub fn new() -> Self {
        Self::default()
    }

    // ANCHOR[contextra-testkit:FAULT-VFS-SET-CONFIG-001]
    /// Aktualisiert die aktive Konfiguration für Fehlerinjektion.
    ///
    /// **Parameter:**
    /// - `config`: Die neue [`FaultConfig`].
    pub fn set_config(&self, config: FaultConfig) {
        *self.config.write() = config;
    }

    // ANCHOR[contextra-testkit:FAULT-VFS-TRIGGER-CRASH-001]
    /// Simuliert einen abrupten Systemabsturz (Power-Cut).
    ///
    /// Nach diesem Aufruf schlagen alle folgenden Schreib-, Lese- und Sync-Operationen
    /// mit `ErrorKind::BrokenPipe` fehl, bis [`Self::reset_counters`] aufgerufen wird.
    pub fn trigger_crash(&self) {
        self.crashed.store(true, Ordering::SeqCst);
    }

    // ANCHOR[contextra-testkit:FAULT-VFS-RESET-COUNTERS-001]
    /// Setzt die Operationszähler und den Crash-Status zurück.
    ///
    /// Die bestehenden Dateiinhalte in `files` bleiben dabei unverändert erhalten.
    pub fn reset_counters(&self) {
        self.read_count.store(0, Ordering::SeqCst);
        self.write_count.store(0, Ordering::SeqCst);
        self.sync_count.store(0, Ordering::SeqCst);
        self.crashed.store(false, Ordering::SeqCst);
    }

    /// Legt fest, was `link_count(path)` meldet (`None` = nicht feststellbar, `D-222` Nr. 6).
    pub fn set_link_count(&self, path: &Path, count: Option<u64>) {
        self.link_counts.write().insert(path.to_path_buf(), count);
    }

    /// Absturz und `fail_all` ohne Zählung: für Aufrufe, die kein eigenes Fehlerlimit haben.
    fn check_alive(&self) -> io::Result<()> {
        if self.crashed.load(Ordering::SeqCst) {
            return Err(io_err(ErrorKind::BrokenPipe, "VFS simulated crash"));
        }
        if self.config.read().fail_all {
            return Err(io::Error::other("Simulated injected failure (fail_all)"));
        }
        Ok(())
    }

    /// Ein erschöpftes Schreiblimit verhindert auch das Anlegen, ohne selbst mitzuzählen.
    fn check_creatable(&self) -> io::Result<()> {
        let limit = self.config.read().fail_writes_after;
        if limit.is_some_and(|limit| self.write_count.load(Ordering::SeqCst) >= limit) {
            return Err(io_err(ErrorKind::WriteZero, "Simulated disk write failure"));
        }
        Ok(())
    }

    /// `true` für angelegte Verzeichnisse und für solche, unter denen Dateien liegen.
    fn is_dir(&self, path: &Path) -> bool {
        // Nie beide Sperren zugleich: wartende Schreiber könnten sonst verklemmen.
        let listed = self.dirs.read().contains(path);
        listed
            || self
                .files
                .read()
                .keys()
                .any(|k| k != path && k.starts_with(path))
    }

    fn node(&self, path: &Path) -> Option<NodeRef> {
        self.files.read().get(path).cloned()
    }

    // ANCHOR[contextra-testkit:FAULT-VFS-CHECK-WRITE-001]
    /// Prüft vor einem Schreibvorgang, ob eine Fehlerbedingung erfüllt ist.
    ///
    /// **Ablauf:**
    /// 1. Crash-Zustand prüfen -> Fehler `ErrorKind::BrokenPipe`.
    /// 2. `fail_all`-Konfiguration prüfen -> Fehler `io::Error::other`.
    /// 3. Schreibzähler atomar inkrementieren.
    /// 4. Prüfen, ob das Limit `fail_writes_after` erreicht oder überschritten wurde.
    /// 5. Bei Überschreitung Rückgabe von `ErrorKind::WriteZero`.
    fn check_write_fault(&self) -> io::Result<()> {
        if self.crashed.load(Ordering::SeqCst) {
            return Err(io::Error::new(ErrorKind::BrokenPipe, "VFS simulated crash"));
        }
        let cfg = self.config.read();
        if cfg.fail_all {
            return Err(io::Error::other("Simulated injected failure (fail_all)"));
        }
        let current = self.write_count.fetch_add(1, Ordering::SeqCst);
        if let Some(limit) = cfg.fail_writes_after {
            if current >= limit {
                return Err(io::Error::new(
                    ErrorKind::WriteZero,
                    "Simulated disk write failure",
                ));
            }
        }
        Ok(())
    }

    // ANCHOR[contextra-testkit:FAULT-VFS-CHECK-READ-001]
    /// Prüft vor einem Lesevorgang, ob eine Fehlerbedingung erfüllt ist.
    ///
    /// **Ablauf:**
    /// 1. Crash-Zustand prüfen -> Fehler `ErrorKind::BrokenPipe`.
    /// 2. `fail_all`-Konfiguration prüfen -> Fehler `io::Error::other`.
    /// 3. Lesezähler atomar inkrementieren.
    /// 4. Prüfen, ob das Limit `fail_reads_after` erreicht oder überschritten wurde.
    /// 5. Bei Überschreitung Rückgabe von `ErrorKind::UnexpectedEof`.
    fn check_read_fault(&self) -> io::Result<()> {
        if self.crashed.load(Ordering::SeqCst) {
            return Err(io::Error::new(ErrorKind::BrokenPipe, "VFS simulated crash"));
        }
        let cfg = self.config.read();
        if cfg.fail_all {
            return Err(io::Error::other("Simulated injected failure (fail_all)"));
        }
        let current = self.read_count.fetch_add(1, Ordering::SeqCst);
        if let Some(limit) = cfg.fail_reads_after {
            if current >= limit {
                return Err(io::Error::new(
                    ErrorKind::UnexpectedEof,
                    "Simulated disk read failure",
                ));
            }
        }
        Ok(())
    }

    // ANCHOR[contextra-testkit:FAULT-VFS-WRITE-FILE-001]
    /// Schreibt Bytes an den angegebenen Pfad unter Berücksichtigung der Fehlerrichtlinien.
    ///
    /// **Fehlerbehandlung:**
    /// Schlägt fehl, falls ein Crash aktiv ist oder das Schreiblimit erreicht wurde.
    /// Im Fehlerfall werden keine Daten im In-Memory-Speicher abgelegt.
    pub fn write_file(&self, path: &Path, data: &[u8]) -> io::Result<()> {
        self.check_write_fault()?;
        // Wie Überschreiben an Ort und Stelle: offene Handles sehen den neuen Inhalt.
        match self.node(path) {
            Some(node) => node.write().data = data.to_vec(),
            None => {
                self.files
                    .write()
                    .insert(path.to_path_buf(), new_node(data.to_vec()));
            }
        }
        Ok(())
    }

    // ANCHOR[contextra-testkit:FAULT-VFS-READ-FILE-001]
    /// Liest Bytes vom angegebenen Pfad unter Berücksichtigung der Fehlerrichtlinien.
    ///
    /// **Fehlerbehandlung:**
    /// Liefert einen Lesefehler bei injiziertem Fault oder `ErrorKind::NotFound`,
    /// falls die Datei nicht existiert.
    pub fn read_file(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.check_read_fault()?;
        self.node(path)
            .map(|node| node.read().data.clone())
            .ok_or_else(|| io_err(ErrorKind::NotFound, "File not found in FaultVfs"))
    }

    // ANCHOR[contextra-testkit:FAULT-VFS-SYNC-001]
    /// Simuliert einen `fsync`-Aufruf zur dauerhaften Bestätigung auf dem Speichermedium.
    ///
    /// **Ablauf:**
    /// 1. Crash-Zustand prüfen.
    /// 2. `fail_all` prüfen.
    /// 3. Sync-Zähler inkrementieren.
    /// 4. Falls `fail_syncs_after` erreicht ist, Rückgabe eines `io::Error`.
    pub fn sync(&self) -> io::Result<()> {
        if self.crashed.load(Ordering::SeqCst) {
            return Err(io::Error::new(ErrorKind::BrokenPipe, "VFS simulated crash"));
        }
        let cfg = self.config.read();
        if cfg.fail_all {
            return Err(io::Error::other("Simulated injected failure (fail_all)"));
        }
        let current = self.sync_count.fetch_add(1, Ordering::SeqCst);
        if let Some(limit) = cfg.fail_syncs_after {
            if current >= limit {
                return Err(io::Error::other("Simulated fsync I/O failure"));
            }
        }
        Ok(())
    }

    // ANCHOR[contextra-testkit:FAULT-VFS-COUNTS-001]
    /// Liefert die Anzahl der bisher versuchten Schreiboperationen.
    pub fn write_count(&self) -> usize {
        self.write_count.load(Ordering::SeqCst)
    }

    /// Liefert die Anzahl der bisher versuchten Leseoperationen.
    pub fn read_count(&self) -> usize {
        self.read_count.load(Ordering::SeqCst)
    }

    /// Liefert die Anzahl der bisher versuchten Sync-Operationen.
    pub fn sync_count(&self) -> usize {
        self.sync_count.load(Ordering::SeqCst)
    }
}

impl contextra_ports::Vfs for FaultVfs {
    fn open(
        &self,
        path: &Path,
        options: &VfsOpenOptions,
    ) -> contextra_types::Result<Box<dyn VfsFile>> {
        self.check_alive().map_err(lift)?;
        let writable = options.write || options.append;
        let creates = options.create || options.create_new;
        if (options.truncate || creates) && !writable {
            return Err(lift(io_err(
                ErrorKind::InvalidInput,
                "create/truncate require write access",
            )));
        }
        if !options.read && !writable {
            return Err(lift(io_err(ErrorKind::InvalidInput, "no access mode")));
        }
        let node = match self.node(path) {
            Some(_) if options.create_new => {
                return Err(lift(io_err(
                    ErrorKind::AlreadyExists,
                    "File already exists in FaultVfs",
                )));
            }
            Some(node) => {
                if writable && node.read().readonly {
                    return Err(lift(io_err(
                        ErrorKind::PermissionDenied,
                        "file is read-only",
                    )));
                }
                node
            }
            None if creates => {
                if self.dirs.read().contains(path) {
                    return Err(lift(io_err(ErrorKind::IsADirectory, "path is a directory")));
                }
                self.check_creatable().map_err(lift)?;
                Arc::clone(
                    self.files
                        .write()
                        .entry(path.to_path_buf())
                        .or_insert_with(|| new_node(Vec::new())),
                )
            }
            None => {
                return Err(lift(io_err(
                    ErrorKind::NotFound,
                    "File not found in FaultVfs",
                )));
            }
        };
        if options.truncate {
            self.check_write_fault().map_err(lift)?;
            node.write().data.clear();
        }
        Ok(Box::new(FaultVfsFile {
            vfs: self.clone(),
            node,
            options: options.clone(),
        }))
    }

    fn read(&self, path: &Path) -> contextra_types::Result<Vec<u8>> {
        self.read_file(path).map_err(|e| {
            if e.kind() == ErrorKind::NotFound {
                not_found(path)
            } else {
                lift(e)
            }
        })
    }

    fn write_atomic(&self, path: &Path, data: &[u8]) -> contextra_types::Result<()> {
        self.check_write_fault().map_err(lift)?;
        self.sync().map_err(lift)?;
        if self.dirs.read().contains(path) {
            return Err(lift(io_err(ErrorKind::IsADirectory, "path is a directory")));
        }
        // Neuer Inode wie beim Umbenennen der Temp-Datei: alte Handles behalten den alten Stand.
        self.files
            .write()
            .insert(path.to_path_buf(), new_node(data.to_vec()));
        Ok(())
    }

    /// Dateirechte werden nicht simuliert; Fehlerinjektion wie bei `write_atomic`.
    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> contextra_types::Result<()> {
        self.write_atomic(path, data)
    }

    fn create_dir_all(&self, path: &Path) -> contextra_types::Result<()> {
        self.check_write_fault().map_err(lift)?;
        let wanted: Vec<&Path> = path
            .ancestors()
            .filter(|a| !a.as_os_str().is_empty())
            .collect();
        {
            let files = self.files.read();
            if wanted.iter().any(|a| files.contains_key(*a)) {
                return Err(lift(io_err(ErrorKind::AlreadyExists, "file in the way")));
            }
        }
        self.dirs
            .write()
            .extend(wanted.into_iter().map(Path::to_path_buf));
        Ok(())
    }

    fn remove_file(&self, path: &Path) -> contextra_types::Result<()> {
        self.check_write_fault().map_err(lift)?;
        if self.files.write().remove(path).is_some() {
            Ok(())
        } else if self.is_dir(path) {
            Err(lift(io_err(ErrorKind::IsADirectory, "path is a directory")))
        } else {
            Err(not_found(path))
        }
    }

    fn rename(&self, from: &Path, to: &Path) -> contextra_types::Result<()> {
        self.check_write_fault().map_err(lift)?;
        if self.node(from).is_none() && self.is_dir(from) {
            return Err(lift(io_err(
                ErrorKind::Unsupported,
                "FaultVfs does not rename directories",
            )));
        }
        if self.dirs.read().contains(to) {
            return Err(lift(io_err(ErrorKind::IsADirectory, "path is a directory")));
        }
        let mut files = self.files.write();
        let node = files
            .remove(from)
            .ok_or_else(|| lift(io_err(ErrorKind::NotFound, "rename source missing")))?;
        files.insert(to.to_path_buf(), node);
        Ok(())
    }

    fn exists(&self, path: &Path) -> contextra_types::Result<bool> {
        self.check_read_fault().map_err(lift)?;
        Ok(self.node(path).is_some() || self.is_dir(path))
    }

    fn len(&self, path: &Path) -> contextra_types::Result<u64> {
        self.check_read_fault().map_err(lift)?;
        self.node(path)
            .map(|node| node.read().data.len() as u64)
            .ok_or_else(|| not_found(path))
    }

    fn link_count(&self, path: &Path) -> contextra_types::Result<Option<u64>> {
        self.check_alive().map_err(lift)?;
        if let Some(count) = self.link_counts.read().get(path) {
            return Ok(*count);
        }
        match self.node(path) {
            Some(_) => Ok(Some(1)),
            None => Err(lift(io_err(ErrorKind::NotFound, "File not found"))),
        }
    }

    fn set_readonly(&self, path: &Path) -> contextra_types::Result<()> {
        self.check_alive().map_err(lift)?;
        match self.node(path) {
            Some(node) => {
                node.write().readonly = true;
                Ok(())
            }
            None if self.is_dir(path) => Ok(()),
            None => Err(not_found(path)),
        }
    }

    fn list_dir(&self, path: &Path) -> contextra_types::Result<Vec<String>> {
        self.check_read_fault().map_err(lift)?;
        let dir = if path == Path::new(".") {
            Path::new("")
        } else {
            path
        };
        // Nacheinander sperren, nie beide zugleich.
        let mut paths: Vec<PathBuf> = self.files.read().keys().cloned().collect();
        paths.extend(self.dirs.read().iter().cloned());
        let entries: BTreeSet<String> = paths
            .iter()
            .filter_map(|key| match key.strip_prefix(dir) {
                Ok(rel) => rel
                    .components()
                    .next()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned()),
                Err(_) => None,
            })
            .collect();
        Ok(entries.into_iter().collect())
    }

    fn sync_dir(&self, _path: &Path) -> contextra_types::Result<()> {
        self.sync().map_err(lift)
    }
}

struct FaultVfsFile {
    vfs: FaultVfs,
    node: NodeRef,
    options: VfsOpenOptions,
}

impl FaultVfsFile {
    fn require_write(&self) -> io::Result<()> {
        if self.options.write || self.options.append {
            Ok(())
        } else {
            Err(io_err(
                ErrorKind::PermissionDenied,
                "file not opened for writing",
            ))
        }
    }
}

impl VfsFile for FaultVfsFile {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
        if !self.options.read {
            return Err(io_err(
                ErrorKind::PermissionDenied,
                "file not opened for reading",
            ));
        }
        self.vfs.check_read_fault()?;
        let node = self.node.read();
        let tail = contextra_types::try_narrow::<_, usize>(offset)
            .and_then(|o| node.data.get(o..))
            .unwrap_or(&[]);
        let count = tail.len().min(buf.len());
        if let (Some(dst), Some(src)) = (buf.get_mut(..count), tail.get(..count)) {
            dst.copy_from_slice(src);
        }
        Ok(count)
    }

    fn write_at(&self, buf: &[u8], offset: u64) -> io::Result<usize> {
        self.require_write()?;
        self.vfs.check_write_fault()?;
        // POSIX: ein Schreibvorgang der Länge 0 verlängert die Datei nicht.
        if buf.is_empty() {
            return Ok(0);
        }
        let mut node = self.node.write();
        let offset = if self.options.append {
            node.data.len() as u64
        } else {
            offset
        };
        let end = checked_end(offset, buf.len())?;
        if node.data.len() < end {
            node.data.resize(end, 0);
        }
        node.data
            .get_mut(end - buf.len()..end)
            .ok_or_else(|| io_err(ErrorKind::InvalidInput, "write range invalid"))?
            .copy_from_slice(buf);
        Ok(buf.len())
    }

    fn set_len(&self, len: u64) -> io::Result<()> {
        self.require_write()?;
        self.vfs.check_write_fault()?;
        let len = checked_end(len, 0)?;
        self.node.write().data.resize(len, 0);
        Ok(())
    }

    fn len(&self) -> io::Result<u64> {
        self.vfs.check_alive()?;
        Ok(self.node.read().data.len() as u64)
    }

    fn sync_data(&self) -> io::Result<()> {
        self.vfs.sync()
    }

    fn sync_all(&self) -> io::Result<()> {
        self.vfs.sync()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
#[allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]
mod tests {
    use super::*;

    // ANCHOR[contextra-testkit:TEST-FAULT-VFS-WRITE-LIMIT-001]
    // Prüft, dass nach Erreichen des konfigurierten Schreiblimits folgende Schreibvorgänge abgewiesen werden.
    #[test]
    fn test_fault_vfs_write_limit() {
        let vfs = FaultVfs::new();
        vfs.set_config(FaultConfig {
            fail_writes_after: Some(2),
            ..Default::default()
        });

        let p1 = Path::new("file1.txt");
        let p2 = Path::new("file2.txt");
        let p3 = Path::new("file3.txt");

        assert!(vfs.write_file(p1, b"hello").is_ok());
        assert!(vfs.write_file(p2, b"world").is_ok());
        let res3 = vfs.write_file(p3, b"fail");
        assert!(res3.is_err());
        assert_eq!(res3.unwrap_err().kind(), ErrorKind::WriteZero);
    }

    // ANCHOR[contextra-testkit:TEST-FAULT-VFS-SYNC-FAILURE-001]
    // Prüft, dass Sync-Aufrufe nach dem Schwellenwert fehlschlagen (fsync-Fehlersimulation).
    #[test]
    fn test_fault_vfs_sync_failure() {
        let vfs = FaultVfs::new();
        vfs.set_config(FaultConfig {
            fail_syncs_after: Some(1),
            ..Default::default()
        });

        assert!(vfs.sync().is_ok());
        assert!(vfs.sync().is_err());
    }
    // ANCHOR[contextra-testkit:TEST-FAULT-VFS-PORT-001]
    // Validiert die Vfs-Port-Implementierung unter normalem und fehlerhaftem Verhalten.
    #[test]
    fn test_fault_vfs_port_interface() -> contextra_types::Result<()> {
        use contextra_ports::Vfs;

        let vfs = FaultVfs::new();
        let dir = Path::new("my_dir");
        vfs.create_dir_all(dir)?;
        vfs.sync_dir(dir)?;

        let path = Path::new("my_dir/vfs_test.txt");
        assert!(!vfs.exists(path)?);
        vfs.write_atomic(path, b"hello world")?;
        assert!(vfs.exists(path)?);
        assert_eq!(vfs.len(path)?, 11);
        let read = vfs.read(path)?;
        assert_eq!(read, b"hello world");

        let entries = vfs.list_dir(dir)?;
        assert!(entries.contains(&"vfs_test.txt".to_string()));

        vfs.set_config(FaultConfig {
            fail_reads_after: Some(0),
            ..Default::default()
        });
        assert!(vfs.read(path).is_err());

        vfs.reset_counters();
        vfs.set_config(FaultConfig::default());

        vfs.remove_file(path)?;
        assert!(!vfs.exists(path)?);
        Ok(())
    }

    // ANCHOR[contextra-testkit:TEST-FAULT-VFS-CRASH-MATRIX-001]
    // Prüft die deterministische Crash-Matrix: Crash-Zustand blockiert Lese-, Schreib-
    // und Sync-Operationen vollständig; Reset und fail_all steuern das System feingranular.
    #[test]
    fn test_fault_vfs_crash_matrix_invariants() {
        use contextra_ports::Vfs;

        let vfs = FaultVfs::new();
        let path = Path::new("matrix_test.bin");
        assert!(vfs.write_file(path, b"initial").is_ok());
        assert_eq!(vfs.read_file(path).ok().as_deref(), Some(&b"initial"[..]));

        // 1. Crash simulieren
        vfs.trigger_crash();

        // Lese-, Schreib- und Sync-Operationen müssen im Crashzustand fehlschlagen
        let write_res = vfs.write_file(path, b"after_crash");
        assert!(write_res.is_err());
        assert_eq!(
            write_res.as_ref().err().map(|e| e.kind()),
            Some(ErrorKind::BrokenPipe)
        );

        let read_res = vfs.read_file(path);
        assert!(read_res.is_err());
        assert_eq!(
            read_res.as_ref().err().map(|e| e.kind()),
            Some(ErrorKind::BrokenPipe)
        );

        let sync_res = vfs.sync();
        assert!(sync_res.is_err());
        assert_eq!(
            sync_res.as_ref().err().map(|e| e.kind()),
            Some(ErrorKind::BrokenPipe)
        );

        // Vfs-Port-Aufrufe müssen ebenfalls fehlschlagen
        assert!(Vfs::read(&vfs, path).is_err());
        assert!(Vfs::write_atomic(&vfs, path, b"atomic").is_err());
        assert!(Vfs::exists(&vfs, path).is_err());
        assert!(Vfs::len(&vfs, path).is_err());

        // 2. Erholung aus Crash über reset_counters
        vfs.reset_counters();
        assert_eq!(vfs.read_file(path).ok().as_deref(), Some(&b"initial"[..]));

        // 3. Zähler nach erfolgreichem Lesen/Schreiben/Sync prüfen
        assert!(vfs.write_file(Path::new("count_test.txt"), b"data").is_ok());
        assert!(vfs.sync().is_ok());
        assert_eq!(vfs.write_count(), 1);
        assert_eq!(vfs.read_count(), 1);
        assert_eq!(vfs.sync_count(), 1);

        // 4. fail_all Flag
        vfs.set_config(FaultConfig {
            fail_all: true,
            ..Default::default()
        });
        assert!(vfs.write_file(path, b"blocked").is_err());
        assert!(vfs.read_file(path).is_err());
        assert!(vfs.sync().is_err());

        // 5. Reset Counters
        vfs.set_config(FaultConfig::default());
        vfs.reset_counters();
        assert_eq!(vfs.write_count(), 0);
        assert_eq!(vfs.read_count(), 0);
        assert_eq!(vfs.sync_count(), 0);
    }
}
