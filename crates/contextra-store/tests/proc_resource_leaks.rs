// Testcode: gleicher Lint-Satz wie `src/lib.rs` unter `cfg_attr(test, …)`;
// Produktionscode bleibt durch die Workspace-Lints (`R-1`) panikfrei.
#![cfg(not(contextra_loom))]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
mod support;

#[cfg(target_os = "linux")]
use bytes::Bytes;
use contextra_ports::StorageEngine;
#[cfg(target_os = "linux")]
use contextra_ports::{CommitOutcome, CommitRequest, NoopCommitApplier, StagedOp};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::{Result, TxId};
use tempfile::TempDir;

/// FD- und RSS-Messungen gelten prozessweit; `cargo test` liefe die Tests sonst parallel.
/// Jeder Test dieses Binaries nimmt die Sperre, auch `t_replay_rss_1` (Kindprozess mit Pipes).
static PROCESS_METRICS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[tokio::test]
async fn test_file_descriptor_leak_on_repeated_open_close() -> Result<()> {
    let _exclusive = PROCESS_METRICS.lock().await;
    let tmp = TempDir::new().expect("temp dir");
    let config = LsmConfig {
        path: tmp.path().to_path_buf(),
        ..Default::default()
    };

    // Warm-up open/close
    {
        let storage = LsmStorage::new(config.clone()).await?;
        let tx = TxId::new(1);
        storage.put(tx, b"init_key", b"init_val").await?;
        storage.commit(tx).await?;
        storage.force_flush().await?;
    }

    let baseline_fds = support::get_open_fd_count();
    println!("Baseline Open File Descriptors: {}", baseline_fds);

    // 1000 Open / Read / Close cycles
    for i in 2..=1000 {
        let storage = LsmStorage::new(config.clone()).await?;
        let val = storage.get(b"init_key").await?;
        assert_eq!(val, Some(bytes::Bytes::from_static(b"init_val")));

        if i % 100 == 0 {
            let tx = TxId::new(i);
            storage.put(tx, b"k", b"v").await?;
            storage.commit(tx).await?;
        }
        storage.wait_shutdown().await;
        drop(storage);
    }

    let final_fds = support::get_open_fd_count();
    println!(
        "Final Open File Descriptors after 1000 cycles: {}",
        final_fds
    );

    if baseline_fds > 0 {
        // Nur Zuwachs ist ein Leck; weniger Deskriptoren am Ende sind kein Fehler.
        let growth = final_fds.saturating_sub(baseline_fds);
        assert!(
            growth <= 5,
            "File descriptor leak detected! Baseline: {}, Final: {}, Growth: {}",
            baseline_fds,
            final_fds,
            growth
        );
    }

    Ok(())
}

#[tokio::test]
async fn test_memory_rss_footprint_under_continuous_load() -> Result<()> {
    let _exclusive = PROCESS_METRICS.lock().await;
    let tmp = TempDir::new().expect("temp dir");
    let config = LsmConfig {
        path: tmp.path().to_path_buf(),
        memtable_size_limit: 64 * 1024, // 64 KB limit
        ..Default::default()
    };
    let storage = LsmStorage::new(config).await?;

    let initial_rss = support::get_rss_bytes();
    println!("Initial RSS: {} MB", initial_rss / (1024 * 1024));

    // Sustained load: 10,000 writes with frequent flushes
    for i in 1..=10_000 {
        let tx = TxId::new(i);
        let k = format!("rss_key_{:05}", i);
        let v = format!("rss_val_{:05}_data_payload", i);
        storage.put(tx, k.as_bytes(), v.as_bytes()).await?;
        storage.commit(tx).await?;

        if i % 2000 == 0 {
            storage.force_flush().await?;
            storage.maybe_compact().await?;
        }
    }

    let final_rss = support::get_rss_bytes();
    println!("Final RSS after 10k ops: {} MB", final_rss / (1024 * 1024));

    if initial_rss > 0 {
        let rss_increase_mb = (final_rss.saturating_sub(initial_rss)) / (1024 * 1024);
        println!("RSS Increase: {} MB", rss_increase_mb);
        assert!(
            rss_increase_mb <= 150,
            "Memory growth exceeds 150 MB under sustained load! Growth: {} MB",
            rss_increase_mb
        );
    }

    Ok(())
}

// Misst `VmHWM` aus `/proc`, das es nur unter Linux gibt.
#[cfg(target_os = "linux")]
/// Spitzen-RSS des eigenen Prozesses (`VmHWM` aus `/proc/self/status`, entspricht `ru_maxrss`) in Bytes.
fn peak_rss_bytes() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let kib: u64 = status
        .lines()
        .find_map(|l| l.strip_prefix("VmHWM:"))
        .and_then(|v| v.split_whitespace().next())
        .unwrap()
        .parse()
        .unwrap();
    kib * 1024
}

