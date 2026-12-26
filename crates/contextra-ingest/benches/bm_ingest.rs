//! Criterion-Benchmark-Suite für contextra-ingest (SPEC v4.0 B8, Gate G6).
//!
//! `bm_ingest_markdown_text` misst Parsen und Chunking von Markdown. Die übrigen Ziele messen
//! je Format den Produktweg aus Bytes: Extraktion über die Registry plus Chunking.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use criterion::{black_box, criterion_group, criterion_main, Criterion, Throughput};

use contextra_ingest::extractor::{ExtractContext, ResourceBudget};
use contextra_ingest::format::FormatId;
use contextra_ingest::formats::text::markdown::parse_markdown;
use contextra_ingest::limits::{ExtractPolicy, IngestLimits};
use contextra_ingest::registry::ExtractorRegistry;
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

/// Extraktion und Chunking wie im Produkt.
fn ingest(format: FormatId, bytes: &[u8]) -> usize {
    let registry = ExtractorRegistry::with_defaults();
    let (limits, policy) = (IngestLimits::default(), ExtractPolicy::default());
    let budget = ResourceBudget::new(limits.clone());
    let ctx = ExtractContext {
        limits: &limits,
        policy: &policy,
        budget: &budget,
        registry: &registry,
        filename: None,
    };
    let ir = registry.extract(format, bytes, &ctx).unwrap();
    sections(&ir).len()
}

fn bench_format(c: &mut Criterion, name: &str, format: FormatId, bytes: &[u8]) {
    let mut group = c.benchmark_group("bm_ingest_format");
    group.throughput(Throughput::Bytes(bytes.len() as u64));
    group.bench_function(name, |b| b.iter(|| ingest(format, black_box(bytes))));
    group.finish();
}

const SENTENCE: &str = "Der Speicherkern schreibt jede Aenderung zuerst in das Protokoll. ";

fn bench_text_formats(c: &mut Criterion) {
    let rst = format!("Titel\n=====\n\n{}\n\n", SENTENCE.repeat(8)).repeat(100);
    bench_format(c, "rst", FormatId::Rst, rst.as_bytes());
}

#[cfg(feature = "ingest-office")]
fn bench_office_formats(c: &mut Criterion) {
    let paragraph = SENTENCE.repeat(8);

    let rtf = format!(
        "{{\\rtf1\\ansi {}}}",
        format!("{paragraph}\\par ").repeat(100)
    );
    bench_format(c, "rtf", FormatId::Rtf, rtf.as_bytes());

    bench_format(c, "docx", FormatId::Docx, &docx(&paragraph, 500));
    bench_format(c, "pdf", FormatId::Pdf, &pdf(20));
}

#[cfg(not(feature = "ingest-office"))]
fn bench_office_formats(_: &mut Criterion) {}

#[cfg(feature = "ingest-office")]
fn docx(paragraph: &str, count: usize) -> Vec<u8> {
    use std::io::Write;
    let body = format!("<w:p><w:r><w:t>{paragraph}</w:t></w:r></w:p>").repeat(count);
    let xml = format!(r#"<w:document xmlns:w="w"><w:body>{body}</w:body></w:document>"#);
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    writer.start_file("word/document.xml", options).unwrap();
    writer.write_all(xml.as_bytes()).unwrap();
    writer.finish().unwrap().into_inner()
}

#[cfg(feature = "ingest-office")]
fn pdf(pages: usize) -> Vec<u8> {
    use lopdf::{dictionary, Object, Stream};
    let mut doc = lopdf::Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Courier",
    });
    let resources = doc.add_object(dictionary! { "Font" => dictionary! { "F1" => font } });
    let line = format!("({SENTENCE}) Tj T* ").repeat(40);
    let content = format!("BT /F1 12 Tf 50 800 Td {line}ET");
    let kids: Vec<Object> = (0..pages)
        .map(|_| {
            let mut stream = Stream::new(dictionary! {}, content.clone().into_bytes());
            stream.compress().unwrap();
            let content = doc.add_object(stream);
            doc.add_object(dictionary! {
                "Type" => "Page", "Parent" => pages_id, "Contents" => content,
                "Resources" => resources,
                "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            })
            .into()
        })
        .collect();
    let count = kids.len() as i64;
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }),
    );
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog);
    let mut out = Vec::new();
    doc.save_to(&mut out).unwrap();
    out
}

criterion_group!(
    benches,
    bench_markdown_ingest,
    bench_text_formats,
    bench_office_formats
);
criterion_main!(benches);
