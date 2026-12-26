// STAND: 2026-11-08T00:00:00Z
// ZWECK: Criterion benchmarks for contextra-sys low-level OS primitives (SPEC §10.1 / B8)
// INVARIANTEN: Zero panic; reliable benchmarking of flush and read operations.

//! # Benchmark-Suite: `sys_bench`
//!
//! Misst Durchsatz und Latenz zentraler Betriebssystem-Primitive aus `contextra-sys`:
//! - **Dauerhaftes Schreiben** (Gruppe `durability`): `write_all_durable` (mit `fdatasync`).
//! - **`O_DIRECT` gegen gepuffert** (Gruppe `direct_io_m5`).

#![allow(clippy::unwrap_used)]
#![allow(clippy::expect_used)]
#![allow(clippy::indexing_slicing)]

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::fs::{File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};

use contextra_sys::write_all_durable;
#[cfg(unix)]
use contextra_sys::{
    fadvise_dontneed, open_direct_readonly, pread_aligned, pread_aligned_slice, AlignedBuffer,
    IO_ALIGN,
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

    let mut write_file = OpenOptions::new()
        .write(true)
        .open(&file_path)
        .expect("open write file");

    let chunk = vec![0xBBu8; 4096];
    group.bench_function("write_all_durable_4k", |b| {
        b.iter(|| {
            write_file
                .seek(SeekFrom::Start(0))
                .expect("seek before write");
            write_all_durable(black_box(&mut write_file), black_box(&chunk))
                .expect("write all durable");
        })
    });

    group.finish();
}

/// M5 (`D-196`, `B-1064`, `SPEC §5.7`): `O_DIRECT` (4-KiB-ausgerichtetes `pread_aligned`)
/// gegen gepuffertes `read_at`. Die Datei wird einmal vor der Messung mit `POSIX_FADV_DONTNEED`
/// verdrängt; die Schleife liest dieselben 30 Seiten wieder, `buffered_*` misst also den warmen
/// Seitencache (Kaltvergleich: `B-1064`).
fn bench_direct_io_vs_buffered(c: &mut Criterion) {
    // Der Vergleich braucht `read_at` und `O_DIRECT`; anderswo gibt es nichts zu messen.
    #[cfg(not(unix))]
    let _ = c;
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
            fadvise_dontneed(&f, 0, FILE_BYTES as u64).expect("fadvise DONTNEED");
        }

        // Deterministische Pseudo-Zufalls-Offsets (30 Records für Top-3k-Nachbewertung)
        let offsets: Vec<u64> = (0..30usize)
            .map(|i| (((i * 37 + 13) % PAGES) * IO_ALIGN) as u64)
            .collect();

        let mut group = c.benchmark_group("direct_io_m5");

        // 1. Gepuffert
        let buf_file = File::open(&file_path).expect("open buffered file");
        let mut heap_buf = vec![0u8; IO_ALIGN];

        group.bench_function("buffered_point_read_4k", |b| {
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

        group.bench_function("buffered_rerank_30x4k", |b| {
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

        // Lesepfad versiegelter SSTables (`B-217`): je Block ein neuer Puffer und ein Lesen.
        const BLOCK: usize = 16 * IO_ALIGN;
        group.bench_function("aligned_alloc_zeroed_64k", |b| {
            b.iter(|| AlignedBuffer::new_zeroed(black_box(BLOCK)).expect("aligned 64k buffer"))
        });

        // 2. O_DIRECT + AlignedBuffer (nur wenn das Dateisystem O_DIRECT unterstützt)
        let direct = open_direct_readonly(&file_path);
        if let Err(e) = &direct {
            eprintln!("direct_io_m5: O_DIRECT nicht verfügbar, o_direct_* nicht gemessen: {e}");
        }
        if let Ok(direct_file) = direct {
            group.bench_function("o_direct_alloc_slice_read_64k", |b| {
                b.iter(|| {
                    let mut block = AlignedBuffer::new_zeroed(BLOCK).expect("aligned 64k buffer");
                    let n = pread_aligned_slice(&direct_file, 0, &mut block, 0, BLOCK)
                        .expect("o_direct pread_aligned_slice");
                    assert_eq!(n, BLOCK);
                    black_box(block[0]);
                })
            });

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
    bench_direct_io_vs_buffered
);
criterion_main!(benches);
