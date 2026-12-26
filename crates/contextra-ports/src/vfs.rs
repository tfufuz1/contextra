//! Virtual File System (VFS) port trait definition.
//!
//! # SPEC-REF & Rule 5 Compliance
//! In accordance with AGENTS.md Rule 5 ("I/O nur über `Vfs`") and contract V-VFS,
//! all file system I/O operations in storage, engine, and index layers must interact
//! exclusively through this abstract VFS interface.
//!
//! # Crash Consistency & Durability Contract
//! Concrete implementations of [`Vfs`] must satisfy strict crash-consistency guarantees:
//! - **Atomic Write (`write_atomic`)**:
//!   1. Data must first be written completely to a temporary file in the target directory (or sibling location on the same filesystem).
//!   2. The temporary file must be explicitly flushed/synced to disk (`fsync` / `FlushFileBuffers`).
//!   3. The temporary file must be atomically renamed to the target `path`.
//!   4. The parent directory must be synced (`sync_dir`) to ensure directory entry durability on filesystems like ext4/xfs.
//!   5. If any failure occurs prior to final rename, the original file at `path` must remain untouched and uncorrupted.
//! - **Directory Sync (`sync_dir`)**:
//!   Flushes pending directory metadata changes (file additions/deletions/renames) to persistent storage.
//! - **Fail-Closed Propagation**:
//!   I/O errors must be converted into [`ContextraError::Io`](crate::error::ContextraError::Io) or appropriate domain errors
//!   and propagated immediately. Swallowing I/O errors or ignoring sync returns is strictly prohibited.
//! - **Cancel-Safety**:
//!   Synchronous VFS operations are inherently non-preemptible by async cancellations once executing within OS boundaries.

use crate::Result;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Method via which medium verification was performed (SPEC D-113).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VerifiedVia {
    /// Read bypassed page cache via Direct I/O (`O_DIRECT` or `F_NOCACHE`).
    Direct,
    /// Read performed after page cache eviction hint (`posix_fadvise(POSIX_FADV_DONTNEED)`).
    CacheDropped,
    /// Read performed through ordinary cache path (fallback if direct I/O or drop unsupported).
    Cached,
}

/// Options configuring how a file is opened via [`Vfs::open`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VfsOpenOptions {
    /// Opens the file with read access.
    pub read: bool,
    /// Opens the file with write access.
    pub write: bool,
    /// Creates a new file if it does not exist.
    pub create: bool,
    /// Creates a new file, failing if it already exists (`create_new`).
    pub create_new: bool,
    /// Truncates the file length to 0 upon opening.
    pub truncate: bool,
    /// Sets append mode for write operations.
    pub append: bool,
}

impl VfsOpenOptions {
    /// Creates options configured for read-only access.
    pub fn read_only() -> Self {
        Self {
            read: true,
            ..Default::default()
        }
    }

    /// Creates options configured for write-only access, creating the file if missing.
    pub fn write_create() -> Self {
        Self {
            write: true,
            create: true,
            ..Default::default()
        }
    }
}

/// Schrittweite der Standardfassung von [`VfsFile::read_verified`] (`B-157`).
const VERIFIED_READ_CHUNK: usize = 64 * 1024;

/// Abstract file handle providing positional I/O without modifying internal file offsets.
pub trait VfsFile: Send + Sync {
    /// Reads data from byte offset `offset` into `buf` without moving the file pointer.
    ///
    /// # Fehler
    /// Liefert `std::io::Error` bei Lesefehlern oder ungültigem Offset.
    ///
    /// # Crash
    /// Reiner positioneller Lesezugriff; verändert keine Dateimetadaten oder persistente Zustände.
    fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize>;

