//! Diagnose des `MFW5`-WAL ohne geöffnete Instanz (`B-32`, `wal inspect`).
//!
//! Rein lesend: Es werden keine Bytes verändert. `wal repair` fehlt bewusst: Die Reparatur
//! muss die Verzeichnissperre des Stores halten (`acquire_dir_lock` ist `pub(crate)`);
//! ohne sie könnte sie eine laufende Instanz beschädigen. Übergabe an `contextra-store`.

use std::path::{Path, PathBuf};

use contextra_store::{
    repair_wal, wal::mfw5::inspect_wal_dir, OpenReport, StoreEnv, WalTailPolicy,
};
use contextra_types::ContextraError;

/// Befund eines einzelnen WAL-Segments.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WalSegment {
    /// Segment-ID.
    pub seg_id: u32,
    /// Pfad der Segmentdatei.
    pub path: PathBuf,
    /// Ob das Segment verschlüsselt ist (dann ohne Schlüssel nicht prüfbar, siehe `error`).
    pub encrypted: bool,
    /// Anzahl vollständig gültiger Frames.
    pub frames_ok: u64,
    /// Abgerissener oder mehrdeutiger Tail erkannt.
    pub tail_issue: bool,
    /// Diagnosemeldung bei Korruption oder nicht lesbarem Segment.
    pub error: Option<String>,
}

/// Prüft alle WAL-Segmente unter `data_dir` rein lesend.
///
/// Fehler: `NotFound`, wenn `data_dir` fehlt; sonst unverändert aus dem Store.
/// Verschlüsselte Segmente werden ohne Schlüssel mit `error` gemeldet, nicht verworfen.
pub fn wal_inspect(data_dir: &Path) -> Result<Vec<WalSegment>, ContextraError> {
    if !data_dir.is_dir() {
        return Err(ContextraError::NotFound(
            format!("Datenverzeichnis fehlt: {}", data_dir.display()).into(),
        ));
    }
    let env = StoreEnv::system();
    let segments = inspect_wal_dir(&env.io, data_dir, None)?;
    Ok(segments
        .into_iter()
        .map(|s| WalSegment {
            seg_id: s.seg_id,
            path: s.path,
            encrypted: s.encrypted,
            frames_ok: s.frames_ok,
            tail_issue: s.tail_issue,
            error: s.error,
        })
        .collect())
}

/// Repariert alle `MFW5`-WAL-Segmente unter `data_dir` unter Verzeichnissperre (`B-39b`, `D-171`).
///
/// Fehler: `NotFound`, wenn `data_dir` fehlt; `AlreadyLocked`, wenn eine Instanz geöffnet ist.
pub fn wal_repair(data_dir: &Path, policy: WalTailPolicy) -> Result<OpenReport, ContextraError> {
    if !data_dir.is_dir() {
        return Err(ContextraError::NotFound(
            format!("Datenverzeichnis fehlt: {}", data_dir.display()).into(),
        ));
    }
    repair_wal(data_dir, None, policy)
}
