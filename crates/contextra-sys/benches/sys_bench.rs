// STAND: 2026-11-08T00:00:00Z
// ZWECK: Criterion benchmarks for contextra-sys low-level OS primitives (SPEC §10.1 / B8)
// INVARIANTEN: Zero panic; reliable benchmarking of flush and mmap operations.

//! # Benchmark-Suite: `sys_bench`
//!
//! Misst Durchsatz und Latenz zentraler Betriebssystem-Primitive aus `contextra-sys`:
//! - **Durability Flushes** (Gruppe `durability`): `durable_flush_file`, `write_all_durable`
//!   (mit `fdatasync`) und `DurableFile`.
//! - **Gepuffert, ohne Dauerhaftigkeit** (Gruppe `buffered`): `write_all_buffered_nosync`.
//! - **Memory-Mapping:** `mmap_readonly` und `SealedMap` Zugriffe.

#![allow(unsafe_code)]
#![allow(clippy::unwrap_used)]
#![allow(clippy::expect_used)]
#![allow(clippy::indexing_slicing)]

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::fs::{File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};

use contextra_sys::{
    durable_flush_file, fadvise_dontneed, fadvise_random, mmap_readonly, open_direct_readonly,
    pread_aligned, write_all_buffered_nosync, write_all_durable, AlignedBuffer, DurableFile,
    SealedFile, IO_ALIGN,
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
    // Nur dauerhafte Schreibwege; das Ziel ohne `fdatasync` liegt in der Gruppe `buffered` (F-03).
    group.bench_function("write_all_durable_4k", |b| {
        b.iter(|| {
            write_file
                .seek(SeekFrom::Start(0))
                .expect("seek before write");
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

/// Vergleichsziel ohne `fdatasync` (F-03): bewusst nicht in `durability/`, denn der Wert sagt
/// nichts über Dauerhaftigkeit. Gleiche Schreiblänge und gleiches Überschreiben ab Offset 0 wie
/// `durability/write_all_durable_4k`, damit die Datei über die Iterationen nicht wächst.
fn bench_buffered_write(c: &mut Criterion) {
    let data_dir = validated_data_dir();
    let mut group = c.benchmark_group("buffered");

    let temp_dir = tempfile::tempdir_in(&data_dir).expect("tempdir im validierten Medium");
    let mut write_file =
        File::create(temp_dir.path().join("bench_buffered.bin")).expect("create write file");
    let chunk = vec![0xBBu8; 4096];
    group.bench_function("write_all_buffered_nosync_4k", |b| {
        b.iter(|| {
            write_file
                .seek(SeekFrom::Start(0))
                .expect("seek before write");
            write_all_buffered_nosync(black_box(&mut write_file), black_box(&chunk))
                .expect("write all buffered");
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

/// M5 (`D-196`, `B-1064`, `SPEC §5.7`): `O_DIRECT` (4-KiB-ausgerichtetes `pread_aligned`)
/// gegen gepuffertes `read_at` mit `POSIX_FADV_RANDOM` / `POSIX_FADV_DONTNEED`.
fn bench_direct_io_vs_buffered(c: &mut Criterion) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;

        let data_dir = validated_data_dir();
        let temp_dir = tempfile::tempdir_in(&data_dir).expect("tempdir im validierten Medium");
        let file_path = temp_dir.path().join("bench_direct_io_4m.bin");

        // 4 MiB versiegelte Datei (1.024 × 4-KiB-Seiten) auf echtem Blockgerät
        const PAGES: usize = 1_024;
        const FILE_BYTES: usize = PAGES * IO_ALIGN;
        {
            let mut f = File::create(&file_path).expect("create 4 MiB direct_io file");
            let mut block = vec![0u8; IO_ALIGN];
            for p in 0..PAGES {
                block.fill(u8::try_from(p % 251).unwrap_or(0));
                f.write_all(&block).expect("write page");
            }
            f.sync_all().expect("sync 4 MiB file");
            let _ = fadvise_dontneed(&f, 0, FILE_BYTES as u64);
        }

        // Deterministische Pseudo-Zufalls-Offsets (30 Records für Top-3k-Nachbewertung)
        let offsets: Vec<u64> = (0..30usize)
            .map(|i| (((i * 37 + 13) % PAGES) * IO_ALIGN) as u64)
            .collect();

        let mut group = c.benchmark_group("direct_io_m5");

        // 1. Gepuffert + POSIX_FADV_RANDOM
        let buf_file = File::open(&file_path).expect("open buffered file");
        let _ = fadvise_random(&buf_file);
        let mut heap_buf = vec![0u8; IO_ALIGN];

        group.bench_function("buffered_fadvise_point_read_4k", |b| {
            let mut idx = 0usize;
            b.iter(|| {
                let off = offsets[idx % offsets.len()];
                idx = idx.wrapping_add(1);
                let n = buf_file
                    .read_at(&mut heap_buf, off)
                    .expect("buffered read_at");
                black_box(n);
                black_box(heap_buf[0]);
            })
        });

        group.bench_function("buffered_fadvise_rerank_30x4k", |b| {
            b.iter(|| {
                let mut sum = 0u64;
                for &off in &offsets {
                    let n = buf_file
                        .read_at(&mut heap_buf, off)
                        .expect("buffered read_at");
                    sum = sum.wrapping_add(n as u64 + u64::from(heap_buf[0]));
                }
                black_box(sum);
            })
        });

        // 2. O_DIRECT + AlignedBuffer (nur wenn das Dateisystem O_DIRECT unterstützt)
        if let Ok(direct_file) = open_direct_readonly(&file_path) {
            let mut aligned = AlignedBuffer::new_zeroed(IO_ALIGN).expect("aligned 4k buffer");

            group.bench_function("o_direct_point_read_4k", |b| {
                let mut idx = 0usize;
                b.iter(|| {
                    let off = offsets[idx % offsets.len()];
                    idx = idx.wrapping_add(1);
                    let n = pread_aligned(&direct_file, off, &mut aligned)
                        .expect("o_direct pread_aligned");
                    black_box(n);
                    black_box(aligned[0]);
                })
            });

            group.bench_function("o_direct_rerank_30x4k", |b| {
                b.iter(|| {
                    let mut sum = 0u64;
                    for &off in &offsets {
                        let n = pread_aligned(&direct_file, off, &mut aligned)
                            .expect("o_direct pread_aligned");
                        sum = sum.wrapping_add(n as u64 + u64::from(aligned[0]));
                    }
                    black_box(sum);
                })
            });
        }

        group.finish();
    }
}

criterion_group!(
    benches,
    bench_durability_primitives,
    bench_buffered_write,
    bench_mmap_primitives,
    bench_direct_io_vs_buffered
);
criterion_main!(benches);
