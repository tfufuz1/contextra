// STAND: 2026-11-08T00:00:00Z
// ZWECK: Platform-aware low-level durability primitives for file and directory flushes (Ring 0 / SPEC §10.1 / INV-SYS-FSYNC-1)
// INVARIANTEN: Zero panic; typed error propagation; fail-closed on unsupported targets; EINTR retry only; Handle-Poisoning on sync failure
// SIEHE AUCH: docs/SPEC.md §7.7, §10.1 (INV-SYS-FSYNC-1)

//! # Modul: Dauerhaftigkeit und physische Synchronisation (`durability`)
//!
//! Dieses Modul stellt plattformspezifische Grundfunktionen (Primitiven) zur Verfügung,
//! um sicherzustellen, dass geschriebene Daten tatsächlich auf dem physischen Speichermedium
//! (SSD/HDD) dauerhaft persistiert werden (Durability gemäß ACID-Kriterien).
//!
//! ## Ring-Zugehörigkeit und Zweck
//! - **Ring 0 (Kern):** Kapselt direkte Betriebssystem-Aufrufe (`libc::fsync`, `libc::fdatasync`,
//!   `libc::fcntl(F_FULLFSYNC)`, `FlushFileBuffers`).
//! - **Verwendung im System:** Wird von `contextra-store` (Write-Ahead-Log WAL und LSM-SSTables) genutzt.
//! - **Persistenz & Fehlergarantie (INV-SYS-FSYNC-1):**
//!   Schlägt ein `fsync`/`fdatasync` fehl, wird sofort ein [`crate::Error::SyncFailed`] bzw.
//!   [`std::io::Error`] an den Aufrufer propagiert. Es gibt keinen stillen Retry auf demselben
//!   Handle: Ein fehlerhaftes Handle wird permanent vergiftet ([`DurableFile`]) und alle
//!   nachfolgenden Flush- oder Schreibversuche scheitern sofort fail-closed.
//!
//! ## Plattformunterschiede
//! - **Linux:** Nutzt `fdatasync` (wenn keine Metadaten wie Dateigröße geändert wurden) oder `fsync`.
//! - **macOS:** Standardmäßiges `fsync` flasht auf Apple-Dateisystemen (APFS) oft nur den Betriebssystem-Cache,
//!   nicht jedoch den Festplattencache. Daher wird zwingend `fcntl(fd, F_FULLFSYNC, 0)` verwendet.
//! - **Windows:** Verwendet `FlushFileBuffers`.
//! - **Signalbehandlung:** Aufrufe werden bei Unterbrechung durch Unix-Signale (`EINTR`) automatisch wiederholt,
//!   da `EINTR` anzeigt, dass der Syscall vor der Ausführung unterbrochen wurde.

use std::fs::File;
use std::io::{Error as IoError, ErrorKind, Result as IoResult, Write};
use std::path::Path;

use crate::dir::DirSyncStatus;
use crate::error::{Error, Result};

/// Fehlerinjektion je Thread (F-7): parallel laufende Tests sehen nichts davon.
#[cfg(test)]
pub(crate) mod fault_injection {
    use std::cell::Cell;

    thread_local! {
        static INJECTED_ERRNO: Cell<Option<i32>> = const { Cell::new(None) };
    }

    /// Lässt jeden `fsync` dieses Threads mit `errno` scheitern, bis der Guard fällt.
    pub(crate) struct FailFsync;

    impl FailFsync {
        pub(crate) fn new(errno: i32) -> Self {
            INJECTED_ERRNO.set(Some(errno));
            Self
        }
    }

    impl Drop for FailFsync {
        fn drop(&mut self) {
            INJECTED_ERRNO.set(None);
        }
    }

    pub(crate) fn should_fail_fsync() -> Option<i32> {
        INJECTED_ERRNO.get()
    }
}

