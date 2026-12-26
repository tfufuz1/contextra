//! Angriffe und stiller Inhaltsverlust (B-600): selbst erzeugte, nicht vertrauenswürdige Dateien.
#![cfg(feature = "ingest-office")]
// `disallowed_methods`: `Instant::now` prüft hier nur Laufzeitschranken der Tests.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::disallowed_methods
)]

use contextra_ingest::error::{IngestError, LimitKind};
use contextra_ingest::format::FormatId;
use contextra_ingest::ir::{DocumentIr, WarningCode};
use contextra_ingest::limits::IngestLimits;
use contextra_ingest::registry::ExtractorRegistry;
use contextra_ingest::sections::sections;
use proptest::prelude::*;
use std::io::{Cursor, Write};
use std::time::{Duration, Instant};

fn extract_with(
    format: FormatId,
    bytes: &[u8],
    limits: IngestLimits,
) -> Result<DocumentIr, IngestError> {
    let registry = ExtractorRegistry::with_defaults();
    let policy = Default::default();
    let budget = contextra_ingest::extractor::ResourceBudget::new(limits.clone());
    let ctx = contextra_ingest::extractor::ExtractContext {
        limits: &limits,
        policy: &policy,
        budget: &budget,
        registry: &registry,
        filename: None,
    };
    registry.extract(format, bytes, &ctx)
}

fn extract(format: FormatId, bytes: &[u8]) -> Result<DocumentIr, IngestError> {
    extract_with(format, bytes, IngestLimits::default())
}

fn text_of(ir: &DocumentIr) -> String {
    ir.canonical().text
}

fn has_warning(ir: &DocumentIr, code: WarningCode) -> bool {
    ir.warnings.iter().any(|w| w.code == code)
}

// ---------------------------------------------------------------- DOCX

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

