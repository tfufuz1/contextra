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
fn parse_block_stat(stat: &str) -> Option<u64> {
    stat.split_whitespace()
        .nth(6)?
        .parse::<u64>()
        .ok()
        .map(|sectors| sectors.saturating_mul(512))
}

/// Summe aller `wbytes=` aus `io.stat`; ohne Gerätezeile gibt es keinen Messwert.
fn parse_io_stat(stat: &str) -> Option<u64> {
    let mut values = stat
        .split_whitespace()
        .filter_map(|f| f.strip_prefix("wbytes="))
        .map(str::parse::<u64>)
        .peekable();
    values.peek()?;
    values.try_fold(0u64, |sum, v| v.ok().map(|v| sum.saturating_add(v)))
}

fn device_bytes(dir: &Path) -> Option<u64> {
    let dev = std::fs::metadata(dir).ok()?.dev();
    let major = ((dev >> 8) & 0xfff) | ((dev >> 32) & !0xfff);
    let minor = (dev & 0xff) | ((dev >> 12) & !0xff);
    let stat = std::fs::read_to_string(format!("/sys/dev/block/{major}:{minor}/stat")).ok()?;
    parse_block_stat(&stat)
}

fn cgroup_bytes() -> Option<u64> {
    let entry = std::fs::read_to_string("/proc/self/cgroup").ok()?;
    let rel = entry.lines().find_map(|l| l.strip_prefix("0::"))?;
    let path = Path::new("/sys/fs/cgroup")
        .join(rel.trim_start_matches('/'))
        .join("io.stat");
    parse_io_stat(&std::fs::read_to_string(path).ok()?)
}

impl WriteCounters {
    /// Schreibt ausstehende Seiten des Dateisystems zurück (`sync -f`) und liest die Zähler.
    ///
    /// # Errors
    ///
    /// `sync` scheitert oder `/proc/self/io` ist nicht lesbar.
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
            device_bytes: device_bytes(dir),
            cgroup_bytes: cgroup_bytes(),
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
        assert_eq!(parse_block_stat(stat), Some(2048 * 512));
        assert_eq!(parse_block_stat("1 2 3"), None);
        let io = "259:0 rbytes=1 wbytes=100 rios=1\n8:0 rbytes=0 wbytes=20 wios=2\n";
        assert_eq!(parse_io_stat(io), Some(120));
        assert_eq!(parse_io_stat(""), None);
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
