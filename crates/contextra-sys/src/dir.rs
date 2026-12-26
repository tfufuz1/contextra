//! Verzeichnis-Sync (`sync_dir`) mit plattformbewusstem Ergebnis [`DirSyncStatus`] (`R-4`,
//! `D-84`).
//!
//! Windows kann Verzeichnisse nicht synchronisieren; dort meldet `sync_dir` planmäßig
//! `UnsupportedOnPlatform`.

#[cfg(unix)]
use std::fs::OpenOptions;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

#[cfg(unix)]
use crate::durability::durable_flush_file;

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
/// Ein `Err` ist ein echter I/O-Fehler. Ein fehlendes Verzeichnis ist auf allen Plattformen
/// `NotFound`, eine Datei an seiner Stelle `NotADirectory`. Nach einem gescheiterten `fsync` darf
/// der Aufrufer nicht erneut synchronisieren.
pub fn sync_dir(path: &Path) -> io::Result<DirSyncStatus> {
    #[cfg(unix)]
    {
        // Ohne `O_DIRECTORY` gälte auch der Sync einer Datei als gesicherter Verzeichniseintrag.
        let dir = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY)
            .open(path)?;
        durable_flush_file(&dir, true)?;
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
    #[cfg_attr(miri, ignore = "Dateisystemzugriff")]
    fn sync_dir_auf_datei_ist_ein_fehler() {
        let d = tempfile::tempdir().unwrap();
        let datei = d.path().join("datei");
        std::fs::write(&datei, b"x").unwrap();
        assert_eq!(
            sync_dir(&datei).unwrap_err().kind(),
            io::ErrorKind::NotADirectory
        );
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
}