fn docx(body: &str) -> Vec<u8> {
    let xml = format!(r#"<w:document xmlns:w="w"><w:body>{body}</w:body></w:document>"#);
    zip_of(&[("word/document.xml", xml.as_bytes())])
}

fn p(text: &str) -> String {
    format!("<w:p><w:r><w:t>{text}</w:t></w:r></w:p>")
}

/// Setzt die deklarierte entpackte Größe in lokalem und zentralem Header.
fn lie_about_size(zip: &mut [u8], declared: u32) {
    for i in 0..zip.len().saturating_sub(30) {
        let off = match &zip[i..i + 4] {
            b"PK\x03\x04" => 22,
            b"PK\x01\x02" => 24,
            _ => continue,
        };
        zip[i + off..i + off + 4].copy_from_slice(&declared.to_le_bytes());
    }
}

#[test]
fn docx_gelogene_groesse_wird_beim_lesen_begrenzt() {
    let mut zip = docx(&p(&"abcdefgh ".repeat(500_000)));
    lie_about_size(&mut zip, 100);
    let mut limits = IngestLimits::default();
    limits.max_decompressed_bytes = 1 << 20;
    limits.max_compression_ratio = u32::MAX;
    let err = extract_with(FormatId::Docx, &zip, limits).unwrap_err();
    assert!(
        matches!(
            err,
            IngestError::LimitExceeded {
                kind: LimitKind::DecompressedBytes,
                ..
            }
        ),
        "{err}"
    );
}

#[test]
fn docx_kompressionsbombe_wird_abgelehnt() {
    let zip = docx(&p(&" ".repeat(8 << 20)));
    let err = extract(FormatId::Docx, &zip).unwrap_err();
    assert!(
        matches!(
            err,
            IngestError::LimitExceeded {
                kind: LimitKind::CompressionRatio,
                ..
            }
        ),
        "{err}"
    );
}

#[test]
fn docx_eintragsgrenze_aus_limits_gilt() {
    let zip = zip_of(&[("a", b"a"), ("b", b"b"), ("word/document.xml", b"<a/>")]);
    let mut limits = IngestLimits::default();
    limits.max_archive_entries = 2;
    let err = extract_with(FormatId::Docx, &zip, limits).unwrap_err();
    assert!(
        matches!(
            err,
            IngestError::LimitExceeded {
                kind: LimitKind::ArchiveEntries,
                ..
            }
        ),
        "{err}"
    );
}

#[test]
fn docx_riesiger_grid_span_ist_typisierter_fehler() {
    let zip = docx(
        r#"<w:tbl><w:tr><w:tc><w:tcPr><w:gridSpan w:val="4000000000"/></w:tcPr><w:p><w:r><w:t>x</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#,
    );
    let err = extract(FormatId::Docx, &zip).unwrap_err();
    assert!(matches!(err, IngestError::LimitExceeded { .. }), "{err}");
}

#[test]
fn docx_grid_span_vervielfacht_keinen_text_ohne_grenze() {
    let cell = "y".repeat(100_000);
    let zip = docx(&format!(
        r#"<w:tbl><w:tr><w:tc><w:tcPr><w:gridSpan w:val="1000"/></w:tcPr>{}</w:tc></w:tr></w:tbl>"#,
        p(&cell)
    ));
    let mut limits = IngestLimits::default();
    limits.max_compression_ratio = u32::MAX;
    let err = extract_with(FormatId::Docx, &zip, limits).unwrap_err();
    assert!(
        matches!(
            err,
            IngestError::LimitExceeded {
                kind: LimitKind::TextBytes,
                ..
            }
        ),
        "{err}"
    );
}

#[test]
fn docx_absaetze_in_zelle_bleiben_getrennt() {
    let zip = docx(&format!(
        "<w:tbl><w:tr><w:tc>{}{}</w:tc></w:tr></w:tbl>",
        p("Alpha"),
        p("Beta")
    ));
    let text = text_of(&extract(FormatId::Docx, &zip).unwrap());
    assert!(text.contains("Alpha Beta"), "{text:?}");
}

#[test]
fn docx_textfeld_verschluckt_den_umgebenden_absatz_nicht() {
    let zip = docx(&format!(
        "<w:p><w:r><w:t>Davor </w:t></w:r><w:r><w:pict><w:txbxContent>{}</w:txbxContent></w:pict></w:r><w:r><w:t>Danach</w:t></w:r></w:p>",
        p("Kasten")
    ));
    let text = text_of(&extract(FormatId::Docx, &zip).unwrap());
    for word in ["Davor", "Kasten", "Danach"] {
        assert!(text.contains(word), "{word} fehlt: {text:?}");
    }
}

#[test]
fn docx_fussnotenabsaetze_bleiben_getrennt_und_kopfzeilen_werden_gemeldet() {
    let doc = format!(
        r#"<w:document xmlns:w="w"><w:body>{}</w:body></w:document>"#,
        p("Haupttext")
    );
    let notes = format!(
        r#"<w:footnotes xmlns:w="w"><w:footnote w:id="1">{}{}</w:footnote></w:footnotes>"#,
        p("Erstens"),
        p("Zweitens")
    );
    let header = format!(r#"<w:hdr xmlns:w="w">{}</w:hdr>"#, p("Kopfvermerk"));
    let rels = r#"<Relationships><Relationship Id="a" Type="x/footnotes" Target="footnotes.xml"/><Relationship Id="b" Type="x/header" Target="header1.xml"/></Relationships>"#;
    let zip = zip_of(&[
        ("word/document.xml", doc.as_bytes()),
        ("word/_rels/document.xml.rels", rels.as_bytes()),
        ("word/footnotes.xml", notes.as_bytes()),
        ("word/header1.xml", header.as_bytes()),
    ]);
    let ir = extract(FormatId::Docx, &zip).unwrap();
    let text = text_of(&ir);
    assert!(text.contains("Erstens\nZweitens"), "{text:?}");
    assert!(
        ir.warnings.iter().any(|w| w.detail.contains("Kopf")),
        "{:?}",
        ir.warnings
    );
}

#[test]
fn docx_viele_attribute_bleiben_linear() {
    let attrs: String = (0..100_000).map(|i| format!(" a{i}=\"1\"")).collect();
    let zip = docx(&format!(
        "<w:p><w:pPr><w:pStyle{attrs}/></w:pPr><w:r><w:t>x</w:t></w:r></w:p>"
    ));
    let start = Instant::now();
    let mut limits = IngestLimits::default();
    limits.max_compression_ratio = u32::MAX;
    let _ = extract_with(FormatId::Docx, &zip, limits);
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn docx_entitaeten_bombe_und_tiefe_sind_typisiert() {
    let bomb = r#"<!DOCTYPE a [<!ENTITY x "xxxxxxxxxx"><!ENTITY y "&x;&x;&x;&x;">]><w:document xmlns:w="w">&y;</w:document>"#;
    let zip = zip_of(&[("word/document.xml", bomb.as_bytes())]);
    assert!(matches!(
        extract(FormatId::Docx, &zip),
        Err(IngestError::Corrupt { .. })
    ));
    let deep = docx(&"<w:p>".repeat(10_000));
    assert!(matches!(
        extract(FormatId::Docx, &deep),
        Err(IngestError::LimitExceeded { .. })
    ));
}

// ---------------------------------------------------------------- PDF

fn pdf(pages: &[Vec<u8>], form: Option<lopdf::Stream>) -> Vec<u8> {
    use lopdf::{dictionary, Object, Stream};
    let mut doc = lopdf::Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Courier",
    });
    let mut resources = dictionary! { "Font" => dictionary! { "F1" => font } };
    if let Some(form) = form {
        let form = doc.add_object(form);
        resources.set("XObject", dictionary! { "Fm0" => form });
    }
    let resources = doc.add_object(resources);
    let kids: Vec<Object> = pages
        .iter()
        .map(|content| {
            let mut stream = Stream::new(dictionary! {}, content.clone());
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

fn page(lines: &[&str]) -> Vec<u8> {
    let mut s = String::from("BT /F1 12 Tf 50 800 Td ");
    for line in lines {
        s.push_str(&format!("({line}) Tj T* "));
    }
    s.push_str("ET");
    s.into_bytes()
}

/// Seite „Hallo“, deren Inhaltsstrom durch den schon kodierten `stream` ersetzt ist.
fn pdf_mit_strom(filter: &str, stream: Vec<u8>) -> Vec<u8> {
    let mut doc = lopdf::Document::load_mem(&pdf(&[page(&["Hallo"])], None)).unwrap();
    let (_, page_id) = doc.get_pages().into_iter().next().unwrap();
    let content_id = doc.get_page_contents(page_id).into_iter().next().unwrap();
    let content = doc
        .get_object_mut(content_id)
        .unwrap()
        .as_stream_mut()
        .unwrap();
    content
        .dict
        .set("Filter", lopdf::Object::Name(filter.into()));
    content.set_content(stream);
    let mut out = Vec::new();
    doc.save_to(&mut out).unwrap();
    out
}

/// zlib-Strom, der an einer Operatorgrenze abreißt: `Z_SYNC_FLUSH` ohne Ende.
fn flate_abgerissen(content: &[u8]) -> Vec<u8> {
    let mut packer = flate2::Compress::new(flate2::Compression::default(), true);
    let mut out = Vec::with_capacity(content.len() + 64);
    packer
        .compress_vec(content, &mut out, flate2::FlushCompress::Sync)
        .unwrap();
    out
}

/// `B-613`: `lopdf` liefert aus einem abgerissenen Strom Teiltext ohne Fehler.
#[test]
fn pdf_abgerissener_flate_strom_ist_ein_fehler() {
    let strom = flate_abgerissen(&page(&["Erste Zeile"]));
    let err = extract(FormatId::Pdf, &pdf_mit_strom("FlateDecode", strom)).unwrap_err();
    assert!(matches!(err, IngestError::Corrupt { .. }), "{err}");
}

#[test]
fn pdf_abgerissener_lzw_strom_ist_ein_fehler() {
    let content = page(&["Erste Zeile"]);
    let ganz = weezl::encode::Encoder::with_tiff_size_switch(weezl::BitOrder::Msb, 8)
        .encode(&content)
        .unwrap();
    assert!(extract(FormatId::Pdf, &pdf_mit_strom("LZWDecode", ganz.clone())).is_ok());
    let halb = ganz.get(..ganz.len() - 4).unwrap().to_vec();
    let err = extract(FormatId::Pdf, &pdf_mit_strom("LZWDecode", halb)).unwrap_err();
    assert!(matches!(err, IngestError::Corrupt { .. }), "{err}");
}

#[test]
fn pdf_inhaltsbombe_wird_vor_dem_dekodieren_begrenzt() {
    let mut content = page(&["Hallo"]);
    content.extend_from_slice(&b"0 0 m\n".repeat(1_000_000));
    let bytes = pdf(&[content], None);
    let mut limits = IngestLimits::default();
    limits.max_decompressed_bytes = 1 << 20;
    let err = extract_with(FormatId::Pdf, &bytes, limits).unwrap_err();
    assert!(
        matches!(
            err,
            IngestError::LimitExceeded {
                kind: LimitKind::DecompressedBytes,
                ..
            }
        ),
        "{err}"
    );
}

#[test]
fn pdf_betraege_am_seitenende_sind_keine_fusszeile() {
    let pages: Vec<Vec<u8>> = [(1, "100"), (2, "250"), (3, "975"), (4, "480")]
        .iter()
        .map(|(n, amount)| {
            page(&[
                &format!("Rechnung {n}"),
                "Leistung laut Vertrag",
                &format!("Summe {amount} EUR"),
            ])
        })
        .collect();
    let text = text_of(&extract(FormatId::Pdf, &pdf(&pages, None)).unwrap());
    for amount in ["100", "250", "975", "480"] {
        assert!(text.contains(amount), "Summe {amount} fehlt: {text}");
    }
}

#[test]
fn pdf_entfernte_kopfzeilen_werden_gemeldet() {
    let pages: Vec<Vec<u8>> = (1..=4)
        .map(|n| {
            page(&[
                "Vertraulicher Entwurf",
                &format!("Inhalt Nummer {n}"),
                &format!("Seite {n}"),
            ])
        })
        .collect();
    let ir = extract(FormatId::Pdf, &pdf(&pages, None)).unwrap();
    assert!(
        ir.warnings
            .iter()
            .any(|w| w.detail.contains("Vertraulicher Entwurf")),
        "{:?}",
        ir.warnings
    );
}

#[test]
fn pdf_form_xobject_wird_als_nicht_extrahiert_gemeldet() {
    use lopdf::{dictionary, Stream};
    let form = Stream::new(
        dictionary! { "Type" => "XObject", "Subtype" => "Form" },
        page(&["Verborgen im Formular"]),
    );
    let mut content = page(&["Sichtbar"]);
    content.extend_from_slice(b" /Fm0 Do");
    let ir = extract(FormatId::Pdf, &pdf(&[content], Some(form))).unwrap();
    assert!(
        has_warning(&ir, WarningCode::EmbeddedObjectSkipped),
        "{:?}",
        ir.warnings
    );
}

#[test]
fn pdf_ergaenzungsstrich_vor_und_bleibt() {
    let pages = [page(&["Haupt-", "und Nebenwirkung"])];
    let text = text_of(&extract(FormatId::Pdf, &pdf(&pages, None)).unwrap());
    assert!(!text.contains("Hauptund"), "{text}");
}

// ---------------------------------------------------------------- TeX / RTF

#[test]
fn tex_viele_labels_bleiben_linear() {
    let tex = "\\label{a}".repeat(200_000);
    let start = Instant::now();
    extract(FormatId::Tex, tex.as_bytes()).unwrap();
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn tex_verliert_weder_resttext_noch_umlaute() {
    let tex = "\\section{Titel} Direkt dahinter\nStra\\ss e, \\\"Uber, M\\\"{u}ller, \\ss{}";
    let text = text_of(&extract(FormatId::Tex, tex.as_bytes()).unwrap());
    for word in ["Titel", "Direkt dahinter", "Straße", "Über", "Müller"] {
        assert!(text.contains(word), "{word} fehlt: {text:?}");
    }
}

#[test]
fn rtf_umlaut_fallback_und_steuersymbole() {
    let rtf =
        br"{\rtf1{\*\generator Muell 1.0;}M\u252\'fcller Donau\-schiff A\~B x\_y \uc1\u228?h}";
    let text = text_of(&extract(FormatId::Rtf, rtf).unwrap());
    assert_eq!(text, "Müller Donauschiff A\u{a0}B x-y äh");
}

#[test]
fn rtf_tabellenzellen_und_emoji() {
    let rtf = br"{\rtf1\trowd links\cell rechts\cell\row\pard \u-10179?\u-8704?}";
    let text = text_of(&extract(FormatId::Rtf, rtf).unwrap());
    assert!(!text.contains("linksrechts"), "{text:?}");
    assert!(text.contains('\u{1F600}'), "{text:?}");
}

#[test]
fn rtf_tiefe_ist_typisiert() {
    let rtf = format!("{{\\rtf1{}", "{".repeat(100_000));
    assert!(matches!(
        extract(FormatId::Rtf, rtf.as_bytes()),
        Err(IngestError::LimitExceeded { .. })
    ));
}

// ---------------------------------------------------------------- E-Mail / HTML

#[test]
fn eml_zweiter_textteil_geht_nicht_verloren() {
    let eml = b"Subject: t\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n\
--b\r\nContent-Type: text/plain\r\n\r\nErster Teil\r\n\
--b\r\nContent-Type: image/png\r\nContent-Disposition: inline\r\nContent-Transfer-Encoding: base64\r\n\r\niVBORw0KGgo=\r\n\
--b\r\nContent-Type: text/plain\r\n\r\nZweiter Teil\r\n--b--\r\n";
    let text = text_of(&extract(FormatId::Eml, eml).unwrap());
    assert!(text.contains("Erster Teil"), "{text}");
    assert!(text.contains("Zweiter Teil"), "{text}");
}

#[test]
fn eml_abgeschnittene_signatur_wird_gemeldet() {
    let eml = b"Subject: t\r\n\r\nOben\r\n--\r\nUnten steht noch mehr\r\n";
    let ir = extract(FormatId::Eml, eml).unwrap();
    assert!(
        ir.warnings.iter().any(|w| w.detail.contains("Signatur")),
        "{:?}",
        ir.warnings
    );
}

#[test]
fn eml_html_behaelt_umlaute_kleiner_als_und_zellgrenzen() {
    let eml = b"Subject: t\r\nContent-Type: text/html; charset=utf-8\r\n\r\n\
<p>Gr&uuml;&szlig;e &#228;&#x20AC;</p><p>a < b bleibt</p><table><tr><td>links</td><td>rechts</td></tr></table>";
    let text = text_of(&extract(FormatId::Eml, eml).unwrap());
    for word in ["Grüße", "ä€", "a < b bleibt", "links rechts"] {
        assert!(text.contains(word), "{word} fehlt: {text:?}");
    }
}

#[test]
fn eml_tiefe_verschachtelung_endet_typisiert() {
    let mut eml = String::from("Subject: innen\r\n\r\nKern\r\n");
    for _ in 0..50 {
        eml = format!("Subject: a\r\nContent-Type: message/rfc822\r\n\r\n{eml}");
    }
    let result = extract(FormatId::Eml, eml.as_bytes());
    assert!(
        matches!(result, Ok(_) | Err(IngestError::LimitExceeded { .. })),
        "{result:?}"
    );
}

// ---------------------------------------------------------------- Abdeckung

fn words(s: &str) -> Vec<String> {
    s.split_whitespace().map(str::to_string).collect()
}

/// Jedes Wort der Quelle muss in Reihenfolge in den Teilstücken wiederzufinden sein.
fn assert_covered(source: &str, parts: &[String]) {
    let joined = parts.join(" ");
    let mut rest = joined.as_str();
    for word in words(source) {
        // Überlange Wörter dürfen an Zeichengrenzen geteilt werden.
        for ch in word.chars() {
            let Some(at) = rest.find(ch) else {
                panic!("Zeichen {ch:?} aus {word:?} fehlt");
            };
            rest = &rest[at + ch.len_utf8()..];
        }
    }
}

fn document() -> impl Strategy<Value = String> {
    let word = prop_oneof![
        "[a-zäöüß€]{1,12}",
        "[A-Z][a-z]{1,8}\\.",
        Just("z. B.".to_string()),
        "[漢字かな]{1,30}",
        "[a-z]{900,2300}",
    ];
    let paragraph = prop::collection::vec(word, 1..60).prop_map(|w| w.join(" "));
    prop::collection::vec(paragraph, 1..30).prop_map(|p| p.join("\n\n"))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn abschnitte_decken_den_text_ab(text in document()) {
        let ir = contextra_ingest::formats::text::markdown::parse_markdown(&text);
        let parts: Vec<String> = sections(&ir).into_iter().map(|s| s.text).collect();
        assert_covered(&text, &parts);
        prop_assert_eq!(&sections(&ir), &sections(&ir));
    }
}

#[test]
fn leere_und_kaputte_eingaben_liefern_keinen_scheininhalt() {
    for format in [FormatId::Pdf, FormatId::Docx, FormatId::Mbox] {
        assert!(extract(format, b"").is_err(), "{format:?}");
    }
    for format in [
        FormatId::Txt,
        FormatId::Markdown,
        FormatId::Tex,
        FormatId::Rtf,
    ] {
        assert!(
            sections(&extract(format, b"").unwrap()).is_empty(),
            "{format:?}"
        );
    }
}

/// Ein PDF mit zusätzlichem Objektstrom aus `index` (Verzeichnis) und `body` (Objekte).
fn pdf_mit_objektstrom(index: &str, body: &[u8]) -> Vec<u8> {
    let first = lopdf::Object::Integer(index.len() as i64);
    pdf_mit_objektstrom_first(index, body, first)
}

fn pdf_mit_objektstrom_first(index: &str, body: &[u8], first: lopdf::Object) -> Vec<u8> {
    use lopdf::{dictionary, Stream};
    let mut content = index.as_bytes().to_vec();
    content.extend_from_slice(body);
    let mut stream = Stream::new(
        // `lopdf` schreibt `ObjStm`-Objekte beim Speichern nicht mit; der Typ wird
        // deshalb erst in den fertigen Bytes gesetzt (gleiche Länge, Offsets bleiben).
        dictionary! {
            "Type" => "ObjStX",
            "N" => index.split_whitespace().count() as i64 / 2,
            "First" => first,
        },
        content,
    );
    stream.compress().unwrap();
    let mut doc = lopdf::Document::load_mem(&pdf(&[page(&["Hallo"])], None)).unwrap();
    doc.add_object(stream);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    let at = bytes
        .windows(6)
        .position(|w| w == b"ObjStX")
        .expect("Objektstrom fehlt in der Testdatei");
    bytes[at..at + 6].copy_from_slice(b"ObjStm");
    bytes
}

/// `B-604`: Viele Einträge auf dasselbe Objekt vervielfachen es im Speicher.
#[test]
fn pdf_objektstrom_mit_geteiltem_objekt_wird_abgewiesen() {
    let body = format!("   [{}]", "1 ".repeat(1_000));
    // Gleicher Offset, und verschiedene Offsets im Leerraum vor demselben Objekt.
    for index in ["9001 0 9002 0 9003 0 ", "9001 0 9002 1 9003 2 "] {
        let err = extract(FormatId::Pdf, &pdf_mit_objektstrom(index, body.as_bytes())).unwrap_err();
        assert!(
            matches!(&err, IngestError::Corrupt { detail, .. }
                if detail.contains("dasselbe Objekt")),
            "{index}: {err:?}"
        );
    }
    let getrennt = pdf_mit_objektstrom("9001 0 9002 2 ", b"1 2");
    assert!(extract(FormatId::Pdf, &getrennt).is_ok());
}

#[test]
fn pdf_objektstrom_mit_zu_vielen_eintraegen_ist_limit() {
    let index: String = (0..500_001u32)
        .map(|i| format!("{} {} ", 10_000 + i, 2 * i))
        .collect();
    let body = "1 ".repeat(500_001);
    let err = extract(FormatId::Pdf, &pdf_mit_objektstrom(&index, body.as_bytes())).unwrap_err();
    assert!(
        matches!(
            err,
            IngestError::LimitExceeded {
                kind: LimitKind::ObjectStreamEntries,
                ..
            }
        ),
        "{err:?}"
    );
}

#[test]
fn pdf_objektstrom_bombe_ist_limit_und_nicht_corrupt() {
    use lopdf::{dictionary, Stream};
    let mut content = b"9999 0 << >>".to_vec();
    content.extend(std::iter::repeat_n(b' ', 8 << 20));
    let mut bomb = Stream::new(
        // `lopdf` schreibt `ObjStm`-Objekte beim Speichern nicht mit; der Typ wird
        // deshalb erst in den fertigen Bytes gesetzt (gleiche Länge, Offsets bleiben).
        dictionary! { "Type" => "ObjStX", "N" => 1, "First" => 7 },
        content,
    );
    bomb.compress().unwrap();
    let mut doc = lopdf::Document::load_mem(&pdf(&[page(&["Hallo"])], None)).unwrap();
    doc.add_object(bomb);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    assert!(bytes.len() < 100_000);
    let at = bytes
        .windows(6)
        .position(|w| w == b"ObjStX")
        .expect("Bombe fehlt in der Testdatei");
    bytes[at..at + 6].copy_from_slice(b"ObjStm");
    let mut limits = IngestLimits::default();
    limits.max_decompressed_bytes = 1 << 20;
    let err = extract_with(FormatId::Pdf, &bytes, limits).unwrap_err();
    assert!(
        matches!(
            err,
            IngestError::LimitExceeded {
                kind: LimitKind::DecompressedBytes,
                ..
            }
        ),
        "{err}"
    );
}

/// `lopdf` übergeht einen unlesbaren Objektstrom stillschweigend: Seine Objekte fehlten.
#[test]
fn pdf_objektstrom_mit_defektem_verweis_ist_ein_fehler() {
    let kaputt = lopdf::Object::Reference((999, 0));
    let bytes = pdf_mit_objektstrom_first("50 0 ", b"<<>>", kaputt);
    let err = extract(FormatId::Pdf, &bytes).unwrap_err();
    assert!(
        matches!(&err, IngestError::Corrupt { detail, .. } if detail.contains("/First unlesbar")),
        "{err:?}"
    );
}

/// PDF, dessen Katalog-Eintrag `key` auf ein auf sich selbst verweisendes Objekt zeigt.
fn pdf_mit_katalogzyklus(
    key: &str,
    knoten: impl Fn(lopdf::ObjectId) -> lopdf::Dictionary,
) -> Vec<u8> {
    let mut doc = lopdf::Document::load_mem(&pdf(&[page(&["Hallo"])], None)).unwrap();
    let id = doc.new_object_id();
    doc.objects.insert(id, knoten(id).into());
    let root = doc.trailer.get(b"Root").unwrap().as_reference().unwrap();
    let catalog = doc.get_object_mut(root).unwrap().as_dict_mut().unwrap();
    match key {
        "Outlines" => catalog.set("Outlines", id),
        _ => {
            catalog.set("Outlines", lopdf::Dictionary::new());
            catalog.set("Names", lopdf::dictionary! { "Dests" => id });
        }
    }
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

/// `lopdf` liefe in `get_toc` ohne Ende; der Text bleibt, das Verzeichnis entfällt.
#[test]
fn pdf_zyklisches_inhaltsverzeichnis_endet_mit_warnung() {
    use lopdf::{dictionary, Object};
    let faelle = [
        pdf_mit_katalogzyklus("Outlines", |id| dictionary! { "Next" => id }),
        pdf_mit_katalogzyklus("Names", |id| {
            dictionary! { "Kids" => vec![Object::Reference(id), Object::Reference(id)] }
        }),
    ];
    for bytes in faelle {
        let ir = extract(FormatId::Pdf, &bytes).unwrap();
        assert!(
            ir.warnings.iter().any(|w| w.detail.contains("Zyklus")),
            "{:?}",
            ir.warnings
        );
        assert!(sections(&ir).iter().any(|s| s.text.contains("Hallo")));
    }
}

#[test]
fn pdf_objektstrom_mit_unlesbarem_verzeichnis_ist_ein_fehler() {
    let err = extract(FormatId::Pdf, &pdf_mit_objektstrom("50 x ", b"<<>>")).unwrap_err();
    assert!(
        matches!(&err, IngestError::Corrupt { detail, .. } if detail.contains("keine Zahl")),
        "{err:?}"
    );
}

fn ist_corrupt(bytes: &[u8], teil: &str) {
    match extract(FormatId::Pdf, bytes) {
        Err(IngestError::Corrupt { detail, .. }) => assert!(detail.contains(teil), "{detail}"),
        other => panic!("erwartet Corrupt mit {teil:?}: {other:?}"),
    }
}

/// `B-612`: Einträge mitten im Objekt eines anderen legen dessen Bytes erneut an.
#[test]
fn pdf_objektstrom_mit_verschachtelten_eintraegen_wird_abgewiesen() {
    for body in [&b"[[1 1 1]]"[..], b"((aaaaaa))", b"<</K[1 1]>>"] {
        ist_corrupt(
            &pdf_mit_objektstrom("9001 0 9002 1 ", body),
            "dasselbe Objekt",
        );
    }
    let getrennt = pdf_mit_objektstrom("9001 0 9002 8 9003 13 ", b"[(]\\))] <<>> <41> ");
    assert!(extract(FormatId::Pdf, &getrennt).is_ok());
}

/// `B-608`: `lopdf` verwirft solche Einträge still.
#[test]
fn pdf_objektstrom_mit_verlorenem_eintrag_ist_ein_fehler() {
    ist_corrupt(
        &pdf_mit_objektstrom("9001 0 9002 500 ", b"1"),
        "ohne lesbares Objekt",
    );
    ist_corrupt(
        &pdf_mit_objektstrom("9001 0 9002 2 ", b"1 )"),
        "ohne lesbares Objekt",
    );
}

/// `B-608`: Nicht auflösbare `/Contents` überspringt `lopdf` still.
#[test]
fn pdf_fehlender_seiteninhalt_ist_ein_fehler() {
    use lopdf::Object;
    let mut doc = lopdf::Document::load_mem(&pdf(&[page(&["Hallo"])], None)).unwrap();
    let page_id = *doc.get_pages().values().next().unwrap();
    let dict = doc.get_object_mut(page_id).unwrap().as_dict_mut().unwrap();
    let gut = dict.get(b"Contents").unwrap().clone();
    dict.set("Contents", vec![gut, Object::Reference((999, 0))]);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    ist_corrupt(&bytes, "ins Leere");
}

/// `B-610`: Hinter einem Syntaxfehler läse `lopdf` nichts mehr.
#[test]
fn pdf_syntaxfehler_im_seiteninhalt_ist_ein_fehler() {
    let content = b"BT /F1 12 Tf (Anfang) Tj ET ) BT /F1 12 Tf (Ende) Tj ET".to_vec();
    ist_corrupt(&pdf(&[page(&["Hallo"]), content], None), "Seite 2");
}

/// `B-611`: Ohne Font verwirft `lopdf` den Text nur mit einer Protokollzeile.
#[test]
fn pdf_text_ohne_font_ist_ein_fehler() {
    for content in [
        "BT /F9 12 Tf (weg) Tj ET",
        "BT [(weg)] TJ ET",
        "BT (weg) ' ET",
    ] {
        ist_corrupt(
            &pdf(&[page(&["Hallo"]), content.into()], None),
            "ohne auflösbaren Font",
        );
    }
}

// ---------------------------------------------------------------- PDF: Fonts und Seitenbaum

/// Ändert jedes Font-Objekt eines sonst unveränderten Test-PDF.
fn pdf_mit_font(
    pages: usize,
    edit: impl Fn(&mut lopdf::Document, &mut lopdf::Dictionary),
) -> Vec<u8> {
    let content: Vec<Vec<u8>> = (0..pages).map(|_| page(&["Hallo"])).collect();
    let mut doc = lopdf::Document::load_mem(&pdf(&content, None)).unwrap();
    let id = *doc
        .objects
        .iter()
        .find(|(_, object)| object.as_dict().is_ok_and(|dict| dict.has_type(b"Font")))
        .unwrap()
        .0;
    let mut font = doc.get_dictionary(id).unwrap().clone();
    edit(&mut doc, &mut font);
    doc.objects.insert(id, lopdf::Object::Dictionary(font));
    let mut out = Vec::new();
    doc.save_to(&mut out).unwrap();
    out
}

#[test]
fn pdf_type0_ohne_zeichenzuordnung_ist_ein_fehler() {
    let bytes = pdf_mit_font(1, |_, font| {
        font.set("Subtype", "Type0");
        font.set("Encoding", "Identity-H");
    });
    ist_corrupt(&bytes, "Zeichenzuordnung");
}

#[test]
fn pdf_abgeschnittene_zeichenzuordnung_ist_ein_fehler() {
    let cmap = b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap \
        1 begincodespacerange <00> <FF> endcodespacerange \
        1 beginbfrange <20> <7E> <0020> endbfrange endcmap end end";
    let bytes = pdf_mit_font(1, |doc, font| {
        let stream = lopdf::Stream::new(
            lopdf::dictionary! { "Filter" => "FlateDecode" },
            flate_abgerissen(cmap),
        );
        let id = doc.add_object(stream);
        font.set("ToUnicode", id);
    });
    ist_corrupt(&bytes, "ToUnicode");
}

/// `lopdf` baut `/Differences` je Seite neu auf; die Summe hat eine Grenze.
#[test]
fn pdf_font_arbeit_ueber_alle_seiten_ist_begrenzt() {
    let bytes = pdf_mit_font(50, |_, font| {
        let mut differences = vec![lopdf::Object::Integer(0)];
        differences.extend((0..200_000).map(|_| lopdf::Object::Name(b"A".to_vec())));
        font.set(
            "Encoding",
            lopdf::dictionary! { "Type" => "Encoding", "Differences" => differences },
        );
    });
    let result = extract(FormatId::Pdf, &bytes);
    assert!(
        matches!(
            result,
            Err(IngestError::LimitExceeded {
                kind: LimitKind::DecompressedBytes,
                ..
            })
        ),
        "{:?}",
        result.map(|_| ())
    );
}

#[test]
fn pdf_nicht_lesbare_seiten_fallen_auf() {
    let mut doc = lopdf::Document::load_mem(&pdf(&[page(&["Hallo"])], None)).unwrap();
    let pages_id = doc
        .catalog()
        .unwrap()
        .get(b"Pages")
        .unwrap()
        .as_reference()
        .unwrap();
    doc.get_object_mut(pages_id)
        .unwrap()
        .as_dict_mut()
        .unwrap()
        .set("Count", 3);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    ist_corrupt(&bytes, "Seitenbaum");
}

#[test]
fn pdf_abgeschnittener_objektstrom_ist_ein_fehler() {
    use lopdf::{dictionary, Stream};
    let stream = Stream::new(
        dictionary! { "Type" => "ObjStX", "N" => 1, "First" => 6, "Filter" => "FlateDecode" },
        flate_abgerissen(b"900 0 (ungenutzt)"),
    );
    let mut doc = lopdf::Document::load_mem(&pdf(&[page(&["Hallo"])], None)).unwrap();
    doc.add_object(stream);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    let at = bytes.windows(6).position(|w| w == b"ObjStX").unwrap();
    bytes[at..at + 6].copy_from_slice(b"ObjStm");
    ist_corrupt(&bytes, "Objektstrom");
}
