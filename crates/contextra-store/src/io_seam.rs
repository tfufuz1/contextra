//! # StoreIo / VFS Seam for SSTable, Compaction, and Recovery (Ring 1)
//!
//! Kapselt Datei- und Verzeichnisoperationen über [`contextra_ports::Vfs`].
//! Bietet synchronen und asynchronen Zugriff für SSTable-Reader, Builder,
//! Compaction und Recovery unter Vermeidung direkter std::fs / tokio::fs Aufrufe.

pub(crate) mod append_file;
mod env;
mod real_fs;

pub use env::{FreeSpaceProbe, StoreEnv};
pub(crate) use real_fs::sync_written;
pub(crate) use real_fs::DirectReadFile;
pub use real_fs::{RealFs, RealFsFile};

/// Blockgröße der streamenden Kopie in [`StoreIo::copy_durable`].
pub const COPY_CHUNK_BYTES: usize = 64 * 1024;

/// Temp-Pfad für einen atomaren Ersatz von `target` (`R-4`, `DEC-26`).
///
/// Schema: `<parent>/.{ziel}.{pid}.{counter}.tmp` — versteckt, prozess- und aufrufeindeutig
/// (prozessweiter `AtomicU64`), Endung `.tmp` (wird von der Recovery als Rest erkannt und
/// entfernt). Der Aufrufer öffnet die Datei mit `create_new`, damit eine Kollision nie eine
/// fremde Datei überschreibt.
#[must_use]
pub fn temp_path_for(target: &Path) -> PathBuf {
    let file_name = target
        .file_name()
        .map_or_else(|| "tmp_file".into(), |n| n.to_string_lossy());
    parent_dir(target).join(format!(
        ".{}.{}.{}.tmp",
        file_name,
        std::process::id(),
        crate::util::next_temp_file_counter()
    ))
}

/// Marker im `io::Error`-Quellfehler: Das Ziel ist per `rename` ersetzt, der abschließende
/// `sync_dir` schlug fehl (B-55c). Der Ausgang nach einem Absturz ist mehrdeutig (neu oder alt);
/// der Aufrufer darf die Datei weder als unverändert noch als durabel behandeln.
#[derive(Debug)]
pub struct ReplacedSyncOpen {
    /// Ziel der atomaren Ersetzung.
    pub path: std::path::PathBuf,
    /// Meldung des fehlgeschlagenen `sync_dir`.
    pub cause: String,
}

impl std::fmt::Display for ReplacedSyncOpen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "rename von {} erfolgt, sync_dir fehlgeschlagen (Ausgang mehrdeutig): {}",
            self.path.display(),
            self.cause
        )
    }
}

impl std::error::Error for ReplacedSyncOpen {}

/// Ergebnisklasse „ersetzt, Sync offen“: `true`, wenn `err` von [`wrap_replaced_sync_open`] stammt.
#[must_use]
pub fn is_replaced_sync_open(err: &ContextraError) -> bool {
    match err {
        ContextraError::Io(io) => io
            .get_ref()
            .is_some_and(|inner| inner.is::<ReplacedSyncOpen>()),
        _ => false,
    }
}

/// Markiert einen `sync_dir`-Fehler nach erfolgreichem `rename` als „ersetzt, Sync offen“.
pub(crate) fn wrap_replaced_sync_open(path: &Path, err: ContextraError) -> ContextraError {
    match err {
        ContextraError::Io(io) => ContextraError::Io(std::io::Error::new(
            io.kind(),
            ReplacedSyncOpen {
                path: path.to_path_buf(),
                cause: io.to_string(),
            },
        )),
        other => other,
    }
}

/// Elternverzeichnis von `path`; leerer Elternpfad bedeutet das aktuelle Verzeichnis.
pub(crate) fn parent_dir(path: &Path) -> &Path {
    match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    }
}

/// Erkennt Temp-Reste des **früheren** Schemas (`{ziel}.tmp.{pid}.{counter}` bzw.
/// `{ziel}.tmp.{pid}` des SSTable-Builders), damit sie nach einem Upgrade von der Recovery
/// bereinigt werden. Das aktuelle Schema endet auf `.tmp` und braucht diese Prüfung nicht.
#[must_use]
pub fn is_legacy_temp_name(file_name: &str) -> bool {
    let Some(idx) = file_name.rfind(".tmp.") else {
        return false;
    };
    let suffix = file_name.get(idx + ".tmp.".len()..).unwrap_or("");
    let mut parts = suffix.split('.');
    let all_numeric = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    match (parts.next(), parts.next(), parts.next()) {
        (Some(pid), None, None) => all_numeric(pid),
        (Some(pid), Some(counter), None) => all_numeric(pid) && all_numeric(counter),
        _ => false,
    }
}

