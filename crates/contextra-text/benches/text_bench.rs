#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use criterion::{black_box, criterion_group, criterion_main, Criterion};

criterion_group!(
    benches,
    bench_tail_search,
    bench_s4d_scale,
    bench_analyze,
    bench_tail_remove
);
criterion_main!(benches);

#[allow(clippy::disallowed_methods)] // Benchmark-Messung außerhalb des Produktpfads
fn bench_s4d_scale(c: &mut Criterion) {
    use contextra_text::tail::{SegmentPostings, TextTail, TextTailLimits};
    use contextra_text::{analyze, Analysis, AnalyzerConfig};
    use contextra_types::ChunkSlot;
    use std::time::Instant;

    let cfg = AnalyzerConfig::default();
    let mut out = Analysis::default();

    for &count in &[1_000u32, 10_000, 100_000] {
        let mut tail = TextTail::new(TextTailLimits::default());
        let mut latencies_ns = Vec::with_capacity(count as usize);
        for slot in 0..count {
            let text = match slot % 20 {
                0 => "Arbeitsvertrag Regelung Datenschutzrichtlinie Kündigungsfrist",
                1 => "Arbeitsvertrag Gehalt Urlaubsanspruch Probezeit",
                2 => "Datenschutzrichtlinie Verarbeitung Speicherung Auskunft",
                _ => "Allgemeiner Textabschnitt ohne besondere Suchbegriffe im Dokument",
            };
            analyze(text, &cfg, &mut out).unwrap();
            let t0 = Instant::now();
            tail.insert(ChunkSlot(slot), &out).unwrap();
            latencies_ns.push(t0.elapsed().as_nanos());
        }
        latencies_ns.sort_unstable();
        let p99 = latencies_ns
            .get(latencies_ns.len() * 99 / 100)
            .copied()
            .unwrap_or(0);
        let bytes_per_doc = tail.approx_bytes() as f64 / f64::from(count);
        eprintln!(
            "[S4d] N={count}: approx_bytes={}, bytes/doc={bytes_per_doc:.1}, insert_p99={p99} ns",
            tail.approx_bytes()
        );
    }

    // Neustart-Pfad: freeze + SegmentPostings::from_decoded für 20 000 Chunks.
    let mut tail_20k = TextTail::new(TextTailLimits::default());
    for slot in 0..20_000u32 {
        let text = "Arbeitsvertrag Regelung Datenschutzrichtlinie Kündigungsfrist Probezeit";
        analyze(text, &cfg, &mut out).unwrap();
        tail_20k.insert(ChunkSlot(slot), &out).unwrap();
    }
    let (postings, lengths) = tail_20k.freeze(|_| true);
    let t0 = Instant::now();
    let seg = SegmentPostings::from_decoded(&lengths, &postings).unwrap();
    let load_ms = t0.elapsed().as_secs_f64() * 1000.0;
    black_box(&seg);
    eprintln!("[S4d] SegmentPostings::from_decoded(20k): {load_ms:.2} ms");

    c.bench_function("segment_from_decoded_20k", |b| {
        b.iter(|| black_box(SegmentPostings::from_decoded(&lengths, &postings).unwrap()));
    });
}

fn bench_tail_search(c: &mut Criterion) {
    use contextra_text::tail::{TextTail, TextTailLimits};
    use contextra_text::{
        analyze, analyze_query, search, Analysis, AnalyzerConfig, Bm25Params, CorpusStats,
    };
    use contextra_types::ChunkSlot;
    use roaring::RoaringBitmap;

    let cfg = AnalyzerConfig::default();
    let mut tail = TextTail::new(TextTailLimits::default());
    let mut out = Analysis::default();
    let mut allowed = RoaringBitmap::new();
    for slot in 0..30_000u32 {
        let text = match slot % 20 {
            0 => "Arbeitsvertrag Regelung Datenschutzrichtlinie Kündigungsfrist",
            1 => "Arbeitsvertrag Gehalt Urlaubsanspruch Probezeit",
            2 => "Datenschutzrichtlinie Verarbeitung Speicherung Auskunft",
            _ => "Allgemeiner Textabschnitt ohne besondere Suchbegriffe im Dokument",
        };
        analyze(text, &cfg, &mut out).unwrap();
        tail.insert(ChunkSlot(slot), &out).unwrap();
        allowed.insert(slot);
    }
    let query =
        analyze_query("Arbeitsvertrag Datenschutzrichtlinie Kündigungsfrist", &cfg).unwrap();
    let sources: [&dyn contextra_text::tail::PostingSource; 1] = [&tail];
    let stats = CorpusStats::over(&allowed, &sources);
    let params = Bm25Params::default();

    c.bench_function("tail_search_30k", |b| {
        b.iter(|| {
            let hits = search(
                black_box(&sources),
                black_box(&query),
                black_box(&allowed),
                black_box(&stats),
                black_box(&params),
                10,
            )
            .unwrap();
            black_box(hits);
        });
    });
}

/// Heißer Pfad beim Indexieren: ein Chunk mit Komposita, Kennung, Paragraf und IBAN.
fn bench_analyze(c: &mut Criterion) {
    use contextra_text::{analyze, Analysis, AnalyzerConfig};

    let text = "Die Kündigungsfrist im Haftpflichtversicherungsvertrag richtet sich nach \
        § 573 Abs. 2 Satz 1 BGB. Rückfragen zu ERR-4021 an max@example.org, Zahlung auf \
        DE89 3704 0044 0532 0130 00 bis zum 01.02.2027. "
        .repeat(4);
    let cfg = AnalyzerConfig::default();
    let mut out = Analysis::default();
    c.bench_function("analyze_de_chunk", |b| {
        b.iter(|| {
            analyze(black_box(&text), &cfg, &mut out).unwrap();
            black_box(out.doc_len);
        });
    });
}

/// Löschpfad: ein gebündelter Durchgang über alle Listen.
fn bench_tail_remove(c: &mut Criterion) {
    use contextra_text::tail::{TextTail, TextTailLimits};
    use contextra_text::{analyze, Analysis, AnalyzerConfig};
    use contextra_types::ChunkSlot;
    use criterion::BatchSize;
    use roaring::RoaringBitmap;

    let cfg = AnalyzerConfig::default();
    let mut out = Analysis::default();
    analyze(
        "Arbeitsvertrag Regelung Datenschutzrichtlinie Kündigungsfrist Probezeit",
        &cfg,
        &mut out,
    )
    .unwrap();
    let dead: RoaringBitmap = (0..10_000u32).step_by(100).collect();
    c.bench_function("tail_remove_100_of_10k", |b| {
        b.iter_batched(
            || {
                let mut tail = TextTail::new(TextTailLimits::default());
                for slot in 0..10_000u32 {
                    tail.insert(ChunkSlot(slot), &out).unwrap();
                }
                tail
            },
            |mut tail| {
                tail.remove(black_box(&dead));
                tail
            },
            BatchSize::LargeInput,
        );
    });
}
