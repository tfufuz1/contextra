//! Geschriebene Bytes aus drei Quellen für die Schreibverstärkung (F-15).
//!
//! `/proc/self/io` sieht nur Schreibaufträge des Prozesses, nicht was Dateisystem-Journal und
//! Metadaten auf dem Gerät daraus machen. Deshalb zusätzlich der Zähler des Blockgeräts
//! (`/sys/dev/block/<maj>:<min>/stat`, zählt auch fremde Prozesse) und, falls der
//! I/O-Controller delegiert ist, `io.stat` der eigenen cgroup.

use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::process::Command;

use crate::r1::proc_io_stats;

/// Stand der Zähler; `None` heißt: auf diesem System nicht messbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteCounters {
    pub proc_bytes: u64,
    pub device_bytes: Option<u64>,
    pub cgroup_bytes: Option<u64>,
}

/// Schreibverstärkung je Quelle (geschriebene Bytes / Nutzlast).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WriteAmplification {
    pub proc: f64,
    pub device: Option<f64>,
    pub cgroup: Option<f64>,
}

/// Geschriebene Bytes aus `stat` eines Blockgeräts: siebtes Feld, Sektoren zu 512 Byte.
pub(crate) fn parse_block_stat(stat: &str) -> Result<u64, String> {
    let field = stat.split_whitespace().nth(6).ok_or("Feld 7 fehlt")?;
    let sectors: u64 = field
        .parse()
        .map_err(|e| format!("Feld 7 `{field}`: {e}"))?;
    Ok(sectors.saturating_mul(512))
}

/// Summe aller `wbytes=` aus `io.stat`; `None` ohne Gerätezeile (noch kein Messwert).
pub(crate) fn parse_io_stat(stat: &str) -> Result<Option<u64>, String> {
    let mut total = None;
    for value in stat
        .split_whitespace()
        .filter_map(|f| f.strip_prefix("wbytes="))
    {
        let bytes: u64 = value.parse().map_err(|e| format!("wbytes={value}: {e}"))?;
        total = Some(total.unwrap_or(0u64).saturating_add(bytes));
    }
    Ok(total)
}

/// Liest eine Zählerdatei; `None`, wenn das System sie nicht anbietet.
pub(crate) fn read_counter(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// `None` ohne eigenes Blockgerät (`tmpfs`, `overlayfs`, btrfs-Subvolume).
pub(crate) fn device_bytes(dir: &Path) -> Result<Option<u64>, String> {
    let dev = std::fs::metadata(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .dev();
    let major = ((dev >> 8) & 0xfff) | ((dev >> 32) & !0xfff);
    let minor = (dev & 0xff) | ((dev >> 12) & !0xff);
    let path = format!("/sys/dev/block/{major}:{minor}/stat");
    read_counter(Path::new(&path))?
        .map(|stat| parse_block_stat(&stat).map_err(|e| format!("{path}: {e}")))
        .transpose()
}

/// `None` ohne cgroup v2 oder ohne delegierten I/O-Controller.
fn cgroup_bytes() -> Result<Option<u64>, String> {
    let Some(entry) = read_counter(Path::new("/proc/self/cgroup"))? else {
        return Ok(None);
    };
    let Some(rel) = entry.lines().find_map(|l| l.strip_prefix("0::")) else {
        return Ok(None);
    };
    let path = Path::new("/sys/fs/cgroup")
        .join(rel.trim_start_matches('/'))
        .join("io.stat");
    match read_counter(&path)? {
        Some(stat) => parse_io_stat(&stat).map_err(|e| format!("{}: {e}", path.display())),
        None => Ok(None),
    }
}

impl WriteCounters {
    /// Schreibt ausstehende Seiten des Dateisystems zurück (`sync -f`) und liest die Zähler.
    ///
    /// # Errors
    ///
    /// `sync` scheitert oder ein vorhandener Zähler ist nicht lesbar.
    pub fn read(dir: &Path) -> Result<Self, String> {
        let status = Command::new("sync")
            .arg("-f")
            .arg(dir)
            .status()
            .map_err(|e| format!("sync -f: {e}"))?;
        if !status.success() {
            return Err(format!("sync -f {}: {status}", dir.display()));
        }
        Ok(Self {
            proc_bytes: proc_io_stats()?.write_bytes,
            device_bytes: device_bytes(dir)?,
            cgroup_bytes: cgroup_bytes()?,
        })
    }

    /// Schreibverstärkung seit `start` bezogen auf `payload_bytes`.
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // Messwerte < 2^52
    pub fn amplification_since(&self, start: &Self, payload_bytes: u64) -> WriteAmplification {
        let ratio = |now: u64, before: u64| {
            if payload_bytes == 0 {
                0.0
            } else {
                now.saturating_sub(before) as f64 / payload_bytes as f64
            }
        };
        WriteAmplification {
            proc: ratio(self.proc_bytes, start.proc_bytes),
            device: self
                .device_bytes
                .zip(start.device_bytes)
                .map(|(n, b)| ratio(n, b)),
            cgroup: self
                .cgroup_bytes
                .zip(start.cgroup_bytes)
                .map(|(n, b)| ratio(n, b)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blockstat_und_iostat_werden_gelesen() {
        let stat = "  10 0 80 5   20 0 2048 7 0 9 12";
        assert_eq!(parse_block_stat(stat), Ok(2048 * 512));
        assert!(parse_block_stat("1 2 3").is_err());
        let io = "259:0 rbytes=1 wbytes=100 rios=1\n8:0 rbytes=0 wbytes=20 wios=2\n";
        assert_eq!(parse_io_stat(io), Ok(Some(120)));
        assert_eq!(parse_io_stat(""), Ok(None));
        assert!(parse_io_stat("8:0 wbytes=x").is_err());
    }

    #[test]
    fn verstaerkung_je_quelle() {
        let start = WriteCounters {
            proc_bytes: 100,
            device_bytes: Some(1000),
            cgroup_bytes: None,
        };
        let now = WriteCounters {
            proc_bytes: 400,
            device_bytes: Some(1800),
            cgroup_bytes: Some(5),
        };
        let wa = now.amplification_since(&start, 100);
        assert_eq!((wa.proc, wa.device, wa.cgroup), (3.0, Some(8.0), None));
    }
}
