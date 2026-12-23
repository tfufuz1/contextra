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
#[cfg(not(contextra_loom))]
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

/// Wohin [`DurableRewrite`] schreibt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RewriteTarget {
    /// In diese Temp-Datei, die erst nach ihrem `fsync` das Ziel ersetzt.
    NewFile(PathBuf),
    /// Über den Bestand selbst, wenn für eine Kopie der Platz fehlt.
    InPlace,
}

/// Schreibt geprüfte Bytes neu und macht sie dauerhaft.
///
/// Nach einem gescheiterten `fsync` meldet Linux die Seiten als sauber: Sie sind lesbar, stehen
/// aber nicht auf der Platte, und ein erneutes `fsync` schreibt sie nicht. Nur neues Schreiben
/// macht den gelesenen Stand dauerhaft.
///
/// An Ort und Stelle wird nach jedem Stück synchronisiert: Ein Absturz hinterlässt so höchstens
/// ein abgerissenes Stück ohne gültigen Nachfolger. Mit einem einzigen `fsync` am Ende könnte
/// ein späteres Stück vor einem früheren auf der Platte liegen, und das Öffnen endete
/// fail-closed. Die Temp-Datei gilt erst nach dem `rename`, dort genügt ein `fsync`.
pub(crate) struct DurableRewrite<'a> {
    io: &'a StoreIo,
    path: &'a Path,
    tmp: Option<PathBuf>,
    file: Option<Box<dyn VfsFile>>,
    category: IoWriteCategory,
    pending: Vec<u8>,
    written: u64,
}

impl<'a> DurableRewrite<'a> {
    const CHUNK_BYTES: usize = 1024 * 1024;

    pub(crate) fn begin(
        io: &'a StoreIo,
        path: &'a Path,
        target: RewriteTarget,
        category: IoWriteCategory,
    ) -> Result<Self> {
        let tmp = match target {
            RewriteTarget::NewFile(tmp) => Some(tmp),
            RewriteTarget::InPlace => None,
        };
        let options = VfsOpenOptions {
            write: true,
            create: tmp.is_some(),
            truncate: tmp.is_some(),
            ..Default::default()
        };
        let file = io.vfs().open(tmp.as_deref().unwrap_or(path), &options)?;
        Ok(Self {
            io,
            path,
            tmp,
            file: Some(file),
            category,
            pending: Vec::new(),
            written: 0,
        })
    }

    /// Hängt ein Stück an, das für sich gültig ist (Header oder ganzer Frame).
    pub(crate) fn push(&mut self, piece: &[u8]) -> Result<()> {
        self.pending.extend_from_slice(piece);
        if self.tmp.is_none() {
            self.flush()?;
            self.sync()?;
        } else if self.pending.len() >= Self::CHUNK_BYTES {
            self.flush()?;
        }
        Ok(())
    }

    fn file(&self) -> Result<&dyn VfsFile> {
        self.file
            .as_deref()
            .ok_or_else(|| ContextraError::Internal("rewrite already committed".into()))
    }

    fn flush(&mut self) -> Result<()> {
        write_all_at(self.file()?, &self.pending, self.written)?;
        self.written = self.written.saturating_add(self.pending.len() as u64);
        self.pending.clear();
        Ok(())
    }

    fn sync(&self) -> Result<()> {
        sync_written(self.file()?, true)?;
        self.io.write_stats().record_sync_written(true);
        Ok(())
    }

    /// Schließt ab: Rest schreiben, auf `min_len` verlängern, `fsync`, `rename`, `sync_dir`.
    pub(crate) fn commit(mut self, min_len: u64) -> Result<()> {
        self.flush()?;
        if self.tmp.is_some() {
            if min_len > self.written {
                self.file()?.set_len(min_len).map_err(ContextraError::Io)?;
            }
            self.sync()?;
        }
        // Windows ersetzt keine Datei mit offenem Handle.
        self.file = None;
        if let Some(tmp) = &self.tmp {
            self.io.vfs().rename(tmp, self.path)?;
            self.tmp = None;
        }
        self.io.vfs().sync_dir(parent_dir(self.path))?;
        self.io.write_stats().record_sync_dir();
        self.io
            .write_stats()
            .record_write(self.category, self.written);
        Ok(())
    }
}

impl Drop for DurableRewrite<'_> {
    fn drop(&mut self) {
        self.file = None;
        if let Some(tmp) = &self.tmp {
            if let Err(error) = self.io.vfs().remove_file(tmp) {
                tracing::debug!(%error, "Temp-Datei bleibt bis zum nächsten Öffnen liegen");
            }
        }
    }
}

