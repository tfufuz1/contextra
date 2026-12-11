//! Criterion-Benchmark-Suite für contextra-ingest (SPEC v4.0 B8, Gate G6).
//!
//! Benchmarkt Extraktion und Chunking für Markdown. PDF folgt mit PLAN §12
//! (Ingest PDF-Text).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use criterion::{black_box, criterion_group, criterion_main, Criterion};

use contextra_ingest::chunking::types::DocId;
use contextra_ingest::format::FormatId;
use contextra_ingest::pipeline::{ingest, IngestConfig, IngestRequest};
use contextra_ingest::registry::ExtractorRegistry;

fn bench_markdown_ingest(c: &mut Criterion) {
    let registry = ExtractorRegistry::with_defaults();
    let config = IngestConfig::default();

    let sample_text = r#"
# Technische Architekturbeschreibung
Contextra ist eine hochgradig modulare Bibliothek zur Indizierung und semantischen Suche.

## Baukasten-Architektur
Jede Komponente ist ein autarker Baustein, der strengen Entkopplungsmustern folgt.
Abhängigkeiten zeigen stets nur nach unten. Keine zyklischen Abhängigkeiten.

### Segment-Speicher
Der LSM-Baum speichert Schlüssel-Werte-Paare in unveränderlichen SSTables.

### Chunking
Das Chunking erfolgt strukturbewusst unter Berücksichtigung von Dokumenthierarchien.
- Ebene 1: Kapitel
- Ebene 2: Abschnitte
- Ebene 3: Absätze und Listen
"#;

    c.bench_function("bm_ingest_markdown_text", |b| {
        b.iter(|| {
            let req = IngestRequest {
                bytes: sample_text.as_bytes(),
                filename: Some("architektur.md"),
                mime: Some("text/markdown"),
                format_override: Some(FormatId::Markdown),
                doc_id: DocId::new(1),
            };
            let out = ingest(black_box(&req), black_box(&config), black_box(&registry)).unwrap();
            black_box(out);
        });
    });
}

criterion_group!(benches, bench_markdown_ingest);
criterion_main!(benches);
