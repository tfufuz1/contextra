// STAND: 2026-11-08T00:00:00Z
// ZWECK: Criterion benchmarks for contextra-sys low-level OS primitives (SPEC §10.1 / B8)
// INVARIANTEN: Zero panic; reliable benchmarking of flush and mmap operations.

//! # Benchmark-Suite: `sys_bench`
//!
//! Misst Durchsatz und Latenz zentraler Betriebssystem-Primitive aus `contextra-sys`:
//! - **Durability Flushes:** `durable_flush_file`, `write_all_durable`, und `DurableFile`.
//! - **Memory-Mapping:** `mmap_readonly` und `SealedMap` Zugriffe.

#![allow(unsafe_code)]
#![allow(clippy::unwrap_used)]
#![allow(clippy::expect_used)]
#![allow(clippy::indexing_slicing)]

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::fs::{File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};

use contextra_sys::{
    durable_flush_file, mmap_readonly, write_all_durable, DurableFile, SealedFile,
};

fn validated_data_dir() -> std::path::PathBuf {
    static DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        // PA-37 / B-1066: Gate und Messung müssen dasselbe Medium nutzen. Auf tmpfs oder ohne
        // echten fsync bricht der Bench mit `INVALID` ab, statt Werte zu liefern.
        match contextra_testkit::bench_support::bench_data_dir().and_then(|dir| {
            contextra_testkit::bench_support::require_real_fsync_in(&dir).map(|()| dir)
        }) {
            Ok(dir) => dir,
            Err(e) => {
                let msg = e.to_string();
                if msg.starts_with("INVALID") {
                    eprintln!("{msg}");
                } else {
                    eprintln!("INVALID: {msg}");
                }
                // PA-37: Ungültiges Messmedium beendet den Lauf mit Code 2 (INVALID), statt
                // falsche Werte zu messen; Bench-Code, kein Produktionspfad.
                #[allow(clippy::exit)]
                std::process::exit(2);
            }
        }
    })
    .clone()
}

fn bench_durability_primitives(c: &mut Criterion) {
    let data_dir = validated_data_dir();
    let mut group = c.benchmark_group("durability");

    let temp_dir = tempfile::tempdir_in(&data_dir).expect("tempdir im validierten Medium");
    let file_path = temp_dir.path().join("bench_durability.bin");

    // Pre-create file
    {
        let mut f = File::create(&file_path).expect("create file");
        let dummy = vec![0xAAu8; 64 * 1024];
        f.write_all(&dummy).expect("write dummy");
        f.sync_all().expect("sync");
    }

    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&file_path)
        .expect("open file");

    group.bench_function("durable_flush_file_no_meta", |b| {
        b.iter(|| {
            file.seek(SeekFrom::Start(0)).expect("seek before flush");
            file.write_all(&[0x5A; 4096])
                .expect("dirty file before flush");
            durable_flush_file(black_box(&file), false).expect("durable flush");
        })
    });

    group.bench_function("durable_flush_file_with_meta", |b| {
        b.iter(|| {
            file.seek(SeekFrom::Start(0)).expect("seek before flush");
            file.write_all(&[0xA5; 4096])
                .expect("dirty file before flush");
            durable_flush_file(black_box(&file), true).expect("durable flush meta");
        })
    });

    let mut write_file = OpenOptions::new()
        .write(true)
        .open(&file_path)
        .expect("open write file");

    let chunk = vec![0xBBu8; 4096];
    group.bench_function("write_all_durable_4k", |b| {
        b.iter(|| {
            write_all_durable(black_box(&mut write_file), black_box(&chunk))
                .expect("write all durable");
        })
    });

    let durable_path = temp_dir.path().join("bench_durable_file.bin");
    let durable_raw = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&durable_path)
        .expect("open durable file");
    let mut durable_file = DurableFile::new(durable_raw);

    let durable_chunk = vec![0xCCu8; 4096];
    group.bench_function("durable_file_sync_data", |b| {
        b.iter(|| {
            durable_file
                .write_all(black_box(&durable_chunk))
                .expect("dirty durable file before sync_data");
            durable_file.sync_data().expect("durable file sync data");
        })
    });

    group.finish();
}

fn bench_mmap_primitives(c: &mut Criterion) {
    let data_dir = validated_data_dir();
    let mut group = c.benchmark_group("mmap");

    let temp_dir = tempfile::tempdir_in(&data_dir).expect("tempdir im validierten Medium");
    let file_path = temp_dir.path().join("bench_mmap.bin");

    let data = vec![0x77u8; 64 * 1024];
    {
        let mut f = File::create(&file_path).expect("create file");
        f.write_all(&data).expect("write data");
        f.sync_all().expect("sync");
    }

    let file = File::open(&file_path).expect("open file");

    group.bench_function("mmap_readonly_map", |b| {
        b.iter(|| {
            let map = mmap_readonly(black_box(&file)).expect("mmap readonly");
            black_box(map.first().copied());
        })
    });

    let sealed_file = SealedFile::new_verified(file, data.len() as u64).expect("sealed file");
    group.bench_function("sealed_file_map_readonly", |b| {
        b.iter(|| {
            let sealed_map = sealed_file.map_readonly().expect("map readonly");
            black_box(sealed_map.first().copied());
        })
    });

    group.finish();
}

criterion_group!(benches, bench_durability_primitives, bench_mmap_primitives);
criterion_main!(benches);