// ANCHOR[contextra-sys:DUR-FLUSH-FILE-RAW-001]
/// Führt den rohen Betriebssystem-Sync-Syscall auf einem Dateideskriptor aus.
///
/// # Invariante (INV-SYS-FSYNC-1)
/// Nur `EINTR` führt zu einer Wiederholung. Jeder andere Fehlercode führt sofort
/// zum Abbruch und Rückgabe von `Error::SyncFailed(errno)`.
#[cfg(unix)]
fn raw_os_sync_file(file: &File, metadata_changed: bool) -> Result<()> {
    #[cfg(test)]
    if let Some(injected_errno) = fault_injection::should_fail_fsync() {
        return Err(Error::SyncFailed(injected_errno));
    }

    use std::os::unix::io::AsRawFd;
    let fd = file.as_raw_fd();

    #[cfg(target_os = "linux")]
    {
        loop {
            // SAFETY: `fd` ist ein gültiger, offener Dateideskriptor aus `std::fs::File::as_raw_fd()`.
            let res = unsafe {
                if metadata_changed {
                    libc::fsync(fd)
                } else {
                    libc::fdatasync(fd)
                }
            };
            if res == 0 {
                return Ok(());
            }
            let err = IoError::last_os_error();
            if err.kind() == ErrorKind::Interrupted {
                continue;
            }
            let errno = err.raw_os_error().unwrap_or(libc::EIO);
            return Err(Error::SyncFailed(errno));
        }
    }

    #[cfg(target_os = "macos")]
    {
        let _ = metadata_changed;
        loop {
            // SAFETY: `fd` ist ein gültiger Dateideskriptor aus `std::fs::File`. F_FULLFSYNC leert physische APFS-Caches.
            let res = unsafe { libc::fcntl(fd, libc::F_FULLFSYNC, 0) };
            if res != -1 {
                return Ok(());
            }
            let err = IoError::last_os_error();
            if err.kind() == ErrorKind::Interrupted {
                continue;
            }
            let errno = err.raw_os_error().unwrap_or(libc::EIO);
            return Err(Error::SyncFailed(errno));
        }
    }

    #[cfg(all(unix, not(target_os = "linux"), not(target_os = "macos")))]
    {
        let _ = metadata_changed;
        loop {
            // SAFETY: `fd` ist ein gültiger offener Dateideskriptor aus `std::fs::File`.
            let res = unsafe { libc::fsync(fd) };
            if res == 0 {
                return Ok(());
            }
            let err = IoError::last_os_error();
            if err.kind() == ErrorKind::Interrupted {
                continue;
            }
            let errno = err.raw_os_error().unwrap_or(libc::EIO);
            return Err(Error::SyncFailed(errno));
        }
    }
}

#[cfg(windows)]
fn raw_os_sync_file(file: &File, _metadata_changed: bool) -> Result<()> {
    #[cfg(test)]
    if let Some(injected_errno) = fault_injection::should_fail_fsync() {
        return Err(Error::SyncFailed(injected_errno));
    }

    use std::os::windows::io::AsRawHandle;
    let handle = file.as_raw_handle() as windows_sys::Win32::Foundation::HANDLE;
    // SAFETY: `handle` ist ein gültiges OS-Datei-Handle aus `std::fs::File::as_raw_handle()`.
    let res = unsafe { windows_sys::Win32::Storage::FileSystem::FlushFileBuffers(handle) };
    if res != 0 {
        Ok(())
    } else {
        let err = IoError::last_os_error();
        let code = err.raw_os_error().unwrap_or(-1);
        Err(Error::SyncFailed(code))
    }
}

#[cfg(not(any(unix, windows)))]
fn raw_os_sync_file(_file: &File, _metadata_changed: bool) -> Result<()> {
    Err(Error::Unsupported(
        "durable_flush_file is not supported on this target architecture (fail-closed)",
    ))
}

