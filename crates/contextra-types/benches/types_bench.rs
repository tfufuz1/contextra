//! Benchmarks der `contextra-types`-Operationen, die auf Lese- und Schreibpfaden liegen.
//!
//! Jede Messung ruft produktiven Code mit durch `black_box` verdeckten Eingaben auf.

use contextra_types::{
    open_crc, seal_crc, ByteReader, ByteWriter, CodecFault, DetMap, DistanceMetric, DocId,
    Embedding, EraseTarget, FilterExpr, SeqBitTombstone, TenantId, TenantRef, TokenBudget,
    TombstoneSemanticsCheck,
};
use criterion::{black_box, criterion_group, criterion_main, BatchSize, Criterion};
use serde_json::json;

fn bench_tombstone(c: &mut Criterion) {
    c.bench_function("tombstone/make", |b| {
        b.iter(|| SeqBitTombstone::make_tombstone(black_box(0x1234_5678)))
    });
    c.bench_function("tombstone/check", |b| {
        b.iter(|| SeqBitTombstone::is_tombstone(black_box(1u64 << 63 | 7), black_box(0)))
    });
}

fn bench_ids(c: &mut Criterion) {
    c.bench_function("ids/doc_id_from_key", |b| {
        b.iter(|| DocId::from_key(black_box("tenant/collection/document-000042")))
    });
    c.bench_function("ids/tenant_ref_try_new_64b", |b| {
        b.iter_batched(
            || vec![0x61u8; 64],
            |bytes| TenantRef::try_new(black_box(bytes)),
            BatchSize::SmallInput,
        )
    });
}

fn bench_filter(c: &mut Criterion) {
    let metadata = json!({"category": "report", "year": 2026, "archived": false});
    let expr = FilterExpr::And(
        Box::new(FilterExpr::Eq {
            field: "category".to_string(),
            value: json!("report"),
        }),
        Box::new(FilterExpr::Not(Box::new(FilterExpr::Gt {
            field: "year".to_string(),
            value: json!(2030),
        }))),
    );
    c.bench_function("filter/and_eq_not_gt", |b| {
        b.iter(|| black_box(&expr).evaluate(black_box(&metadata)))
    });
}

fn bench_budget(c: &mut Criterion) {
    c.bench_function("budget/consume_then_available", |b| {
        b.iter_batched(
            || TokenBudget::new(200_000, 4_096),
            |budget| {
                budget.consume(black_box(128));
                let left = budget.available();
                (budget, left)
            },
            BatchSize::SmallInput,
        )
    });
    let budget = TokenBudget::new(200_000, 4_096);
    // Ohne `settle` erstattet `Drop` sofort: ein voller Reservierungszyklus je Durchlauf.
    c.bench_function("budget/reserve_and_refund", |b| {
        b.iter(|| budget.reserve(black_box(128)).map(drop))
    });
}

/// Skalare Referenz der Distanz (die SIMD-Kerne misst `contextra-simd`) bei 768 Dimensionen.
fn bench_vector(c: &mut Criterion) {
    let a: Vec<f32> = (0..768u16).map(|i| f32::from(i) * 0.001).collect();
    let b: Vec<f32> = a.iter().rev().copied().collect();
    for (name, metric) in [
        ("vector/cosine_768", DistanceMetric::Cosine),
        ("vector/euclidean_768", DistanceMetric::Euclidean),
        ("vector/dot_768", DistanceMetric::DotProduct),
    ] {
        c.bench_function(name, |bench| {
            bench.iter(|| metric.compute(black_box(&a), black_box(&b)))
        });
    }
    let embedding = Embedding::new(a);
    c.bench_function("vector/normalize_768", |bench| {
        bench.iter(|| black_box(&embedding).normalize())
    });
}

fn bench_det_map(c: &mut Criterion) {
    let map: DetMap<u64, u64> = (0..1_024).map(|i| (i, i)).collect();
    c.bench_function("det/map_get_u64", |b| {
        b.iter(|| black_box(&map).get(&black_box(513)).copied())
    });
}

fn bench_erasure(c: &mut Criterion) {
    let target = EraseTarget::Tenant {
        tenant: TenantId::SYSTEM,
    };
    let key = [7u8; 32];
    c.bench_function("erasure/target_hash", |b| {
        b.iter(|| black_box(&target).target_hash(black_box(&key)))
    });
}

/// Codec (Schritt 7): typischer Datensatz aus Feldern fester Breite, Text und Blob,
/// geschrieben und gerahmt bzw. geprüft und gelesen. Nur Messung, kein Gate (D-117).
fn write_record(blob: &[u8]) -> Result<Vec<u8>, CodecFault> {
    let mut w = ByteWriter::with_capacity(512);
    w.u64_le(42);
    w.u32_le(7);
    w.str_u16("tenant/collection/doc-key")?;
    w.bytes_u32(blob)?;
    Ok(seal_crc(&w.into_vec()))
}

fn read_record(framed: &[u8]) -> Result<(u64, u32, usize, usize), CodecFault> {
    let mut r = ByteReader::new(open_crc(framed)?);
    Ok((
        r.u64_le()?,
        r.u32_le()?,
        r.str_u16()?.len(),
        r.bytes_u32()?.len(),
    ))
}

fn bench_codec(c: &mut Criterion) {
    let blob = vec![0xabu8; 256];
    c.bench_function("codec_write_seal", |b| {
        b.iter(|| write_record(black_box(&blob)))
    });
    let framed = match write_record(&blob) {
        Ok(framed) => framed,
        Err(fault) => {
            eprintln!("codec_open_read übersprungen: Datensatz nicht schreibbar ({fault})");
            return;
        }
    };
    c.bench_function("codec_open_read", |b| {
        b.iter(|| read_record(black_box(&framed)))
    });
}

criterion_group!(
    benches,
    bench_codec,
    bench_tombstone,
    bench_ids,
    bench_filter,
    bench_budget,
    bench_vector,
    bench_det_map,
    bench_erasure
);
criterion_main!(benches);