    /// Reads verified data from storage medium bypassing or dropping the page cache (SPEC D-113).
    ///
    /// In accordance with SPEC D-113:
    /// Returns read bytes and classification `VerifiedVia ∈ {Direct, CacheDropped, Cached}`.
    /// Default implementation reads positionally via `read_at` classified as `VerifiedVia::Cached`.
    /// Sie liest, bis `len` Bytes vorliegen oder die Datei endet: Ein Teil-Read allein kürzt das
    /// Ergebnis nicht. Der Puffer wächst mit dem Gelesenen, `len` wird nicht vorab belegt (`B-157`).
    ///
    /// # Fehler
    /// Liefert `std::io::Error` bei I/O-Fehlern oder Leseproblemen.
    ///
    /// # Crash
    /// Reiner Lesezugriff zur Verifikation von Slots oder Medienblöcken.
    fn read_verified(&self, offset: u64, len: usize) -> std::io::Result<(Vec<u8>, VerifiedVia)> {
        let mut buf = Vec::new();
        while buf.len() < len {
            let filled = buf.len();
            let want = (len - filled).min(VERIFIED_READ_CHUNK);
            buf.try_reserve(want)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::OutOfMemory, e))?;
            buf.resize(filled + want, 0);
            let at = u64::try_from(filled)
                .map_or(None, |f| offset.checked_add(f))
                .ok_or_else(|| {
                    std::io::Error::new(std::io::ErrorKind::InvalidInput, "offset overflow")
                })?;
            let read = match buf.get_mut(filled..) {
                Some(rest) => self.read_at(rest, at),
                None => Ok(0),
            };
            match read {
                Ok(n) => {
                    buf.truncate(filled + n.min(want));
                    if n == 0 {
                        break;
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => buf.truncate(filled),
                Err(e) => return Err(e),
            }
        }
        Ok((buf, VerifiedVia::Cached))
    }

    /// Writes data from `buf` to byte offset `offset` without moving the file pointer.
    ///
    /// # Fehler
    /// Liefert `std::io::Error` bei Schreibfehlern oder Speicherplatzmangel.
    ///
    /// # Crash
    /// Schreibt Datenblöcke; Persistenz erfordert nachfolgendes `sync_data` oder `sync_all`.
    fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize>;

    /// Positionsbezogenes Schreiben ohne Page-Cache-Verschmutzung (`RWF_DONTCACHE`, `B-546`).
    ///
    /// Auf Dateisystemen oder Plattformen ohne Unterstützung fällt die Implementierung
    /// transparent auf [`Self::write_at`] zurück.
    fn write_at_dontcache(&self, buf: &[u8], offset: u64) -> std::io::Result<usize> {
        self.write_at(buf, offset)
    }

    /// Hinweis an das Betriebssystem, dass Seiten in `[offset, offset + len)` aus dem
    /// Page Cache verdrängt werden dürfen (`POSIX_FADV_DONTNEED`, `B-546`).
    fn advise_dontneed(&self, _offset: u64, _len: u64) -> std::io::Result<()> {
        Ok(())
    }

    /// Appends bytes at the current end of the file using positional I/O.
    ///
    /// Callers that need a multi-call append transaction must serialize access to this file
    /// handle. The returned byte count may be smaller than `buf.len()` and must be handled
    /// like the result of [`Self::write_at`].
    fn append(&self, buf: &[u8]) -> std::io::Result<usize> {
        let offset = self.len()?;
        self.write_at(buf, offset)
    }

    /// Truncates or extends the underlying file length to `len` bytes.
    ///
    /// # Fehler
    /// Liefert `std::io::Error` bei Kürzungs- oder Allokationsfehlern.
    ///
    /// # Crash
    /// Modifiziert die Dateigröße; wird erst durch `sync_all` crash-resistent festgeschrieben.
    fn set_len(&self, len: u64) -> std::io::Result<()>;

    /// Queries the current physical file length in bytes.
    ///
    /// # Fehler
    /// Liefert `std::io::Error` falls Dateimetadaten nicht abgefragt werden können.
    ///
    /// # Crash
    /// Reines Abfragen von Dateimetadaten ohne Seiteneffekte.
    fn len(&self) -> std::io::Result<u64>;

