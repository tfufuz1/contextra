//! Benchmarks der `contextra-types`-Operationen, die auf Lese- und Schreibpfaden liegen.
//!
//! Jede Messung ruft produktiven Code mit durch `black_box` verdeckten Eingaben auf.

use contextra_types::{
    DocId, FilterExpr, SeqBitTombstone, TenantRef, TokenBudget, TombstoneSemanticsCheck,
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
}

criterion_group!(
    benches,
    bench_tombstone,
    bench_ids,
    bench_filter,
    bench_budget
);
criterion_main!(benches);