/// Blockierender Kern von [`StoreIo::copy_durable`] (nur auf dem Blocking-Pool aufrufen).
fn copy_durable_blocking(vfs: &dyn Vfs, from: &Path, to: &Path) -> Result<u64> {
    let src = vfs.open(from, &VfsOpenOptions::read_only())?;
    let total = src.len().map_err(ContextraError::Io)?;
    let tmp = temp_path_for(to);
    let dst_opts = VfsOpenOptions {
        write: true,
        create_new: true,
        ..Default::default()
    };
    let dst = vfs.open(&tmp, &dst_opts)?;
    let copy_res = copy_range(src.as_ref(), dst.as_ref(), total)
        .and_then(|()| dst.sync_all().map_err(ContextraError::Io));
    drop(dst);
    if let Err(e) = copy_res {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "D-93/none-is-meaning: Aufräumen nach Fehlschlag; der Primärfehler hat Vorrang, Recovery entfernt verwaiste Temp-Dateien"
        )]
        let _ = vfs.remove_file(&tmp);
        return Err(e);
    }
    if let Err(e) = vfs.rename(&tmp, to) {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "D-93/none-is-meaning: Aufräumen nach Fehlschlag; der Primärfehler hat Vorrang, Recovery entfernt verwaiste Temp-Dateien"
        )]
        let _ = vfs.remove_file(&tmp);
        return Err(e);
    }
    vfs.sync_dir(parent_dir(to))
        .map_err(|e| wrap_replaced_sync_open(to, e))?;
    Ok(total)
}

/// Kopiert exakt `total` Bytes ab Offset 0 in Blöcken von [`COPY_CHUNK_BYTES`].
fn copy_range(src: &dyn VfsFile, dst: &dyn VfsFile, total: u64) -> Result<()> {
    let mut buf = vec![0u8; COPY_CHUNK_BYTES];
    let mut offset = 0u64;
    while offset < total {
        let want =
            usize::try_from(total - offset).map_or(COPY_CHUNK_BYTES, |r| r.min(COPY_CHUNK_BYTES));
        let chunk = buf
            .get_mut(..want)
            .ok_or_else(|| ContextraError::Internal("copy_durable: chunk exceeds buffer".into()))?;
        let n = src.read_at(chunk, offset).map_err(ContextraError::Io)?;
        if n == 0 {
            return Err(ContextraError::Io(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "copy_durable: source shrank during copy",
            )));
        }
        let data = chunk.get(..n).ok_or_else(|| {
            ContextraError::Internal("copy_durable: read_at returned more than requested".into())
        })?;
        write_all_at(dst, data, offset)?;
        offset += n as u64;
    }
    Ok(())
}

/// Positionales `write_all` über [`VfsFile::write_at`].
fn write_all_at(dst: &dyn VfsFile, mut data: &[u8], mut offset: u64) -> Result<()> {
    while !data.is_empty() {
        let n = dst.write_at(data, offset).map_err(ContextraError::Io)?;
        if n == 0 {
            return Err(ContextraError::Io(std::io::Error::new(
                std::io::ErrorKind::WriteZero,
                "copy_durable: write_at wrote 0 bytes",
            )));
        }
        data = data.get(n..).unwrap_or_default();
        offset += n as u64;
    }
    Ok(())
}

use contextra_ports::{ContextraError, Result, Vfs, VfsFile, VfsOpenOptions};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Monotone Wanduhr für reine Diagnosemessung (z. B. WAL-Dekodierzeit, `ST-15`).
///
/// Nur für Metriken, nie für Entscheidungslogik; die Uhr bleibt in `io_seam/`.
pub(crate) fn diagnose_monotonic_nanos() -> u64 {
    use contextra_ports::Clock as _;
    static CLOCK: std::sync::OnceLock<contextra_ports::SystemClock> = std::sync::OnceLock::new();
    CLOCK
        .get_or_init(contextra_ports::SystemClock::new)
        .monotonic_nanos()
}

