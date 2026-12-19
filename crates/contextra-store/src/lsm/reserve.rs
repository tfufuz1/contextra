//! Neuschreib-Reserve `RESERVE` (`D-98`, `D-176`, `SB-20`).
//!
//! Eine mit echten Nullen gefüllte Datei hält Platz frei. Bei `ENOSPC` wird sie gelöscht,
//! damit Löschungen und `erase` weiterlaufen; sobald wieder Platz ist, entsteht sie neu.

use crate::io_seam::append_file::{AppendFile, IoFault};
use crate::io_seam::StoreIo;
use contextra_types::{ContextraError, Result};
use std::path::PathBuf;

/// Dateiname der Reserve im Datenverzeichnis.
pub const RESERVE_FILE_NAME: &str = "RESERVE";

/// Ein `fdatasync` je Block hält die Zahl der Syncs bei 128 MiB klein.
const ZERO_CHUNK_BYTES: usize = 4 * 1024 * 1024;

/// Verwaltet die Datei `RESERVE`. Alle Methoden blockieren (nur über `spawn_blocking`).
pub(crate) struct EraseReserve {
    io: StoreIo,
    data_dir: PathBuf,
    bytes: u64,
    lock: parking_lot::Mutex<()>,
}

impl EraseReserve {
    /// `bytes == 0` schaltet die Reserve ab.
    pub(crate) fn new(io: StoreIo, data_dir: PathBuf, bytes: u64) -> Self {
        Self {
            io,
            data_dir,
            bytes,
            lock: parking_lot::Mutex::new(()),
        }
    }

    /// Konfigurierte Größe in Byte.
    pub(crate) fn bytes(&self) -> u64 {
        self.bytes
    }

    /// Ob die Reserve konfiguriert ist.
    pub(crate) fn enabled(&self) -> bool {
        self.bytes > 0
    }

    /// Gibt den Platz frei. Ohne Datei geschieht nichts.
    pub(crate) fn release(&self) -> Result<()> {
        let _guard = self.lock.lock();
        self.remove()
    }

    /// Legt die Reserve in voller Größe an und macht sie dauerhaft. Bei einem Fehler bleibt
    /// keine halbe Datei zurück. Abgeschaltet entfernt der Aufruf eine alte Datei.
    pub(crate) fn refill(&self) -> Result<()> {
        let _guard = self.lock.lock();
        if !self.enabled() {
            return self.remove();
        }
        let path = self.data_dir.join(RESERVE_FILE_NAME);
        if self.io.vfs().exists(&path)? && self.io.vfs().len(&path)? >= self.bytes {
            return Ok(());
        }
        let filled = self.fill(&path);
        if filled.is_err() {
            if let Err(error) = self.remove() {
                tracing::warn!(%error, "Halbe RESERVE nicht entfernbar");
            }
        }
        filled
    }

    fn fill(&self, path: &std::path::Path) -> Result<()> {
        let file = self
            .io
            .vfs()
            .open(path, &contextra_ports::VfsOpenOptions::write_create())?;
        // Schneller Pfad: physische Blockallokation via `fallocate(0)` (< 5 ms für 128 MiB, `B-540`).
        // Bei Dateisystemen ohne `fallocate`-Unterstützung (`Unsupported`) erfolgt der Rückfall
        // auf das bisherige genullte Schreiben.
        match file.preallocate(0, self.bytes) {
            Ok(()) => {
                crate::io_seam::sync_written(file.as_ref(), true)?;
                return self.io.vfs().sync_dir(&self.data_dir);
            }
            Err(err) if err.kind() == std::io::ErrorKind::Unsupported => {}
            Err(err) => return Err(ContextraError::Io(err)),
        }
        let mut out = AppendFile::new(file, 0);
        let zeros = vec![0u8; ZERO_CHUNK_BYTES];
        let mut done = 0u64;
        while done < self.bytes {
            let want = usize::try_from((self.bytes - done).min(ZERO_CHUNK_BYTES as u64))
                .unwrap_or(ZERO_CHUNK_BYTES);
            let chunk = zeros.get(..want).unwrap_or(&zeros);
            out.append_durable(chunk).map_err(fault_to_error)?;
            done = out.committed_len();
        }
        self.io.vfs().sync_dir(&self.data_dir)
    }

    fn remove(&self) -> Result<()> {
        let path = self.data_dir.join(RESERVE_FILE_NAME);
        if !self.io.vfs().exists(&path)? {
            return Ok(());
        }
        self.io.vfs().remove_file(&path)?;
        self.io.vfs().sync_dir(&self.data_dir)
    }
}

fn fault_to_error(fault: IoFault) -> ContextraError {
    match fault {
        IoFault::NoSpace { .. } => ContextraError::Io(std::io::ErrorKind::StorageFull.into()),
        IoFault::PartialWrite { source, .. } | IoFault::SyncFailed(source) => {
            ContextraError::Io(source)
        }
        other => ContextraError::Storage(other.to_string().into()),
    }
}
