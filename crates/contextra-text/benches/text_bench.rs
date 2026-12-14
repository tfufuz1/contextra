#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use contextra_ports::TextIndex;
use contextra_text::bm25::BM25;
use contextra_text::inverted::{InvertedIndex, Language};
use contextra_text::tokenizer::{DefaultTokenizer, GermanMorphTokenizer, Tokenizer};
use contextra_types::{DocId, TxId};
use criterion::{black_box, criterion_group, criterion_main, BatchSize, Criterion};
use std::sync::Arc;

#[path = "../tests/support/fast_ram_storage.rs"]
mod fast_ram_storage;
use fast_ram_storage::FastRamStorage;

const CORPUS: u64 = 200;

/// Baut den produktiven Indexpfad über einem In-RAM-Speicher (keine Persistenzkosten).
fn build_index() -> InvertedIndex<FastRamStorage> {
    let index = InvertedIndex::new_with_language(
        Arc::new(FastRamStorage::new()),
        "bench",
        Language::German,
    );
    futures::executor::block_on(async {
        for i in 1..=CORPUS {
            let text = format!(
                "Dokument {i}: Der Arbeitsvertrag regelt Gehalt und Datenschutzrichtlinie."
            );
            let tx = TxId::new(i);
            index
                .insert(tx, DocId::new(i as _), &text)
                .await
                .expect("insert");
            index.commit(tx).await.expect("commit");
        }
    });
    index
}

fn bench_inverted_index(c: &mut Criterion) {
    c.bench_function("inverted_index_insert_commit_200_docs", |b| {
        b.iter_batched(|| (), |()| build_index(), BatchSize::PerIteration);
    });

    let index = build_index();
    let query = "Arbeitsvertrag Datenschutzrichtlinie";
    let hits = futures::executor::block_on(index.search(query, 10)).expect("search");
    assert_eq!(hits.len(), 10, "Benchmark-Query muss Treffer liefern");
    c.bench_function("inverted_index_search_top10_200_docs", |b| {
        b.iter(|| futures::executor::block_on(index.search(black_box(query), 10)));
    });
}

fn bench_tokenizer(c: &mut Criterion) {
    let default_tok = DefaultTokenizer;
    let german_tok = GermanMorphTokenizer::try_new().expect("GermanMorphTokenizer init");
    let sample_text = "Die Donaudampfschifffahrtselektrizitätenhauptbetriebswerkbauunterbeamtengesellschaft und moderne Volltextsuche";

    c.bench_function("default_tokenizer_sample", |b| {
        b.iter(|| default_tok.tokenize(black_box(sample_text)));
    });

    c.bench_function("german_morph_tokenizer_sample", |b| {
        b.iter(|| german_tok.tokenize(black_box(sample_text)));
    });
}

fn bench_bm25_scoring(c: &mut Criterion) {
    let bm25 = BM25::default();

    c.bench_function("bm25_score_term", |b| {
        b.iter(|| {
            let score = bm25.score_term(
                black_box(3),
                black_box(120),
                black_box(100.0),
                black_box(15),
                black_box(1_000),
            );
            black_box(score);
        });
    });
}

criterion_group!(
    benches,
    bench_tokenizer,
    bench_bm25_scoring,
    bench_analyzer_pipeline,
    bench_inverted_index,
    bench_tail_search,
    bench_s4d_scale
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

fn bench_analyzer_pipeline(c: &mut Criterion) {
    use contextra_text::tokenizer::{Analyzer, AnalyzerPipeline};

    let p_en = AnalyzerPipeline::default_english();
    let p_de = AnalyzerPipeline::default_german();

    let short_text = "Die Softwarearchitektur von Contextra ist modular und deterministisch.";
    let long_text = "Das Bundesverfassungsgericht entschied über die Verfassungsmäßigkeit der Regelung zur Vorratsdatenspeicherung und Datenschutzrichtlinie. ".repeat(50);

    c.bench_function("analyzer_pipeline_short_de", |b| {
        b.iter(|| p_de.analyze(black_box(short_text)));
    });

    c.bench_function("analyzer_pipeline_long_de", |b| {
        b.iter(|| p_de.analyze(black_box(&long_text)));
    });

    c.bench_function("analyzer_pipeline_short_en", |b| {
        b.iter(|| p_en.analyze(black_box(short_text)));
    });

    c.bench_function("analyzer_pipeline_long_en", |b| {
        b.iter(|| p_en.analyze(black_box(&long_text)));
    });
}