    /// Returns `true` if the file length is zero.
    ///
    /// # Fehler
    /// Liefert `std::io::Error` falls die Längenabfrage fehlschlägt.
    ///
    /// # Crash
    /// Reine Längenprüfung ohne Seiteneffekte.
    fn is_empty(&self) -> std::io::Result<bool> {
        Ok(self.len()? == 0)
    }

    /// Flushes data blocks to disk (`fdatasync`).
    ///
    /// # Fehler
    /// Liefert `std::io::Error` bei fehlschlagendem Flush. Bei Sync-Fehlern muss das Handle vergiftet werden (DF-03, D-55, T-FSYNC-1).
    ///
    /// # Crash
    /// Garantiert die Haltbarkeit der geschriebenen Datenblöcke bis zum Aufrufzeitpunkt.
    fn sync_data(&self) -> std::io::Result<()>;

    /// Flushes data blocks and metadata to disk (`fsync`).
    ///
    /// # Fehler
    /// Liefert `std::io::Error` bei Synchronisationsfehlern. Scheitert `sync_all`, ist das Handle dauerhaft vergiftet und darf nicht weiterverwendet werden (D-55, I-10).
    ///
    /// # Crash
    /// Bewirkt Haltbarkeit aller Datenblöcke und Inode-Metadaten (z. B. Dateilänge).
    fn sync_all(&self) -> std::io::Result<()>;

    /// Reserviert physischen Speicherplatz für `[offset, offset + len)` (`fallocate(0)`).
    ///
    /// Standardimplementierung liefert `Unsupported`, sodass Aufrufer auf genulltes Schreiben
    /// zurückfallen können (`B-205`, `B-540`).
    fn preallocate(&self, _offset: u64, _len: u64) -> std::io::Result<()> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "preallocate is not supported by this VfsFile",
        ))
    }
}

