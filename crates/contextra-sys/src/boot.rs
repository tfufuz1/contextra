//! Kernel-Boot-Kennung und `CLOCK_BOOTTIME` (`B-47b`, `D-188`).
//!
//! Nur unter Linux verfügbar; andere Plattformen liefern `Ok(None)`, niemals einen Ersatzwert.

use crate::error::{Error, Result};

/// Pfad zur Linux-Kernel-Boot-Kennung.
#[cfg(target_os = "linux")]
const BOOT_ID_PATH: &str = "/proc/sys/kernel/random/boot_id";

/// Parst eine UUID (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`) in `[u8; 16]`.
///
/// # Errors
/// `Error::InvalidInput`, wenn Länge, Bindestriche oder Hex-Ziffern ungültig sind.
pub fn parse_boot_id_uuid(raw: &str) -> Result<[u8; 16]> {
    let trimmed = raw.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() != 36 {
        return Err(Error::InvalidInput(format!(
            "boot_id UUID muss 36 Zeichen haben, erhalten: {}",
            bytes.len()
        )));
    }
    for &idx in &[8usize, 13, 18, 23] {
        if bytes.get(idx).copied() != Some(b'-') {
            return Err(Error::InvalidInput(
                "boot_id UUID hat ungültiges Bindestrich-Format".to_string(),
            ));
        }
    }
    let mut out = [0u8; 16];
    let mut byte_idx = 0usize;
    let mut pos = 0usize;
    while pos < bytes.len() {
        if bytes.get(pos).copied() == Some(b'-') {
            pos = pos.saturating_add(1);
            continue;
        }
        let hi = bytes
            .get(pos)
            .copied()
            .and_then(hex_nibble)
            .ok_or_else(|| {
                Error::InvalidInput("boot_id UUID enthält ungültiges Hex".to_string())
            })?;
        let lo = bytes
            .get(pos.saturating_add(1))
            .copied()
            .and_then(hex_nibble)
            .ok_or_else(|| {
                Error::InvalidInput("boot_id UUID enthält ungültiges Hex".to_string())
            })?;
        let slot = out
            .get_mut(byte_idx)
            .ok_or_else(|| Error::InvalidInput("boot_id UUID Überlauf".to_string()))?;
        *slot = (hi << 4) | lo;
        byte_idx = byte_idx.saturating_add(1);
        pos = pos.saturating_add(2);
    }
    if byte_idx != 16 {
        return Err(Error::InvalidInput(
            "boot_id UUID unvollständig".to_string(),
        ));
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Liest die 16-Byte-Kernel-Boot-Kennung aus `/proc/sys/kernel/random/boot_id`.
///
/// Andere Plattformen als Linux liefern `Ok(None)`.
///
/// # Errors
/// Lesefehler oder ungültiges UUID-Format unter Linux werden als `Err` zurückgegeben.
pub fn boot_id() -> Result<Option<[u8; 16]>> {
    #[cfg(target_os = "linux")]
    {
        read_boot_id_from_path(std::path::Path::new(BOOT_ID_PATH)).map(Some)
    }
    #[cfg(not(target_os = "linux"))]
    {
        Ok(None)
    }
}

/// Hilfsfunktion zum Lesen und Parsen einer `boot_id`-Datei.
///
/// # Errors
/// I/O-Fehler oder ungültiges UUID-Format.
pub fn read_boot_id_from_path(path: &std::path::Path) -> Result<[u8; 16]> {
    let content = std::fs::read_to_string(path)?;
    parse_boot_id_uuid(&content)
}

/// Liest `CLOCK_BOOTTIME` in Nanosekunden (monoton inklusive Suspend).
///
/// Andere Plattformen als Linux liefern `Ok(None)`.
///
/// # Errors
/// Systemaufruffehler von `clock_gettime` oder Zeitüberlauf unter Linux.
pub fn boottime_nanos() -> Result<Option<u64>> {
    #[cfg(target_os = "linux")]
    {
        let mut ts = std::mem::MaybeUninit::<libc::timespec>::uninit();
        // SAFETY: `ts` ist ein gültiger stapelallozierter `libc::timespec`-Zeiger; bei Rückgabewert 0
        // initialisiert `clock_gettime(CLOCK_BOOTTIME, ...)` alle Felder vollständig.
        let rc = unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, ts.as_mut_ptr()) };
        if rc != 0 {
            return Err(Error::Io(std::io::Error::last_os_error()));
        }
        // SAFETY: `rc == 0` garantiert vollständige Initialisierung durch `clock_gettime`.
        let ts = unsafe { ts.assume_init() };
        let secs = u64::try_from(ts.tv_sec)
            .map_err(|_| Error::InvalidInput("negatives tv_sec von CLOCK_BOOTTIME".to_string()))?;
        let nanos = u64::try_from(ts.tv_nsec)
            .map_err(|_| Error::InvalidInput("negatives tv_nsec von CLOCK_BOOTTIME".to_string()))?;
        let total = secs
            .checked_mul(1_000_000_000)
            .and_then(|s| s.checked_add(nanos))
            .ok_or_else(|| Error::InvalidInput("CLOCK_BOOTTIME Überlauf".to_string()))?;
        Ok(Some(total))
    }
    #[cfg(not(target_os = "linux"))]
    {
        Ok(None)
    }
}

