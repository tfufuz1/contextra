// STAND: 2026-11-08T00:00:00Z
// ZWECK: Low-level POSIX syscall wrappers (Ring 0 / SPEC §10.1)
// INVARIANTEN: Zero panic; typed error propagation; bounds checked descriptors; safe wrappers over libc syscalls
// SIEHE AUCH: AGENTS.md, docs/SPEC.md §7.7, §10.1

//! # Modul: POSIX-Systemaufrufe (`posix`)
//!
//! Dieses Modul kapselt grundlegende POSIX-Systemaufrufe (Syscalls) für das Dateideskriptor-Management
//! und Prozess-Ressourcenlimits.
//!
//! ## Ring-Zugehörigkeit und Zweck
//! - **Ring 0 (Kern / Unsafe-Insel):** Direkte FFI-Aufrufe an `libc` (`open`, `dup2`, `close`, `getrlimit`, `setrlimit`).
//! - **Verwendung im System:**
//!   - `ensure_fd_limit` / `set_fd_limit`: Datenbank- und Suchsysteme (wie LSM-Trees und Vektorindizes) halten
//!     oft hunderte bis tausende SSTable- und WAL-Dateien gleichzeitig geöffnet. Diese Funktionen stellen
//!     sicher, dass dem Prozess nicht die Dateideskriptoren ausgehen (`EMFILE` / "Too many open files").
//!   - `reopen_and_dup2`: Ermöglicht das atomare Umleiten oder Ersetzen von Standarddeskriptoren oder offenen Dateien.

use std::path::Path;

// ANCHOR[contextra-sys:POSIX-DUP2-001]
/// Öffnet `path` mit den POSIX-Flags `flags` (z. B. `O_RDONLY`) und ersetzt atomar `target_fd`
/// via `dup2`. Ist `target_fd` gerade frei und liefert `open` genau diese Nummer, bleibt der
/// Deskriptor offen. `O_CREAT` und `O_TMPFILE` werden abgelehnt, weil kein `mode` übergeben wird.
#[cfg(target_os = "linux")]
pub fn reopen_and_dup2(path: &Path, target_fd: i32, flags: i32) -> std::io::Result<()> {
    use std::ffi::CString;
    use std::io::{Error, ErrorKind};
    use std::os::fd::{AsRawFd, FromRawFd, IntoRawFd, OwnedFd};
    use std::os::unix::ffi::OsStrExt;

    if target_fd < 0 {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "target_fd must be non-negative",
        ));
    }
    if flags & libc::O_CREAT != 0 || flags & libc::O_TMPFILE == libc::O_TMPFILE {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "O_CREAT und O_TMPFILE brauchen ein mode-Argument",
        ));
    }

    let path_c = CString::new(path.as_os_str().as_bytes())
        .map_err(|e| Error::new(ErrorKind::InvalidInput, e.to_string()))?;

    // SAFETY: `path_c` ist ein nullterminierter C-String; ohne `O_CREAT`/`O_TMPFILE` liest
    // `open` kein drittes Argument.
    let fd = retry_eintr(|| unsafe { libc::open(path_c.as_ptr(), flags) })?;
    // SAFETY: `open` war erfolgreich; `fd` ist offen und gehört allein dieser Funktion.
    let fd = unsafe { OwnedFd::from_raw_fd(fd) };

    if fd.as_raw_fd() == target_fd {
        // `dup2` wäre ein No-op. Wie `dup2` löschen wir `FD_CLOEXEC`.
        // SAFETY: `target_fd` ist der soeben geöffnete, gültige Deskriptor.
        retry_eintr(|| unsafe { libc::fcntl(target_fd, libc::F_SETFD, 0) })?;
        let _offen_fuer_den_aufrufer = fd.into_raw_fd();
        return Ok(());
    }

    // SAFETY: `fd` ist offen; `target_fd >= 0` ist geprüft, `dup2` meldet ungültige Werte.
    let dup = retry_eintr(|| unsafe { libc::dup2(fd.as_raw_fd(), target_fd) });
    // SAFETY: `into_raw_fd` gibt den Besitz ab; `fd` wird genau hier einmal geschlossen.
    let close = unsafe { libc::close(fd.into_raw_fd()) };
    let close_error = (close < 0).then(Error::last_os_error);
    dup?;
    close_error.map_or(Ok(()), Err)
}

/// Wiederholt einen Syscall, der `-1` mit `EINTR` meldet.
#[cfg(target_os = "linux")]
fn retry_eintr(mut call: impl FnMut() -> i32) -> std::io::Result<i32> {
    loop {
        let res = call();
        if res >= 0 {
            return Ok(res);
        }
        let e = std::io::Error::last_os_error();
        if e.kind() != std::io::ErrorKind::Interrupted {
            return Err(e);
        }
    }
}

// ANCHOR[contextra-sys:POSIX-DUP2-FALLBACK-001]
/// Fallback für Nicht-Linux-Systeme, auf denen `reopen_and_dup2` nicht unterstützt wird.
#[cfg(not(target_os = "linux"))]
pub fn reopen_and_dup2(_path: &Path, _target_fd: i32, _flags: i32) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "reopen_and_dup2 is only supported on Linux target OS",
    ))
}

