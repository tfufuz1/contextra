//! Dateisystem-Klassifikation für Datenverzeichnisse (`SPEC §9.3`, `D-57`, `F1.3`).

use std::path::Path;

/// Rohe Dateisystem-Klasse von `contextra-sys` ohne Abhängigkeit zu `contextra-types`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SysFsClass {
    /// Lokales Dateisystem ohne CoW-Besonderheit (`ext4`, `xfs`, `ntfs`).
    Local,
    /// Arbeitsspeicher-Dateisystem (`tmpfs`, `ramfs`): `fsync` ist dort wirkungslos,
    /// Durability-Messwerte sind ungültig (`PA-37`).
    Tmpfs,
    /// Lokales Copy-on-Write-Dateisystem (`btrfs`, `zfs`, `apfs`, `refs`).
    CowWithHint,
    /// Netzwerkdateisystem (SMB, NFS).
    Network,
    /// FUSE-Dateisystem.
    Fuse,
    /// Cloud-Sync-Ordner (`OneDrive`, `Dropbox`, `iCloud Drive`, `Google Drive`).
    CloudSync,
    /// FAT32 / exFAT.
    FatExfat,
    /// Nicht klassifizierbar.
    Unknown,
    /// `overlayfs`: Dauerhaftigkeit hängt vom unteren/oberen Dateisystem ab.
    OverlayFs,
    /// `virtiofs`: FUSE-Protokoll zum Host, `fsync`-Semantik hängt vom Host ab.
    VirtioFs,
}

/// Klassifiziert den Speicherpfad gemäß `SPEC §9.3`.
///
/// Stufe 1 fragt das Betriebssystem (Linux `statfs`, macOS `f_fstypename`, Windows
/// `GetVolumeInformationW`). Stufe 2 erkennt Cloud-Sync-Ordner am Pfadnamen, denn die liegen
/// technisch auf einem lokalen Dateisystem. Ist die Klasse unbekannt, wird gewarnt.
pub fn classify_filesystem(path: &Path) -> SysFsClass {
    let vorhanden = crate::probe::nearest_existing(path);
    let os = classify_os_fs(vorhanden);
    let in_cloud = |p: &Path| zweite_stufe(os, p) == SysFsClass::CloudSync;
    // Symlinks und relative Pfade zeigen den Cloud-Ordner erst aufgelöst. Lässt sich nichts
    // auflösen, bleibt der Pfad wie angegeben.
    if in_cloud(path) || std::fs::canonicalize(vorhanden).is_ok_and(|p| in_cloud(&p)) {
        return SysFsClass::CloudSync;
    }
    if os == SysFsClass::Unknown {
        tracing::warn!(path = %path.display(), "Dateisystem nicht erkannt, Klasse Unknown");
    }
    os
}

/// Stufe 2: Ein Cloud-Sync-Ordnername schlägt die Betriebssystemklasse.
fn zweite_stufe(os: SysFsClass, path: &Path) -> SysFsClass {
    // Netzwerk, FUSE, FAT und virtiofs werden ohnehin abgelehnt und behalten ihren Grund.
    if matches!(
        os,
        SysFsClass::Local
            | SysFsClass::CowWithHint
            | SysFsClass::Unknown
            | SysFsClass::OverlayFs
            | SysFsClass::Tmpfs
    ) && has_cloud_sync_component(path)
    {
        return SysFsClass::CloudSync;
    }
    os
}

fn has_cloud_sync_component(path: &Path) -> bool {
    let namen: Vec<String> = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase())
        .collect();
    // macOS legt jeden File-Provider-Ordner unter `Library/CloudStorage/<Anbieter>` ab.
    let file_provider = namen
        .windows(3)
        .any(|w| matches!(w, [a, b, _] if a == "library" && b == "cloudstorage"));
    file_provider
        || namen.iter().any(|name| {
            matches!(
                name.as_str(),
                "onedrive" | "dropbox" | "icloud drive" | "google drive" | "googledrive"
            ) || name.starts_with("onedrive -")
                // iCloud Drive heißt auf der Platte so.
                || name == "com~apple~clouddocs"
        })
}

#[cfg(target_os = "linux")]
fn classify_os_fs(path: &Path) -> SysFsClass {
    use std::ffi::CString;
    use std::mem::MaybeUninit;
    use std::os::unix::ffi::OsStrExt;

    let Ok(c_path) = CString::new(path.as_os_str().as_bytes()) else {
        return SysFsClass::Unknown;
    };
    let mut stat = MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: `c_path` ist nullterminiert und `stat` ist gültig allozierter `statfs`-Speicher.
    let rc = unsafe { libc::statfs(c_path.as_ptr(), stat.as_mut_ptr()) };
    if rc != 0 {
        return SysFsClass::Unknown;
    }
    // SAFETY: `libc::statfs` hat `0` zurückgegeben und die Struktur vollständig initialisiert.
    let stat = unsafe { stat.assume_init() };
    // Die Kennzahlen sind 32 Bit breit. Auf 32-Bit-Zielen ist `f_type` vorzeichenbehaftet; die
    // Kürzung stellt die Kennzahl für CIFS, SMB2, btrfs und ramfs wieder her.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let kennzahl = stat.f_type as u32;
    klasse_zur_kennzahl(kennzahl)
}