/// Central Store I/O abstraction (`StoreIo`) wrapping `Arc<dyn Vfs>`.
#[derive(Clone)]
pub struct StoreIo {
    vfs: Arc<dyn Vfs>,
    /// `true` nur für das echte Dateisystem (`RealFs`); nur dort ist mmap möglich.
    real_fs: bool,
}

impl std::fmt::Debug for StoreIo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoreIo").finish()
    }
}

impl StoreIo {
    /// Echtes Dateisystem; nur über [`StoreEnv::system`] erreichbar.
    fn real() -> Self {
        Self {
            vfs: Arc::new(RealFs),
            real_fs: true,
        }
    }

    /// Creates a new `StoreIo` with the specified `Vfs`.
    pub fn new(vfs: Arc<dyn Vfs>) -> Self {
        Self {
            vfs,
            real_fs: false,
        }
    }

    /// Returns `true` if this port is backed by the real filesystem and can serve mmap.
    pub fn supports_mmap(&self) -> bool {
        self.real_fs
    }

    /// Opens `path` as a plain `std::fs::File` for memory mapping.
    ///
    /// Returns `Ok(None)` for every non-real `Vfs` (in-memory, crash or fault injection),
    /// whose callers must fall back to reading through the port. This is the only place
    /// besides `RealFs` that hands out a raw file descriptor.
    pub fn open_mmap_source(&self, path: &Path) -> Result<Option<std::fs::File>> {
        if !self.real_fs {
            return Ok(None);
        }
        RealFs.open_sealed_source(path)
    }

    /// Returns a reference to the inner `Vfs`.
    pub fn vfs(&self) -> &Arc<dyn Vfs> {
        &self.vfs
    }

