//! # Benchmark-Suite: Kryptographische Kernoperationen
//!
//! AES-256-GCM-SIV über den `KeyManager`, Record-Umschläge (heißer Pfad des Stores, mit
//! Commitment), Inhalts-Hash, Schlüsselableitungen und Argon2id mit den Standardkosten.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::num::NonZeroU32;

use contextra_crypto::{
    KdfParams, KeyManager, KeysHeader, RecordCipher, RecordContext, SecretString,
};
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

/// Ableitungszeit der Passphrase mit den Standardkosten (`D-63`): Gate ≤ 1 s auf R1.
fn argon2id_derive(c: &mut Criterion) {
    let hdr = KeysHeader {
        salt: vec![0x5a; 16],
        params: KdfParams::DEFAULT,
    };
    let mut group = c.benchmark_group("argon2id_derive");
    group.sample_size(10);
    group.bench_function("default_64mib_t3_p4", |b| {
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

/// Umschläge in den Größen eines Katalogeintrags, eines Chunks und eines großen Blocks.
/// `open_earlier_epoch` ist der Normalfall nach einem Neustart: Der Teilschlüssel wird je Lesen
/// neu abgeleitet.
fn bench_record_envelope(c: &mut Criterion) {
    let cipher = |boot_epoch| {
        RecordCipher::new(&[0x11; 32], [0x5a; 16], NonZeroU32::MIN, 1, boot_epoch).unwrap()
    };
    let writer = cipher(1);
    let later = cipher(2);
    let ctx = RecordContext {
        subject_id_hash: [0xab; 16],
        record_kind: 1,
        logical_key: b"tenant/collection/document",
    };
    let mut group = c.benchmark_group("record_envelope");
    for size in [128, 4 * 1024, 64 * 1024] {
        let payload = vec![0x42u8; size];
        let envelope = writer.seal(&ctx, &payload).unwrap();
        group.throughput(Throughput::Bytes(size as u64));
        group.bench_with_input(BenchmarkId::new("seal", size), &payload, |b, p| {
            b.iter(|| writer.seal(&ctx, black_box(p)).unwrap());
        });
        group.bench_with_input(BenchmarkId::new("open", size), &envelope, |b, e| {
            b.iter(|| writer.open(&ctx, black_box(e)).unwrap());
        });
        group.bench_with_input(
            BenchmarkId::new("open_earlier_epoch", size),
            &envelope,
            |b, e| {
                b.iter(|| later.open(&ctx, black_box(e)).unwrap());
            },
        );
        group.bench_with_input(BenchmarkId::new("content_hash", size), &payload, |b, p| {
            b.iter(|| writer.keyed_content_hash(&[black_box(p)]).unwrap());
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    argon2id_derive,
    bench_aes_256_gcm_siv_encrypt,
    bench_aes_256_gcm_siv_decrypt,
    bench_hkdf_derivation,
    bench_record_envelope
);
criterion_main!(benches);
