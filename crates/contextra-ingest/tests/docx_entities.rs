#![cfg(feature = "fmt-docx")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic
)]

//! XML-Entitäten und Zeichenreferenzen dürfen beim Extrahieren nicht verloren gehen.
//! Seit `quick-xml` 0.38 liefert der Parser sie als eigenes Ereignis (`GeneralRef`).

mod docx_support;

use contextra_ingest::extractor::{DocumentExtractor, ExtractContext, ResourceBudget};
use contextra_ingest::format::FormatId;
use contextra_ingest::formats::docx::DocxExtractor;
use contextra_ingest::limits::{ExtractPolicy, IngestLimits};
use contextra_ingest::registry::ExtractorRegistry;
use contextra_ingest::safe::xml::parse_xml;
use docx_support::build_test_docx;

const ROH: &str = "A &amp; B &lt;C&gt; &quot;D&quot; &apos;E&apos; &#228;&#xDF;";
const ERWARTET: &str = "A & B <C> \"D\" 'E' äß";

#[test]
fn parse_xml_behaelt_entitaeten_in_text_und_attributen() {
    let limits = IngestLimits::default();
    let budget = ResourceBudget::new(limits);
    let xml = format!("<a k=\"{ROH}\">{ROH}<b/>&amp;</a>");
    let root = parse_xml(xml.as_bytes(), &budget).unwrap();
    assert_eq!(root.collect_text(), format!("{ERWARTET}&"));
    assert_eq!(root.attr("k"), Some(ERWARTET));
}

#[test]
fn docx_behaelt_entitaeten_in_absatz_fussnote_kommentar_und_titel() {
    let w = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";
    let document = format!(
        "<w:document {w}><w:body><w:p><w:r><w:t>Absatz {ROH}</w:t></w:r></w:p></w:body></w:document>"
    );
    let footnotes = format!(
        "<w:footnotes {w}><w:footnote w:id=\"1\"><w:p><w:r><w:t>Note {ROH}</w:t></w:r></w:p></w:footnote></w:footnotes>"
    );
    let comments = format!(
        "<w:comments {w}><w:comment w:id=\"1\"><w:p><w:r><w:t>Kommentar {ROH}</w:t></w:r></w:p></w:comment></w:comments>"
    );
    let core = format!(
        "<cp:coreProperties xmlns:cp=\"c\" xmlns:dc=\"d\"><dc:title>  Titel {ROH}  </dc:title></cp:coreProperties>"
    );
    let bytes = build_test_docx(
        &document,
        None,
        None,
        Some(&footnotes),
        Some(&comments),
        &[],
        Some(&core),
    );

    let limits = IngestLimits::default();
    let policy = ExtractPolicy::default();
    let budget = ResourceBudget::new(limits.clone());
    let registry = ExtractorRegistry::new_empty();
    let ctx = ExtractContext {
        limits: &limits,
        policy: &policy,
        budget: &budget,
        registry: &registry,
        filename: Some("e.docx"),
    };
    let ir = DocxExtractor::new()
        .extract(FormatId::Docx, &bytes, &ctx)
        .unwrap();

    let alles = format!("{ir:?}");
    for praefix in ["Absatz", "Note", "Kommentar", "Titel"] {
        // `{:?}` maskiert Anführungszeichen; so vergleichen wir beide Seiten gleich.
        let gesucht = format!("{:?}", format!("{praefix} {ERWARTET}"));
        let gesucht = gesucht.trim_matches('"');
        assert!(alles.contains(gesucht), "{praefix} fehlt in {alles}");
    }
}
