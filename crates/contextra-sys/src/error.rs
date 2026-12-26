// STAND: 2026-11-08T00:00:00Z
// ZWECK: Crate-level structured error types for contextra-sys (Ring 0 / SPEC §10.1 / B4)
// INVARIANTEN: Zero panic; structured error propagation; no string-parsed errnos; thiserror integration

//! # Modul: Fehlerbehandlung (`error`)
//!
//! Zentrales Fehlermodell für systemnahe POSIX-, Windows- und Speicherschutz-Operationen.
//! Alle Fehler werden strukturiert typisiert und transportieren rohe Betriebssystem-Fehlercodes
//! (`errno` als `i32`), um maschinenlesbare Diagnosen und Fail-Closed-Entscheidungen ohne
//! String-Parsing zu ermöglichen.

use thiserror::Error;

/// Typisierter Systemfehler für Low-Level-OS-Operationen.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// Eine physische Synchronisation (`fsync`/`fdatasync`/`FlushFileBuffers`) ist fehlgeschlagen.
    /// Auf demselben Handle darf danach nicht erneut synchronisiert werden (INV-SYS-FSYNC-1).
    #[error("durability sync failed (errno {0})")]
    SyncFailed(i32),

    /// Der Dateizugriff oder die Rechteprüfung wurde vom Betriebssystem verweigert (`EPERM`/`EACCES`).
    #[error("permission denied: {0}")]
    PermissionDenied(String),

    /// Eine ungültige Eingabe wurde übergeben (z. B. Nullbyte im Dateipfad oder Bereichsüberschreitung).
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// Eine Standard-E/A-Operation ist fehlgeschlagen.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    /// Die angeforderte Operation wird auf der Zielplattform nicht unterstützt.
    #[error("operation unsupported on this platform: {0}")]
    Unsupported(&'static str),

    /// Ein anderer Halter besitzt die exklusive Sperre.
    #[error("already locked: {path}")]
    AlreadyLocked {
        /// Gesperrte Datei.
        path: std::path::PathBuf,
    },
}

/// Spezifischer Result-Typ für `contextra-sys`.
pub type Result<T> = std::result::Result<T, Error>;

impl From<Error> for std::io::Error {
    fn from(err: Error) -> Self {
        match err {
            Error::Io(io_err) => io_err,
            Error::SyncFailed(code) => std::io::Error::from_raw_os_error(code),
            Error::PermissionDenied(msg) => {
                std::io::Error::new(std::io::ErrorKind::PermissionDenied, msg)
            }
            Error::InvalidInput(msg) => std::io::Error::new(std::io::ErrorKind::InvalidInput, msg),
            Error::Unsupported(msg) => std::io::Error::new(std::io::ErrorKind::Unsupported, msg),
            Error::AlreadyLocked { path } => std::io::Error::new(
                std::io::ErrorKind::WouldBlock,
                format!("already locked: {}", path.display()),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::ErrorKind;

    #[test]
    fn jede_variante_behaelt_ihre_fehlerklasse_als_io_fehler() {
        let als_io = std::io::Error::from;
        for (fehler, art) in [
            (
                Error::PermissionDenied("x".into()),
                ErrorKind::PermissionDenied,
            ),
            (Error::InvalidInput("x".into()), ErrorKind::InvalidInput),
            (Error::Unsupported("x"), ErrorKind::Unsupported),
            (
                Error::AlreadyLocked { path: "p".into() },
                ErrorKind::WouldBlock,
            ),
            (Error::Io(ErrorKind::NotFound.into()), ErrorKind::NotFound),
        ] {
            let text = fehler.to_string();
            assert_eq!(als_io(fehler).kind(), art, "{text}");
        }
        assert_eq!(als_io(Error::SyncFailed(5)).raw_os_error(), Some(5));
    }
}