    /// Opens a file using positional VfsFile options.
    pub fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        self.vfs.open(path, opts)
    }

    /// Opens a file on the blocking pool through the configured VFS.
    pub async fn open_async(&self, path: &Path, opts: VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        let vfs = Arc::clone(&self.vfs);
        let path = path.to_path_buf();
        tokio::task::spawn_blocking(move || vfs.open(&path, &opts))
            .await
            .map_err(|error| {
                ContextraError::Storage(format!("VFS open task failed: {error}").into())
            })?
    }

    /// Reads an entire file to a vector of bytes.
    pub async fn read(&self, path: &Path) -> Result<Vec<u8>> {
        let vfs = Arc::clone(&self.vfs);
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || vfs.read(&p))
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }

    /// Reads data positionally from `offset` into `buf`.
    pub async fn read_at(&self, path: &Path, offset: u64, len: usize) -> Result<Vec<u8>> {
        let vfs = Arc::clone(&self.vfs);
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || -> Result<Vec<u8>> {
            let mut buf = vec![0u8; len];
            let file = vfs.open(&p, &VfsOpenOptions::read_only())?;
            let mut read_bytes = 0;
            while read_bytes < len {
                let n = file
                    .read_at(
                        buf.get_mut(read_bytes..).ok_or_else(|| {
                            std::io::Error::new(
                                std::io::ErrorKind::InvalidInput,
                                "buffer underflow",
                            )
                        })?,
                        offset + read_bytes as u64,
                    )
                    .map_err(ContextraError::Io)?;
                if n == 0 {
                    return Err(ContextraError::Storage(
                        "Unexpected EOF reading block".into(),
                    ));
                }
                read_bytes += n;
            }
            Ok(buf)
        })
        .await
        .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }

    /// Atomically writes data to `path` with crash-consistency.
    pub async fn write_atomic(&self, path: &Path, data: Vec<u8>) -> Result<()> {
        let vfs = Arc::clone(&self.vfs);
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || vfs.write_atomic(&p, &data))
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }

    /// Marks `path` read-only through the configured VFS.
    ///
    /// Auf dem echten Dateisystem wird zusätzlich verifiziert, dass keine Schreibbits mehr
    /// gesetzt sind (`real_fs::set_readonly_verified`).
    pub async fn set_readonly(&self, path: &Path) -> Result<()> {
        if self.real_fs {
            let p = path.to_path_buf();
            tokio::task::spawn_blocking(move || real_fs::set_readonly_verified(&p))
                .await
                .map_err(|error| {
                    ContextraError::Storage(format!("Join error: {error}").into())
                })??;
        }
        let vfs = Arc::clone(&self.vfs);
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || vfs.set_readonly(&p))
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }

    /// Copies `from` to `to` durably and streaming (`S-06`, `R-4`).
    ///
    /// Ablauf: Quelle `read_only` öffnen und Länge einfrieren → Ziel-Temp
    /// `.{to}.{pid}.{counter}.tmp` mit `create_new` → Kopie in [`COPY_CHUNK_BYTES`]-Blöcken →
    /// `sync_all` → `rename` → `sync_dir(parent)`. Bei jedem Fehler vor dem `rename` wird die
    /// Temp-Datei entfernt; das Ziel bleibt dann unverändert. Speicherbedarf O(64 KiB) statt O(Datei).
    pub async fn copy_durable(&self, from: &Path, to: &Path) -> Result<u64> {
        let vfs = Arc::clone(&self.vfs);
        let (from, to) = (from.to_path_buf(), to.to_path_buf());
        tokio::task::spawn_blocking(move || copy_durable_blocking(vfs.as_ref(), &from, &to))
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }

    /// Creates directories along `path`.
    pub async fn create_dir_all(&self, path: &Path) -> Result<()> {
        let vfs = Arc::clone(&self.vfs);
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || vfs.create_dir_all(&p))
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }

    /// Removes a file at `path`.
    pub async fn remove_file(&self, path: &Path) -> Result<()> {
        let vfs = Arc::clone(&self.vfs);
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || vfs.remove_file(&p))
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }

    /// Atomically renames a file.
    pub async fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        let vfs = Arc::clone(&self.vfs);
        let f = from.to_path_buf();
        let t = to.to_path_buf();
        tokio::task::spawn_blocking(move || vfs.rename(&f, &t))
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }

    /// Checks if a file exists.
    pub async fn exists(&self, path: &Path) -> Result<bool> {
        let vfs = Arc::clone(&self.vfs);
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || vfs.exists(&p))
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }

    /// Returns the length in bytes of the file at `path`.
    pub async fn len(&self, path: &Path) -> Result<u64> {
        let vfs = Arc::clone(&self.vfs);
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || vfs.len(&p))
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }

    /// Reads directory entries as PathBufs.
    pub async fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>> {
        let vfs = Arc::clone(&self.vfs);
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || vfs.read_dir(&p))
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }

    /// Syncs the parent directory of `path` (empty parent means the current directory).
    ///
    /// Windows has no directory fsync (E20) and reports `Unsupported`.
    pub async fn sync_parent_dir(&self, path: &Path) -> Result<()> {
        #[cfg(not(windows))]
        {
            let dir_path = parent_dir(path);
            self.sync_dir(dir_path).await.map_err(|e| {
                ContextraError::Storage(
                    format!("Directory fsync failed for {}: {e}", dir_path.display()).into(),
                )
            })
        }
        #[cfg(windows)]
        {
            let _ = path;
            Err(ContextraError::Io(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "Windows directory sync is unsupported under E20",
            )))
        }
    }

    /// Performs fsync on the file at `path` (opens it read-only and syncs).
    ///
    /// Windows has no file-by-path sync here (E20) and reports `Unsupported`.
    pub async fn sync_file(&self, path: &Path) -> Result<()> {
        #[cfg(not(windows))]
        {
            let file = self
                .open_async(path, VfsOpenOptions::read_only())
                .await
                .map_err(|e| {
                    ContextraError::Storage(
                        format!("File open failed for fsync on {}: {e}", path.display()).into(),
                    )
                })?;
            tokio::task::spawn_blocking(move || file.sync_all())
                .await
                .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
                .map_err(|e| {
                    ContextraError::Storage(
                        format!("File fsync failed for {}: {e}", path.display()).into(),
                    )
                })
        }
        #[cfg(windows)]
        {
            let _ = path;
            Err(ContextraError::Io(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "Windows file sync is unsupported under E20",
            )))
        }
    }

    /// Syncs directory metadata.
    pub async fn sync_dir(&self, path: &Path) -> Result<()> {
        let vfs = Arc::clone(&self.vfs);
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || vfs.sync_dir(&p))
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }
}
