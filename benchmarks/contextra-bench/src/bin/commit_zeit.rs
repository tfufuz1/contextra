//! `commit-zeit`: Commit-Latenz und Wiederanlaufzeit nach Abbruch (`B-584`).
//!
//! ```text
//! commit-zeit latenz <Pfad> <Commits>        # Einzel-Commits, p50/p99 in µs
//! commit-zeit schreiben <Pfad> <Dokumente>   # ohne Frame-Grenze, endet ohne close()
//! commit-zeit oeffnen <Pfad>                 # misst das Öffnen danach
//! ```
#![allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit

use std::path::Path;
use std::time::Instant;

use contextra_bench::engine_harness::BenchStore;
use contextra_ports::StorageEngine;
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::TxId;

const DIM: u32 = 384;
const NAME: &str = "commit_zeit";

type R = Result<(), Box<dyn std::error::Error>>;

async fn latenz(dir: &Path, commits: u64) -> R {
    let db = LsmStorage::open(LsmConfig {
        path: dir.to_path_buf(),
        ..Default::default()
    })
    .await?;
    let value = vec![0x5a_u8; 2806];
    let mut micros = Vec::new();
    for n in 0..commits {
        let tx = TxId::new(n + 1);
        db.put(tx, format!("k{n:012}").as_bytes(), &value).await?;
        let start = Instant::now();
        db.commit(tx).await?;
        micros.push(start.elapsed().as_micros());
    }
    db.close().await?;
    micros.sort_unstable();
    let at = |p: usize| micros.get(micros.len() * p / 100).copied().unwrap_or(0);
    println!(
        "latenz commits={commits} p50_us={} p99_us={}",
        at(50),
        at(99)
    );
    Ok(())
}

// Der Abbruch ohne `close()` ist der Zweck: `Drop` liefe sonst noch.
#[allow(clippy::exit)]
async fn schreiben(dir: &Path, docs: u64) -> R {
    let store = BenchStore::open_with_config(
        LsmConfig {
            path: dir.to_path_buf(),
            wal_checkpoint_max_bytes: 0,
            memtable_size_limit: 1 << 30,
            max_ram_mb: 4096,
            ..Default::default()
        },
        NAME,
        DIM,
    )
    .await?;
    for n in 0..docs {
        let vector: Vec<f32> = (0..DIM)
            .map(|i| ((n * 31 + u64::from(i) * 17) % 97) as f32 / 97.0 - 0.5)
            .collect();
        let text = format!("dokument {n} ").repeat(80);
        store.insert(&format!("k{n:012}"), &vector, text).await?;
    }
    std::process::exit(0);
}

async fn oeffnen(dir: &Path) -> R {
    let (store, t) = BenchStore::reopen_timed(dir, NAME).await?;
    println!(
        "oeffnen ms={:.0} frames={} segmente={}",
        t.engine_open_ms, t.frames_replayed, t.segments_loaded
    );
    store.close().await?;
    Ok(())
}

async fn run() -> R {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map(String::as_str).ok_or("Argument fehlt");
    let dir = Path::new(arg(1)?);
    match arg(0)? {
        "latenz" => latenz(dir, arg(2)?.parse()?).await,
        "schreiben" => schreiben(dir, arg(2)?.parse()?).await,
        "oeffnen" => oeffnen(dir).await,
        other => Err(format!("unbekannt: {other}").into()),
    }
}

fn main() -> R {
    tokio::runtime::Runtime::new()?.block_on(run())
}
