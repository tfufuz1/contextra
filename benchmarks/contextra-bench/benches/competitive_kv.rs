#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::disallowed_methods
)] // Bench-Harness: misst Wandzeit, bricht bei Fehlern ab
use std::ops::Bound;
use std::path::Path;
use std::time::{Duration, Instant};

use contextra_ports::StorageEngine;
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use redb::{Database as RedbDb, TableDefinition as RedbTableDefinition};
use tempfile::TempDir;
use tokio::runtime::Runtime;

/// Messmedium (B-1066): `BENCH_DATA_DIR` bzw. `target/bench-fsync-probe`, nie das tmpfs `/tmp`.
/// Bricht mit `INVALID` ab, wenn `fsync` dort nicht echt ist.
fn bench_temp_dir() -> TempDir {
    static BASE: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    let base = BASE.get_or_init(|| {
        let base = contextra_testkit::bench_support::bench_data_dir().expect("bench_data_dir");
        std::fs::create_dir_all(&base).expect("Messverzeichnis anlegen");
        contextra_testkit::bench_support::require_real_fsync_in(&base)
            .expect("INVALID: Messmedium ohne echtes fsync");
        eprintln!("Messmedium gültig: {}", base.display());
        base
    });
    TempDir::new_in(base).expect("TempDir im Messmedium")
}

const REDB_TABLE: RedbTableDefinition<&[u8], &[u8]> = RedbTableDefinition::new("competitive_kv");

// Matrix dataset sizes
const WRITE_KEY_COUNT: usize = 1_000_000;
const READ_KEY_COUNT: usize = 100_000;
const MIXED_OP_COUNT: usize = 10_000;
const MIXED_WRITE_BATCH_SIZE: usize = 50;
const SCAN_RANGE_LIMIT: usize = 10_000;
const TX_BATCH_SIZE: usize = 5_000;

/// Begrenzt `LsmConfig::max_ram_mb` fuer alle Contextra-Instanzen dieser Bench (WP-03).
/// `LsmConfig::default_max_ram_mb()` reserviert 25% des physischen RAM (SPEC §9.1, `D-55`);
/// auf dem 10-GiB-Messrechner sind das ~2,5 GiB je Instanz. Zusammen mit redb (mmap) und
/// den materialisierten KV-Datensaetzen loeste das unter `MemorySwapMax=0` Swap-Thrashing
/// aus (Referenzbefund: 8.589 Swap-Seiten, INVALID). Festes Budget je Contextra-Instanz,
/// unabhaengig vom Speicher des Messrechners; `WRITE_KEY_COUNT` bleibt unveraendert.
const BENCH_MAX_RAM_MB: u64 = 256;

#[derive(Clone)]
enum KvOp {
    Read(Vec<u8>),
    Write(Vec<u8>, Vec<u8>),
}

/// Generates a synthetic dataset of key-value pairs using a deterministic seed.
fn generate_kv_pairs(count: usize, seed: u64) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut pairs = Vec::with_capacity(count);
    for i in 0..count {
        let key = format!("key_{:08}", i).into_bytes();
        let mut val = Vec::with_capacity(100);
        val.extend_from_slice(format!("val_{:08}_", i).as_bytes());
        let padding: Vec<u8> = (0..80).map(|_| rng.gen::<u8>()).collect();
        val.extend_from_slice(&padding);
        pairs.push((key, val));
    }
    pairs
}

/// Generates random keys selected from an existing dataset.
fn generate_random_read_keys(
    dataset: &[(Vec<u8>, Vec<u8>)],
    count: usize,
    seed: u64,
) -> Vec<Vec<u8>> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut keys = Vec::with_capacity(count);
    let n = dataset.len();
    for _ in 0..count {
        let idx = rng.gen_range(0..n);
        keys.push(dataset[idx].0.clone());
    }
    keys
}

