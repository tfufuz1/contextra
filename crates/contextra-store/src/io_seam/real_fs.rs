//! # `RealFs` — einziger Produktionsadapter mit direktem Dateisystemzugriff (Ring 1, `DEC-26`)
//!
//! Alle übrigen Produktionsmodule greifen über [`super::StoreIo`] / [`contextra_ports::Vfs`]
//! auf das Dateisystem zu (`INV-IO1`, Ratchet `tests/core/no_direct_fs_in_production.rs`).
//! Neben dem [`Vfs`]-Adapter stellt das Modul die zwei Real-FS-Sonderfälle von `StoreIo`
//! bereit: versiegelte Quelle (roher Dateideskriptor) und strikt geprüftes `set_readonly`.

use contextra_ports::{ContextraError, Result, Vfs, VfsFile, VfsOpenOptions};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

fn not_found_or_io(path: &Path, e: std::io::Error) -> ContextraError {
    if e.kind() == std::io::ErrorKind::NotFound {
        ContextraError::NotFound(path.display().to_string().into())
    } else {
        ContextraError::Io(e)
    }
}

/// Entzieht alle Schreibrechte und verifiziert das Ergebnis (WAL-Segmente versiegeln).
pub(crate) fn set_readonly_verified(path: &Path) -> Result<()> {
    let mut perms = std::fs::metadata(path)
        .map_err(|e| not_found_or_io(path, e))?
        .permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        perms.set_mode(perms.mode() & !0o222);
    }
    #[cfg(not(unix))]
    perms.set_readonly(true);
    std::fs::set_permissions(path, perms).map_err(ContextraError::Io)?;
    let metadata = std::fs::metadata(path).map_err(ContextraError::Io)?;
    #[cfg(unix)]
    let still_writable = {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o222 != 0
    };
    #[cfg(not(unix))]
    let still_writable = !metadata.permissions().readonly();
    if still_writable {
        return Err(ContextraError::Storage(
            "WAL segment could not be made read-only".into(),
        ));
    }
    Ok(())
}

/// Sync-Wahl für vorab gefüllte Append-Dateien (WAL): bei Dateiwachstum `sync_all` (die neue
/// Länge muss dauerhaft sein), sonst `sync_data`. Der Verzeichnis-Sync eines neuen Segments
/// bleibt Sache des Aufrufers.
pub(crate) fn sync_written(file: &dyn VfsFile, grew: bool) -> std::io::Result<()> {
    if grew {
        file.sync_all()
    } else {
        file.sync_data()
    }
}

/// Default POSIX/OS filesystem implementation of [`Vfs`] for contextra-store.
#[derive(Debug, Clone, Copy, Default)]
pub struct RealFs;

impl RealFs {
    /// R-4: `.{ziel}.{pid}.{counter}.tmp` (create_new) → write_all → sync_all → rename → sync_dir.
    /// Bei `private` hat schon die Temp-Datei nur den Eigentümer als Berechtigten (Unix `0600`,
    /// Windows Eigentümer-ACL vor dem ersten Schreiben); das Recht bleibt über `rename` erhalten,
    /// ein Fenster mit Standardrechten gibt es nicht (`D-123`).
    fn write_atomic_with(&self, path: &Path, data: &[u8], private: bool) -> Result<()> {
        let tmp_path = super::temp_path_for(path);
        let write_res = (|| -> std::io::Result<()> {
            use std::io::Write;
            let mut opts = std::fs::OpenOptions::new();
            opts.write(true).create_new(true);
            #[cfg(unix)]
            if private {
                use std::os::unix::fs::OpenOptionsExt;
                opts.mode(0o600);
            }
            let mut f = opts.open(&tmp_path)?;
            #[cfg(not(unix))]
            if private {
                contextra_sys::set_restrictive_file_acl(&tmp_path)?;
            }
            f.write_all(data)?;
            contextra_sys::durable::sync_file_all(&f)
        })();
        if let Err(e) = write_res {
            // Kein unbereinigtes `.tmp` bei Schreib-/Sync-Fehler (Datei existiert evtl. nicht).
            #[expect(
                clippy::let_underscore_must_use,
                reason = "D-93/none-is-meaning: Aufräumen nach Fehlschlag; der Primärfehler hat Vorrang, Recovery entfernt verwaiste Temp-Dateien"
            )]
            let _ = std::fs::remove_file(&tmp_path);
            return Err(ContextraError::Io(e));
        }
        if let Err(e) = std::fs::rename(&tmp_path, path) {
            #[expect(
                clippy::let_underscore_must_use,
                reason = "D-93/none-is-meaning: Aufräumen nach Fehlschlag; der Primärfehler hat Vorrang, Recovery entfernt verwaiste Temp-Dateien"
            )]
            let _ = std::fs::remove_file(&tmp_path);
            return Err(ContextraError::Io(e));
        }
        // F-03: Ab hier ist das Ziel schon ersetzt. Scheitert nur `sync_dir`, ist der Ausgang
        // mehrdeutig (neu oder alt nach Stromausfall), nicht „nichts geschrieben". Der Fehler
        // nennt das ausdrücklich; Aufrufer dürfen die Datei nicht als unverändert behandeln.
        self.sync_dir(super::parent_dir(path))
            .map_err(|e| super::wrap_replaced_sync_open(path, e))
    }
}

