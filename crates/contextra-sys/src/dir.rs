// FILE-CONTEXT
// ZWECK: Einziger Verzeichnis-Sync des Workspace (RP-8 8.2/8.3, R-4, D-84, B-9, SYS-01, SYS-03, SYS-15).
// INVARIANTEN: Fehler werden propagiert; ein fehlendes Verzeichnis ist auf allen Plattformen
//   `NotFound` und vergiftet nicht; ein `fsync`-Fehler vergiftet, danach folgt kein zweiter `fsync`.
// NICHT-OFFENSICHTLICH: Windows kann Verzeichnisse nicht synchronisieren; dort meldet
//   `sync_dir` planmäßig `UnsupportedOnPlatform` (kein Fehler, keine Vergiftung).

//! Verzeichnis-Sync (`sync_dir`) mit plattformbewusstem Ergebnis [`DirSyncStatus`].

use std::fmt;
#[cfg(unix)]
use std::fs::File;
use std::io;
use std::path::Path;

#[cfg(unix)]
use crate::durability::durable_flush_file;
use crate::durable::{err, DurabilityState, DurableError, DurableStep, Poisoned};

/// Ergebnis eines plattformbewussten Verzeichnis-Syncs (`R-4`, `D-84`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirSyncStatus {
    /// Verzeichnis-Metadaten wurden physisch synchronisiert.
    Synced,
    /// Die Plattform unterstützt kein Verzeichnis-`fsync` (Windows + `MoveFileExW`).
    UnsupportedOnPlatform,
}

/// Fehler von [`DurabilityState::sync_dir`] (SYS-15). Vergiftet und echtes I/O sind getrennte
/// Varianten, damit der Aufrufer sie nicht am Text unterscheiden muss.
#[derive(Debug)]
pub enum SyncDirError {
    /// Der Zustand ist vergiftet: nach einem `fsync`-Fehler wird nicht erneut synchronisiert (R-4).
    Poisoned(Poisoned),
    /// Ein echter I/O-Fehler mit Schritt (`DirOpen` oder `DirSync`) und Fehlerart.
    Io(DurableError),
}

impl fmt::Display for SyncDirError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Poisoned(p) => fmt::Display::fmt(p, f),
            Self::Io(e) => fmt::Display::fmt(e, f),
        }
    }
}

impl std::error::Error for SyncDirError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Poisoned(p) => Some(p),
            Self::Io(e) => Some(e),
        }
    }
}

/// Synchronisiert ein Verzeichnis und unterscheidet `Synced` und `UnsupportedOnPlatform` (`D-84`).
///
/// Ein `Err` ist ein echter I/O-Fehler. Der Aufrufer, der einen Zustand führt, nutzt
/// [`DurabilityState::sync_dir`], damit ein `fsync`-Fehler vergiftet.
pub fn sync_dir(path: &Path) -> io::Result<DirSyncStatus> {
    sync_dir_step(path).map_err(|e| e.source)
}

/// Wie [`sync_dir`], mit Schritt im Fehler (für die Poison-Matrix).
fn sync_dir_step(path: &Path) -> Result<DirSyncStatus, DurableError> {
    #[cfg(unix)]
    {
        let dir = File::open(path).map_err(err(DurableStep::DirOpen))?;
        durable_flush_file(&dir, true).map_err(err(DurableStep::DirSync))?;
        Ok(DirSyncStatus::Synced)
    }

    #[cfg(windows)]
    {
        let meta = std::fs::metadata(path).map_err(err(DurableStep::DirOpen))?;
        if !meta.is_dir() {
            return Err(DurableError {
                step: DurableStep::DirOpen,
                source: io::Error::new(
                    io::ErrorKind::NotADirectory,
                    "sync_dir: Pfad ist kein Verzeichnis",
                ),
            });
        }
        Ok(DirSyncStatus::UnsupportedOnPlatform)
    }

    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Err(DurableError {
            step: DurableStep::DirOpen,
            source: io::Error::new(
                io::ErrorKind::Unsupported,
                "sync_dir is not supported on this target architecture (fail-closed)",
            ),
        })
    }
}

impl DurabilityState {
    /// [`sync_dir`] mit Vergiftung (R-4/R-10). Ein `fsync`-Fehler vergiftet, danach verweigert
    /// jeder weitere Aufruf den Sync ohne erneuten `fsync`, weil der Kernel nach einem
    /// fehlgeschlagenen `fsync` schmutzige Seiten verworfen haben kann und ein zweiter `fsync`
    /// dann fälschlich Erfolg meldet. Ein fehlendes Verzeichnis (`NotFound`) vergiftet nicht.
    pub fn sync_dir(&self, path: &Path) -> Result<DirSyncStatus, SyncDirError> {
        if self.is_poisoned() {
            return Err(SyncDirError::Poisoned(Poisoned));
        }
        sync_dir_step(path).map_err(|e| {
            self.observe(&e);
            SyncDirError::Io(e)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync on directory")]
    fn sync_dir_synced_or_unsupported() {
        let d = tempfile::tempdir().unwrap();
        let status = sync_dir(d.path()).unwrap();
        #[cfg(unix)]
        assert_eq!(status, DirSyncStatus::Synced);
        #[cfg(windows)]
        assert_eq!(status, DirSyncStatus::UnsupportedOnPlatform);
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync on directory")]
    fn sync_dir_missing_dir_is_notfound() {
        let d = tempfile::tempdir().unwrap();
        let missing = d.path().join("fehlt");
        assert_eq!(
            sync_dir(&missing).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
    }

    /// SYS-03: `NotFound` ist kein `fsync`-Fehler und bleibt wiederholbar.
    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync on directory")]
    fn sync_dir_not_found_does_not_poison() {
        let d = tempfile::tempdir().unwrap();
        let state = DurabilityState::new();
        let missing = d.path().join("fehlt");
        assert!(matches!(
            state.sync_dir(&missing),
            Err(SyncDirError::Io(ref e)) if e.source.kind() == io::ErrorKind::NotFound
        ));
        assert!(!state.is_poisoned());
        assert!(state.sync_dir(d.path()).is_ok());
    }

    /// SYS-03/15: Nach einem `fsync`-Fehler ist der Zustand vergiftet, und der Fehler ist typisiert.
    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync on directory")]
    fn sync_failure_poisons_and_reports_poisoned_type() {
        let d = tempfile::tempdir().unwrap();
        let state = DurabilityState::new();
        state.observe(&DurableError {
            step: DurableStep::DirSync,
            source: io::Error::other("fsync fehlgeschlagen"),
        });
        assert!(state.is_poisoned());
        assert!(matches!(
            state.sync_dir(d.path()),
            Err(SyncDirError::Poisoned(_))
        ));
        state.clear();
        assert!(state.sync_dir(d.path()).is_ok());
    }
}
