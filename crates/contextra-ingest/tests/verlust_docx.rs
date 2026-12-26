//! Stiller Verlust und Lecks in DOCX und OOXML-Grundlagen (B-615 bis B-617).
#![cfg(feature = "ingest-office")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic
)]

use contextra_ingest::error::IngestError;
use contextra_ingest::extractor::{ExtractContext, ResourceBudget};
use contextra_ingest::format::FormatId;
use contextra_ingest::ir::{DocumentIr, WarningCode};
use contextra_ingest::limits::{ExtractPolicy, IngestLimits};
use contextra_ingest::registry::ExtractorRegistry;
use std::io::{Cursor, Write};

fn extract_with(bytes: &[u8], policy: &ExtractPolicy) -> Result<DocumentIr, IngestError> {
    let registry = ExtractorRegistry::with_defaults();
    let limits = IngestLimits::default();
    let budget = ResourceBudget::new(limits.clone());
    let ctx = ExtractContext {
        limits: &limits,
        policy,
        budget: &budget,
        registry: &registry,
        filename: None,
    };
    registry.extract(FormatId::Docx, bytes, &ctx)
}

fn text(bytes: &[u8]) -> String {
    extract_with(bytes, &ExtractPolicy::default())
        .unwrap()
        .canonical()
        .text
}

fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut buf = Vec::new();
    let mut zw = zip::ZipWriter::new(Cursor::new(&mut buf));
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in entries {
        zw.start_file(*name, opts).unwrap();
        zw.write_all(data).unwrap();
    }
    zw.finish().unwrap();
    buf
}

