//! Dauerhaftes Schreiben und Datei-Sync mit Fehlerinjektion für Tests.
//!
//! Der Systemaufruf kommt aus der Standardbibliothek: `File::sync_all`/`sync_data` rufen in
//! Rust 1.89 `fsync`/`fdatasync` (Apple: beide `F_FULLFSYNC`) mit `EINTR`-Wiederholung und unter
//! Windows `FlushFileBuffers` auf (`std/src/sys/fs/unix.rs`, `File::fsync`/`File::datasync`;
//! `std/src/sys/fs/windows.rs`, `File::fsync`; `B-207`).
//!
//! Nach einem Fehler darf auf demselben Handle nicht erneut synchronisiert werden (fsyncgate).

use std::fs::File;
use std::io::{Result as IoResult, Write};

use crate::error::Error;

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

/// Synchronisiert `file`; mit `metadata_changed` auch die Metadaten (`sync_all`), sonst nur das
/// zum Lesen Nötige (`sync_data`). Ein Fehler mit Betriebssystem-Code wird zu
/// [`Error::SyncFailed`].
pub(crate) fn durable_flush_file(file: &File, metadata_changed: bool) -> IoResult<()> {
    #[cfg(test)]
    if let Some(errno) = fault_injection::should_fail_fsync() {
        return Err(Error::SyncFailed(errno).into());
    }
    let ergebnis = if metadata_changed {
        file.sync_all()
    } else {
        file.sync_data()
    };
    ergebnis.map_err(|e| match e.raw_os_error() {
        Some(errno) => Error::SyncFailed(errno).into(),
        None => e,
    })
}

/// Schreibt `buf` vollständig in `file` und macht Inhalt und Länge mit `fdatasync` (bzw. der
/// Plattform-Entsprechung) dauerhaft. Den Verzeichniseintrag einer neuen Datei sichert der
/// Aufrufer mit [`crate::sync_dir`].
///
/// Nach einem Fehler ist der Zustand der Datei ungewiss; der Aufrufer darf auf demselben
/// Handle nicht erneut synchronisieren (fsyncgate).
pub fn write_all_durable(file: &mut File, buf: &[u8]) -> IoResult<()> {
    // `write_all` wiederholt `EINTR` und meldet `Ok(0)` als `WriteZero`.
    file.write_all(buf)?;
    durable_flush_file(file, false)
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

    /// F-7: Eine Injektion darf parallel laufende Tests nicht treffen.
    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync/fdatasync")]
    fn injected_fault_stays_in_its_thread() {
        let file = tempfile::tempfile().unwrap();
        let _fault = fault_injection::FailFsync::new(5);
        assert!(durable_flush_file(&file, true).is_err());
        let other = std::thread::scope(|s| s.spawn(|| durable_flush_file(&file, true)).join());
        assert!(other.unwrap().is_ok());
    }

    /// Der Aufrufer erkennt den Fehlercode des gescheiterten `fsync` (`R-2`).
    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync/fdatasync")]
    fn sync_fehler_traegt_die_fehlernummer() {
        let mut file = tempfile::tempfile().unwrap();
        let _fault = fault_injection::FailFsync::new(5);
        let fehler = write_all_durable(&mut file, b"x").unwrap_err();
        assert_eq!(fehler.raw_os_error(), Some(5));
    }
}