/// Generates a 50/50 mix of read and write operations.
fn generate_mixed_ops(dataset: &[(Vec<u8>, Vec<u8>)], count: usize, seed: u64) -> Vec<KvOp> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut ops = Vec::with_capacity(count);
    let n = dataset.len();
    for i in 0..count {
        if rng.gen_bool(0.5) {
            let idx = rng.gen_range(0..n);
            ops.push(KvOp::Read(dataset[idx].0.clone()));
        } else {
            let key = format!("mixed_key_{:08}", i).into_bytes();
            let val = format!("mixed_val_{:08}", i).into_bytes();
            ops.push(KvOp::Write(key, val));
        }
    }
    ops
}

async fn create_contextra_store(dir: &Path) -> LsmStorage {
    let config = LsmConfig {
        path: dir.to_path_buf(),
        max_ram_mb: BENCH_MAX_RAM_MB,
        ..Default::default()
    };
    LsmStorage::new(config)
        .await
        .expect("Failed to create Contextra LsmStorage")
}

/// Baut und befuellt eine Contextra-LSM-Instanz; Rueckgabe haelt `TempDir` und `LsmStorage`
/// zusammen, damit Aufrufer beide im selben Scope droppen koennen, bevor die zweite Engine
/// aufgebaut wird (WP-03: keine zwei parallel befuellten 1M-Instanzen).
async fn setup_populated_contextra(dataset: &[(Vec<u8>, Vec<u8>)]) -> (TempDir, LsmStorage) {
    let tmp = bench_temp_dir();
    let db = create_contextra_store(tmp.path()).await;
    populate_contextra(&db, dataset).await;
    (tmp, db)
}

/// Baut und befuellt eine redb-Instanz; siehe [`setup_populated_contextra`].
fn setup_populated_redb(dataset: &[(Vec<u8>, Vec<u8>)]) -> (TempDir, RedbDb) {
    let tmp = bench_temp_dir();
    let db = create_redb(tmp.path());
    populate_redb(&db, dataset);
    (tmp, db)
}

async fn populate_contextra(db: &LsmStorage, dataset: &[(Vec<u8>, Vec<u8>)]) {
    let mut tx_counter = 1u64;
    for chunk in dataset.chunks(TX_BATCH_SIZE) {
        let tx = TxId(tx_counter);
        tx_counter += 1;
        for (key, val) in chunk {
            db.put(tx, key, val)
                .await
                .expect("Contextra put failed during populate");
        }
        db.commit(tx)
            .await
            .expect("Contextra commit failed during populate");
    }
}

fn create_redb(dir: &Path) -> RedbDb {
    RedbDb::create(dir.join("redb.db")).expect("Failed to create redb database")
}

fn populate_redb(db: &RedbDb, dataset: &[(Vec<u8>, Vec<u8>)]) {
    for chunk in dataset.chunks(TX_BATCH_SIZE) {
        let write_txn = db.begin_write().expect("redb begin_write failed");
        {
            let mut table = write_txn
                .open_table(REDB_TABLE)
                .expect("redb open_table failed");
            for (k, v) in chunk {
                table
                    .insert(k.as_slice(), v.as_slice())
                    .expect("redb insert failed");
            }
        }
        write_txn.commit().expect("redb commit failed");
    }
}

