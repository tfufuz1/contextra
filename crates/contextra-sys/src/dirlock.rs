//! Exklusive Verzeichnissperre (`R-4`).

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

/// Name der Sperrdatei im Datenverzeichnis.
pub const DIR_LOCK_FILE: &str = ".dirlock";

/// Exklusive Sperre auf einer Datei, die beim `Drop` bewusst liegen bleibt.
///
/// Ein Unlink beim Freigeben öffnete eine Race: A löscht die Datei, B hält die Sperre auf
/// dem alten Inode, C sperrt einen neuen. Freigegeben wird allein durch Schließen des
/// Handles, also auch bei Prozessabbruch.
#[derive(Debug)]
pub struct DirLock {
    _file: File,
}

impl DirLock {
    /// Sperrt `dir/.dirlock` mit genau einem Versuch.
    ///
    /// # Errors
    /// Siehe [`DirLock::try_acquire_file`].
    pub fn try_acquire(dir: &Path) -> Result<Self> {
        Self::try_acquire_file(dir.join(DIR_LOCK_FILE))
    }

    /// Sperrt die Datei `path` mit genau einem Versuch und legt sie bei Bedarf an.
    ///
    /// # Errors
    /// [`Error::AlreadyLocked`], wenn ein anderer Halter die Sperre besitzt;
    /// [`Error::Unsupported`], wenn das Dateisystem keine Sperren kennt; sonst [`Error::Io`].
    pub fn try_acquire_file(path: PathBuf) -> Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)?;
        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => Err(Error::AlreadyLocked { path }),
            Err(TryLockError::Error(e)) if e.kind() == std::io::ErrorKind::Unsupported => {
                Err(Error::Unsupported("file locking"))
            }
            Err(TryLockError::Error(e)) => Err(Error::Io(e)),
        }
    }
}
