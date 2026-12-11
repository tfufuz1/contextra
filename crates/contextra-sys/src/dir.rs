// FILE-CONTEXT
// ZWECK: Einziger Verzeichnis-Sync des Workspace (RP-8 8.2/8.3, R-4, D-84, B-9).
// INVARIANTEN: Fehler werden propagiert; ein fehlendes Verzeichnis ist auf allen Plattformen
//   `NotFound`; nach einem Sync-Fehler folgt über `DurabilityState` kein zweiter `fsync`.
// NICHT-OFFENSICHTLICH: Windows kann Verzeichnisse nicht synchronisieren; dort meldet
//   `sync_dir` planmäßig `UnsupportedOnPlatform` (kein Fehler, keine Vergiftung).

//! Verzeichnis-Sync (`sync_dir`) mit plattformbewusstem Ergebnis [`DirSyncStatus`].

use std::io;
use std::path::Path;

use crate::durable::DurabilityState;

/// Ergebnis eines plattformbewussten Verzeichnis-Syncs (`R-4`, `D-84`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirSyncStatus {
    /// Verzeichnis-Metadaten wurden physisch synchronisiert.
    Synced,
    /// Die Plattform unterstützt kein Verzeichnis-`fsync` (Windows + `MoveFileExW`).
    UnsupportedOnPlatform,
}

/// Synchronisiert ein Verzeichnis und unterscheidet `Synced` und `UnsupportedOnPlatform` (`D-84`).
///
/// Ein `Err` ist ein echter I/O-Fehler; der Aufrufer muss danach vergiften (siehe
/// [`DurabilityState::sync_dir`]). Ein fehlendes Verzeichnis ist auf allen Plattformen `NotFound`.
pub fn sync_dir(path: &Path) -> io::Result<DirSyncStatus> {
    #[cfg(unix)]
    {
        let dir = std::fs::File::open(path)?;
        crate::durability::durable_flush_file(&dir, true)?;
        Ok(DirSyncStatus::Synced)
    }

    #[cfg(windows)]
    {
        if !std::fs::metadata(path)?.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotADirectory,
                "sync_dir: Pfad ist kein Verzeichnis",
            ));
        }
        Ok(DirSyncStatus::UnsupportedOnPlatform)
    }

    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "sync_dir is not supported on this target architecture (fail-closed)",
        ))
    }
}

impl DurabilityState {
    /// [`sync_dir`] mit Vergiftung (R-4/R-10): Nach einem Fehler gilt der Zustand als vergiftet,
    /// und jeder weitere Aufruf scheitert **ohne** erneuten `fsync`, weil der Kernel nach einem
    /// fehlgeschlagenen `fsync` schmutzige Seiten verworfen haben kann und ein zweiter `fsync`
    /// dann fälschlich Erfolg meldet.
    pub fn sync_dir(&self, path: &Path) -> io::Result<DirSyncStatus> {
        if self.is_poisoned() {
            return Err(io::Error::other(
                "Durability-Zustand vergiftet: kein zweiter fsync nach Fehler (R-4)",
            ));
        }
        sync_dir(path).inspect_err(|_| self.poison())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_dir_synced_or_unsupported() {
        let d = tempfile::tempdir().unwrap();
        let status = sync_dir(d.path()).unwrap();
        #[cfg(unix)]
        assert_eq!(status, DirSyncStatus::Synced);
        #[cfg(windows)]
        assert_eq!(status, DirSyncStatus::UnsupportedOnPlatform);
    }

    #[test]
    fn sync_dir_missing_dir_is_notfound() {
        let d = tempfile::tempdir().unwrap();
        let missing = d.path().join("fehlt");
        assert_eq!(
            sync_dir(&missing).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
    }

    #[test]
    fn sync_dir_after_failure_poisons() {
        let d = tempfile::tempdir().unwrap();
        let state = DurabilityState::new();
        assert!(state.sync_dir(d.path()).is_ok());
        assert!(!state.is_poisoned());

        assert!(state.sync_dir(&d.path().join("fehlt")).is_err());
        assert!(state.is_poisoned());
        // Auch ein gültiges Verzeichnis wird jetzt verweigert: kein zweiter fsync.
        let e = state.sync_dir(d.path()).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::Other);

        state.clear();
        assert!(state.sync_dir(d.path()).is_ok());
    }
}