/// Ordnet die `statfs`-Kennzahl (`linux/magic.h`) einer Klasse zu.
#[cfg(target_os = "linux")]
fn klasse_zur_kennzahl(kennzahl: u32) -> SysFsClass {
    match kennzahl {
        // NFS / SMB / CIFS
        0x6969 | 0xFF53_4D42 | 0xFE53_4D42 | 0x517B => SysFsClass::Network,
        // 9p (WSL2, VM-Freigaben) / Ceph / AFS / Lustre
        0x0102_1997 | 0x00C3_6400 | 0x5346_414F | 0x0BD0_0BD0 => SysFsClass::Network,
        // FUSE / FUSEBLK
        0x6573_5546 | 0x6573_5543 => SysFsClass::Fuse,
        // virtiofs: FUSE-Protokoll zum Host; `fsync`-Semantik hängt vom Host ab (B-7, B-55c).
        0x6A65_6A63 => SysFsClass::VirtioFs,
        // overlayfs: Durability hängt vom unteren/oberen Dateisystem (B-7, B-55c).
        0x794C_7630 => SysFsClass::OverlayFs,
        // MSDOS / VFAT / EXFAT
        0x4D44 | 0x2011_BAB0 => SysFsClass::FatExfat,
        // BTRFS / ZFS
        0x9123_683E | 0x2FC1_2FC1 => SysFsClass::CowWithHint,
        // TMPFS / RAMFS
        0x0102_1994 | 0x8584_58F6 => SysFsClass::Tmpfs,
        // EXT2/3/4, XFS
        0xEF53 | 0x5846_5342 => SysFsClass::Local,
        _ => SysFsClass::Unknown,
    }
}

#[cfg(target_os = "macos")]
fn classify_os_fs(path: &Path) -> SysFsClass {
    use std::ffi::{CStr, CString};
    use std::mem::MaybeUninit;
    use std::os::unix::ffi::OsStrExt;

    let Ok(c_path) = CString::new(path.as_os_str().as_bytes()) else {
        return SysFsClass::Unknown;
    };
    let mut stat = MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: `c_path` ist nullterminiert und `stat` gültig allozierter Speicher für `statfs`.
    let rc = unsafe { libc::statfs(c_path.as_ptr(), stat.as_mut_ptr()) };
    if rc != 0 {
        return SysFsClass::Unknown;
    }
    // SAFETY: `stat` wurde erfolgreich initialisiert.
    let stat = unsafe { stat.assume_init() };
    // SAFETY: `f_fstypename` ist ein nullterminiertes C-Char-Array innerhalb `libc::statfs`.
    let fstype = unsafe { CStr::from_ptr(stat.f_fstypename.as_ptr()) }
        .to_string_lossy()
        .to_ascii_lowercase();
    match fstype.as_str() {
        "apfs" | "zfs" => SysFsClass::CowWithHint,
        "nfs" | "smbfs" | "afpfs" => SysFsClass::Network,
        "msdos" | "exfat" => SysFsClass::FatExfat,
        "macfuse" | "osxfuse" | "fuse" => SysFsClass::Fuse,
        "hfs" => SysFsClass::Local,
        "tmpfs" => SysFsClass::Tmpfs,
        _ => SysFsClass::Unknown,
    }
}