impl Vfs for RealFs {
    fn open_sealed_source(&self, path: &Path) -> Result<Option<std::fs::File>> {
        std::fs::File::open(path)
            .map(Some)
            .map_err(|e| not_found_or_io(path, e))
    }

    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        let mut std_opts = std::fs::OpenOptions::new();
        std_opts
            .read(opts.read)
            .write(opts.write)
            .create(opts.create)
            .create_new(opts.create_new)
            .truncate(opts.truncate)
            .append(opts.append);

        let file = std_opts.open(path).map_err(ContextraError::Io)?;
        Ok(Box::new(RealFsFile { file }))
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        std::fs::read(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ContextraError::NotFound(path.display().to_string().into())
            } else {
                ContextraError::Io(e)
            }
        })
    }

    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()> {
        self.write_atomic_with(path, data, false)
    }

    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> Result<()> {
        self.write_atomic_with(path, data, true)
    }

    fn create_dir_all(&self, path: &Path) -> Result<()> {
        std::fs::create_dir_all(path).map_err(ContextraError::Io)
    }

    fn remove_file(&self, path: &Path) -> Result<()> {
        std::fs::remove_file(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ContextraError::NotFound(path.display().to_string().into())
            } else {
                ContextraError::Io(e)
            }
        })
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        std::fs::rename(from, to).map_err(ContextraError::Io)
    }

    fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>> {
        let entries = std::fs::read_dir(path).map_err(ContextraError::Io)?;
        let mut res = Vec::new();
        for entry in entries {
            res.push(entry.map_err(ContextraError::Io)?.path());
        }
        Ok(res)
    }

    fn exists(&self, path: &Path) -> Result<bool> {
        match std::fs::metadata(path) {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(ContextraError::Io(error)),
        }
    }

    fn len(&self, path: &Path) -> Result<u64> {
        std::fs::metadata(path).map(|m| m.len()).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ContextraError::NotFound(path.display().to_string().into())
            } else {
                ContextraError::Io(e)
            }
        })
    }

    #[cfg(unix)]
    fn link_count(&self, path: &Path) -> Result<Option<u64>> {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(path)
            .map(|m| Some(m.nlink()))
            .map_err(ContextraError::Io)
    }

    fn set_readonly(&self, path: &Path) -> Result<()> {
        let mut perms = std::fs::metadata(path)
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    ContextraError::NotFound(path.display().to_string().into())
                } else {
                    ContextraError::Io(e)
                }
            })?
            .permissions();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = perms.mode() & !0o222;
            perms.set_mode(mode);
        }
        #[cfg(not(unix))]
        perms.set_readonly(true);
        std::fs::set_permissions(path, perms).map_err(ContextraError::Io)?;
        let metadata = std::fs::metadata(path).map_err(ContextraError::Io)?;
        if !metadata.permissions().readonly() {
            return Err(ContextraError::Storage(
                "WAL segment could not be made read-only".into(),
            ));
        }
        Ok(())
    }

    fn list_dir(&self, path: &Path) -> Result<Vec<String>> {
        let entries = std::fs::read_dir(path).map_err(ContextraError::Io)?;
        let mut res = Vec::new();
        for entry in entries {
            let entry = entry.map_err(ContextraError::Io)?;
            if let Some(name) = entry.file_name().to_str() {
                res.push(name.to_string());
            }
        }
        res.sort();
        Ok(res)
    }

    /// Delegiert an den einzigen Verzeichnis-Sync [`contextra_sys::sync_dir`] (RP-8 8.3, B-9);
    /// Windows meldet dort planmäßig `UnsupportedOnPlatform`, das hier als Erfolg gilt.
    fn sync_dir(&self, path: &Path) -> Result<()> {
        contextra_sys::sync_dir(path).map(drop).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ContextraError::NotFound(path.display().to_string().into())
            } else {
                ContextraError::Io(e)
            }
        })
    }
}

