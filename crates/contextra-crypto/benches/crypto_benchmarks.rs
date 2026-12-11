//! # Benchmark-Suite: Kryptographische Kernoperationen (`benches/crypto_benchmarks.rs`)
//!
//! Misst Durchsatz und Latenz von AES-256-GCM-SIV, HKDF-Schlüsselableitung und KV-Sharding.
// FILE-CONTEXT
// ZWECK: Criterion benchmark suite for contextra-crypto throughput and latency measurement.
// INVARIANTEN: Measures AES-256-GCM-SIV throughput at 1KB/64KB/1MB/16MB, HKDF derivation, HMAC throughput, and nonce overhead.
// STAND: TS:2026-08-30T19:50:00Z (SESSION: 20260830)

#![allow(clippy::unwrap_used, clippy::expect_used)]

use contextra_crypto::{ledger_mac, KdfParams, KeyManager, KeysHeader, SecretString};
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};

fn bench_aes_256_gcm_siv_encrypt(c: &mut Criterion) {
    let km = KeyManager::try_new("bench-passphrase", b"bench-salt-123456").unwrap();
    let mut group = c.benchmark_group("aes_256_gcm_siv_encrypt");

    for size in &[1024, 64 * 1024, 1024 * 1024, 16 * 1024 * 1024] {
        let payload = vec![0x42u8; *size];
        group.throughput(Throughput::Bytes(*size as u64));
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, _| {
            b.iter(|| km.encrypt_auto_nonce(black_box(&payload)).unwrap());
        });
    }
    group.finish();
}

fn bench_aes_256_gcm_siv_decrypt(c: &mut Criterion) {
    let km = KeyManager::try_new("bench-passphrase", b"bench-salt-123456").unwrap();
    let mut group = c.benchmark_group("aes_256_gcm_siv_decrypt");

    for size in &[1024, 64 * 1024, 1024 * 1024, 16 * 1024 * 1024] {
        let payload = vec![0x42u8; *size];
        let (ct, nonce) = km.encrypt_auto_nonce(&payload).unwrap();
        group.throughput(Throughput::Bytes(*size as u64));
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, _| {
            b.iter(|| {
                km.decrypt_auto_nonce(black_box(&ct), black_box(&nonce))
                    .unwrap()
            });
        });
    }
    group.finish();
}

fn bench_hkdf_derivation(c: &mut Criterion) {
    c.bench_function("hkdf_key_derivation_latency", |b| {
        b.iter(|| {
            KeyManager::try_new(
                black_box("user-provided-passphrase"),
                black_box(b"salt-for-hkdf-bench-123"),
            )
            .unwrap()
        });
    });
}

fn bench_hmac_integrity(c: &mut Criterion) {
    let key = [0x5Au8; 32];
    let record = vec![0x42u8; 256];
    c.bench_function("ledger_mac_hmac_sha256_256b", |b| {
        b.iter(|| ledger_mac(black_box(&key), black_box(&record)).unwrap());
    });
}

/// Ableitungszeit der Passphrase mit den Standardkosten (`D-63`): Gate ≤ 1 s auf R1.
fn argon2id_derive(c: &mut Criterion) {
    let hdr = KeysHeader {
        salt: vec![0x5a; 16],
        params: KdfParams::DEFAULT,
    };
    let mut group = c.benchmark_group("argon2id_derive");
    group.sample_size(10);
    group.bench_function("default_64mib_t3_p1", |b| {
        b.iter(|| {
            KeyManager::open(
                SecretString::new(black_box("bench-passphrase".to_owned())),
                black_box(&hdr),
            )
            .unwrap()
        });
    });
    group.finish();
}

criterion_group!(
    benches,
    argon2id_derive,
    bench_aes_256_gcm_siv_encrypt,
    bench_aes_256_gcm_siv_decrypt,
    bench_hkdf_derivation,
    bench_hmac_integrity
);
criterion_main!(benches);
