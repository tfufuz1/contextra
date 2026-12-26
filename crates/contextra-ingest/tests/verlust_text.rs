//! Stiller Verlust, Lecks und Laufzeit in Textformaten (B-619 bis B-625).
#![cfg_attr(not(feature = "ingest-office"), allow(unused_imports))]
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
use contextra_ingest::sections::sections;

fn extract_with(
    format: FormatId,
    bytes: &[u8],
    policy: &ExtractPolicy,
) -> Result<DocumentIr, IngestError> {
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
    registry.extract(format, bytes, &ctx)
}

fn extract(format: FormatId, source: &str) -> DocumentIr {
    extract_with(format, source.as_bytes(), &ExtractPolicy::default()).unwrap()
}

/// Text, wie er in den Index ginge.
fn indexed(format: FormatId, source: &str) -> String {
    sections(&extract(format, source))
        .into_iter()
        .map(|section| section.text)
        .collect::<Vec<_>>()
        .join("\n")
}

fn assert_contains(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "{part:?} fehlt in {text:?}");
    }
}

// ---------------------------------------------------------------- RTF

#[cfg(feature = "ingest-office")]
mod rtf {
    use super::*;

    #[test]
    fn info_felder_sind_kein_text() {
        let source = r"{\rtf1{\info{\title Titel}{\author Erika Muster}{\operator Max}{\company Firma}}Inhalt\par}";
        let ir = extract(FormatId::Rtf, source);
        assert_eq!(ir.canonical().text, "Inhalt");
        assert!(ir.meta.authors.is_empty());

        let mut policy = ExtractPolicy::default();
        policy.keep_personal_metadata = true;
        let ir = extract_with(FormatId::Rtf, source.as_bytes(), &policy).unwrap();
        assert_eq!(ir.meta.authors, ["Erika Muster"]);
    }

    #[test]
    fn geloeschtes_bleibt_draussen_und_plain_hebt_auf() {
        let text = indexed(
            FormatId::Rtf,
            r"{\rtf1 bleibt \deleted weg \deleted0 auch \v versteckt \plain wieder\par}",
        );
        assert_contains(&text, &["bleibt", "auch", "wieder"]);
        assert!(
            !text.contains("weg") && !text.contains("versteckt"),
            "{text}"
        );
    }

    #[test]
    fn rohdaten_und_geschuetzte_klammern_verschieben_keine_gruppe() {
        let text = indexed(
            FormatId::Rtf,
            r"{\rtf1{\pict\bin4 }}{{ \'7d}{\*\x a\{b}vor \bin3 {{{nach\par}",
        );
        assert_eq!(text, "vor nach");
    }

    #[test]
    fn abgeschnittene_datei_ist_ein_fehler() {
        let result = extract_with(
            FormatId::Rtf,
            br"{\rtf1 Erster Teil",
            &ExtractPolicy::default(),
        );
        assert!(matches!(result, Err(IngestError::Corrupt { .. })));
    }

    #[test]
    fn codepage_wird_beachtet() {
        assert_eq!(
            indexed(FormatId::Rtf, r"{\rtf1\ansicpg1251 \'cf\'f0\'e8\par}"),
            "При"
        );
        let ir = extract(FormatId::Rtf, r"{\rtf1\ansicpg932 \'82\'a0\par}");
        assert!(ir
            .warnings
            .iter()
            .any(|w| w.code == WarningCode::EncodingGuessed));
    }
}

// ---------------------------------------------------------------- RST

#[test]
fn rst_direktiven_fussnoten_und_einleitungssatz_bleiben() {
    let source = "Beispiel folgt ::\n\n  code\n\n\
        .. tip:: Erster Hinweis\n\n   Zweiter Hinweis\n\n\
        .. list-table:: Tabellentitel\n   :widths: 10\n\n   * - Zellwert\n\n\
        .. [1] Fussnotentext\n\n\
        .. figure:: bild.png\n\n   Bildtext\n\n\
        .. Kommentar ohne Wirkung\n\n\
        .. toctree::\n\n   unterseite\n";
    let text = indexed(FormatId::Rst, source);
    assert_contains(
        &text,
        &[
            "Beispiel folgt",
            "Erster Hinweis",
            "Zweiter Hinweis",
            "Tabellentitel",
            "Zellwert",
            "Fussnotentext",
            "Bildtext",
        ],
    );
    for part in ["Kommentar", "unterseite", "bild.png", "widths"] {
        assert!(!text.contains(part), "{part:?} in {text:?}");
    }
}