// ANCHOR[contextra-sys:DUR-FLUSH-FILE-001]
/// Flasht Dateiinhalt und optional Metadaten auf den physischen Datenträger gemäß den Garantien der Zielplattform.
pub fn durable_flush_file(file: &File, metadata_changed: bool) -> IoResult<()> {
    raw_os_sync_file(file, metadata_changed).map_err(Into::into)
}

/// Benennt `src` atomar nach `dst` um (`MoveFileExW` mit `WRITE_THROUGH` unter Windows, `D-84`).
pub fn atomic_rename_durable(src: &Path, dst: &Path) -> IoResult<()> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::{
            MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
        };
        let src_w: Vec<u16> = src
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let dst_w: Vec<u16> = dst
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        // SAFETY: `src_w` und `dst_w` sind gültige, nullterminierte UTF-16-Strings für Win32 `MoveFileExW`.
        let ok = unsafe {
            MoveFileExW(
                src_w.as_ptr(),
                dst_w.as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        };
        if ok != 0 {
            Ok(())
        } else {
            Err(IoError::last_os_error())
        }
    }

    #[cfg(not(windows))]
    {
        std::fs::rename(src, dst)
    }
}

/// Schreibt `data` atomar und dauerhaft nach `target`. Dünne Hülle um
/// [`crate::durable::write_atomic_bytes`], die einzige Implementierung dieser Folge (ES-1).
pub fn write_atomic(target: &Path, data: &[u8]) -> IoResult<DirSyncStatus> {
    if target.file_name().and_then(|n| n.to_str()).is_none() {
        return Err(IoError::new(
            ErrorKind::InvalidInput,
            "write_atomic target must have a valid UTF-8 file name",
        ));
    }
    crate::durable::write_atomic_bytes(target, data)
        .map(|receipt| receipt.dir_sync)
        .map_err(|e| e.source)
}

// ANCHOR[contextra-sys:DUR-WRITE-ALL-001]
/// Schreibt `buf` vollständig in `file` und macht Inhalt und Länge mit `fdatasync` (bzw. der
/// Plattform-Entsprechung) dauerhaft. Den Verzeichniseintrag einer neuen Datei sichert der
/// Aufrufer mit [`crate::sync_dir`].
///
/// Nach einem Fehler ist der Zustand der Datei ungewiss; der Aufrufer darf auf demselben
/// Handle nicht erneut synchronisieren (fsyncgate). [`DurableFile`] erzwingt das.
pub fn write_all_durable(file: &mut File, buf: &[u8]) -> IoResult<()> {
    write_all_buffered_nosync(file, buf)?;
    durable_flush_file(file, false)
}