/// Liest `(boot_id, CLOCK_BOOTTIME_ns)` zusammen (`Ok(None)` außerhalb von Linux).
///
/// # Errors
/// Reicht Lese- oder Systemaufruffehler weiter.
pub fn boot_sample() -> Result<Option<([u8; 16], u64)>> {
    let Some(id) = boot_id()? else {
        return Ok(None);
    };
    let Some(ns) = boottime_nanos()? else {
        return Ok(None);
    };
    Ok(Some((id, ns)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_boot_id_uuid_korrekt_und_fehlerpfade() {
        let parsed = parse_boot_id_uuid("550e8400-e29b-41d4-a716-446655440000\n").unwrap();
        assert_eq!(
            parsed,
            [
                0x55, 0x0e, 0x84, 0x00, 0xe2, 0x9b, 0x41, 0xd4, 0xa7, 0x16, 0x44, 0x66, 0x55, 0x44,
                0x00, 0x00
            ]
        );
        assert!(parse_boot_id_uuid("").is_err());
        assert!(parse_boot_id_uuid("550e8400-e29b-41d4-a716-44665544000z").is_err());
        assert!(parse_boot_id_uuid("550e8400xe29b-41d4-a716-446655440000").is_err());
        // Ungültige erste Ziffer eines Paars und überzählige Bindestriche.
        assert!(parse_boot_id_uuid("z50e8400-e29b-41d4-a716-446655440000").is_err());
        assert!(parse_boot_id_uuid("550e8400-e29b-41d4-a716-4466554400--").is_err());
    }

    #[test]
    fn read_boot_id_from_missing_or_invalid_file_returns_err() {
        let dir = tempfile::tempdir().unwrap();
        assert!(read_boot_id_from_path(&dir.path().join("fehlt")).is_err());
        let bad = dir.path().join("bad_boot_id");
        std::fs::write(&bad, "nicht-eine-uuid").unwrap();
        assert!(read_boot_id_from_path(&bad).is_err());
    }

    #[cfg(target_os = "linux")]
    #[cfg_attr(miri, ignore = "requires OS CLOCK_BOOTTIME")]
    #[test]
    fn linux_boot_id_und_monotones_boottime() {
        let id1 = boot_id().unwrap().expect("Linux liefert boot_id");
        let id2 = boot_id().unwrap().expect("Linux liefert boot_id");
        assert_eq!(id1, id2);
        assert_ne!(id1, [0u8; 16]);

        let t1 = boottime_nanos()
            .unwrap()
            .expect("Linux liefert CLOCK_BOOTTIME");
        let t2 = boottime_nanos()
            .unwrap()
            .expect("Linux liefert CLOCK_BOOTTIME");
        assert!(t2 >= t1, "CLOCK_BOOTTIME rückwärts: {t1} -> {t2}");
        assert!(boot_sample().unwrap().is_some());
    }
}