/// Abstract object-safe Virtual File System interface.
///
/// Implements required file operations for LSM storage engine, SSTables, WAL sidecars,
/// vault slot storage, and vector index persistence (SPEC 3.1, D-113, DF-01..DF-03).
pub trait Vfs: Send + Sync + 'static {
    /// Opens a file according to the specified options.
    ///
    /// # Contract V-VFS
    /// Default implementation delegates to `std::io::ErrorKind::Unsupported` unless overridden.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) bei Berechtigungs-, Nicht-Gefunden- oder I/O-Fehlern.
    ///
    /// # Crash
    /// Öffnet Dateideskriptor; erzeugt ggf. eine leere Datei bei `create_new`/`create`. Keine implizite Datenpersistenz.
    fn open(&self, _path: &Path, _opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        Err(crate::ContextraError::Io(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "positional VfsFile open is not supported by default in this Vfs implementation",
        )))
    }

    /// Öffnet `path` für direkte I/O (`O_DIRECT`, `D-196`), ohne Seitencache.
    ///
    /// Default: [`std::io::ErrorKind::Unsupported`]. Aufrufer fallen dann auf
    /// [`Vfs::open`] zurück. Optional; nur Adapter auf dem echten Dateisystem
    /// überschreiben dies.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io); im Default
    /// mit `ErrorKind::Unsupported`.
    ///
    /// # Crash
    /// Wie [`Vfs::open`]; keine implizite Datenpersistenz.
    fn open_direct(&self, _path: &Path) -> Result<Box<dyn VfsFile>> {
        Err(crate::ContextraError::Io(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "open_direct is not supported by default in this Vfs implementation",
        )))
    }

    /// Hinweis: Seiten von `file` im Bereich `offset..offset+len` werden nicht mehr
    /// gebraucht (`posix_fadvise(DONTNEED)`; `RWF_DONTCACHE` wo verfügbar).
    ///
    /// Reiner Hinweis ohne Fehlerpfad; Default ist ein No-Op.
    fn advise_dontneed(&self, _file: &dyn VfsFile, _offset: u64, _len: u64) {}

    /// Hinweis: `file` wird wahlfrei gelesen (`posix_fadvise(RANDOM)`), Vorlesen
    /// ist unerwünscht. Reiner Hinweis; Default ist ein No-Op.
    fn advise_random(&self, _file: &dyn VfsFile) {}

    /// Klassifiziert das Dateisystem unter `path` (`SPEC §9.3`, `B-152`).
    ///
    /// Der Default liefert konservativ [`FsClass::Unknown`](crate::FsClass::Unknown) und
    /// behauptet ausdrücklich **kein** sicheres lokales Dateisystem. Plattform-Adapter
    /// überschreiben diese Methode mit einer echten Dateisystem-Erkennung.
    fn fs_class(&self, _path: &Path) -> Result<crate::FsClass> {
        Ok(crate::FsClass::Unknown)
    }

    /// Reads data from byte offset `offset` into `buf` for file at `path`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) bei I/O-Fehlern.
    ///
    /// # Crash
    /// Reiner Lesezugriff ohne persistente Mutation.
    fn read_at(&self, path: &Path, offset: u64, buf: &mut [u8]) -> Result<usize> {
        let file = self.open(path, &VfsOpenOptions::read_only())?;
        file.read_at(buf, offset).map_err(crate::ContextraError::Io)
    }

    /// Reads verified bytes directly from media or cache-dropped layer (SPEC D-113).
    ///
    /// Returns the verified byte payload and the verification classification `VerifiedVia`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) bei Lesefehlern.
    fn read_verified(
        &self,
        path: &Path,
        offset: u64,
        len: usize,
    ) -> Result<(Vec<u8>, VerifiedVia)> {
        let file = self.open(path, &VfsOpenOptions::read_only())?;
        file.read_verified(offset, len)
            .map_err(crate::ContextraError::Io)
    }

    /// Reads the entire contents of a file at `path`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) oder [`ContextraError::NotFound`](crate::error::ContextraError::NotFound)
    /// falls die Datei fehlt oder nicht gelesen werden kann.
    ///
    /// # Crash
    /// Reiner Lesezugriff; keine Zustandsänderung auf dem Speichermedium.
    fn read(&self, path: &Path) -> Result<Vec<u8>>;

    /// Atomically writes `data` to `path` with crash-consistency guarantees.
    ///
    /// # Crash-Consistency Contract
    /// Writes to a temporary file, calls `fsync` on the file handle, renames the temporary
    /// file over `path`, and syncs the parent directory (`sync_dir`).
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) falls Schreiben, Synchronisieren oder Umbenennen fehlschlägt.
    ///
    /// # Crash
    /// Crash-konsistente All-or-Nothing-Garantie: Bricht der Vorgang vor atomarem Rename ab, bleibt die Originaldatei unberührt.
    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()>;

    /// Wie [`Vfs::write_atomic`], aber die Datei ist nur für den Eigentümer lesbar
    /// (Unix `0600`, Windows Eigentümer-ACL) — für Schlüsseldateien (`D-123`).
    ///
    /// # Crash-Consistency Contract
    /// Wie `write_atomic`. Die Rechte gelten schon für die Temp-Datei und bleiben über den
    /// `rename` erhalten; es gibt kein Fenster, in dem der Inhalt mit Standardrechten liegt.
    ///
    /// # Fehler
    /// Die Standardimplementierung liefert `Io(Unsupported)`: ein Adapter, der keine Rechte
    /// setzen kann, darf eine Schlüsseldatei nicht stillschweigend mit Standardrechten anlegen.
    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> Result<()> {
        let _ = (path, data);
        Err(crate::error::ContextraError::Io(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "write_atomic_private wird von diesem Vfs nicht unterstützt",
        )))
    }

    /// Creates a directory and all parent directories along `path` if missing.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) falls Verzeichnisanlage fehlschlägt.
    ///
    /// # Crash
    /// Idempotente Verzeichnisanlage; Durability der Verzeichnisstruktur wird über `sync_dir` sichergestellt.
    fn create_dir_all(&self, path: &Path) -> Result<()>;

    /// Removes a file at `path`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) oder [`ContextraError::NotFound`](crate::error::ContextraError::NotFound)
    /// falls das Entfernen fehlschlägt oder die Datei fehlt.
    ///
    /// # Crash
    /// Entfernt Verzeichniseintrag; Persistenz erfordert `sync_dir` des übergeordneten Verzeichnisses.
    fn remove_file(&self, path: &Path) -> Result<()>;

    /// Canonical alias for removing a file (SPEC D-113 / Purge-Primitive).
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) oder [`ContextraError::NotFound`](crate::error::ContextraError::NotFound).
    /// # Crash
    /// Entfernt Verzeichniseintrag; Persistenz erfordert `sync_dir`.
    fn unlink(&self, path: &Path) -> Result<()> {
        self.remove_file(path)
    }

    /// Atomically renames a file from `from` to `to`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) falls das Umbenennen fehlschlägt.
    ///
    /// # Crash
    /// Atomarer Dateisystem-Rename; bei Systemabsturz existiert entweder der Quell- oder der Zielpfad.
    fn rename(&self, _from: &Path, _to: &Path) -> Result<()> {
        Err(crate::ContextraError::Io(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "atomic rename is not supported by default in this Vfs implementation",
        )))
    }

    /// Reads all entry paths within directory `path`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) bei Lesefehlern des Verzeichnisses.
    ///
    /// # Crash
    /// Reiner Lesezugriff; keine Verzeichnisänderung.
    fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>> {
        let entries = self.list_dir(path)?;
        Ok(entries.into_iter().map(|name| path.join(name)).collect())
    }

    /// Returns `true` if a file or directory exists at `path`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) falls Pfadstatus nicht ermittelt werden kann.
    ///
    /// # Crash
    /// Reiner Statusabruf ohne Mutation.
    fn exists(&self, path: &Path) -> Result<bool>;

    /// Returns the length in bytes of the file at `path`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) oder [`ContextraError::NotFound`](crate::error::ContextraError::NotFound)
    /// falls Metadaten nicht abgefragt werden können.
    ///
    /// # Crash
    /// Reines Abfragen der Dateilänge ohne Seiteneffekte.
    fn len(&self, path: &Path) -> Result<u64>;

    /// Anzahl der Namen (Hardlinks), unter denen die Datei an `path` erreichbar ist
    /// (`D-222` Nr. 6).
    ///
    /// `Ok(None)` (Default) heißt **nicht feststellbar**, nicht „genau ein Name“: Ein
    /// Löschnachweis darf daraus nicht schließen, dass kein zweiter Name existiert.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io), wenn ein Adapter,
    /// der die Anzahl kennt, die Metadaten nicht lesen kann.
    ///
    /// # Crash
    /// Reines Abfragen von Dateimetadaten ohne Seiteneffekte.
    fn link_count(&self, _path: &Path) -> Result<Option<u64>> {
        Ok(None)
    }

    /// Marks the file at `path` read-only (used to seal rotated WAL segments).
    ///
    /// Default is a no-op, because purely in-memory implementations have no permission bits.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) oder [`ContextraError::NotFound`](crate::error::ContextraError::NotFound)
    /// falls die Berechtigungen nicht gesetzt werden können.
    ///
    /// # Crash
    /// Ändert nur Metadaten; bei Absturz ist die Datei entweder beschreibbar oder schreibgeschützt.
    fn set_readonly(&self, _path: &Path) -> Result<()> {
        Ok(())
    }

    /// Lists entry names (file and directory names, excluding `.` and `..`) inside directory `path`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) oder [`ContextraError::NotFound`](crate::error::ContextraError::NotFound)
    /// falls Pfad kein Verzeichnis ist oder nicht gelesen werden kann.
    ///
    /// # Crash
    /// Reiner Lesezugriff auf Verzeichniseinträge.
    fn list_dir(&self, path: &Path) -> Result<Vec<String>>;

    /// Canonical alias for listing entries in directory `path` (SPEC 3.1).
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) oder [`ContextraError::NotFound`](crate::error::ContextraError::NotFound).
    /// # Crash
    /// Reiner Lesezugriff auf Verzeichniseinträge.
    fn list(&self, path: &Path) -> Result<Vec<String>> {
        self.list_dir(path)
    }

    /// Flushes directory metadata to persistent storage for durable file additions and renames.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) falls Directory-Sync fehlschlägt.
    ///
    /// # Crash
    /// Schreibt Verzeichnis-Metadaten dauerhaft auf Festplatte; schützt vor Datenverlust bei Stromausfall.
    fn sync_dir(&self, path: &Path) -> Result<()>;

    /// Öffnet eine **versiegelte** (nie mehr veränderte) Datei als rohe Datei zum
    /// Memory-Mapping.
    ///
    /// `Ok(None)` (Default) bedeutet: kein Mapping möglich, Aufrufer lesen über
    /// [`VfsFile::read_at`]. Nur Adapter auf dem echten Dateisystem liefern `Some`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io), wenn die Datei nicht
    /// geöffnet werden kann.
    ///
    /// # Crash
    /// Reiner Lesezugriff ohne persistente Mutation.
    fn open_sealed_source(&self, _path: &Path) -> Result<Option<std::fs::File>> {
        Ok(None)
    }
}