/// Schreibt `buf` vollständig in den Page-Cache, unter Behandlung partieller Schreibvorgänge
/// und Signal-Unterbrechungen. **Ohne** `fsync`: Nach Stromausfall kann alles fehlen.
pub fn write_all_buffered_nosync(file: &mut File, mut buf: &[u8]) -> IoResult<()> {
    while !buf.is_empty() {
        match file.write(buf) {
            Ok(0) => {
                return Err(IoError::new(
                    ErrorKind::WriteZero,
                    "failed to write whole buffer: write returned 0 bytes",
                ));
            }
            Ok(n) => {
                buf = buf.get(n..).unwrap_or(&[]);
            }
            Err(ref e) if e.kind() == ErrorKind::Interrupted => {
                continue;
            }
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

// ANCHOR[contextra-sys:DUR-DURABLE-FILE-001]
/// Ein sicherer RAII-Wrapper um [`std::fs::File`], der die Invariante **INV-SYS-FSYNC-1** erzwingt:
/// Sobald ein Schreibzugriff oder ein `fsync`/`fdatasync` fehlschlägt, wird das Handle permanent vergiftet (`is_poisoned() == true`).
/// Alle nachfolgenden Schreib- und Synchronisationsaufrufe auf dieser Instanz schlagen sofort mit [`Error::HandlePoisoned`] fehl.
#[derive(Debug)]
pub struct DurableFile {
    file: File,
    poisoned: bool,
}

impl DurableFile {
    /// Kapselt eine geöffnete [`File`] in einem gesunden, unvergifteten Zustand.
    pub fn new(file: File) -> Self {
        Self {
            file,
            poisoned: false,
        }
    }

    /// Gibt `true` zurück, wenn das Datei-Handle infolge eines früheren Flush-Fehlers vergiftet ist.
    pub fn is_poisoned(&self) -> bool {
        self.poisoned
    }

    /// Gibt eine Referenz auf die innere [`File`] zurück, sofern das Handle nicht vergiftet ist.
    pub fn get_ref(&self) -> Result<&File> {
        if self.poisoned {
            Err(Error::HandlePoisoned)
        } else {
            Ok(&self.file)
        }
    }

    /// Schreibt `buf` vollständig (ohne `fsync`). Ein Fehler vergiftet das Handle, weil nach einem
    /// Teilschreiben die Append-Position ungewiss ist (ES-3).
    pub fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        if self.poisoned {
            return Err(Error::HandlePoisoned);
        }
        write_all_buffered_nosync(&mut self.file, buf).map_err(|e| {
            self.poisoned = true;
            Error::Io(e)
        })
    }

    /// Flasht Dateiinhalt und Metadaten auf das physische Speichermedium.
    pub fn sync_all(&mut self) -> Result<()> {
        if self.poisoned {
            return Err(Error::HandlePoisoned);
        }
        match raw_os_sync_file(&self.file, true) {
            Ok(()) => Ok(()),
            Err(err) => {
                self.poisoned = true;
                Err(err)
            }
        }
    }

    /// Flasht den Dateiinhalt (ohne Metadaten, z. B. via `fdatasync` unter Linux).
    pub fn sync_data(&mut self) -> Result<()> {
        if self.poisoned {
            return Err(Error::HandlePoisoned);
        }
        match raw_os_sync_file(&self.file, false) {
            Ok(()) => Ok(()),
            Err(err) => {
                self.poisoned = true;
                Err(err)
            }
        }
    }
}

// ANCHOR[contextra-sys:DUR-TESTS-001]
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::OpenOptions;
    use std::io::Read;

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync/fdatasync")]
    fn test_write_all_durable_and_flush_file() -> IoResult<()> {
        let temp_dir = std::env::temp_dir();
        let file_path = temp_dir.join(format!(
            "contextra_sys_durability_test_{}.bin",
            std::process::id()
        ));

        {
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&file_path)?;

            write_all_durable(&mut file, b"contextra durability payload")?;
            durable_flush_file(&file, false)?;
            durable_flush_file(&file, true)?;
        }

        {
            let mut file = File::open(&file_path)?;
            let mut content = Vec::new();
            file.read_to_end(&mut content)?;
            assert_eq!(&content[..], b"contextra durability payload");
        }

        let _ = std::fs::remove_file(file_path);
        Ok(())
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync/fdatasync")]
    fn test_durable_flush_file_metadata_variations() -> IoResult<()> {
        let temp_dir = std::env::temp_dir();
        let file_path = temp_dir.join(format!(
            "contextra_sys_durability_meta_{}.bin",
            std::process::id()
        ));

        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&file_path)?;

        write_all_durable(&mut file, b"metadata variation test")?;
        durable_flush_file(&file, false)?;
        durable_flush_file(&file, true)?;

        let _ = std::fs::remove_file(file_path);
        Ok(())
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync/fdatasync")]
    fn test_write_all_durable_empty_buffer() -> IoResult<()> {
        let temp_dir = std::env::temp_dir();
        let file_path = temp_dir.join(format!(
            "contextra_sys_empty_test_{}.bin",
            std::process::id()
        ));

        let mut file = File::create(&file_path)?;
        write_all_durable(&mut file, &[])?;
        durable_flush_file(&file, false)?;

        let _ = std::fs::remove_file(file_path);
        Ok(())
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync/fdatasync")]
    fn test_write_all_durable_chunked() -> IoResult<()> {
        let temp_dir = std::env::temp_dir();
        let file_path = temp_dir.join(format!(
            "contextra_sys_chunk_test_{}.bin",
            std::process::id()
        ));

        let mut file = File::create(&file_path)?;
        let data = vec![0x37u8; 64 * 1024];
        write_all_durable(&mut file, &data)?;
        durable_flush_file(&file, true)?;

        let _ = std::fs::remove_file(file_path);
        Ok(())
    }

    // ANCHOR[contextra-sys:INV-SYS-FSYNC-1-TEST-001]
    /// Prüft INV-SYS-FSYNC-1: Ein fehlgeschlagener Flush vergiftet das Handle unwiderruflich.
    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync/fdatasync")]
    fn test_inv_sys_fsync_1_poisoning() -> Result<()> {
        let temp_dir = std::env::temp_dir();
        let file_path = temp_dir.join(format!(
            "contextra_sys_poison_test_{}.bin",
            std::process::id()
        ));

        let raw_file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&file_path)
            .map_err(Error::Io)?;

        let mut durable_file = DurableFile::new(raw_file);
        assert!(!durable_file.is_poisoned());

        durable_file.write_all(b"initial healthy write")?;
        durable_file.sync_data()?;
        assert!(!durable_file.is_poisoned());

        let fault = fault_injection::FailFsync::new(libc::EIO);

        let sync_res = durable_file.sync_all();
        assert!(sync_res.is_err());
        assert!(
            matches!(sync_res, Err(Error::SyncFailed(code)) if code == libc::EIO),
            "expected SyncFailed(EIO)"
        );

        assert!(durable_file.is_poisoned());

        drop(fault);

        let follow_up_sync = durable_file.sync_all();
        assert!(matches!(follow_up_sync, Err(Error::HandlePoisoned)));

        let follow_up_write = durable_file.write_all(b"must fail");
        assert!(matches!(follow_up_write, Err(Error::HandlePoisoned)));

        let follow_up_data = durable_file.sync_data();
        assert!(matches!(follow_up_data, Err(Error::HandlePoisoned)));

        let get_ref = durable_file.get_ref();
        assert!(matches!(get_ref, Err(Error::HandlePoisoned)));

        let _ = std::fs::remove_file(file_path);
        Ok(())
    }

    /// F-2 / ES-3: Nach einem Schreibfehler ist die Append-Position ungewiss, also vergiftet.
    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync/fdatasync")]
    fn failed_write_poisons_handle() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("ro");
        std::fs::write(&path, b"x").unwrap();
        let mut f = DurableFile::new(File::open(&path).unwrap());
        assert!(f.write_all(b"y").is_err());
        assert!(f.is_poisoned());
        assert!(matches!(f.sync_all(), Err(Error::HandlePoisoned)));
    }

    /// F-7: Eine Injektion darf parallel laufende Tests nicht treffen.
    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync/fdatasync")]
    fn injected_fault_stays_in_its_thread() {
        let file = tempfile::tempfile().unwrap();
        let _fault = fault_injection::FailFsync::new(libc::EIO);
        assert!(durable_flush_file(&file, true).is_err());
        let other = std::thread::scope(|s| s.spawn(|| durable_flush_file(&file, true)).join());
        assert!(other.unwrap().is_ok());
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync on directory")]
    fn test_write_atomic_and_sync_dir_roundtrip() -> IoResult<()> {
        let dir =
            std::env::temp_dir().join(format!("contextra_sys_write_atomic_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        let target = dir.join("MANIFEST-TEST");
        let status = write_atomic(&target, b"hello atomic")?;
        #[cfg(unix)]
        assert_eq!(status, DirSyncStatus::Synced);
        assert_eq!(std::fs::read(&target)?, b"hello atomic");
        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }
}
