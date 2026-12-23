//! Realistische deutsche Eingaben: Anfrage und Dokument laufen durch denselben Analyseweg
//! (`analyze`/`analyze_query`) und müssen sich treffen bzw. nicht treffen.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use contextra_text::{analyze, analyze_query, Analysis, AnalyzerConfig};
use proptest::prelude::*;

fn doc(text: &str) -> Vec<String> {
    let mut out = Analysis::default();
    analyze(text, &AnalyzerConfig::default(), &mut out).expect("analyze");
    out.terms.iter().map(|t| t.as_str().to_string()).collect()
}

fn anfrage(text: &str) -> Vec<String> {
    analyze_query(text, &AnalyzerConfig::default())
        .expect("analyze_query")
        .iter()
        .map(|t| t.as_str().to_string())
        .collect()
}

/// Sammelt alle Fälle, damit ein Lauf alle Fehler zeigt.
fn pruefe(faelle: &[(&str, &str)], treffer: bool) {
    let fehler: Vec<String> = faelle
        .iter()
        .filter(|(text, frage)| {
            let d = doc(text);
            anfrage(frage).iter().any(|t| d.contains(t)) != treffer
        })
        .map(|(text, frage)| {
            format!(
                "{text:?} / {frage:?}: Anfrage {:?}, Dokument {:?}",
                anfrage(frage),
                doc(text)
            )
        })
        .collect();
    assert!(
        fehler.is_empty(),
        "erwartet Treffer={treffer}:\n{}",
        fehler.join("\n")
    );
}

#[test]
fn umlaute_eszett_nfc_nfd() {
    pruefe(
        &[
            ("Die Kündigung wurde erklärt", "Kuendigung"),
            ("Die Kuendigung wurde erklaert", "Kündigung"),
            ("Müllerstraße 5", "Muellerstrasse"),
            ("MUELLERSTRASSE", "Müllerstraße"),
            ("Die Ku\u{308}ndigung", "Kündigung"),
            ("Die Kündigung", "Ku\u{308}ndigung"),
            ("GROẞE STRAẞE", "große Straße"),
        ],
        true,
    );
}

#[test]
fn komposita_und_flexion() {
    pruefe(
        &[
            ("Mietvertragskündigung", "Kündigung"),
            ("Mietvertragskuendigung", "Kündigung"),
            ("Mietvertragskündigungen", "Kündigung"),
            ("Haftpflichtversicherung", "Versicherung"),
            ("Kündigungsfrist", "Frist"),
            ("Datenschutzauskunft", "Auskunft"),
            ("Gewerbemietvertrag", "Vertrag"),
            ("die Kündigungen des Vermieters", "Kündigung"),
            ("des Gesetzes", "Gesetz"),
            ("mit den Mietern", "Mieter"),
            ("Kfz-Versicherung", "Versicherung"),
            ("2-Zimmer-Wohnungen", "Wohnung"),
        ],
        true,
    );
}

#[test]
fn zerlegung_liefert_keine_fehlalarme() {
    pruefe(
        &[
            ("Staubecken", "Staub"),
            ("Urlaubsanspruch", "Laub"),
            ("Versicherung", "Sicher"),
            ("Bausparvertrag", "Rage"),
            ("Kindergarten", "Art"),
            ("Ausschreibung", "Reibung"),
            ("Gründung", "Rund"),
        ],
        false,
    );
}

#[test]
fn rechtsangaben_zahlen_kennungen() {
    pruefe(
        &[
            ("Kündigung nach § 573 BGB", "§ 573 BGB"),
            ("Kündigung nach §573 BGB", "§ 573"),
            ("nach § 573a Abs. 1 BGB", "§573a"),
            ("Löschung gemäß Art. 17 DSGVO", "Art. 17 DSGVO"),
            ("Aktenzeichen VIII ZR 12/23", "VIII ZR 12/23"),
            ("Az.: 3 O 123/22", "123/22"),
            ("Frist bis 01.02.2024.", "01.02.2024"),
            ("Frist bis 01.02.2024.", "2024"),
            ("Betrag 1.250,00 EUR", "1.250,00"),
            (
                "Mail an max.mueller@example.de senden",
                "max.mueller@example.de",
            ),
            ("Mail an max.mueller@example.de senden", "Müller"),
            ("Mail an max.mueller@example.de senden", "example.de"),
            ("Die E-Mail-Adresse fehlt", "Adresse"),
            ("Die E-Mail-Adresse fehlt", "E-Mail"),
        ],
        true,
    );
}

/// PDF-Text enthält weiche Trennzeichen, unsichtbare Zeichen und Ligaturen.
#[test]
fn pdf_artefakte_stoeren_die_suche_nicht() {
    pruefe(
        &[
            ("Die Kün\u{ad}di\u{ad}gung", "Kündigung"),
            ("Die Kündi\u{200b}gung", "Kündigung"),
            ("verp\u{fb02}ichtet", "verpflichtet"),
            ("Ta\u{fb01}l o\u{fb00}en", "offen"),
        ],
        true,
    );
}

proptest! {
    /// Groß- und Kleinschreibung ändern die Terme nicht.
    #[test]
    fn schreibung_aendert_die_terme_nicht(s in "[a-zäöüA-ZÄÖÜ]{1,30}") {
        prop_assert_eq!(anfrage(&s), anfrage(&s.to_lowercase()));
    }
}
