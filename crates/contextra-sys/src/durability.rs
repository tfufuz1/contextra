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
/// zum Lesen Nötige (`sync_data`). Der Fehler trägt den Code des Betriebssystems.
pub(crate) fn durable_flush_file(file: &File, metadata_changed: bool) -> IoResult<()> {
    #[cfg(test)]
    if let Some(errno) = fault_injection::should_fail_fsync() {
        return Err(std::io::Error::from_raw_os_error(errno));
    }
    if metadata_changed {
        file.sync_all()
    } else {
        file.sync_data()
    }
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

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync/fdatasync")]
    fn write_all_durable_schreibt_vollstaendig() {
        let dir = tempfile::tempdir().unwrap();
        let pfad = dir.path().join("daten");
        let mut file = File::create(&pfad).unwrap();
        let daten = vec![0x37u8; 64 * 1024];
        write_all_durable(&mut file, &daten).unwrap();
        write_all_durable(&mut file, &[]).unwrap();
        durable_flush_file(&file, true).unwrap();
        assert_eq!(std::fs::read(&pfad).unwrap(), daten);
    }

    /// Scheitert schon das Schreiben, meldet die Funktion diesen Fehler.
    #[test]
    #[cfg_attr(miri, ignore = "Dateisystemzugriff")]
    fn schreibfehler_wird_gemeldet() {
        let dir = tempfile::tempdir().unwrap();
        let pfad = dir.path().join("nur_lesen");
        std::fs::write(&pfad, b"alt").unwrap();
        let mut file = File::open(&pfad).unwrap();
        assert!(write_all_durable(&mut file, b"neu").is_err());
        assert_eq!(std::fs::read(&pfad).unwrap(), b"alt");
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
