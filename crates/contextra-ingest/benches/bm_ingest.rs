//! Criterion-Benchmark-Suite für contextra-ingest (SPEC v4.0 B8, Gate G6).
//!
//! Benchmarkt Extraktion und Chunking für Markdown. PDF folgt mit PLAN §12
//! (Ingest PDF-Text).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use criterion::{black_box, criterion_group, criterion_main, Criterion};

use contextra_ingest::formats::text::markdown::parse_markdown;
use contextra_ingest::sections::sections;

fn bench_markdown_ingest(c: &mut Criterion) {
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
        b.iter(|| black_box(sections(&parse_markdown(black_box(sample_text)))));
    });
}

criterion_group!(benches, bench_markdown_ingest);
criterion_main!(benches);
