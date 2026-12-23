//! Block-Schreibverstärkung des Speicherkerns (`B-1060`, `M1`).
//!
//! Zählt nur, was unter dem Dateisystem ankommt: `/sys/dev/block/<maj>:<min>/stat` des
//! Datenträgers und `io.stat` der eigenen cgroup. `/proc/self/io` zählt nicht.
//! Fehlt ein Zähler, bricht die Messung ab; es wird nichts geschätzt.
//! Ohne Root gibt es den ausdrücklich zu wählenden Modus [`crate::block_io_geraet`].

use std::path::{Path, PathBuf};
use std::process::Command;

use contextra_ports::StorageEngine;
use contextra_store::{LsmConfig, LsmStorage, StoreEnv};
use contextra_types::TxId;
use rand::rngs::StdRng;
use rand::{RngCore, SeedableRng};
use serde::Serialize;

use crate::write_counters::{device_bytes, parse_io_stat, read_counter};

/// Wertgrößen der Matrix: 2,74 KiB und 200 B.
pub const VALUE_SIZES: [usize; 2] = [2806, 200];
/// Datensätze je Commit.
pub const GROUPS: [u64; 2] = [1, 16];
/// Datensätze je Lauf der Abnahme.
pub const DEFAULT_DOCS: u64 = 100_000;
const MAX_RAM_MB: u64 = 256;

/// Ergebnis eines Laufs (ein Format, eine Wertgröße, eine Gruppe).
#[derive(Debug, Serialize)]
pub struct BlockIoRun {
    pub docs: u64,
    pub value_bytes: usize,
    pub group: u64,
    pub payload_bytes: u64,
    pub device_bytes: u64,
    pub cgroup_bytes: u64,
    pub wa_device: f64,
    pub wa_cgroup: f64,
}

/// Zuwachs eines Zählers; Fehler, wenn er fehlt, rückwärts läuft oder stillsteht.
fn counter_delta(source: &str, start: Option<u64>, end: Option<u64>) -> Result<u64, String> {
    let (Some(start), Some(end)) = (start, end) else {
        return Err(format!("{source}: Zähler fehlt, Messung abgebrochen"));
    };
    match end.checked_sub(start) {
        Some(delta) if delta > 0 => Ok(delta),
        _ => Err(format!(
            "{source}: kein Zuwachs ({start} -> {end}), Messung abgebrochen"
        )),
    }
}

/// Verzeichnis der eigenen cgroup, sofern darin nur dieser Prozess läuft.
fn own_cgroup() -> Result<PathBuf, String> {
    let entry = std::fs::read_to_string("/proc/self/cgroup")
        .map_err(|e| format!("/proc/self/cgroup: {e}"))?;
    let rel = entry
        .lines()
        .find_map(|l| l.strip_prefix("0::"))
        .ok_or("cgroup v2 fehlt")?;
    let dir = Path::new("/sys/fs/cgroup").join(rel.trim_start_matches('/'));
    let procs = std::fs::read_to_string(dir.join("cgroup.procs"))
        .map_err(|e| format!("{}/cgroup.procs: {e}", dir.display()))?;
    let own = std::process::id().to_string();
    if procs.lines().any(|pid| pid != own) {
        return Err(format!(
            "{} enthält fremde Prozesse; in eigener Scope mit IOAccounting starten",
            dir.display()
        ));
    }
    Ok(dir)
}

/// Schreibt das Dateisystem zurück und liest Gerät und cgroup.
/// `io.stat` ohne Gerätezeile heißt laut Kernel: noch nichts geschrieben.
fn read_counters(dir: &Path, cgroup: &Path) -> Result<(Option<u64>, Option<u64>), String> {
    let status = Command::new("sync")
        .arg("-f")
        .arg(dir)
        .status()
        .map_err(|e| format!("sync -f: {e}"))?;
    if !status.success() {
        return Err(format!("sync -f {}: {status}", dir.display()));
    }
    let io_stat = cgroup.join("io.stat");
    let cg = match read_counter(&io_stat)? {
        Some(text) => Some(parse_io_stat(&text)?.unwrap_or(0)),
        None => None,
    };
    Ok((device_bytes(dir)?, cg))
}

/// Prüft alle Voraussetzungen, bevor geschrieben wird.
///
/// # Errors
///
/// Ein Zähler fehlt oder die cgroup gehört nicht allein diesem Prozess.
pub fn preflight(data_dir: &Path) -> Result<(), String> {
    crate::r1::require_real_fsync_in(data_dir)?;
    let (device, cgroup) = read_counters(data_dir, &own_cgroup()?)?;
    if device.is_none() {
        return Err("Gerätezähler /sys/dev/block/*/stat fehlt, Messung abgebrochen".into());
    }
    if cgroup.is_none() {
        return Err("cgroup io.stat fehlt (IOAccounting), Messung abgebrochen".into());
    }
    Ok(())
}

