// STAND: 2026-11-08T00:00:00Z
// ZWECK: Low-level POSIX syscall wrappers (Ring 0 / SPEC §10.1)
// INVARIANTEN: Zero panic; typed error propagation; bounds checked descriptors; safe wrappers over libc syscalls
// SIEHE AUCH: docs/SPEC.md §7.7, §10.1

//! # Modul: POSIX-Systemaufrufe (`posix`)
//!
//! Dieses Modul kapselt grundlegende POSIX-Systemaufrufe (Syscalls) für das Prozess-Ressourcenlimits
//! und freien Speicherplatz.
//!
//! ## Ring-Zugehörigkeit und Zweck
//! - **Ring 0 (Kern / Unsafe-Insel):** FFI-Aufrufe (Schnittstelle zum Betriebssystem) für
//!   Prozessgrenzen: FD-Limit (`ensure_fd_limit`, `set_fd_limit`), damit LSM-Speicher und
//!   Vektorindex nicht an `EMFILE` scheitern, und freier Platz ([`available_space`]).

use std::path::Path;

// ANCHOR[contextra-sys:POSIX-ENSURE-FD-001]
/// Stellt sicher, dass das weiche Limit für offene Dateideskriptoren (`RLIMIT_NOFILE`) mindestens
/// `min_fds` beträgt. Hebt es höchstens bis zum harten Limit an; `false`, wenn das nicht reicht.
// `rlim_t` ist je nach Ziel `u64`; nur dort ist die geprüfte Umwandlung wirkungslos.
#[allow(
    irrefutable_let_patterns,
    clippy::useless_conversion,
    clippy::unnecessary_fallible_conversions
)]
pub fn ensure_fd_limit(min_fds: u64) -> bool {
    #[cfg(unix)]
    {
        // Auf 32-Bit-Zielen wäre ein gekürzter Wert ein anderer, kleinerer.
        let Ok(wanted) = libc::rlim_t::try_from(min_fds) else {
            return false;
        };
        let Some(mut limit) = nofile_limit() else {
            return false;
        };
        if limit.rlim_cur >= wanted {
            return true;
        }
        limit.rlim_cur = wanted.min(limit.rlim_max);
        // SAFETY: `limit` ist vollständig initialisiert und wird nur gelesen.
        let rc = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) };
        rc == 0 && limit.rlim_cur >= wanted
    }
    #[cfg(not(unix))]
    {
        let _ = min_fds;
        true
    }
}

#[cfg(unix)]
fn nofile_limit() -> Option<libc::rlimit> {
    let mut limit = std::mem::MaybeUninit::<libc::rlimit>::uninit();
    // SAFETY: `limit` ist gültiger Speicher für genau eine `rlimit`-Struktur.
    let rc = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, limit.as_mut_ptr()) };
    // SAFETY: Nach `rc == 0` hat `getrlimit` die Struktur vollständig geschrieben.
    (rc == 0).then(|| unsafe { limit.assume_init() })
}

// ANCHOR[contextra-sys:POSIX-SET-FD-001]
/// Setzt das weiche und harte Dateideskriptorlimit (`RLIMIT_NOFILE`) des aktuellen Prozesses exakt auf `limit`.
// `rlim_t` ist je nach Ziel `u64`; nur dort ist die geprüfte Umwandlung wirkungslos.
#[allow(
    irrefutable_let_patterns,
    clippy::useless_conversion,
    clippy::unnecessary_fallible_conversions
)]
pub fn set_fd_limit(limit: u64) -> bool {
    #[cfg(unix)]
    {
        let Ok(wert) = libc::rlim_t::try_from(limit) else {
            return false;
        };
        let rlim = libc::rlimit {
            rlim_cur: wert,
            rlim_max: wert,
        };
        // SAFETY: `rlim` ist eine vollständig initialisierte C-Struktur auf dem Stack. `setrlimit` liest diese sicher ein.
        let res = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &rlim) };
        res == 0
    }
    #[cfg(not(unix))]
    {
        let _ = limit;
        true
    }
}

