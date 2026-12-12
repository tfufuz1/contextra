//! Verhalten von `analyze` (I-TXT-1): Faltung, Komposita, Kennungen, Grenzen.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use contextra_text::{
    analyze, analyze_query, analyzer_fingerprint, Analysis, AnalyzerConfig, DomainSet, Lang,
    TextError,
};
use proptest::prelude::*;

fn run(text: &str, cfg: &AnalyzerConfig) -> (Vec<String>, u32) {
    let mut out = Analysis::default();
    analyze(text, cfg, &mut out).expect("analyze");
    let terms = out.terms.iter().map(|t| t.as_str().to_string()).collect();
    (terms, out.doc_len)
}

fn de(text: &str) -> Vec<String> {
    run(text, &AnalyzerConfig::default()).0
}

#[test]
fn nur_die_gefaltete_form_wird_emittiert() {
    assert_eq!(de("Über Öl"), ["oel"]);
    assert_eq!(de("Straße"), ["strasse"]);
}

#[test]
fn zerlegte_umlaute_werden_wie_zusammengesetzte_gefaltet() {
    assert_eq!(de("Ka\u{308}se"), de("Käse"));
    assert_eq!(de("Ka\u{308}se"), ["kaese"]);
}

#[test]
fn komposita_haben_inkrement_null() {
    let (terms, len) = run("Bundesverfassungsgericht", &AnalyzerConfig::default());
    assert_eq!(
        terms.first().map(String::as_str),
        Some("bundesverfassungsgericht")
    );
    assert!(terms.iter().any(|t| t == "gericht"), "{terms:?}");
    assert_eq!(len, 1);
}

#[test]
fn paragraphenangabe_ganz_und_in_teilen() {
    for text in ["§ 4 Abs. 2", "§4 Abs.2"] {
        let terms = de(text);
        for want in ["§4", "§4abs2", "4", "abs", "2"] {
            assert!(
                terms.iter().any(|t| t == want),
                "{text}: {want} fehlt in {terms:?}"
            );
        }
    }
}

#[test]
fn kennungen_bleiben_ganz_und_in_teilen() {
    let cases: [(&str, &[&str]); 5] = [
        ("Version 1.89.0.", &["1.89.0"]),
        ("Az. 123/20,", &["123/20", "123", "20"]),
        ("(max@example.org)", &["max@example.org", "max"]),
        (
            "siehe https://example.org/a.",
            &["https://example.org/a", "https"],
        ),
        (
            "DE89 3704 0044 0532 0130 00",
            &["de89370400440532013000", "3704"],
        ),
    ];
    for (text, wanted) in cases {
        let terms = de(text);
        for want in wanted {
            assert!(
                terms.iter().any(|t| t == want),
                "{text}: {want} fehlt in {terms:?}"
            );
        }
    }
}

#[test]
fn geschuetzte_fachbegriffe_ueberleben_den_stoppwortfilter() {
    let cfg = AnalyzerConfig {
        domains: DomainSet {
            legal: true,
            medical: true,
        },
        ..AnalyzerConfig::default()
    };
    use contextra_text::{DomainVocabulary, LegalDomainVocabulary, MedicalDomainVocabulary};
    let vocabularies: [&dyn DomainVocabulary; 2] =
        [&LegalDomainVocabulary, &MedicalDomainVocabulary];
    for term in vocabularies.iter().flat_map(|v| v.protected_terms()) {
        assert!(!run(term, &cfg).0.is_empty(), "{term} wurde verworfen");
    }
}

#[test]
fn sprache_waehlt_die_stoppwortliste() {
    let en = AnalyzerConfig {
        lang: Lang::En,
        ..AnalyzerConfig::default()
    };
    assert_eq!(run("the and", &en).0, Vec::<String>::new());
    assert_eq!(de("und oder"), Vec::<String>::new());
}

#[test]
fn zu_grosse_eingabe_wird_abgewiesen_statt_abgeschnitten() {
    let mut cfg = AnalyzerConfig::default();
    cfg.limits.max_input_bytes = 8;
    let mut out = Analysis::default();
    let err = analyze("neun Byte", &cfg, &mut out).unwrap_err();
    assert!(matches!(
        err,
        TextError::CapacityExceeded {
            requested: 9,
            maximum: 8
        }
    ));

    let mut cfg = AnalyzerConfig::default();
    cfg.limits.max_terms = 2;
    let err = analyze("rot gelb blau", &cfg, &mut out).unwrap_err();
    assert!(matches!(
        err,
        TextError::CapacityExceeded { maximum: 2, .. }
    ));
}

#[test]
fn ueberlanges_wort_bleibt_ungeteilt_und_wird_gezaehlt() {
    let word = "haus".repeat(40);
    let mut out = Analysis::default();
    analyze(&word, &AnalyzerConfig::default(), &mut out).unwrap();
    assert_eq!(out.terms.len(), 1);
    assert_eq!(out.splitter_limit_hits, 1);
}

#[test]
fn anfrage_ist_dedupliziert_und_nach_bytes_sortiert() {
    let q = analyze_query("zebra apfel zebra", &AnalyzerConfig::default()).unwrap();
    let q: Vec<&str> = q.iter().map(|t| t.as_str()).collect();
    assert_eq!(q, ["apfel", "zebra"]);
}

/// Schlägt dieser Test fehl, ändern sich gespeicherte Terme: `ANALYZER_VERSION` anheben und
/// den Wert neu festhalten.
#[test]
fn fingerprint_ist_festgehalten() {
    assert_eq!(contextra_text::ANALYZER_VERSION, 1);
    let hex: String = analyzer_fingerprint(&AnalyzerConfig::default())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(hex, "d3cdce9887d8b6368c3e17b72078dd52");
}

proptest! {
    #[test]
    fn analyse_ist_stabil(text in "\\PC{0,200}") {
        let (terms, len) = run(&text, &AnalyzerConfig::default());
        prop_assert!(len as usize <= terms.len());
        // Faltung ist idempotent: Ein Term enthält nichts mehr, was gefaltet würde.
        for t in &terms {
            prop_assert!(!t.contains(['ä', 'ö', 'ü', 'ß']), "{t}");
        }
        prop_assert_eq!(run(&text, &AnalyzerConfig::default()).0, terms);
    }
}