// ---------------------------------------------------------------------------
// 3.a) Sequential Write 1M keys: put(tx, k, v) / insert(k, v)
// ---------------------------------------------------------------------------
fn bench_sequential_write_1m(c: &mut Criterion) {
    let rt = Runtime::new().expect("Tokio runtime creation failed");
    let mut group = c.benchmark_group("a_sequential_write_1m");
    group.sample_size(10);
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(2));
    group.throughput(Throughput::Elements(WRITE_KEY_COUNT as u64));

    let dataset = generate_kv_pairs(WRITE_KEY_COUNT, 42);

    // Contextra-LSM
    group.bench_function(BenchmarkId::new("Contextra-LSM", WRITE_KEY_COUNT), |b| {
        b.to_async(&rt).iter_custom(|iters| {
            let dataset = &dataset;
            async move {
                let mut total_duration = Duration::ZERO;
                for i in 0..iters {
                    let tmp = bench_temp_dir();
                    let db = create_contextra_store(tmp.path()).await;
                    let start = Instant::now();
                    let mut tx_counter = i * 1_000_000 + 1;
                    for chunk in dataset.chunks(TX_BATCH_SIZE) {
                        let tx = TxId(tx_counter);
                        tx_counter += 1;
                        for (k, v) in chunk {
                            db.put(tx, k, v).await.expect("Contextra put failed");
                        }
                        db.commit(tx).await.expect("Contextra commit failed");
                    }
                    total_duration += start.elapsed();
                    db.close().await.expect("Contextra close failed");
                }
                total_duration
            }
        });
    });

    // redb
    group.bench_function(BenchmarkId::new("redb", WRITE_KEY_COUNT), |b| {
        b.iter_custom(|iters| {
            let mut total_duration = Duration::ZERO;
            for _ in 0..iters {
                let tmp = bench_temp_dir();
                let db = create_redb(tmp.path());
                let start = Instant::now();
                for chunk in dataset.chunks(TX_BATCH_SIZE) {
                    let write_txn = db.begin_write().expect("redb begin_write failed");
                    {
                        let mut table = write_txn
                            .open_table(REDB_TABLE)
                            .expect("redb open_table failed");
                        for (k, v) in chunk {
                            table
                                .insert(k.as_slice(), v.as_slice())
                                .expect("redb insert failed");
                        }
                    }
                    write_txn.commit().expect("redb commit failed");
                }
                total_duration += start.elapsed();
                black_box(db);
            }
            total_duration
        });
    });

    group.finish();
}

// ---------------------------------------------------------------------------
// 3.b) Random Read 100k keys: get(&k) / get(&k)
// ---------------------------------------------------------------------------
fn bench_random_read_100k(c: &mut Criterion) {
    let rt = Runtime::new().expect("Tokio runtime creation failed");
    let mut group = c.benchmark_group("b_random_read_100k");
    group.sample_size(10);
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(2));
    group.throughput(Throughput::Elements(READ_KEY_COUNT as u64));

    let dataset = generate_kv_pairs(WRITE_KEY_COUNT, 42);
    let read_keys = generate_random_read_keys(&dataset, READ_KEY_COUNT, 99);

    // Contextra-LSM: eigener Scope, damit db_ctx/tmp_ctx freigegeben sind, bevor redb
    // (zweite 1M-Instanz) aufgebaut wird (WP-03, Referenzbefund 8.589 Swap-Seiten).
    {
        let (tmp_ctx, db_ctx) = rt.block_on(setup_populated_contextra(&dataset));
        group.bench_function(BenchmarkId::new("Contextra-LSM", READ_KEY_COUNT), |b| {
            b.to_async(&rt).iter(|| async {
                for k in &read_keys {
                    let res = db_ctx.get(k).await.expect("Contextra get failed");
                    black_box(res);
                }
            });
        });
        drop(db_ctx);
        drop(tmp_ctx);
    }

    // redb: erst jetzt aufbauen, Contextra-Instanz ist bereits freigegeben.
    {
        let (tmp_redb, db_redb) = setup_populated_redb(&dataset);
        group.bench_function(BenchmarkId::new("redb", READ_KEY_COUNT), |b| {
            b.iter(|| {
                let read_txn = db_redb.begin_read().expect("redb begin_read failed");
                let table = read_txn
                    .open_table(REDB_TABLE)
                    .expect("redb open_table failed");
                for k in &read_keys {
                    let res = table.get(k.as_slice()).expect("redb get failed");
                    black_box(res);
                }
            });
        });
        drop(db_redb);
        drop(tmp_redb);
    }

    group.finish();
}