#[cfg(target_os = "linux")]
const RSS_CHILD_ENV: &str = "CONTEXTRA_REPLAY_RSS_CHILD_DIR";
#[cfg(target_os = "linux")]
/// WAL-Umfang für T-REPLAY-RSS-1 (PLAN WPS-08); 1 GiB über `CONTEXTRA_REPLAY_RSS_MIB`.
#[allow(clippy::disallowed_methods)] // Teststeuerung über die Umgebung, nicht Kernlogik.
fn replay_rss_wal_mib() -> u64 {
    match std::env::var("CONTEXTRA_REPLAY_RSS_MIB") {
        Ok(s) => s.parse().expect("CONTEXTRA_REPLAY_RSS_MIB ist keine Zahl"),
        Err(_) => 256,
    }
}
#[cfg(target_os = "linux")]
const REPLAY_RSS_BUDGET_MB: u64 = 64;

// Misst `VmHWM` aus `/proc`, das es nur unter Linux gibt.
#[cfg(target_os = "linux")]
/// Kindprozess: öffnet den Store mit 64 MiB Budget und meldet den RSS-Zuwachs des Open.
#[test]
#[ignore = "nur als Kindprozess von t_replay_rss_1 aufgerufen"]
#[allow(clippy::disallowed_methods)] // Verzeichnis vom Elternprozess.
fn t_replay_rss_1_child() {
    let Ok(dir) = std::env::var(RSS_CHILD_ENV) else {
        return;
    };
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let before = peak_rss_bytes();
    let frames = rt.block_on(async {
        let cfg = LsmConfig {
            path: dir.into(),
            max_ram_mb: REPLAY_RSS_BUDGET_MB,
            ..Default::default()
        };
        let store = LsmStorage::open_with_applier(cfg, std::sync::Arc::new(NoopCommitApplier))
            .await
            .expect("Open mit Replay");
        let frames = store.open_report().frames_replayed;
        drop(store);
        frames
    });
    let after = peak_rss_bytes();
    println!("REPLAY_RSS frames={frames} before={before} after={after}");
}

// Misst `VmHWM` aus `/proc`, das es nur unter Linux gibt.
#[cfg(target_os = "linux")]
/// T-REPLAY-RSS-1 (WPS-08, I-STO-12): Replay eines großen WALs bleibt unter 64 MiB RSS-Zuwachs.
#[test]
fn t_replay_rss_1_streaming_replay_bounded() {
    let _exclusive = PROCESS_METRICS.blocking_lock();
    let mib = replay_rss_wal_mib();
    let tmp = TempDir::new().unwrap();
    let value_len = 256 * 1024usize;
    let commits = mib * 4;
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        // Schreiben ohne Flush: Memtable und Budget groß genug, damit das WAL vollständig liegen bleibt.
        let cfg = LsmConfig {
            path: tmp.path().to_path_buf(),
            memtable_size_limit: usize::try_from(mib * 2 * 1024 * 1024).unwrap(),
            max_ram_mb: mib * 8,
            wal_checkpoint_max_bytes: 0,
            ..Default::default()
        };
        let store = LsmStorage::open_with_applier(cfg, std::sync::Arc::new(NoopCommitApplier))
            .await
            .unwrap();
        for i in 0..commits {
            let out = store
                .submit_commit(CommitRequest::SubmitBatch {
                    ops: vec![StagedOp::KvPut {
                        key: Bytes::from(format!("rss:{i:06}")),
                        value: Bytes::from(vec![(i % 251) as u8; value_len]),
                    }],
                })
                .await;
            assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
        }
        drop(store);
    });
    drop(rt);

    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "t_replay_rss_1_child",
            "--ignored",
            "--nocapture",
        ])
        .env(RSS_CHILD_ENV, tmp.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "Kindprozess fehlgeschlagen: {stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let line = stdout
        .lines()
        // Bei einem Test-Thread steht `test … ... ` vor der Marke in derselben Zeile.
        .find(|l| l.contains("REPLAY_RSS "))
        .expect("Messzeile fehlt");
    let field = |name: &str| -> u64 {
        line.split_whitespace()
            .find_map(|kv| kv.strip_prefix(name))
            .unwrap()
            .parse()
            .unwrap()
    };
    let (frames, before, after) = (field("frames="), field("before="), field("after="));
    let delta_mib = after.saturating_sub(before) / (1024 * 1024);
    println!("T-REPLAY-RSS-1: WAL {mib} MiB, Frames {frames}, RSS-Delta {delta_mib} MiB");
    assert!(
        frames >= commits,
        "nicht alle Frames nachgespielt: {frames} < {commits}"
    );
    assert!(
        delta_mib < 64,
        "Replay-RSS-Delta {delta_mib} MiB ≥ 64 MiB bei {mib} MiB WAL"
    );
}
