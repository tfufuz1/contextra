use std::fs::{self, OpenOptions};
use std::io::{self, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const PROBE_WRITES: usize = 200;
const MIN_FSYNC_MEDIAN_MICROS: f64 = 20.0;

/// Reject durability measurements on fast-memory filesystems or ineffective fsync media.
#[allow(clippy::disallowed_methods)]
pub fn require_real_fsync() -> io::Result<()> {
    require_real_fsync_in(&probe_directory()?)
}

/// Verzeichnis, in dem Durability-Benchmarks messen dürfen (`BENCH_DATA_DIR` oder `target/`).
/// Der Bench muss hier arbeiten, nicht im Temp-Verzeichnis, sonst prüft das Gate das falsche Medium (`PA-37`).
pub fn bench_data_dir() -> io::Result<PathBuf> {
    probe_directory()
}

/// Wie [`require_real_fsync`] für ein gegebenes Verzeichnis. Fehlermeldungen beginnen mit `INVALID`.
#[allow(clippy::disallowed_methods)]
pub fn require_real_fsync_in(path: &Path) -> io::Result<()> {
    let path = path.to_path_buf();
    let filesystem = filesystem_type(&path).ok_or_else(|| {
        io::Error::other(format!(
            "cannot identify filesystem for durability benchmark directory {}",
            path.display()
        ))
    })?;
    let allow_fast_fs = std::env::var("CONTEXTRA_BENCH_ALLOW_FAST_FS").as_deref() == Ok("1");
    if matches!(filesystem.as_str(), "tmpfs" | "ramfs") && !allow_fast_fs {
        return Err(io::Error::other(format!(
            "INVALID: durability benchmark requires a block filesystem; found {filesystem:?}"
        )));
    }
    if matches!(filesystem.as_str(), "tmpfs" | "ramfs") {
        eprintln!("durability benchmark override enabled on {filesystem}");
    }

    let probe_path = path.join(format!(".contextra_fsync_probe_{}", std::process::id()));
    let result = measure_fsync(&probe_path);
    if result.is_err() {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "D-93/none-is-meaning: Aufräumen nach fehlgeschlagener Messung; der Messfehler hat Vorrang"
        )]
        let _ = fs::remove_file(&probe_path);
    }
    let median_us = result?;
    if median_us < MIN_FSYNC_MEDIAN_MICROS && !allow_fast_fs {
        return Err(io::Error::other(
            format!(
                "INVALID: durability benchmark rejected: fsync median {median_us:.1} us is below {MIN_FSYNC_MEDIAN_MICROS:.0} us"
            ),
        ));
    }
    if median_us < MIN_FSYNC_MEDIAN_MICROS {
        eprintln!("durability benchmark override enabled: fsync median {median_us:.1} us");
    }
    Ok(())
}

#[allow(clippy::disallowed_methods)]
fn probe_directory() -> io::Result<PathBuf> {
    if let Some(path) = std::env::var_os("BENCH_DATA_DIR") {
        let path = PathBuf::from(path);
        fs::create_dir_all(&path)?;
        return Ok(path);
    }
    let path = std::env::current_dir()?.join("target/bench-fsync-probe");
    fs::create_dir_all(&path)?;
    Ok(path)
}

#[expect(
    clippy::disallowed_methods,
    reason = "D-93/best-effort-telemetry: Dateisystemtyp ist nur Messkontext; fehlt findmnt, bleibt er leer"
)]
fn filesystem_type(path: &Path) -> Option<String> {
    let output = std::process::Command::new("findmnt")
        .args(["-n", "-o", "FSTYPE", "-T"])
        .arg(path)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|filesystem| !filesystem.is_empty())
}

/// Converts a latency into microseconds, the unit of `MIN_FSYNC_MEDIAN_MICROS`.
fn duration_micros(elapsed: Duration) -> f64 {
    elapsed.as_secs_f64() * 1_000_000.0
}

#[allow(clippy::disallowed_methods)]
fn measure_fsync(path: &Path) -> io::Result<f64> {
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(path)?;
    let payload = [0xA5; 4096];
    let mut latencies = Vec::with_capacity(PROBE_WRITES);
    for offset in 0..PROBE_WRITES {
        file.seek(SeekFrom::Start((offset * payload.len()) as u64))?;
        file.write_all(&payload)?;
        let start = Instant::now();
        file.sync_all()?;
        latencies.push(duration_micros(start.elapsed()));
    }
    drop(file);
    fs::remove_file(path)?;
    latencies.sort_by(f64::total_cmp);
    latencies
        .get(latencies.len() / 2)
        .copied()
        .ok_or_else(|| io::Error::other("fsync probe produced no measurements"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `PA-37`: Auf tmpfs liefert das Gate `INVALID` statt zu messen.
    #[cfg(target_os = "linux")]
    #[test]
    fn tmpfs_ist_invalid() {
        let shm = Path::new("/dev/shm");
        if filesystem_type(shm).as_deref() != Some("tmpfs") {
            return; // kein tmpfs oder kein findmnt
        }
        let dir = shm.join(format!("contextra_bench_gate_{}", std::process::id()));
        let res = fs::create_dir_all(&dir).and_then(|()| require_real_fsync_in(&dir));
        let removed = fs::remove_dir_all(&dir);
        assert!(removed.is_ok(), "Aufräumen: {removed:?}");
        let msg = res.err().map(|e| e.to_string());
        assert!(
            msg.as_deref().is_some_and(|m| m.starts_with("INVALID")),
            "tmpfs muss mit INVALID abgelehnt werden: {msg:?}"
        );
    }

    #[test]
    fn duration_micros_returns_microseconds() {
        assert!((duration_micros(Duration::from_micros(1)) - 1.0).abs() < 1e-9);
        assert!((duration_micros(Duration::from_millis(4)) - 4_000.0).abs() < 1e-6);
    }

    #[test]
    fn gate_threshold_is_compared_in_microseconds() {
        // Ein Medium mit 4,6 ms fsync liegt klar ueber der Grenze von 20 us,
        // ein Median von 1 us (No-Op-fsync) klar darunter.
        assert!(duration_micros(Duration::from_micros(4_600)) >= MIN_FSYNC_MEDIAN_MICROS);
        assert!(duration_micros(Duration::from_micros(1)) < MIN_FSYNC_MEDIAN_MICROS);
    }
}
