//! Typisierte Fehler der Oberfläche (`PLAN.md` §7).

use std::path::{Path, PathBuf};

use contextra::ContextraError;

/// Präfix der Engine-Meldung bei belegter Verzeichnissperre
/// (`contextra-store/src/util.rs`, `DIR_LOCK_BUSY_MSG`). Entfällt mit `AlreadyLocked` (V3).
const DIR_LOCK_BUSY: &str = "Datenverzeichnis bereits in Benutzung";

/// Höchstlänge angezeigter Engine-Texte in Zeichen.
const MAX_DETAIL_CHARS: usize = 300;

/// Fehler, wie die Oberfläche sie anzeigt.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GuiError {
    /// Anderer Prozess hält die Sperre.
    #[error("Gesperrt, anderer Prozess nutzt dieses Verzeichnis: {}", .data_dir.display())]
    Locked {
        /// Datenverzeichnis.
        data_dir: PathBuf,
    },
    /// Beschädigte Daten.
    #[error("Datenbank beschädigt. Wiederherstellung über `contextra restore` (CLI)")]
    Corrupt,
    /// Ein-/Ausgabefehler; nur die Kategorie, nie die rohe OS-Meldung.
    #[error("Zugriffsfehler ({kind:?}) auf {}", .data_dir.display())]
    Io {
        /// Datenverzeichnis.
        data_dir: PathBuf,
        /// Fehlerkategorie.
        kind: std::io::ErrorKind,
    },
    /// Nicht gefunden.
    #[error("Nicht gefunden")]
    NotFound,
    /// Von der Engine abgelehnt.
    #[error("Abgelehnt: {0}")]
    Rejected(String),
    /// Interner Fehler.
    #[error("Interner Fehler. Bitte Log beilegen.")]
    Internal,
    /// Command-Warteschlange voll.
    #[error("Warteschlange voll, bitte erneut versuchen")]
    QueueFull,
    /// Worker ist beendet.
    #[error("Hintergrunddienst ist beendet")]
    WorkerGone,
    /// Schließen hat das Zeitlimit überschritten.
    #[error("Schließen hat das Zeitlimit überschritten")]
    ShutdownTimeout,
    /// Platzhalter, bis das genannte Paket umgesetzt ist.
    #[error("Noch nicht umgesetzt (Paket {0})")]
    NotImplemented(&'static str),
    /// Ohne Feature `window` gebaut.
    #[error("Ohne Fensterunterstützung gebaut (Feature `window`)")]
    WindowUnavailable,
    /// Fenstersystem meldet einen Fehler.
    #[error("Fensterfehler: {0}")]
    Window(String),
}

impl GuiError {
    /// Bildet einen Engine-Fehler auf die Anzeige ab.
    pub fn from_engine(error: &ContextraError, data_dir: &Path) -> Self {
        let data_dir = data_dir.to_path_buf();
        match error {
            ContextraError::Storage(msg) if msg.starts_with(DIR_LOCK_BUSY) => {
                Self::Locked { data_dir }
            }
            ContextraError::Io(io) => Self::Io {
                data_dir,
                kind: io.kind(),
            },
            ContextraError::WalCorruption { .. }
            | ContextraError::ChecksumMismatch { .. }
            | ContextraError::WalTruncationDetected { .. } => Self::Corrupt,
            ContextraError::NotFound(_) => Self::NotFound,
            ContextraError::InvalidInput(msg) | ContextraError::PolicyViolation(msg) => {
                Self::Rejected(msg.chars().take(MAX_DETAIL_CHARS).collect())
            }
            ContextraError::Erased => Self::Rejected("Ziel unterliegt einer Löschung".into()),
            _ => Self::Internal,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_errors_map_to_display_states() {
        let dir = Path::new("/d");
        let map = |e: ContextraError| GuiError::from_engine(&e, dir);
        assert_eq!(
            map(ContextraError::Storage(format!("{DIR_LOCK_BUSY}: /d"))),
            GuiError::Locked {
                data_dir: dir.into()
            }
        );
        assert_eq!(map(ContextraError::Storage("x".into())), GuiError::Internal);
        assert_eq!(
            map(ContextraError::NotFound("x".into())),
            GuiError::NotFound
        );
        assert_eq!(
            map(ContextraError::Io(
                std::io::ErrorKind::PermissionDenied.into()
            )),
            GuiError::Io {
                data_dir: dir.into(),
                kind: std::io::ErrorKind::PermissionDenied
            }
        );
        let long = "x".repeat(1_000);
        assert_eq!(
            map(ContextraError::PolicyViolation(long)),
            GuiError::Rejected("x".repeat(MAX_DETAIL_CHARS))
        );
    }
}