// ---------------------------------------------------------------------------
// 3.c) Mixed 50/50 Read/Write, interleaved (gleichwertige Batch-Commits)
// ---------------------------------------------------------------------------
fn bench_mixed_50_50(c: &mut Criterion) {
    let rt = Runtime::new().expect("Tokio runtime creation failed");
    let mut group = c.benchmark_group("c_mixed_50_50_10k");
    group.sample_size(10);
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(2));
    group.throughput(Throughput::Elements(MIXED_OP_COUNT as u64));

    let base_dataset = generate_kv_pairs(100_000, 42);
    let ops = generate_mixed_ops(&base_dataset, MIXED_OP_COUNT, 123);

    // Contextra-LSM
    group.bench_function(BenchmarkId::new("Contextra-LSM", MIXED_OP_COUNT), |b| {
        b.to_async(&rt).iter_custom(|iters| {
            let base_dataset = &base_dataset;
            let ops = &ops;
            async move {
                let mut total_duration = Duration::ZERO;
                for iter in 0..iters {
                    let tmp = bench_temp_dir();
                    let db = create_contextra_store(tmp.path()).await;
                    populate_contextra(&db, base_dataset).await;

                    let start = Instant::now();
                    let mut tx_seq = iter * (ops.len() as u64) + 10_000;
                    let mut pending_tx: Option<TxId> = None;
                    let mut pending_writes = 0usize;
                    for op in ops {
                        match op {
                            KvOp::Read(k) => {
                                let res = db.get(k).await.expect("Contextra get failed");
                                black_box(res);
                            }
                            KvOp::Write(k, v) => {
                                let tx = *pending_tx.get_or_insert_with(|| {
                                    tx_seq += 1;
                                    TxId(tx_seq)
                                });
                                db.put(tx, k, v).await.expect("Contextra put failed");
                                pending_writes += 1;
                                if pending_writes >= MIXED_WRITE_BATCH_SIZE {
                                    db.commit(tx).await.expect("Contextra commit failed");
                                    pending_tx = None;
                                    pending_writes = 0;
                                }
                            }
                        }
                    }
                    if let Some(tx) = pending_tx {
                        db.commit(tx).await.expect("Contextra final commit failed");
                    }
                    total_duration += start.elapsed();
                    db.close().await.expect("Contextra close failed");
                }
                total_duration
            }
        });
    });

    // redb
    group.bench_function(BenchmarkId::new("redb", MIXED_OP_COUNT), |b| {
        b.iter_custom(|iters| {
            let mut total_duration = Duration::ZERO;
            for _ in 0..iters {
                let tmp = bench_temp_dir();
                let db = create_redb(tmp.path());
                populate_redb(&db, &base_dataset);

                let start = Instant::now();
                let mut write_batch: Vec<(&[u8], &[u8])> =
                    Vec::with_capacity(MIXED_WRITE_BATCH_SIZE);
                for op in &ops {
                    match op {
                        KvOp::Read(k) => {
                            let read_txn = db.begin_read().expect("redb begin_read failed");
                            let table = read_txn
                                .open_table(REDB_TABLE)
                                .expect("redb open_table failed");
                            let res = table.get(k.as_slice()).expect("redb get failed");
                            black_box(res);
                        }
                        KvOp::Write(k, v) => {
                            write_batch.push((k.as_slice(), v.as_slice()));
                            if write_batch.len() >= MIXED_WRITE_BATCH_SIZE {
                                let write_txn = db.begin_write().expect("redb begin_write failed");
                                {
                                    let mut table = write_txn
                                        .open_table(REDB_TABLE)
                                        .expect("redb open_table failed");
                                    for (bk, bv) in write_batch.drain(..) {
                                        table.insert(bk, bv).expect("redb insert failed");
                                    }
                                }
                                write_txn.commit().expect("redb commit failed");
                            }
                        }
                    }
                }
                if !write_batch.is_empty() {
                    let write_txn = db.begin_write().expect("redb begin_write failed");
                    {
                        let mut table = write_txn
                            .open_table(REDB_TABLE)
                            .expect("redb open_table failed");
                        for (bk, bv) in write_batch.drain(..) {
                            table.insert(bk, bv).expect("redb insert failed");
                        }
                    }
                    write_txn.commit().expect("redb commit failed");
                }
                total_duration += start.elapsed();
                black_box(db);
            }
            total_duration
        });
    });

    group.finish();
}