fn part(root: &str, body: &str) -> String {
    format!(r#"<w:{root} xmlns:w="w">{body}</w:{root}>"#)
}

fn document(body: &str) -> String {
    part("document", &format!("<w:body>{body}</w:body>"))
}

fn docx(body: &str) -> Vec<u8> {
    zip_of(&[("word/document.xml", document(body).as_bytes())])
}

/// Dokument mit einem per Beziehung referenzierten Teil.
fn docx_mit_teil(kind: &str, target: &str, name: &str, content: Option<&str>) -> Vec<u8> {
    let body = document("<w:p><w:r><w:t>Haupttext</w:t></w:r></w:p>");
    let rels = format!(
        r#"<Relationships><Relationship Id="r1" Type="x/{kind}" Target="{target}"/></Relationships>"#
    );
    let mut entries = vec![
        ("word/_rels/document.xml.rels", rels.as_bytes()),
        ("word/document.xml", body.as_bytes()),
    ];
    if let Some(content) = content {
        entries.push((name, content.as_bytes()));
    }
    zip_of(&entries)
}

fn run(text: &str) -> String {
    format!("<w:r><w:t>{text}</w:t></w:r>")
}

fn is_corrupt(bytes: &[u8]) -> bool {
    matches!(
        extract_with(bytes, &ExtractPolicy::default()),
        Err(IngestError::Corrupt { .. })
    )
}

// ---------------------------------------------------------------- XML

#[test]
fn abgeschnittenes_xml_ist_ein_fehler() {
    let xml = r#"<w:document xmlns:w="w"><w:body><w:p><w:r><w:t>Erster Teil"#;
    assert!(is_corrupt(&zip_of(&[(
        "word/document.xml",
        xml.as_bytes()
    )])));
}

#[test]
fn cdata_bleibt_erhalten() {
    let zip = docx("<w:p><w:r><w:t>vor <![CDATA[a < b]]> nach</w:t></w:r></w:p>");
    assert_eq!(text(&zip), "vor a < b nach");
}

#[test]
fn ungueltige_kodierung_ist_ein_fehler() {
    let mut latin1 = br#"<w:document xmlns:w="w"><w:body><w:p><w:r><w:t>"#.to_vec();
    latin1.push(0xE4);
    latin1.extend_from_slice(b"</w:t></w:r></w:p></w:body></w:document>");
    assert!(is_corrupt(&zip_of(&[("word/document.xml", &latin1)])));

    let mut utf16 = vec![0xFF, 0xFE];
    for unit in document("<w:p><w:r><w:t>Text</w:t></w:r></w:p>").encode_utf16() {
        utf16.extend_from_slice(&unit.to_le_bytes());
    }
    assert!(is_corrupt(&zip_of(&[("word/document.xml", &utf16)])));
}

// ---------------------------------------------------------------- ZIP und Beziehungen

#[test]
fn nicht_oeffenbarer_teil_ist_ein_fehler() {
    let note = part(
        "footnotes",
        &format!(
            r#"<w:footnote w:id="1"><w:p>{}</w:p></w:footnote>"#,
            run("Fußnote")
        ),
    );
    let name = "word/footnotes.xml";
    let mut zip = docx_mit_teil("footnotes", "footnotes.xml", name, Some(&note));
    // Fremde Kompression im Verzeichnis und im lokalen Kopf dieses Eintrags.
    let mut patched = 0;
    for i in 0..zip.len() - 4 {
        let (method, name_at) = match &zip[i..i + 4] {
            b"PK\x03\x04" => (8, 30),
            b"PK\x01\x02" => (10, 46),
            _ => continue,
        };
        if zip.get(i + name_at..i + name_at + name.len()) == Some(name.as_bytes()) {
            zip[i + method] = 99;
            patched += 1;
        }
    }
    assert_eq!(patched, 2);
    assert!(is_corrupt(&zip));
}

#[test]
fn fehlender_referenzierter_teil_wird_gemeldet() {
    let zip = docx_mit_teil("footnotes", "footnotes.xml", "", None);
    let ir = extract_with(&zip, &ExtractPolicy::default()).unwrap();
    assert!(ir
        .warnings
        .iter()
        .any(|w| w.code == WarningCode::FeatureLimited && w.detail.contains("footnotes.xml")));
}

#[test]
fn beziehungsziel_wird_entescaped() {
    let note = part(
        "comments",
        &format!(
            r#"<w:comment w:id="1"><w:p>{}</w:p></w:comment>"#,
            run("Anmerkung")
        ),
    );
    let zip = docx_mit_teil("comments", "a&amp;b.xml", "word/a&b.xml", Some(&note));
    assert!(text(&zip).contains("Anmerkung"));
}

// ---------------------------------------------------------------- Welcher Text zählt

#[test]
fn abgeschaltetes_vanish_und_absatzmarke_verstecken_nichts() {
    let zip = docx(
        r#"<w:p><w:r><w:rPr><w:vanish w:val="false"/></w:rPr><w:t>bleibt eins</w:t></w:r></w:p>
           <w:p><w:pPr><w:rPr><w:vanish/></w:rPr></w:pPr><w:r><w:t>bleibt zwei</w:t></w:r></w:p>
           <w:p><w:r><w:rPr><w:rPrChange><w:rPr><w:vanish/></w:rPr></w:rPrChange></w:rPr><w:t>bleibt drei</w:t></w:r></w:p>"#,
    );
    assert_eq!(text(&zip), "bleibt eins\n\nbleibt zwei\n\nbleibt drei");
}

#[test]
fn verschachtelt_geloeschtes_und_verschobenes_bleibt_draussen() {
    let zip = docx(&format!(
        "<w:p>{}<w:del><w:del>{}</w:del>{}</w:del><w:moveFrom>{}</w:moveFrom></w:p>",
        run("gilt"),
        run("alt eins"),
        run("alt zwei"),
        run("verschoben"),
    ));
    assert_eq!(text(&zip), "gilt");
}

#[test]
fn zeichnungsmasse_und_tabulatorpositionen_sind_kein_text() {
    let zip = docx(
        r#"<w:p><w:pPr><w:tabs><w:tab w:val="left" w:pos="720"/></w:tabs></w:pPr>
           <w:r><w:drawing><wp:posOffset>123456</wp:posOffset></w:drawing><w:t>Text</w:t></w:r></w:p>
           <w:tbl><w:tr><w:tc><w:p><w:pPr><w:tabs><w:tab w:pos="1"/></w:tabs></w:pPr>
           <w:r><w:t>Zelle</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#,
    );
    let text = text(&zip);
    assert!(!text.contains("123456") && !text.contains('\t'), "{text:?}");
}

#[test]
fn notizen_folgen_der_richtlinie() {
    let body = format!(
        "<w:p>{}<w:del><w:r><w:delText>Geloeschtes</w:delText></w:r></w:del>\
         <w:r><w:rPr><w:vanish/></w:rPr><w:t>Verstecktes</w:t></w:r></w:p>",
        run("Sichtbares")
    );
    for (kind, element) in [("footnotes", "footnote"), ("comments", "comment")] {
        let content = part(
            kind,
            &format!(r#"<w:{element} w:id="1">{body}</w:{element}>"#),
        );
        let name = format!("word/{kind}.xml");
        let zip = docx_mit_teil(kind, &format!("{kind}.xml"), &name, Some(&content));
        let ir = extract_with(&zip, &ExtractPolicy::default()).unwrap();
        let text = ir.canonical().text;
        assert!(text.contains("Sichtbares"), "{text}");
        assert!(
            !text.contains("Geloeschtes") && !text.contains("Verstecktes"),
            "{text}"
        );
        assert!(ir
            .warnings
            .iter()
            .any(|w| w.code == WarningCode::HiddenContentSkipped));
    }

    let mut policy = ExtractPolicy::default();
    policy.include_headers_footers = true;
    let zip = docx_mit_teil(
        "header",
        "header1.xml",
        "word/header1.xml",
        Some(&part("hdr", &body)),
    );
    let text = extract_with(&zip, &policy).unwrap().canonical().text;
    assert!(text.contains("[header] Sichtbares"), "{text}");
    assert!(
        !text.contains("Geloeschtes") && !text.contains("Verstecktes"),
        "{text}"
    );
}
