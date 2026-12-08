//! Dateisystem-Klassifikation für Datenverzeichnisse (`SPEC §9.3`, `D-57`, `F1.3`).

use std::path::Path;

/// Rohe Dateisystem-Klasse von `contextra-sys` ohne Abhängigkeit zu `contextra-types`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SysFsClass {
    /// Lokales Dateisystem ohne CoW-Besonderheit (`ext4`, `xfs`, `ntfs`, `tmpfs`).
    Local,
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
}

/// Klassifiziert den Speicherpfad gemäß `SPEC §9.3`.
pub fn classify_filesystem(path: &Path) -> SysFsClass {
    for comp in path.components() {
        let s = comp.as_os_str().to_string_lossy();
        let lower = s.to_ascii_lowercase();
        if lower == "onedrive"
            || lower.starts_with("onedrive -")
            || lower == "dropbox"
            || lower == "icloud drive"
            || lower == "google drive"
            || lower == "googledrive"
        {
            return SysFsClass::CloudSync;
        }
    }

    let mut probe = path;
    while !probe.exists() {
        match probe.parent() {
            Some(p) if !p.as_os_str().is_empty() => probe = p,
            _ => break,
        }
    }

    classify_os_fs(probe)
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
    let fs_type = u64::try_from(stat.f_type).unwrap_or(0);

    match fs_type {
        // NFS / SMB / CIFS
        0x6969 | 0xFF53_4D42 | 0xFE53_4D42 | 0x517B => SysFsClass::Network,
        // FUSE / FUSEBLK
        0x6573_5546 | 0x6573_5543 => SysFsClass::Fuse,
        // MSDOS / VFAT / EXFAT
        0x4D44 | 0x2011_BAB0 => SysFsClass::FatExfat,
        // BTRFS / ZFS
        0x9123_683E | 0x2FC1_2FC1 => SysFsClass::CowWithHint,
        // EXT2/3/4, XFS, TMPFS
        0xEF53 | 0x5846_5342 | 0x0102_1994 => SysFsClass::Local,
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
        _ => SysFsClass::Unknown,
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn classify_os_fs(_path: &Path) -> SysFsClass {
    SysFsClass::Local
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_cloud_sync_folder_names() {
        assert_eq!(
            classify_filesystem(Path::new("/home/user/OneDrive/contextra-db")),
            SysFsClass::CloudSync
        );
        assert_eq!(
            classify_filesystem(Path::new("/home/user/Dropbox/data")),
            SysFsClass::CloudSync
        );
        assert_eq!(
            classify_filesystem(Path::new(
                "/Users/u/Library/Mobile Documents/iCloud Drive/db"
            )),
            SysFsClass::CloudSync
        );
    }

    #[test]
    fn classifies_temp_dir_without_rejecting() {
        let dir = std::env::temp_dir();
        let class = classify_filesystem(&dir);
        assert!(
            matches!(
                class,
                SysFsClass::Local | SysFsClass::CowWithHint | SysFsClass::Unknown
            ),
            "temp dir classified unexpectedly as {class:?}"
        );
    }
}