impl<T: Vfs + ?Sized> Vfs for Arc<T> {
    fn open_sealed_source(&self, path: &Path) -> Result<Option<std::fs::File>> {
        (**self).open_sealed_source(path)
    }

    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        (**self).open(path, opts)
    }

    fn open_direct(&self, path: &Path) -> Result<Box<dyn VfsFile>> {
        (**self).open_direct(path)
    }

    fn advise_dontneed(&self, file: &dyn VfsFile, offset: u64, len: u64) {
        (**self).advise_dontneed(file, offset, len)
    }

    fn advise_random(&self, file: &dyn VfsFile) {
        (**self).advise_random(file)
    }

    fn fs_class(&self, path: &Path) -> Result<crate::FsClass> {
        (**self).fs_class(path)
    }

    fn read_at(&self, path: &Path, offset: u64, buf: &mut [u8]) -> Result<usize> {
        (**self).read_at(path, offset, buf)
    }

    fn read_verified(
        &self,
        path: &Path,
        offset: u64,
        len: usize,
    ) -> Result<(Vec<u8>, VerifiedVia)> {
        (**self).read_verified(path, offset, len)
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        (**self).read(path)
    }

    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()> {
        (**self).write_atomic(path, data)
    }

    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> Result<()> {
        (**self).write_atomic_private(path, data)
    }

    fn create_dir_all(&self, path: &Path) -> Result<()> {
        (**self).create_dir_all(path)
    }

    fn remove_file(&self, path: &Path) -> Result<()> {
        (**self).remove_file(path)
    }

    fn unlink(&self, path: &Path) -> Result<()> {
        (**self).unlink(path)
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        (**self).rename(from, to)
    }

    fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>> {
        (**self).read_dir(path)
    }

    fn exists(&self, path: &Path) -> Result<bool> {
        (**self).exists(path)
    }

    fn len(&self, path: &Path) -> Result<u64> {
        (**self).len(path)
    }

    fn link_count(&self, path: &Path) -> Result<Option<u64>> {
        (**self).link_count(path)
    }

    fn set_readonly(&self, path: &Path) -> Result<()> {
        (**self).set_readonly(path)
    }

    fn list_dir(&self, path: &Path) -> Result<Vec<String>> {
        (**self).list_dir(path)
    }

    fn list(&self, path: &Path) -> Result<Vec<String>> {
        (**self).list(path)
    }

    fn sync_dir(&self, path: &Path) -> Result<()> {
        (**self).sync_dir(path)
    }
}
