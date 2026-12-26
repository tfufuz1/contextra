//! Testsuite `domain_compound_integration.rs` für contextra-text.
//!
//! # Ring-Zuordnung
//! Ring LAB / Testbereich.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// FILE-CONTEXT: Integrationspruefung fuer GermanCompoundSplitter mit Domaenenvokabularen.
// ZWECK: Verifiziert, dass der GermanCompoundSplitter mit den ausgebauten Vokabularen mindestens 20 reprasentative Komposita je Domaene (Recht & Medizin) korrekt zerlegt und geschuetzte Begriffe unangetastet laesst.

use contextra_text::morphology::{
    normalize_umlauts, GermanCompoundSplitter, MorphologicalTokenizer,
};
use proptest::prelude::*;

// ANCHOR[contextra-text:TEST-156]
// Testfall `test_legal_compounds_decomposition_at_least_20_cases`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[cfg(feature = "domain-vocabs")]
#[test]
fn test_legal_compounds_decomposition_at_least_20_cases() {
    let splitter = GermanCompoundSplitter::new_with_all_domains();

    let legal_cases: &[(&str, usize)] = &[
        ("kaufvertrag", 2),
        ("haftpflichtversicherung", 3),
        ("landgericht", 2),
        ("amtsgericht", 2),
        ("arbeitsvertrag", 2),
        ("geldstrafe", 2),
        ("bauantrag", 2),
        ("ehevertrag", 2),
        ("dienstvertrag", 2),
        ("werkvertrag", 2),
        ("datenschutzgrundverordnung", 2),
        ("behandlungsfehleranspruch", 2),
        ("sozialgerichtsbarkeit", 2),
        ("straffreiheitserklaerung", 2),
        ("mietkautionrueckzahlung", 2),
        ("schadensersatzanspruch", 2),
        ("kuendigungsschutzgesetz", 2),
        ("unterhaltspflicht", 2),
        ("vollstreckungsbescheid", 2),
        ("prozesskostenhilfe", 2),
    ];

    assert!(
        legal_cases.len() >= 20,
        "Must test at least 20 legal compounds, found {}",
        legal_cases.len()
    );

    for (word, min_parts) in legal_cases {
        let parts = splitter.decompose(word);
        assert!(
            parts.len() >= *min_parts,
            "Legal compound '{}' should be decomposed into at least {} parts, got {:?}",
            word,
            min_parts,
            parts
        );
    }
}

// ANCHOR[contextra-text:TEST-157]
// Testfall `test_medical_compounds_decomposition_at_least_20_cases`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[cfg(feature = "domain-vocabs")]
#[test]
fn test_medical_compounds_decomposition_at_least_20_cases() {
    let splitter = GermanCompoundSplitter::new_with_all_domains();

    let medical_cases: &[(&str, usize)] = &[
        ("herzmuskelentzuendung", 2),
        ("aortenklappenstenose", 2),
        ("schilddruesenkarzinom", 2),
        ("magenschleimhautentzuendung", 2),
        ("bandscheibenvorfall", 2),
        ("krankenhaus", 2),
        ("krankenpflege", 2),
        ("kinderpflege", 2),
        ("haushaltspflege", 2),
        ("krankentransport", 2),
        ("krankenversicherung", 2),
        ("pflegeheim", 2),
        ("pflegekraft", 2),
        ("pflegedienst", 2),
        ("pflegefall", 2),
        ("blutdruckmessung", 2),
        ("herzbeutelentzuendung", 2),
        ("lungenerkrankung", 2),
        ("gelbfieberimpfung", 2),
        ("leberentzuendung", 2),
    ];

    assert!(
        medical_cases.len() >= 20,
        "Must test at least 20 medical compounds, found {}",
        medical_cases.len()
    );

    for (word, min_parts) in medical_cases {
        let parts = splitter.decompose(word);
        assert!(
            parts.len() >= *min_parts,
            "Medical compound '{}' should be decomposed into at least {} parts, got {:?}",
            word,
            min_parts,
            parts
        );
    }
}

// ANCHOR[contextra-text:TEST-158]
// Testfall `test_protected_terms_are_not_decomposed`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_protected_terms_are_not_decomposed() {
    let splitter = GermanCompoundSplitter::new_with_all_domains();

    let legal_protected = &[
        "akte", "eid", "frist", "klage", "notar", "recht", "urteil", "sorge", "kraft", "pacht",
        "gut", "los", "stand", "straf", "traeger",
    ];

    for term in legal_protected {
        let parts = splitter.decompose(term);
        assert_eq!(
            parts,
            vec![*term],
            "Legal protected term '{}' must NOT be decomposed, got {:?}",
            term,
            parts
        );
    }

    let medical_protected = &[
        "arzt", "dosis", "ekg", "labor", "virus", "wunde", "bauch", "blut", "brust", "darm",
        "herz", "hirn", "lunge", "mark", "muskel", "nerv", "niere", "zahn",
    ];

    for term in medical_protected {
        let parts = splitter.decompose(term);
        assert_eq!(
            parts,
            vec![*term],
            "Medical protected term '{}' must NOT be decomposed, got {:?}",
            term,
            parts
        );
    }
}