// ---------------------------------------------------------------------------
// 3.d) Scan 10k-Range
// ---------------------------------------------------------------------------
fn bench_scan_10k_range(c: &mut Criterion) {
    let rt = Runtime::new().expect("Tokio runtime creation failed");
    let mut group = c.benchmark_group("d_scan_10k_range");
    group.sample_size(10);
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(2));
    group.throughput(Throughput::Elements(SCAN_RANGE_LIMIT as u64));

    let dataset = generate_kv_pairs(100_000, 42);
    let start_key = format!("key_{:08}", 10_000).into_bytes();
    let end_key = format!("key_{:08}", 20_000).into_bytes();

    // Contextra-LSM: eigener Scope, damit db_ctx/tmp_ctx freigegeben sind, bevor redb
    // aufgebaut wird (WP-03, keine zwei parallel befuellten Instanzen).
    {
        let (tmp_ctx, db_ctx) = rt.block_on(setup_populated_contextra(&dataset));
        group.bench_function(BenchmarkId::new("Contextra-LSM", SCAN_RANGE_LIMIT), |b| {
            b.to_async(&rt).iter(|| async {
                let res = db_ctx
                    .scan(
                        Bound::Included(start_key.as_slice()),
                        Bound::Excluded(end_key.as_slice()),
                        Some(SCAN_RANGE_LIMIT),
                    )
                    .await
                    .expect("Contextra scan failed");
                black_box(res);
            });
        });
        drop(db_ctx);
        drop(tmp_ctx);
    }

    // redb: erst jetzt aufbauen, Contextra-Instanz ist bereits freigegeben.
    {
        let (tmp_redb, db_redb) = setup_populated_redb(&dataset);

        // redb (geliehene Slices ohne Kopie — ungleiche Arbeit zu Contextra::scan)
        group.bench_function(BenchmarkId::new("redb_borrowed", SCAN_RANGE_LIMIT), |b| {
            b.iter(|| {
                let read_txn = db_redb.begin_read().expect("redb begin_read failed");
                let table = read_txn
                    .open_table(REDB_TABLE)
                    .expect("redb open_table failed");
                let range = table
                    .range(start_key.as_slice()..end_key.as_slice())
                    .expect("redb range scan failed");
                let mut count = 0;
                for item in range.take(SCAN_RANGE_LIMIT) {
                    let pair = item.expect("redb row decode failed");
                    black_box(pair);
                    count += 1;
                }
                black_box(count);
            });
        });

        // redb (kopierte Paare — gleiche Arbeit wie Contextra::scan, B-1067)
        group.bench_function(BenchmarkId::new("redb_copied", SCAN_RANGE_LIMIT), |b| {
            b.iter(|| {
                let read_txn = db_redb.begin_read().expect("redb begin_read failed");
                let table = read_txn
                    .open_table(REDB_TABLE)
                    .expect("redb open_table failed");
                let range = table
                    .range(start_key.as_slice()..end_key.as_slice())
                    .expect("redb range scan failed");
                let mut out = Vec::with_capacity(SCAN_RANGE_LIMIT);
                for item in range.take(SCAN_RANGE_LIMIT) {
                    let (k, v) = item.expect("redb row decode failed");
                    out.push((k.value().to_vec(), v.value().to_vec()));
                }
                black_box(out);
            });
        });

        drop(db_redb);
        drop(tmp_redb);
    }

    group.finish();
}

const TARGET_FD_LIMIT: u64 = 65_536;

/// Ensures the file descriptor limit (RLIMIT_NOFILE) is at least `min_fds`.
/// If the soft limit is lower, it attempts to raise it up to `min_fds` or the hard limit.
/// Returns `true` if the soft limit is at least `min_fds`, or `false` otherwise.
fn ensure_fd_limit(min_fds: u64) -> bool {
    contextra_sys::ensure_fd_limit(min_fds)
}

