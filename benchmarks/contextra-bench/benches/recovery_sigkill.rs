//! `B-1061`: Wiederanlauf nach `SIGKILL`, Contextra gegen `redb`.
//!
//! Ein Kindprozess schreibt alle Schlüssel dauerhaft und wird ohne `close()` abgeschossen;
//! gemessen wird das erste Öffnen danach bei geleertem Seitencache. Je Wiederholung frisch.
//! Mit `--bench` (`cargo bench`) 1 Mio. Schlüssel und 5 Wiederholungen, sonst ein Kurzlauf.
//! `-- --keys N --repeats N` überschreibt beides.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::Instant;

use contextra_bench::r1::drop_page_cache_dir;
use contextra_bench::recovery::{run_until_ready_then_sigkill, READY};
use contextra_ports::StorageEngine;
use contextra_store::{LsmConfig, LsmStorage};
use contextra_testkit::bench_support::{bench_data_dir, require_real_fsync_in};
use contextra_types::TxId;
use redb::{Database, TableDefinition};

const TABLE: TableDefinition<&[u8], &[u8]> = TableDefinition::new("recovery");
const BATCH: u64 = 5_000;
const VALUE: [u8; 100] = [0x5a; 100];
const ENGINES: [&str; 2] = ["contextra", "redb"];

fn key(n: u64) -> String {
    format!("k{n:012}")
}

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

async fn open_contextra(dir: &Path) -> Result<LsmStorage, String> {
    LsmStorage::new(LsmConfig {
        path: dir.to_path_buf(),
        max_ram_mb: 256,
        ..Default::default()
    })
    .await
    .map_err(text)
}

/// Schreibt, meldet Bereitschaft und wartet auf den Abschuss. Endet `stdin`, ist der
/// Elternprozess weg; dann Fehler, ohne `close()`.
fn announce_and_wait() -> Result<(), String> {
    let mut out = std::io::stdout();
    writeln!(out, "{READY}")
        .and_then(|()| out.flush())
        .map_err(text)?;
    let mut sink = Vec::new();
    std::io::stdin().read_to_end(&mut sink).map_err(text)?;
    Err("Elternprozess beendet".into())
}

fn worker(engine: &str, dir: &Path, keys: u64) -> Result<(), String> {
    let runtime = tokio::runtime::Runtime::new().map_err(text)?;
    match engine {
        "contextra" => runtime.block_on(async {
            let db = open_contextra(dir).await?;
            for n in 0..keys {
                let tx = TxId(n / BATCH + 1);
                db.put(tx, key(n).as_bytes(), &VALUE).await.map_err(text)?;
                if (n + 1) % BATCH == 0 || n + 1 == keys {
                    db.commit(tx).await.map_err(text)?;
                }
            }
            announce_and_wait()
        }),
        "redb" => {
            let db = Database::create(dir.join("redb.db")).map_err(text)?;
            for first in (0..keys).step_by(usize::try_from(BATCH).map_err(text)?) {
                let tx = db.begin_write().map_err(text)?;
                {
                    let mut table = tx.open_table(TABLE).map_err(text)?;
                    for n in first..keys.min(first + BATCH) {
                        table
                            .insert(key(n).as_bytes(), VALUE.as_slice())
                            .map_err(text)?;
                    }
                }
                tx.commit().map_err(text)?;
            }
            announce_and_wait()
        }
        other => Err(format!("unbekannte Engine: {other}")),
    }
}

/// Öffnet nach dem Abschuss, misst die Zeit und prüft danach jeden Schlüssel.
fn reopen_ms(engine: &str, dir: &Path, keys: u64) -> Result<f64, String> {
    let runtime = tokio::runtime::Runtime::new().map_err(text)?;
    let missing = |n: u64| format!("{engine}: quittierter Schlüssel {} fehlt", key(n));
    #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
    let start = Instant::now();
    if engine == "redb" {
        let db = Database::open(dir.join("redb.db")).map_err(text)?;
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        let tx = db.begin_read().map_err(text)?;
        let table = tx.open_table(TABLE).map_err(text)?;
        for n in 0..keys {
            if table.get(key(n).as_bytes()).map_err(text)?.is_none() {
                return Err(missing(n));
            }
        }
        return Ok(ms);
    }
    runtime.block_on(async {
        let db = open_contextra(dir).await?;
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        for n in 0..keys {
            if db.get(key(n).as_bytes()).await.map_err(text)?.is_none() {
                return Err(missing(n));
            }
        }
        db.close().await.map_err(text)?;
        Ok(ms)
    })
}

fn option(args: &[String], name: &str, default: u64) -> Result<u64, String> {
    let Some(at) = args.iter().position(|a| a == name) else {
        return Ok(default);
    };
    let value = args
        .get(at + 1)
        .ok_or_else(|| format!("{name}: Wert fehlt"))?;
    value.parse().map_err(|e| format!("{name} {value}: {e}"))
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    if let [_, mode, engine, dir, keys] = args.as_slice() {
        if mode == "worker" {
            return worker(engine, Path::new(dir), keys.parse().map_err(text)?);
        }
    }
    let full = args.iter().any(|a| a == "--bench");
    let keys = option(&args, "--keys", if full { 1_000_000 } else { 2_000 })?;
    let repeats = option(&args, "--repeats", if full { 5 } else { 1 })?;
    let base = bench_data_dir().map_err(text)?;
    std::fs::create_dir_all(&base).map_err(text)?;
    require_real_fsync_in(&base).map_err(text)?;
    let exe = std::env::current_exe().map_err(text)?;
    for engine in ENGINES {
        for rep in 0..repeats {
            let dir = tempfile::TempDir::new_in(&base).map_err(text)?;
            run_until_ready_then_sigkill(
                Command::new(&exe)
                    .args(["worker", engine])
                    .arg(dir.path())
                    .arg(keys.to_string()),
            )?;
            drop_page_cache_dir(dir.path())?;
            let ms = reopen_ms(engine, dir.path(), keys)?;
            println!(
                "{{\"engine\":\"{engine}\",\"keys\":{keys},\"rep\":{rep},\"reopen_ms\":{ms:.3}}}"
            );
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("recovery_sigkill: {e}");
            ExitCode::FAILURE
        }
    }
}