// ANCHOR[contextra-text:TEST-138]
// Testfall `test_b6_morphology_idempotency_and_proper_nouns`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_b6_morphology_idempotency_and_proper_nouns() {
    let splitter = GermanCompoundSplitter::new();

    // 1. Idempotency test:
    // "bundesverfassungsgericht" -> ["bundes", "verfassungs", "gericht"]
    let norm = normalize_umlauts("bundesverfassungsgericht");
    let parts = splitter.decompose(&norm);
    assert_eq!(parts, vec!["bundes", "verfassungs", "gericht"]);

    // Calling decompose on individual parts must return each part unsplit (idempotency)
    for part in &parts {
        let second_decomp = splitter.decompose(part);
        assert_eq!(
            second_decomp,
            vec![*part],
            "Decomposing already split component '{}' must be idempotent",
            part
        );
    }

    // 2. Unknown Stems / Proper Nouns protection test:
    // Unknown proper noun or company name "contextrasystems"
    let unknown_noun = "contextrasystems";
    let decomp_unknown = splitter.decompose(unknown_noun);
    assert_eq!(
        decomp_unknown,
        vec![unknown_noun],
        "Unknown proper noun/word must fall back to unsplit original token"
    );
}

// ANCHOR[contextra-text:TEST-173]
// Testfall `test_compound_splitter_edge_case_exact_128_bytes`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_compound_splitter_edge_case_exact_128_bytes() {
    let splitter = GermanCompoundSplitter::new();
    let exact_128 = "a".repeat(128);
    let parts = splitter.decompose(&exact_128);
    assert_eq!(parts.len(), 1);

    let over_128 = "a".repeat(129);
    let parts_over = splitter.decompose(&over_128);
    assert_eq!(parts_over.len(), 1);
}

// ANCHOR[contextra-text:TEST-174]
// Testfall `test_compound_splitter_edge_case_empty_and_short`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_compound_splitter_edge_case_empty_and_short() {
    let splitter = GermanCompoundSplitter::new();
    assert_eq!(splitter.decompose(""), vec![""]);
    assert_eq!(splitter.decompose("a"), vec!["a"]);
    assert_eq!(splitter.decompose("ab"), vec!["ab"]);
}

// ANCHOR[contextra-text:TEST-175]
// Testfall `test_compound_splitter_edge_case_hyphenated_words`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_compound_splitter_edge_case_hyphenated_words() {
    let splitter = GermanCompoundSplitter::new();
    let parts = splitter.decompose("kmu-software");
    assert!(!parts.is_empty());
}

// ANCHOR[contextra-text:TEST-176]
// Testfall `test_compound_splitter_edge_case_german_umlauts_and_sz`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_compound_splitter_edge_case_german_umlauts_and_sz() {
    let splitter = GermanCompoundSplitter::new();
    assert_eq!(normalize_umlauts("GROSSSTADTLEBEN"), "grossstadtleben");
    let parts = splitter.decompose("grossstadtleben");
    assert!(!parts.is_empty());
}

// ANCHOR[contextra-text:TEST-181]
// Testfall `test_german_compound_splitter_with_min_length_boundaries`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_german_compound_splitter_with_min_length_boundaries() {
    let splitter = GermanCompoundSplitter::with_min_length(2);
    assert_eq!(splitter.min_component_len(), 2);

    let splitter_4 = GermanCompoundSplitter::with_min_length(4);
    assert_eq!(splitter_4.min_component_len(), 4);
}

// ANCHOR[contextra-text:TEST-182]
// Testfall `test_german_compound_splitter_extend_vocabulary`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_german_compound_splitter_extend_vocabulary() {
    let mut splitter = GermanCompoundSplitter::with_min_length(3);
    splitter.extend_vocabulary(["customstem", "customroot"]);
    let decomp = splitter.decompose("customstemcustomroot");
    assert_eq!(decomp, vec!["customstem", "customroot"]);
}

// ANCHOR[contextra-text:TEST-183]
// Testfall `test_german_compound_splitter_language_code`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_german_compound_splitter_language_code() {
    let splitter = GermanCompoundSplitter::new();
    assert_eq!(splitter.language(), "de");
}

proptest! {
    #[test]
    fn zerleger_paniert_nie_bei_umlauten(s in "[a-zA-ZäöüÄÖÜß-]{1,50}") {
        let splitter = GermanCompoundSplitter::new();
        let norm = normalize_umlauts(&s.to_lowercase());
        prop_assert!(!splitter.decompose(&norm).is_empty());
    }
}
