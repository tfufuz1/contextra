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
    bench_inverted_index
);
criterion_main!(benches);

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