/// Früher quadratisch: Jede Rahmenzeile las den Rest des Blocks erneut. Bei 200 000 Zeilen
/// läge das weit außerhalb jeder Testlaufzeit.
#[test]
fn rst_viele_rahmenzeilen_bleiben_linear() {
    let source = "===\n".repeat(200_000);
    assert!(!extract(FormatId::Rst, &source).blocks.is_empty());
}

// ---------------------------------------------------------------- Markdown

#[test]
fn markdown_trennlinie_am_anfang_ist_kein_front_matter() {
    let text = indexed(
        FormatId::Markdown,
        "---\n\nErster Absatz.\n\n---\n\nZweiter.",
    );
    assert_contains(&text, &["Erster Absatz.", "Zweiter."]);
    let text = indexed(
        FormatId::Markdown,
        "---\nHinweis: wichtig\nFliesstext\n---\n",
    );
    assert_contains(&text, &["Hinweis: wichtig", "Fliesstext"]);
    let text = indexed(
        FormatId::Markdown,
        "---\ntitle: Kopf\ntags:\n  - a\n---\n\nRumpf.",
    );
    assert_eq!(text, "Rumpf.");
}

#[test]
fn markdown_ueberschrift_behaelt_ihr_doppelkreuz() {
    assert_contains(
        &indexed(FormatId::Markdown, "# Lernen in C#\n\nText."),
        &["# Lernen in C#"],
    );
    let closed = indexed(FormatId::Markdown, "## Titel ##\n\nText.");
    assert!(closed.starts_with("## Titel\n"), "{closed:?}");
}

// ---------------------------------------------------------------- AsciiDoc

#[test]
fn asciidoc_folgezeilen_einer_zelle_bleiben() {
    let text = indexed(
        FormatId::AsciiDoc,
        "|===\n| erste Zelle\nweiter in der Zelle\n| zweite\n|===\n",
    );
    assert_contains(&text, &["erste Zelle weiter in der Zelle", "zweite"]);
}

// ---------------------------------------------------------------- TeX

#[cfg(feature = "ingest-office")]
#[test]
fn tex_text_neben_umgebungsbefehlen_bleibt() {
    let source = "\\begin{itemize} \\item Punkt\n\\end{itemize} Danach.\n\
        \\begin{tabular}{p{2cm}|c} a & b \\\\ c & d\ne & f \\end{tabular} Schluss.\n\
        \\begin{verbatim}\n50% Rabatt\n\\end{verbatim}\nEnde.";
    let text = indexed(FormatId::Tex, source);
    assert_contains(
        &text,
        &[
            "Punkt",
            "Danach.",
            "a | b",
            "c | d",
            "e | f",
            "Schluss.",
            "50% Rabatt",
            "Ende.",
        ],
    );
}

// ---------------------------------------------------------------- E-Mail und Kodierung

#[cfg(feature = "ingest-office")]
#[test]
fn html_kommentar_endet_erst_am_kommentarende() {
    let text =
        contextra_ingest::formats::email::html::strip_html("davor<!-- if a > b: geheim --> danach");
    assert_eq!(text, "davor danach");
}

#[test]
fn verlorene_codeeinheiten_werden_gemeldet() {
    // UTF-16LE mit Marke: „a“, ein einzelner Ersatzzeichen-Anfang und ein halbes Paar.
    let bytes = [0xFF, 0xFE, b'a', 0, 0x00, 0xD8, b'b'];
    let ir = extract_with(FormatId::Txt, &bytes, &ExtractPolicy::default()).unwrap();
    assert!(ir
        .warnings
        .iter()
        .any(|w| w.code == WarningCode::TextSanitized && w.detail.contains("Codeeinheiten")));

    let marked = [0xEF, 0xBB, 0xBF, b'a', 0xE4];
    let ir = extract_with(FormatId::Txt, &marked, &ExtractPolicy::default()).unwrap();
    assert_eq!(ir.canonical().text, "aä");
}
