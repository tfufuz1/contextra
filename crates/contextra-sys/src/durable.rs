//! `fsync` für Adapter oberhalb von `sys` (`D-109`), `syncfs` und Temp-Namen der Kernelprobe.

use std::fs::File;
#[cfg(target_os = "linux")]
use std::fs::OpenOptions;
use std::io;
use std::path::Path;
#[cfg(target_os = "linux")]
use std::path::PathBuf;
#[cfg(target_os = "linux")]
use std::sync::atomic::{AtomicU64, Ordering};

/// `File::sync_all` für Adapter oberhalb von `sys` (`D-109`): Inhalt und Metadaten.
///
/// # Errors
/// Reicht den Fehler des Betriebssystems unverändert weiter.
pub fn sync_file_all(file: &File) -> io::Result<()> {
    file.sync_all()
}

/// `File::sync_data` für Adapter oberhalb von `sys` (`D-109`); genügt nur ohne Dateiwachstum.
///
/// # Errors
/// Reicht den Fehler des Betriebssystems unverändert weiter.
pub fn sync_file_data(file: &File) -> io::Result<()> {
    file.sync_data()
}

/// Schreibt alle ausstehenden Daten des Dateisystems, auf dem das Verzeichnis `dir` liegt
/// (`syncfs`), zum Beispiel vor dem Ablesen von Gerätezählern.
///
/// Kein Ersatz für [`sync_file_all`]: Vor Linux 5.8 meldet `syncfs` Schreibfehler nicht, und danach
/// bezieht sich ein Fehler auf irgendeine Datei des Dateisystems.
///
/// # Errors
/// Fehler beim Öffnen oder von `syncfs`; ohne Wiederholung (`R-4`). Außerhalb von Linux
/// [`io::ErrorKind::Unsupported`].
#[cfg(target_os = "linux")]
pub fn syncfs_dir(dir: &Path) -> io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    use std::os::unix::io::AsRawFd;

    let dir = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY)
        .open(dir)?;
    // SAFETY: `dir` hält den Deskriptor für die Dauer des Aufrufs offen; `syncfs` greift auf
    // keinen Speicher dieses Prozesses zu.
    if unsafe { libc::syncfs(dir.as_raw_fd()) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// Fallback auf Nicht-Linux-Plattformen.
#[cfg(not(target_os = "linux"))]
pub fn syncfs_dir(_dir: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "syncfs_dir is only supported on Linux",
    ))
}

/// Folgenummer der Temp-Namen. `Relaxed` genügt: Es zählt nur die Eindeutigkeit, die Zahl ordnet
/// keine anderen Speicherzugriffe.
#[cfg(target_os = "linux")]
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Prozess- und aufrufeindeutiger Temp-Pfad neben `dest`: `.{name}.{pid}.{seq}.tmp`.
#[cfg(target_os = "linux")]
pub(crate) fn unique_tmp_path(dest: &Path) -> PathBuf {
    let name = dest
        .file_name()
        .map_or_else(|| "probe".to_string(), |s| s.to_string_lossy().into_owned());
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    dest.with_file_name(format!(".{name}.{}.{seq}.tmp", std::process::id()))
}

/// PID des Schreibers, falls `file_name` eine Temp-Datei genau für das Ziel `stem` ist. Hinter
/// dem Zielnamen stehen nur PID und Folgenummer, beide rein numerisch.
#[cfg(target_os = "linux")]
fn writer_pid(file_name: &str, stem: &str) -> Option<u32> {
    let is_number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    file_name
        .strip_prefix('.')
        .and_then(|r| r.strip_prefix(stem))
        .and_then(|r| r.strip_prefix('.'))
        .and_then(|r| r.strip_suffix(".tmp"))
        .and_then(|ids| ids.split_once('.'))
        .filter(|(pid, seq)| is_number(pid) && is_number(seq))
        // Überlange Ziffernfolgen gehören zu keinem Prozess.
        .map(|(pid, _)| pid.parse().unwrap_or(u32::MAX))
}

/// Entfernt verwaiste Temp-Dateien zum Ziel `stem` nach einem Absturz (nur reguläre Dateien) und
/// gibt die Anzahl zurück.
///
/// Dateien laufender Prozesse (auch des eigenen) bleiben, weil sie gerade geschrieben werden
/// können. Wird eine PID wiederverwendet, bleibt der Rest bis zum nächsten Lauf liegen. Prozesse
/// in anderen PID-Namensräumen oder auf anderen Hosts sind nicht erkennbar.
#[cfg(target_os = "linux")]
pub(crate) fn sweep_stale_tmp(dir: &Path, stem: &str) -> io::Result<usize> {
    let mut removed = 0;
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let Some(pid) = writer_pid(&entry.file_name().to_string_lossy(), stem) else {
            continue;
        };
        if crate::posix::process_is_alive(pid) || !entry.file_type()?.is_file() {
            continue;
        }
        std::fs::remove_file(entry.path())?;
        removed += 1;
    }
    Ok(removed)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync/fdatasync")]
    fn datei_sync_reicht_fehler_des_systems_weiter() {
        let datei = tempfile::tempfile().unwrap();
        sync_file_all(&datei).unwrap();
        sync_file_data(&datei).unwrap();
        // Eine Pipe lässt sich nicht synchronisieren.
        let (leser, _schreiber) = io::pipe().unwrap();
        let pipe = File::from(std::os::fd::OwnedFd::from(leser));
        for fehler in [sync_file_all(&pipe), sync_file_data(&pipe)] {
            assert_eq!(fehler.unwrap_err().raw_os_error(), Some(libc::EINVAL));
        }
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS syncfs")]
    fn syncfs_nur_auf_verzeichnissen() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("a"), b"x").unwrap();
        syncfs_dir(d.path()).unwrap();
        let datei = syncfs_dir(&d.path().join("a")).unwrap_err();
        assert_eq!(datei.kind(), io::ErrorKind::NotADirectory);
        let fehlt = syncfs_dir(&d.path().join("fehlt")).unwrap_err();
        assert_eq!(fehlt.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS kill(pid, 0)")]
    fn sweep_removes_only_matching_stale_tmp() {
        let d = tempfile::tempdir().unwrap();
        let bleiben = [
            "idx",
            ".other.2147483647.0.tmp",
            ".idxlonger.2147483647.2.tmp",
            ".idx.bak.2147483647.2.tmp",
            ".idx.2147483647.2.3.tmp",
            ".idx.2147483647.tmp",
            ".idx..2.tmp",
            ".idx.a.2.tmp",
        ];
        for name in bleiben {
            std::fs::write(d.path().join(name), b"x").unwrap();
        }
        std::fs::write(d.path().join(".idx.2147483647.0.tmp"), b"x").unwrap();
        // Die eigene PID lebt: Die Datei kann gerade geschrieben werden.
        let eigene = unique_tmp_path(&d.path().join("idx"));
        std::fs::write(&eigene, b"x").unwrap();
        assert_eq!(sweep_stale_tmp(d.path(), "idx").unwrap(), 1);
        assert!(eigene.exists());
        for name in bleiben {
            assert!(d.path().join(name).exists(), "{name}");
        }
    }
}
