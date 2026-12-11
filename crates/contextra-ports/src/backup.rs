//! Backup-Port: Eine Sicherung liest eine konsistente Dateimenge des Stores.
//!
//! Der Port wird synchron definiert (D-72), weil die Store-Seite nur Metadaten
//! sammelt und eine Lease nimmt; das eigentliche Kopieren geschieht außerhalb.
//! `checkpoint` (Ring 1) kennt den Store nicht, deshalb läuft die Abhängigkeit
//! über diesen Port.

use std::path::PathBuf;

use crate::{CommitSeq, Result};

/// Hält die Quelldateien einer Sicherung; solange sie lebt, löscht der Store keine davon (W-90).
///
/// Die Freigabe erfolgt per `Drop` des enthaltenen Guards.
#[must_use]
pub struct BackupLease {
    /// Wird nie gelesen; wirkt allein über seinen `Drop`.
    _guard: Box<dyn Send + Sync>,
}

impl BackupLease {
    /// Erzeugt eine Lease aus einem Guard; dessen `Drop` gibt die Dateien frei.
    pub fn new<G: Send + Sync + 'static>(guard: G) -> Self {
        Self {
            _guard: Box::new(guard),
        }
    }
}

impl std::fmt::Debug for BackupLease {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("BackupLease")
    }
}

/// Eine einzelne Datei der Sicherungsmenge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupFile {
    /// Pfad relativ zum Datenverzeichnis.
    pub path: PathBuf,
    /// Zu kopierende Bytes; beim WAL-Segment die Bytegrenze von `seq`.
    pub len: u64,
}

/// Eine eingefrorene, konsistente Sicherungsmenge mit ihrer Lease.
#[derive(Debug)]
pub struct BackupSet {
    /// Commit-Sequenz, bei der die Menge eingefroren wurde.
    pub seq: CommitSeq,
    /// Store-Formatversion der Menge.
    pub store_format: u32,
    /// Zu kopierende Dateien, relativ zum Datenverzeichnis.
    pub files: Vec<BackupFile>,
    /// Lease, die Löschungen der Dateien verhindert, bis sie freigegeben wird.
    pub lease: BackupLease,
}

/// Quelle für konsistente Sicherungen eines Stores (synchron, D-72).
pub trait BackupSource: Send + Sync {
    /// Friert eine konsistente Dateimenge bei `seq` ein und nimmt die Lease.
    fn begin_backup(&self) -> Result<BackupSet>;
}

impl<T: BackupSource + ?Sized> BackupSource for std::sync::Arc<T> {
    fn begin_backup(&self) -> Result<BackupSet> {
        (**self).begin_backup()
    }
}