#[cfg(windows)]
fn classify_os_fs(path: &Path) -> SysFsClass {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        GetDriveTypeW, GetVolumeInformationW, GetVolumePathNameW,
    };
    use windows_sys::Win32::System::WindowsProgramming::DRIVE_REMOTE;

    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut root = [0u16; 261];
    // SAFETY: `wide` ist nullterminiert; `root` fasst 261 Zeichen und wird mit dieser Länge übergeben.
    if unsafe { GetVolumePathNameW(wide.as_ptr(), root.as_mut_ptr(), 261) } == 0 {
        return SysFsClass::Unknown;
    }
    // SAFETY: `root` ist nach erfolgreichem `GetVolumePathNameW` nullterminiert.
    if unsafe { GetDriveTypeW(root.as_ptr()) } == DRIVE_REMOTE {
        return SysFsClass::Network;
    }
    let mut name = [0u16; 64];
    // SAFETY: `root` ist nullterminiert, `name` fasst 64 Zeichen; die übrigen Ausgaben sind
    // optional und werden als Nullzeiger mit Länge 0 übergeben.
    let ok = unsafe {
        GetVolumeInformationW(
            root.as_ptr(),
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            name.as_mut_ptr(),
            64,
        )
    };
    if ok == 0 {
        return SysFsClass::Unknown;
    }
    let len = name.iter().position(|&c| c == 0).unwrap_or(name.len());
    let fstype = String::from_utf16_lossy(name.get(..len).unwrap_or(&[])).to_ascii_lowercase();
    match fstype.as_str() {
        "ntfs" => SysFsClass::Local,
        "refs" => SysFsClass::CowWithHint,
        "fat" | "fat32" | "exfat" => SysFsClass::FatExfat,
        _ => SysFsClass::Unknown,
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn classify_os_fs(_path: &Path) -> SysFsClass {
    SysFsClass::Unknown
}

#[cfg(test)]
mod tests {
    use super::{has_cloud_sync_component, zweite_stufe, SysFsClass};
    use std::path::Path;

    #[cfg(target_os = "linux")]
    #[test]
    fn kennzahlen_je_klasse() {
        use super::klasse_zur_kennzahl;
        use SysFsClass as K;
        for (klasse, kennzahlen) in [
            (
                K::Network,
                &[
                    0x6969,
                    0xFF53_4D42,
                    0xFE53_4D42,
                    0x517B,
                    0x0102_1997,
                    0x00C3_6400,
                    0x5346_414F,
                    0x0BD0_0BD0,
                ][..],
            ),
            (K::Fuse, &[0x6573_5546, 0x6573_5543]),
            (K::VirtioFs, &[0x6A65_6A63]),
            (K::OverlayFs, &[0x794C_7630]),
            (K::FatExfat, &[0x4D44, 0x2011_BAB0]),
            (K::CowWithHint, &[0x9123_683E, 0x2FC1_2FC1]),
            (K::Tmpfs, &[0x0102_1994, 0x8584_58F6]),
            (K::Local, &[0xEF53, 0x5846_5342]),
            (K::Unknown, &[0, 0xF2F5_2010]),
        ] {
            for &kennzahl in kennzahlen {
                assert_eq!(klasse_zur_kennzahl(kennzahl), klasse, "{kennzahl:#x}");
            }
        }
    }

    #[test]
    fn cloud_orte_je_anbieter() {
        for pfad in [
            "/h/OneDrive/x",
            "/h/OneDrive - Firma/x",
            "/h/Dropbox",
            "/h/iCloud Drive/x",
            "/h/Google Drive/x",
            "/h/GoogleDrive/x",
            "/Users/a/Library/CloudStorage/OneDrive-Personal/x",
            "/Users/a/Library/CloudStorage/GoogleDrive-a@b.de",
            "/Users/a/Library/Mobile Documents/com~apple~CloudDocs/x",
        ] {
            assert!(has_cloud_sync_component(Path::new(pfad)), "{pfad}");
        }
        for pfad in [
            "/h/onedrive-backup/x",
            "/h/dropbox-alt",
            "/h/Library/CloudStorage",
            "/h/CloudStorage/x",
            "/h/daten",
        ] {
            assert!(!has_cloud_sync_component(Path::new(pfad)), "{pfad}");
        }
    }

    #[cfg(unix)]
    #[test]
    #[cfg_attr(miri, ignore = "Dateisystemzugriff")]
    fn symlink_in_einen_cloud_ordner_wird_erkannt() {
        use super::classify_filesystem;
        let dir = tempfile::tempdir().unwrap();
        let ziel = dir.path().join("Dropbox/daten");
        std::fs::create_dir_all(&ziel).unwrap();
        let verweis = dir.path().join("store");
        std::os::unix::fs::symlink(ziel.canonicalize().unwrap(), &verweis).unwrap();
        for pfad in [verweis.clone(), verweis.join("noch/nicht")] {
            assert_eq!(
                classify_filesystem(&pfad),
                SysFsClass::CloudSync,
                "{pfad:?}"
            );
        }
    }

    #[test]
    fn cloud_ordner_wird_auf_jeder_zugelassenen_klasse_erkannt() {
        let p = Path::new("/w/Dropbox/daten");
        for os in [
            SysFsClass::Local,
            SysFsClass::CowWithHint,
            SysFsClass::Unknown,
            SysFsClass::OverlayFs,
            SysFsClass::Tmpfs,
        ] {
            assert_eq!(zweite_stufe(os, p), SysFsClass::CloudSync, "{os:?}");
            assert_eq!(zweite_stufe(os, Path::new("/w/daten")), os);
        }
        // Ohnehin abgelehnte Klassen behalten ihren genaueren Grund.
        for os in [
            SysFsClass::Network,
            SysFsClass::Fuse,
            SysFsClass::FatExfat,
            SysFsClass::VirtioFs,
        ] {
            assert_eq!(zweite_stufe(os, p), os);
        }
    }
}