// ---------------------------------------------------------------------------
// 3.e) Recovery-Zeit nach 1M Writes: Drop/Close und neu öffnen
// ---------------------------------------------------------------------------
fn bench_recovery_time_1m(c: &mut Criterion) {
    if !ensure_fd_limit(TARGET_FD_LIMIT) {
        eprintln!(
            "[WARN] Skipping bench_recovery_time_1m benchmark group due to insufficient FD limits."
        );
        return;
    }

    let rt = Runtime::new().expect("Tokio runtime creation failed");
    let mut group = c.benchmark_group("e_recovery_time_1m");
    group.sample_size(10);
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(2));
    group.throughput(Throughput::Elements(WRITE_KEY_COUNT as u64));

    let dataset = generate_kv_pairs(WRITE_KEY_COUNT, 42);

    // Pre-create and populate persisted data directories
    let tmp_ctx = bench_temp_dir();
    let ctx_path = tmp_ctx.path().to_path_buf();
    rt.block_on(async {
        let db = create_contextra_store(&ctx_path).await;
        populate_contextra(&db, &dataset).await;
        if let Err(e) = db.close().await {
            eprintln!("[WARN] Contextra close failed during recovery prep: {e}");
        }
    });

    let tmp_ctx_unclean = bench_temp_dir();
    let ctx_unclean_path = tmp_ctx_unclean.path().to_path_buf();
    rt.block_on(async {
        let db = create_contextra_store(&ctx_unclean_path).await;
        populate_contextra(&db, &dataset).await;
        // B-1067: bewusst ohne close() beenden, damit der ungespuelte WAL-Rest
        // beim naechsten Oeffnen voll nachgespielt wird (analog Absturz).
        drop(db);
    });

    let tmp_redb = bench_temp_dir();
    let redb_db_path = tmp_redb.path().join("redb.db");
    {
        let db = RedbDb::create(&redb_db_path).expect("Failed to create redb database");
        populate_redb(&db, &dataset);
    }
    // Dataset (1M KV-Paare) wird nur zum Befuellen gebraucht; danach lesen die
    // Recovery-Laeufe ausschliesslich vom Messmedium (WP-03, Referenzbefund Swap-Thrashing).
    drop(dataset);

    // Contextra-LSM Recovery (nach sauberem close())
    group.bench_function(
        BenchmarkId::new("Contextra-LSM_clean_close", WRITE_KEY_COUNT),
        |b| {
            b.to_async(&rt).iter_custom(|iters| {
                let ctx_path = &ctx_path;
                async move {
                    let mut total_duration = Duration::ZERO;
                    for _ in 0..iters {
                        let config = LsmConfig {
                            path: ctx_path.clone(),
                            max_ram_mb: BENCH_MAX_RAM_MB,
                            ..Default::default()
                        };
                        let start = Instant::now();
                        let db = LsmStorage::new(config)
                            .await
                            .expect("Contextra recovery failed");
                        total_duration += start.elapsed();
                        db.close().await.expect("Contextra close failed");
                    }
                    total_duration
                }
            });
        },
    );

    // Contextra-LSM Recovery (ohne close() — ungespuelter WAL-Rest, B-1067)
    group.bench_function(
        BenchmarkId::new("Contextra-LSM_unclean_wal_rest", WRITE_KEY_COUNT),
        |b| {
            b.to_async(&rt).iter_custom(|iters| {
                let ctx_unclean_path = &ctx_unclean_path;
                async move {
                    let mut total_duration = Duration::ZERO;
                    for _ in 0..iters {
                        let config = LsmConfig {
                            path: ctx_unclean_path.clone(),
                            max_ram_mb: BENCH_MAX_RAM_MB,
                            ..Default::default()
                        };
                        let start = Instant::now();
                        let db = LsmStorage::new(config)
                            .await
                            .expect("Contextra unclean recovery failed");
                        total_duration += start.elapsed();
                        // Bewusst ohne close() droppen, damit der WAL-Zustand erhalten bleibt.
                        drop(db);
                    }
                    total_duration
                }
            });
        },
    );

    // redb Recovery
    group.bench_function(BenchmarkId::new("redb", WRITE_KEY_COUNT), |b| {
        b.iter_custom(|iters| {
            let mut total_duration = Duration::ZERO;
            for _ in 0..iters {
                let start = Instant::now();
                let db = RedbDb::open(&redb_db_path).expect("redb recovery failed");
                total_duration += start.elapsed();
                drop(db);
            }
            total_duration
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_sequential_write_1m,
    bench_random_read_100k,
    bench_mixed_50_50,
    bench_scan_10k_range,
    bench_recovery_time_1m
);
criterion_main!(benches);
