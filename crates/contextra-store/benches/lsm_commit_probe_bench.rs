//! # Benchmark: Stufenverteilung des Einzel-Writer-Commits (WP-S9, B3)
//!
//! Ein Writer, 1 000 Commits à 1 Put. Die Zeitnahme läuft über `iter_custom`, Setup und
//! Teardown (Verzeichnis, `LsmStorage::new`, Drop) liegen **außerhalb** der Messung (D-08).
//! Die Stufen kommen aus `lsm_commit_stage_seconds{stage=…}` und `lsm_flusher_batch_size`
//! über einen [`InMemoryMetricsSink`]; ausgewiesen werden Mittelwert je Stufe und Anteil an `total`.
//!
//! Gültigkeit (D-03): Das Ergebnis ist nur auf einem validierten Medium (ext4/xfs, kein
//! tmpfs/overlay/ramfs) gültig. Der Dateisystemtyp des Datenverzeichnisses wird deshalb mit
//! ausgegeben; auf Overlay- oder tmpfs-Medien kennzeichnet der Bench die Zahlen als UNGÜLTIG.
//!
//! Aufruf: `cargo bench -p contextra-store --bench lsm_commit_probe_bench`

// Testcode: gleicher Lint-Satz wie `src/lib.rs` unter `cfg_attr(test, …)`;
// Produktionscode bleibt durch die Workspace-Lints (`R-1`) panikfrei.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
#![allow(
    clippy::disallowed_methods,
    reason = "Benchmark: Wanduhr-Messung und Bench-Konfiguration über Umgebungsvariablen"
)]
use contextra_ports::{InMemoryMetricsSink, MetricsSink, StorageEngine};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tempfile::TempDir;
use tokio::runtime::Runtime;

const COMMITS: u64 = 1_000;

/// Dateisystemtyp des Mountpunkts mit dem längsten Präfix von `path` (Linux, `/proc/mounts`).
fn fs_type_of(path: &std::path::Path) -> String {
    let canon = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let Ok(mounts) = std::fs::read_to_string("/proc/mounts") else {
        return "unbekannt".into();
    };
    mounts
        .lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let _dev = parts.next()?;
            let mnt = parts.next()?;
            let fstype = parts.next()?;
            canon
                .starts_with(mnt)
                .then(|| (mnt.len(), fstype.to_string()))
        })
        .max_by_key(|(len, _)| *len)
        .map(|(_, t)| t)
        .unwrap_or_else(|| "unbekannt".into())
}

/// Messverzeichnis wie in `redb_comparative_bench` (D-03): `BENCH_DATA_DIR`, sonst
/// `target/bench-fsync-probe`. Nie das Standard-TMPDIR.
fn bench_data_dir() -> std::path::PathBuf {
    match std::env::var_os("BENCH_DATA_DIR") {
        Some(dir) => std::path::PathBuf::from(dir),
        None => std::path::PathBuf::from("target/bench-fsync-probe"),
    }
}

fn bench_commit_probe(c: &mut Criterion) {
    let rt = Runtime::new().expect("tokio runtime");
    let mut group = c.benchmark_group("lsm_commit_probe");
    group.sample_size(10);

    let base = bench_data_dir();
    std::fs::create_dir_all(&base).expect("bench data dir");
    // Fail-closed: ohne echtes Blockmedium gibt es keine Zahl (siehe `require_real_fsync`).
    contextra_testkit::bench_support::require_real_fsync()
        .expect("durability benchmark requires a real block filesystem");
    let fs_note = fs_type_of(&base);
    let valid = !matches!(fs_note.as_str(), "tmpfs" | "ramfs" | "overlay");
    eprintln!(
        "[lsm_commit_probe] Dateisystem={fs_note} Messgueltigkeit={} verschluesselt={}",
        if valid {
            "gueltig (sofern Medium real)"
        } else {
            "UNGUELTIG"
        },
        LsmConfig::default().encryption_passphrase.is_some(),
    );

    group.bench_function("single_writer_1put_per_commit", |b| {
        b.iter_custom(|iters| {
            let mut measured = Duration::ZERO;
            for _ in 0..iters {
                // Setup außerhalb der Zeitnahme.
                let tmp = TempDir::new_in(&base).expect("tempdir in bench data dir");
                let sink = Arc::new(InMemoryMetricsSink::new());
                let engine = rt.block_on(async {
                    let config = LsmConfig {
                        path: tmp.path().to_path_buf(),
                        ..Default::default()
                    };
                    let e = LsmStorage::new(config).await.expect("open");
                    e.set_metrics_sink(sink.clone() as Arc<dyn MetricsSink>);
                    e
                });

                let start = Instant::now();
                rt.block_on(async {
                    for i in 1..=COMMITS {
                        let tx = TxId::new(i);
                        engine.put(tx, &i.to_be_bytes(), b"v").await.expect("put");
                        engine.commit(tx).await.expect("commit");
                    }
                });
                measured += start.elapsed();

                // Teardown außerhalb der Zeitnahme.
                rt.block_on(engine.wait_shutdown());
                drop(engine);
                drop(tmp);

                report_stages(&sink);
            }
            measured
        });
    });
    group.finish();
    black_box(valid);
}

/// Gibt Mittelwert je Stufe und Anteil an `total` aus (einmal je Sample-Gruppe).
fn report_stages(sink: &InMemoryMetricsSink) {
    let snap = sink.snapshot();
    let mut total = None;
    let mut rows = Vec::new();
    for (key, h) in &snap.histograms {
        if key.name != "lsm_commit_stage_seconds" {
            continue;
        }
        let stage = key
            .labels
            .iter()
            .find(|(k, _)| k == "stage")
            .map(|(_, v)| v.clone())
            .unwrap_or_default();
        let mean = if h.count > 0 {
            h.sum / h.count as f64
        } else {
            0.0
        };
        if stage == "total" {
            total = Some(mean);
        } else {
            rows.push((stage, mean));
        }
    }
    let total = total.unwrap_or(0.0);
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    for (stage, mean) in rows {
        let share = if total > 0.0 {
            100.0 * mean / total
        } else {
            0.0
        };
        eprintln!(
            "[lsm_commit_probe] stage={stage:<13} mean={:>10.3} us  share={share:>5.1} %",
            mean * 1e6
        );
    }
    eprintln!("[lsm_commit_probe] total mean={:.3} us", total * 1e6);
}

criterion_group!(benches, bench_commit_probe);
criterion_main!(benches);