/// Zerlegt eine Datei aus Header und Frames `[len u32 LE][overhead - 4 Byte][len Byte]` in die
/// einzeln zu schreibenden Stücke. `bytes` ist bereits geprüft und endet an einer Frame-Grenze.
fn frame_pieces(
    bytes: &[u8],
    header_len: usize,
    frame_overhead: usize,
) -> impl Iterator<Item = &[u8]> {
    let (header, mut rest) = bytes.split_at_checked(header_len).unwrap_or((bytes, &[]));
    std::iter::once(header).chain(std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let end = rest
            .first_chunk::<4>()
            .and_then(|len| (u32::from_le_bytes(*len) as usize).checked_add(frame_overhead));
        let (frame, tail) = end
            .and_then(|end| rest.split_at_checked(end))
            .unwrap_or((rest, &[]));
        rest = tail;
        Some(frame)
    }))
}

/// Beschreibung des Bestands für [`harden_frames`].
pub(crate) struct FramedFile<'a> {
    pub bytes: &'a [u8],
    pub header_len: usize,
    pub frame_overhead: usize,
    /// Vorbelegte Länge, die eine neue Datei wieder erhält.
    pub min_len: u64,
}

/// Schreibt einen vollständig geprüften Bestand neu, bevor dahinter angehängt wird. Fehlt der
/// Platz für die Kopie, wird an Ort und Stelle geschrieben: Ein volles Dateisystem darf das
/// Öffnen und damit das Löschen nicht verhindern.
pub(crate) fn harden_frames(
    io: &StoreIo,
    path: &Path,
    tmp: PathBuf,
    category: IoWriteCategory,
    file: &FramedFile<'_>,
) -> Result<()> {
    let rewrite = |target| -> Result<()> {
        let mut out = DurableRewrite::begin(io, path, target, category)?;
        for piece in frame_pieces(file.bytes, file.header_len, file.frame_overhead) {
            out.push(piece)?;
        }
        out.commit(file.min_len)
    };
    match rewrite(RewriteTarget::NewFile(tmp)) {
        Err(error) if is_enospc_error(&error) => {
            tracing::warn!(%error, path = ?path, "Kein Platz für die Kopie, Datei wird überschrieben");
            rewrite(RewriteTarget::InPlace)
        }
        other => other,
    }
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

/// Prüft, ob ein Fehler auf erschöpften Plattenspeicher (`ENOSPC` / `StorageFull`) hinweist (`I-8`).
pub(crate) fn is_enospc_error(err: &ContextraError) -> bool {
    match err {
        ContextraError::Io(io_err) => is_enospc_io(io_err),
        ContextraError::Storage(msg) => {
            let lower = msg.to_ascii_lowercase();
            lower.contains("enospc") || lower.contains("no space left on device")
        }
        _ => false,
    }
}

pub(crate) fn is_enospc_io(io_err: &std::io::Error) -> bool {
    if io_err.kind() == std::io::ErrorKind::StorageFull {
        return true;
    }
    matches!(io_err.raw_os_error(), Some(28) | Some(112))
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

/// Positionales `write_all` über [`VfsFile::write_at`]: `Ok` heißt, alle Bytes sind geschrieben.
pub(crate) fn write_all_at(dst: &dyn VfsFile, mut data: &[u8], mut offset: u64) -> Result<()> {
    while !data.is_empty() {
        let n = dst.write_at(data, offset).map_err(ContextraError::Io)?;
        if n == 0 {
            return Err(ContextraError::Io(std::io::Error::new(
                std::io::ErrorKind::WriteZero,
                "write_at wrote 0 bytes",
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

/// Schreibkategorie für den prozessinternen Write-Amplification-Zähler (S-05).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoWriteCategory {
    /// WAL-Frames und WAL-Vorabfüllung.
    Wal,
    /// SSTable-Flush.
    SstFlush,
    /// Abgeleitete `CSG2`-Segmente beim Flush.
    Csg2Flush,
    /// Zusammengeführte `CSG2`-Segmente beim Segment-Merge.
    Csg2Merge,
    /// Manifest-Appends und Rollover.
    Manifest,
    /// Lösch-Umschreibungen (SSTable und `CSG2`).
    Erase,
    /// Erasure-Journal und Pending-Delete-Liste.
    Journal,
    /// Staging-Dateien vor Publikation.
    Staging,
}

/// Momentaufnahme der prozessinternen Schreib- und Sync-Zähler (S-04, S-05).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IoWriteStatsSnapshot {
    /// Geschriebene WAL-Bytes (inkl. Prezero).
    pub wal_bytes: u64,
    /// Geschriebene SSTable-Flush-Bytes.
    pub sst_flush_bytes: u64,
    /// Geschriebene `CSG2`-Flush-Bytes.
    pub csg2_flush_bytes: u64,
    /// Geschriebene `CSG2`-Merge-Bytes.
    pub csg2_merge_bytes: u64,
    /// Geschriebene Manifest-Bytes.
    pub manifest_bytes: u64,
    /// Geschriebene Erase-Bytes.
    pub erase_bytes: u64,
    /// Geschriebene Journal-Bytes.
    pub journal_bytes: u64,
    /// Geschriebene Staging-Bytes.
    pub staging_bytes: u64,
    /// Nutzlast-Bytes der quittierten Commits.
    pub commit_payload_bytes: u64,
    /// Anzahl `sync_data`-Aufrufe.
    pub sync_data_total: u64,
    /// Anzahl `sync_all`-Aufrufe.
    pub sync_all_total: u64,
    /// Anzahl `sync_dir`-Aufrufe.
    pub sync_dir_total: u64,
    /// Gelesene Segment-Bytes beim Löschen (S-04).
    pub erase_bytes_read: u64,
    /// Geschriebene Segment-Bytes beim Löschen (S-04).
    pub erase_bytes_written: u64,
    /// Anzahl synchroner Inline-Prezero-Rückfälle im WAL-Commit-Pfad (S-05).
    pub wal_inline_prezero_total: u64,
    /// Anzahl `ReplacedSyncOpen`-Fehler (`rename` erfolgt, `sync_dir` fehlgeschlagen; `B-55c`).
    pub replaced_sync_open_total: u64,
}

impl IoWriteStatsSnapshot {
    /// Summe aller kategorisierten geschriebenen Bytes.
    #[must_use]
    pub const fn total_written_bytes(&self) -> u64 {
        self.wal_bytes
            .saturating_add(self.sst_flush_bytes)
            .saturating_add(self.csg2_flush_bytes)
            .saturating_add(self.csg2_merge_bytes)
            .saturating_add(self.manifest_bytes)
            .saturating_add(self.erase_bytes)
            .saturating_add(self.journal_bytes)
            .saturating_add(self.staging_bytes)
    }

    /// Prozessinterne Schreibverstärkung (`total_written_bytes / commit_payload_bytes`).
    #[must_use]
    pub fn write_amplification(&self) -> f64 {
        if self.commit_payload_bytes == 0 {
            return 0.0;
        }
        self.total_written_bytes() as f64 / self.commit_payload_bytes as f64
    }
}

/// Atomare Schreib- und Sync-Zähler am [`StoreIo`]-Seam (S-04, S-05).
#[derive(Debug, Default)]
pub struct IoWriteStats {
    wal_bytes: std::sync::atomic::AtomicU64,
    sst_flush_bytes: std::sync::atomic::AtomicU64,
    csg2_flush_bytes: std::sync::atomic::AtomicU64,
    csg2_merge_bytes: std::sync::atomic::AtomicU64,
    manifest_bytes: std::sync::atomic::AtomicU64,
    erase_bytes: std::sync::atomic::AtomicU64,
    journal_bytes: std::sync::atomic::AtomicU64,
    staging_bytes: std::sync::atomic::AtomicU64,
    commit_payload_bytes: std::sync::atomic::AtomicU64,
    sync_data_total: std::sync::atomic::AtomicU64,
    sync_all_total: std::sync::atomic::AtomicU64,
    sync_dir_total: std::sync::atomic::AtomicU64,
    erase_bytes_read: std::sync::atomic::AtomicU64,
    erase_bytes_written: std::sync::atomic::AtomicU64,
    wal_inline_prezero_total: std::sync::atomic::AtomicU64,
    replaced_sync_open_total: std::sync::atomic::AtomicU64,
}

impl IoWriteStats {
    /// Addiert geschriebene Bytes einer Kategorie.
    pub fn record_write(&self, cat: IoWriteCategory, bytes: u64) {
        use std::sync::atomic::Ordering;
        let counter = match cat {
            IoWriteCategory::Wal => &self.wal_bytes,
            IoWriteCategory::SstFlush => &self.sst_flush_bytes,
            IoWriteCategory::Csg2Flush => &self.csg2_flush_bytes,
            IoWriteCategory::Csg2Merge => &self.csg2_merge_bytes,
            IoWriteCategory::Manifest => &self.manifest_bytes,
            IoWriteCategory::Erase => &self.erase_bytes,
            IoWriteCategory::Journal => &self.journal_bytes,
            IoWriteCategory::Staging => &self.staging_bytes,
        };
        counter.fetch_add(bytes, Ordering::Relaxed);
    }

    /// Addiert Commit-Nutzlastbytes.
    pub fn record_commit_payload(&self, bytes: u64) {
        self.commit_payload_bytes
            .fetch_add(bytes, std::sync::atomic::Ordering::Relaxed);
    }

    /// Zählt einen `sync_data`- oder `sync_all`-Aufruf.
    pub fn record_sync_written(&self, full_sync: bool) {
        use std::sync::atomic::Ordering;
        if full_sync {
            self.sync_all_total.fetch_add(1, Ordering::Relaxed);
        } else {
            self.sync_data_total.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Zählt einen `sync_dir`-Aufruf.
    pub fn record_sync_dir(&self) {
        self.sync_dir_total
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// Addiert gelesene und geschriebene Bytes beim Segment-Löschen (S-04).
    pub fn record_erase_io(&self, bytes_read: u64, bytes_written: u64) {
        use std::sync::atomic::Ordering;
        self.erase_bytes_read
            .fetch_add(bytes_read, Ordering::Relaxed);
        self.erase_bytes_written
            .fetch_add(bytes_written, Ordering::Relaxed);
        self.erase_bytes.fetch_add(bytes_written, Ordering::Relaxed);
    }

    /// Zählt einen synchronen Inline-Prezero-Rückfall im WAL-Commit-Pfad (S-05).
    pub fn record_wal_inline_prezero(&self) {
        self.wal_inline_prezero_total
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// Zählt einen `ReplacedSyncOpen`-Fehler (`B-55c`).
    pub fn record_replaced_sync_open(&self) {
        self.replaced_sync_open_total
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// Anzahl der bisher beobachteten `ReplacedSyncOpen`-Fehler (`B-55c`).
    #[must_use]
    pub fn replaced_sync_open_total(&self) -> u64 {
        self.replaced_sync_open_total
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Liefert eine konsistente Momentaufnahme aller Zähler.
    #[must_use]
    pub fn snapshot(&self) -> IoWriteStatsSnapshot {
        use std::sync::atomic::Ordering;
        IoWriteStatsSnapshot {
            wal_bytes: self.wal_bytes.load(Ordering::Relaxed),
            sst_flush_bytes: self.sst_flush_bytes.load(Ordering::Relaxed),
            csg2_flush_bytes: self.csg2_flush_bytes.load(Ordering::Relaxed),
            csg2_merge_bytes: self.csg2_merge_bytes.load(Ordering::Relaxed),
            manifest_bytes: self.manifest_bytes.load(Ordering::Relaxed),
            erase_bytes: self.erase_bytes.load(Ordering::Relaxed),
            journal_bytes: self.journal_bytes.load(Ordering::Relaxed),
            staging_bytes: self.staging_bytes.load(Ordering::Relaxed),
            commit_payload_bytes: self.commit_payload_bytes.load(Ordering::Relaxed),
            sync_data_total: self.sync_data_total.load(Ordering::Relaxed),
            sync_all_total: self.sync_all_total.load(Ordering::Relaxed),
            sync_dir_total: self.sync_dir_total.load(Ordering::Relaxed),
            erase_bytes_read: self.erase_bytes_read.load(Ordering::Relaxed),
            erase_bytes_written: self.erase_bytes_written.load(Ordering::Relaxed),
            wal_inline_prezero_total: self.wal_inline_prezero_total.load(Ordering::Relaxed),
            replaced_sync_open_total: self.replaced_sync_open_total.load(Ordering::Relaxed),
        }
    }
}

/// Central Store I/O abstraction (`StoreIo`) wrapping `Arc<dyn Vfs>`.
#[derive(Clone)]
pub struct StoreIo {
    vfs: Arc<dyn Vfs>,
    /// `true` nur für das echte Dateisystem (`RealFs`); nur dort prüft `set_readonly` die Rechte nach.
    real_fs: bool,
    /// Prozessinterne Schreib- und Sync-Zähler (S-04, S-05).
    write_stats: Arc<IoWriteStats>,
    /// Datei-Ledger (`INV-MANIFEST-FILES`, S-01/S-07); im Release-Build abwesend.
    #[cfg(all(not(contextra_loom), any(test, feature = "test-hooks")))]
    ledger: Arc<parking_lot::RwLock<Option<Arc<crate::file_ledger::FileLedger>>>>,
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
            write_stats: Arc::new(IoWriteStats::default()),
            #[cfg(all(not(contextra_loom), any(test, feature = "test-hooks")))]
            ledger: Arc::new(parking_lot::RwLock::new(None)),
        }
    }

    /// Creates a new `StoreIo` with the specified `Vfs`.
    pub fn new(vfs: Arc<dyn Vfs>) -> Self {
        Self {
            vfs,
            real_fs: false,
            write_stats: Arc::new(IoWriteStats::default()),
            #[cfg(all(not(contextra_loom), any(test, feature = "test-hooks")))]
            ledger: Arc::new(parking_lot::RwLock::new(None)),
        }
    }

    /// Liefert die prozessinternen Schreib- und Sync-Zähler dieses `StoreIo`.
    #[must_use]
    pub fn write_stats(&self) -> &Arc<IoWriteStats> {
        &self.write_stats
    }

    /// Bindet ein [`crate::file_ledger::FileLedger`] an dieses `StoreIo` (und alle Klone).
    #[cfg(all(not(contextra_loom), any(test, feature = "test-hooks")))]
    pub fn attach_file_ledger(&self, ledger: Arc<crate::file_ledger::FileLedger>) {
        *self.ledger.write() = Some(ledger);
    }

    /// Gibt das gebundene [`crate::file_ledger::FileLedger`] zurück, falls vorhanden.
    #[cfg(all(not(contextra_loom), any(test, feature = "test-hooks")))]
    #[must_use]
    pub fn file_ledger(&self) -> Option<Arc<crate::file_ledger::FileLedger>> {
        self.ledger.read().clone()
    }

    /// Prüft einen neuen durablen Manifest-Stand gegen das gebundene Datei-Ledger.
    #[cfg(all(not(contextra_loom), any(test, feature = "test-hooks")))]
    pub(crate) fn verify_manifest_files(
        &self,
        state: &crate::manifest::ManifestState,
    ) -> Result<()> {
        if let Some(ledger) = self.ledger.read().clone() {
            ledger.record_and_verify_manifest(self.vfs.as_ref(), state)?;
        }
        Ok(())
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
        let this = self.clone();
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || this.write_atomic_blocking(&p, &data))
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }

    /// Wie [`Self::write_atomic`] auf dem aufrufenden Thread.
    pub(crate) fn write_atomic_blocking(&self, path: &Path, data: &[u8]) -> Result<()> {
        let res = self.vfs.write_atomic(path, data);
        if let Err(ref err) = res {
            if is_replaced_sync_open(err) {
                self.write_stats.record_replaced_sync_open();
            }
        }
        res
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
        let res =
            tokio::task::spawn_blocking(move || copy_durable_blocking(vfs.as_ref(), &from, &to))
                .await
                .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?;
        if let Err(ref err) = res {
            if is_replaced_sync_open(err) {
                self.write_stats.record_replaced_sync_open();
            }
        }
        res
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
        // Vor dem Blocking-Thread: Die Testprüfung bricht so die aufrufende Task ab.
        self.check_remove(path)?;
        let vfs = Arc::clone(&self.vfs);
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || vfs.remove_file(&p))
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }

    /// Wie [`Self::remove_file`] auf dem aufrufenden Thread.
    pub(crate) fn remove_file_blocking(&self, path: &Path) -> Result<()> {
        self.check_remove(path)?;
        self.vfs.remove_file(path)
    }

    #[cfg_attr(
        not(all(not(contextra_loom), any(test, feature = "test-hooks"))),
        allow(clippy::unused_self, clippy::unnecessary_wraps)
    )]
    fn check_remove(&self, path: &Path) -> Result<()> {
        #[cfg(all(not(contextra_loom), any(test, feature = "test-hooks")))]
        if let Some(ledger) = self.ledger.read().clone() {
            ledger.check_before_remove(path)?;
        }
        #[cfg(not(all(not(contextra_loom), any(test, feature = "test-hooks"))))]
        let _ = path;
        Ok(())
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

    /// Anzahl der Namen der Datei (`Vfs::link_count`); `None` heißt nicht feststellbar.
    pub async fn link_count(&self, path: &Path) -> Result<Option<u64>> {
        let vfs = Arc::clone(&self.vfs);
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || vfs.link_count(&p))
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
        let this = self.clone();
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || this.sync_dir_blocking(&p))
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e).into()))?
    }

    /// Wie [`Self::sync_dir`] auf dem aufrufenden Thread.
    pub(crate) fn sync_dir_blocking(&self, path: &Path) -> Result<()> {
        self.write_stats.record_sync_dir();
        self.vfs.sync_dir(path)
    }
}