/// Direkt lesbares Dateihandle (`O_DIRECT`, `B-546`) für versiegelte SSTables.
#[derive(Debug)]
pub(crate) struct DirectReadFile {
    file: File,
}

impl DirectReadFile {
    /// Öffnet `path` schreibgeschützt mit `O_DIRECT` (liefert `Unsupported`, z. B. auf `tmpfs`).
    pub(crate) fn open_readonly(path: &Path) -> std::io::Result<Self> {
        contextra_sys::open_direct_readonly(path).map(|file| Self { file })
    }

    /// Liest ab einem 4-KiB-ausgerichteten `offset` in den ausgerichteten Puffer.
    pub(crate) fn pread_aligned(
        &self,
        offset: u64,
        buf: &mut contextra_sys::AlignedBuffer,
    ) -> std::io::Result<usize> {
        contextra_sys::pread_aligned(&self.file, offset, buf)
    }

    /// Verdrängt den gepufferten Bereich via `POSIX_FADV_DONTNEED` und schließt den
    /// gepufferten FD, bevor ein `O_DIRECT`-FD geöffnet wird.
    pub(crate) fn evict_and_drop(raw: File, len: u64) {
        if let Err(e) = contextra_sys::fadvise_dontneed(&raw, 0, len) {
            tracing::debug!("fadvise(dontneed) before O_DIRECT failed: {e}");
        }
        drop(raw);
    }
}

/// Standard [`VfsFile`] handle based on [`File`].
#[derive(Debug)]
pub struct RealFsFile {
    file: File,
}

impl RealFsFile {
    /// Creates a new `RealFsFile` from an open file handle.
    pub fn new(file: File) -> Self {
        Self { file }
    }

    /// Returns a reference to the inner file.
    pub fn file(&self) -> &File {
        &self.file
    }
}

impl VfsFile for RealFsFile {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            self.file.read_at(buf, offset)
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            self.file.seek_read(buf, offset)
        }
        #[cfg(not(any(unix, windows)))]
        {
            compile_error!("Unsupported target OS for positional VfsFile");
        }
    }

    fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            self.file.write_at(buf, offset)
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            self.file.seek_write(buf, offset)
        }
        #[cfg(not(any(unix, windows)))]
        {
            compile_error!("Unsupported target OS for positional VfsFile");
        }
    }

    fn write_at_dontcache(&self, buf: &[u8], offset: u64) -> std::io::Result<usize> {
        static DONTCACHE_SUPPORTED: AtomicBool = AtomicBool::new(true);
        if DONTCACHE_SUPPORTED.load(Ordering::Relaxed) {
            let iov = [std::io::IoSlice::new(buf)];
            match contextra_sys::pwritev2_dontcache(&self.file, &iov, offset) {
                Ok(n) => return Ok(n),
                Err(e) if e.kind() == std::io::ErrorKind::Unsupported => {
                    DONTCACHE_SUPPORTED.store(false, Ordering::Relaxed);
                }
                Err(e) => return Err(e),
            }
        }
        self.write_at(buf, offset)
    }

    fn advise_dontneed(&self, offset: u64, len: u64) -> std::io::Result<()> {
        contextra_sys::fadvise_dontneed(&self.file, offset, len)
    }

    fn set_len(&self, len: u64) -> std::io::Result<()> {
        self.file.set_len(len)
    }

    fn len(&self) -> std::io::Result<u64> {
        self.file.metadata().map(|m| m.len())
    }

    fn sync_data(&self) -> std::io::Result<()> {
        contextra_sys::durable::sync_file_data(&self.file)
    }

    fn sync_all(&self) -> std::io::Result<()> {
        contextra_sys::durable::sync_file_all(&self.file)
    }

    fn preallocate(&self, offset: u64, len: u64) -> std::io::Result<()> {
        contextra_sys::fallocate_reserve(&self.file, offset, len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RP-8 8.3: Nach der Delegation an `contextra_sys::sync_dir` bleibt ein fehlendes
    /// Verzeichnis `NotFound`, ein vorhandenes wird ohne Fehler synchronisiert.
    #[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
    #[test]
    fn real_fs_sync_dir_delegates_and_keeps_notfound() {
        let d = tempfile::tempdir().unwrap();
        RealFs.sync_dir(d.path()).unwrap();
        let err = RealFs.sync_dir(&d.path().join("fehlt")).unwrap_err();
        assert!(matches!(err, ContextraError::NotFound(_)), "{err:?}");
    }
}