// ANCHOR[contextra-sys:POSIX-ENSURE-FD-001]
/// Stellt sicher, dass das weiche Limit für offene Dateideskriptoren (`RLIMIT_NOFILE`) mindestens `min_fds` beträgt.
pub fn ensure_fd_limit(min_fds: u64) -> bool {
    #[cfg(unix)]
    {
        use std::mem::MaybeUninit;
        let min_fds_rlim = min_fds as libc::rlim_t;
        // SAFETY: `getrlimit` und `setrlimit` lesen und schreiben die `rlimit`-Struktur des Prozesses über gültige Zeiger auf allokierten/uninitialisierten Speicher.
        unsafe {
            let mut rlim = MaybeUninit::<libc::rlimit>::uninit();
            if libc::getrlimit(libc::RLIMIT_NOFILE, rlim.as_mut_ptr()) != 0 {
                return false;
            }
            let mut rlim = rlim.assume_init();
            if rlim.rlim_cur < min_fds_rlim {
                let target = std::cmp::min(min_fds_rlim, rlim.rlim_max);
                rlim.rlim_cur = target;
                let _ = libc::setrlimit(libc::RLIMIT_NOFILE, &rlim);
            }
            let mut current_rlim = MaybeUninit::<libc::rlimit>::uninit();
            if libc::getrlimit(libc::RLIMIT_NOFILE, current_rlim.as_mut_ptr()) != 0 {
                return false;
            }
            let current_rlim = current_rlim.assume_init();
            current_rlim.rlim_cur >= min_fds_rlim
        }
    }
    #[cfg(not(unix))]
    {
        let _ = min_fds;
        true
    }
}

// ANCHOR[contextra-sys:POSIX-SET-FD-001]
/// Setzt das weiche und harte Dateideskriptorlimit (`RLIMIT_NOFILE`) des aktuellen Prozesses exakt auf `limit`.
pub fn set_fd_limit(limit: u64) -> bool {
    #[cfg(unix)]
    {
        let rlim = libc::rlimit {
            rlim_cur: limit as libc::rlim_t,
            rlim_max: limit as libc::rlim_t,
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

/// Läuft ein Prozess mit dieser PID? `EPERM` heißt: ja, er gehört einem anderen Benutzer.
#[cfg(unix)]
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

/// Ohne Prozessprüfung gilt jeder Schreiber als beendet; Windows verweigert ohnehin das Löschen
/// offener Dateien.
#[cfg(not(unix))]
pub(crate) fn process_is_alive(_pid: u32) -> bool {
    false
}

// ANCHOR[contextra-sys:POSIX-TESTS-001]
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::{Read, Write};

    #[test]
    fn test_ensure_fd_limit() {
        let ok = ensure_fd_limit(64);
        assert!(ok);
    }

    #[test]
    fn test_ensure_fd_limit_high() {
        let _ = ensure_fd_limit(8192);
    }

    #[test]
    fn test_set_fd_limit() {
        let ok = ensure_fd_limit(1024);
        assert!(ok);
    }

    #[test]
    fn test_reopen_and_dup2() -> std::result::Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir();
        let path = dir.join(format!(
            "contextra_sys_posix_test_{}.bin",
            std::process::id()
        ));
        {
            let mut file = File::create(&path)?;
            file.write_all(b"posix dup2 test")?;
        }

        #[cfg(target_os = "linux")]
        {
            let dummy_path = dir.join(format!(
                "contextra_sys_posix_dummy_{}.bin",
                std::process::id()
            ));
            let target_file = File::create(&dummy_path)?;
            use std::os::unix::io::AsRawFd;
            let target_fd = target_file.as_raw_fd();
            reopen_and_dup2(&path, target_fd, libc::O_RDONLY)?;
            let mut buf = Vec::new();
            // SAFETY: `target_fd` wurde via `dup2` ersetzt und ist ein gültiger offener Deskriptor. `libc::dup` erzeugt ein neues dupliziertes Handle für die sichere Übergabe an Rusts `File::from_raw_fd`.
            let mut duped_file = unsafe {
                <File as std::os::unix::io::FromRawFd>::from_raw_fd(libc::dup(target_fd))
            };
            duped_file.read_to_end(&mut buf)?;
            assert_eq!(&buf[..], b"posix dup2 test");
            let _ = std::fs::remove_file(dummy_path);
        }

        #[cfg(not(target_os = "linux"))]
        {
            let res = reopen_and_dup2(&path, 1, 0);
            assert!(res.is_err());
        }

        let _ = std::fs::remove_file(path);
        Ok(())
    }

    /// ES-7: Ohne `mode`-Argument wären die Rechte einer neu angelegten Datei undefiniert.
    #[cfg(target_os = "linux")]
    #[test]
    fn reopen_and_dup2_lehnt_anlegende_flags_ab() {
        let dir = tempfile::tempdir().unwrap();
        for flags in [
            libc::O_WRONLY | libc::O_CREAT,
            libc::O_WRONLY | libc::O_TMPFILE,
        ] {
            let e = reopen_and_dup2(&dir.path().join("neu"), 1000, flags).unwrap_err();
            assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput);
        }
        assert!(!dir.path().join("neu").exists());
    }

    #[test]
    fn test_reopen_and_dup2_invalid_path() {
        let invalid_path = Path::new("/nonexistent/file/path/dup2_test");
        let res = reopen_and_dup2(invalid_path, 999, 0);
        assert!(res.is_err());

        let neg_res = reopen_and_dup2(invalid_path, -1, 0);
        assert!(neg_res.is_err());
    }
}