pub(crate) async fn open_store(dir: &Path) -> Result<LsmStorage, String> {
    open_store_with(dir, StoreEnv::system()).await
}

pub(crate) async fn open_store_with(dir: &Path, env: StoreEnv) -> Result<LsmStorage, String> {
    LsmStorage::new(LsmConfig {
        path: dir.to_path_buf(),
        env,
        max_ram_mb: MAX_RAM_MB,
        ..Default::default()
    })
    .await
    .map_err(|e| format!("Store öffnen: {e}"))
}

/// Schreibt `docs` Datensätze in Commits zu je `group` und schließt den Store.
/// Liefert die Nutzlast (Schlüssel + Werte).
pub(crate) async fn write_records(
    db: &LsmStorage,
    docs: u64,
    value_bytes: usize,
    group: u64,
) -> Result<u64, String> {
    let mut rng = StdRng::seed_from_u64(1060);
    let mut value = vec![0u8; value_bytes];
    let mut payload = 0u64;
    for n in 0..docs {
        let tx = TxId(n / group + 1);
        let key = format!("k{n:012}");
        rng.fill_bytes(&mut value);
        db.put(tx, key.as_bytes(), &value)
            .await
            .map_err(|e| format!("put: {e}"))?;
        payload = payload.saturating_add((key.len() + value.len()) as u64);
        if (n + 1) % group == 0 || n + 1 == docs {
            db.commit(tx).await.map_err(|e| format!("commit: {e}"))?;
        }
    }
    db.close().await.map_err(|e| format!("close: {e}"))?;
    Ok(payload)
}

/// Schreibt `docs` Datensätze, schließt den Store und misst den Zuwachs beider Zähler.
/// Nach `close` laufende Hintergrundarbeit gibt es nicht; eine Compaction wird nicht erzwungen.
///
/// # Errors
///
/// Store- oder Zählerfehler.
pub async fn run(
    data_dir: &Path,
    docs: u64,
    value_bytes: usize,
    group: u64,
) -> Result<BlockIoRun, String> {
    let group = group.max(1);
    let cgroup = own_cgroup()?;
    let dir = tempfile::TempDir::new_in(data_dir).map_err(|e| format!("TempDir: {e}"))?;
    let db = open_store(dir.path()).await?;
    let (device_start, cgroup_start) = read_counters(dir.path(), &cgroup)?;
    let payload = write_records(&db, docs, value_bytes, group).await?;
    let (device_end, cgroup_end) = read_counters(dir.path(), &cgroup)?;
    let device = counter_delta("Blockgerät", device_start, device_end)?;
    let cg = counter_delta("cgroup io.stat", cgroup_start, cgroup_end)?;
    #[allow(clippy::cast_precision_loss)] // Messwerte < 2^52
    let ratio = |bytes: u64| bytes as f64 / payload as f64;
    Ok(BlockIoRun {
        docs,
        value_bytes,
        group,
        payload_bytes: payload,
        device_bytes: device,
        cgroup_bytes: cg,
        wa_device: ratio(device),
        wa_cgroup: ratio(cg),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)] // Testcode
mod tests {
    use super::*;

    #[tokio::test]
    async fn schreibpfad_legt_alle_datensaetze_dauerhaft_ab() {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path()).await.unwrap();
        // 40 Datensätze in Gruppen zu 16: der letzte Commit ist unvollständig.
        let payload = write_records(&db, 40, 200, 16).await.unwrap();
        assert_eq!(payload, 40 * (13 + 200));
        let db = open_store(dir.path()).await.unwrap();
        for n in [0u64, 39] {
            let key = format!("k{n:012}");
            let value = db.get(key.as_bytes()).await.unwrap();
            assert_eq!(value.map(|v| v.len()), Some(200), "{key}");
        }
        db.close().await.unwrap();
    }

    #[test]
    fn fehlender_oder_stehender_zaehler_bricht_ab() {
        assert_eq!(counter_delta("io.stat", Some(10), Some(30)), Ok(20));
        for (start, end) in [
            (None, Some(30)),
            (Some(10), None),
            (Some(30), Some(10)),
            (Some(10), Some(10)),
        ] {
            assert!(
                counter_delta("io.stat", start, end).is_err(),
                "{start:?} {end:?}"
            );
        }
    }
}