/// Ermittelt den für unprivilegierte Prozesse verfügbaren freien Speicherplatz (in Bytes)
/// auf dem Dateisystem, das `path` (bzw. dessen existierendes Elternverzeichnis) enthält.
pub fn available_space(path: &Path) -> std::io::Result<u64> {
    #[cfg(unix)]
    {
        use std::ffi::CString;
        use std::mem::MaybeUninit;
        use std::os::unix::ffi::OsStrExt;

        let probe = crate::probe::nearest_existing(path);
        let path_c = CString::new(probe.as_os_str().as_bytes())
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e.to_string()))?;

        let mut stat = MaybeUninit::<libc::statvfs>::uninit();
        // SAFETY: `path_c` ist ein gültiger nullterminierter C-String, `stat` ein gültiger Zeiger auf `libc::statvfs`.
        let rc = unsafe { libc::statvfs(path_c.as_ptr(), stat.as_mut_ptr()) };
        if rc != 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: `statvfs` war erfolgreich (rc == 0) und hat die Struktur initialisiert.
        let stat = unsafe { stat.assume_init() };
        #[allow(clippy::unnecessary_cast)]
        let frsize = if stat.f_frsize > 0 {
            stat.f_frsize as u64
        } else {
            stat.f_bsize as u64
        };
        #[allow(clippy::unnecessary_cast)]
        Ok((stat.f_bavail as u64).saturating_mul(frsize))
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

        let mut probe = crate::probe::nearest_existing(path);
        // Die API verlangt ein Verzeichnis.
        if probe.is_file() {
            probe = probe
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new("."));
        }
        let wide: Vec<u16> = probe.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut available = 0u64;
        // SAFETY: `wide` ist nullterminiert, `available` ein gültiger Zeiger; die übrigen
        // Ausgaben sind optional und Null.
        let ok = unsafe {
            GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &mut available,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(available)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Err(std::io::ErrorKind::Unsupported.into())
    }
}

/// Anzahl der Namen (Hardlinks) der Datei unter `path`; Symlinks werden verfolgt.
///
/// Unter Windows nennt `std` die Zahl nicht (`number_of_links` ist instabil), deshalb liegt die
/// Abfrage hier: Ohne sie bliebe ein zweiter Name gelöschter Daten unbemerkt.
///
/// # Errors
/// Fehler des Betriebssystems, auch `NotFound`; auf anderen Plattformen
/// [`std::io::ErrorKind::Unsupported`].
pub fn hard_link_count(path: &Path) -> std::io::Result<u64> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(path).map(|m| m.nlink())
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::{
            GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
        };

        // Ohne Zugriffsrechte: Die Abfrage braucht keine und kollidiert so mit keiner Freigabe.
        let file = std::fs::OpenOptions::new().access_mode(0).open(path)?;
        // SAFETY: `BY_HANDLE_FILE_INFORMATION` besteht nur aus Ganzzahlen; Nullen sind gültig.
        let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: Das Handle gehört `file` und ist für die Dauer des Aufrufs offen; `info` ist
        // exklusiver Speicher genau dieser Struktur.
        let ok = unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) };
        if ok == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(u64::from(info.nNumberOfLinks))
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Err(std::io::ErrorKind::Unsupported.into())
    }
}

/// Läuft ein Prozess mit dieser PID? `EPERM` heißt: ja, er gehört einem anderen Benutzer.
#[cfg(target_os = "linux")]
pub(crate) fn process_is_alive(pid: u32) -> bool {
    // `0` und negative Werte würden bei `kill` Prozessgruppen ansprechen.
    let pid = match libc::pid_t::try_from(pid) {
        Ok(p) if p > 0 => p,
        _ => return false,
    };
    // SAFETY: Signal 0 stellt nichts zu, `kill` prüft nur Existenz und Berechtigung.
    let rc = unsafe { libc::kill(pid, 0) };
    rc == 0 || std::io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
}

// ANCHOR[contextra-sys:POSIX-TESTS-001]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(miri, ignore = "requires OS link")]
    fn hard_link_count_zaehlt_jeden_namen() {
        let dir = tempfile::tempdir().unwrap();
        let erste = dir.path().join("a");
        std::fs::write(&erste, b"x").unwrap();
        assert_eq!(hard_link_count(&erste).unwrap(), 1);
        std::fs::hard_link(&erste, dir.path().join("b")).unwrap();
        assert_eq!(hard_link_count(&erste).unwrap(), 2);
        let fehlt = hard_link_count(&dir.path().join("fehlt")).unwrap_err();
        assert_eq!(fehlt.kind(), std::io::ErrorKind::NotFound);
    }
}
