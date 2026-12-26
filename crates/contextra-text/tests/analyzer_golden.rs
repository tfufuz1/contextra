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
    assert_eq!(de("Straße"), ["strasse", "strass"]);
}

#[test]
fn zerlegte_umlaute_werden_wie_zusammengesetzte_gefaltet() {
    assert_eq!(de("Ka\u{308}se"), de("Käse"));
    assert_eq!(de("Ka\u{308}se"), ["kaese", "kaes"]);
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

/// B-413: Wiederholte Gliederungsebenen verlängern die Kette nicht, sonst wüchsen die Kopien
/// quadratisch mit der Eingabe.
#[test]
fn wiederholte_gliederung_waechst_linear() {
    let text = format!("§ 4{}", " Abs. 1".repeat(2_000));
    let terms = de(&text);
    assert!(terms.iter().any(|t| t == "§4abs1"), "{terms:?}");
    assert!(!terms.iter().any(|t| t == "§4abs1abs1"));
    let laengster = terms.iter().map(String::len).max().unwrap_or(0);
    assert!(laengster <= 16, "längster Term: {laengster} Bytes");

    let voll = de("§ 4 Abs. 2 Satz 1 Nr. 3");
    assert!(voll.iter().any(|t| t == "§4abs2satz1nr3"), "{voll:?}");
}

/// B-414: Eine IBAN hat höchstens 34 Zeichen; folgende Zahlen bleiben eigene Wörter.
#[test]
fn iban_verschluckt_keine_folgenden_zahlen() {
    let (terms, len) = run(
        "DE89 3704 0044 0532 0130 00 1111 2222 3333 4444 5555",
        &AnalyzerConfig::default(),
    );
    let iban = terms.first().map(String::as_str).unwrap_or_default();
    assert!(iban.len() <= 34, "{iban}");
    assert!(iban.starts_with("de89370400440532013000"), "{iban}");
    assert!(terms.iter().any(|t| t == "5555"), "{terms:?}");
    assert!(len > 1, "die Zahlen nach der IBAN zählen selbst: {len}");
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

#[cfg(feature = "domain-vocabs")]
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
    // Original und Stammform, keine Zerlegung.
    assert_eq!(out.terms.len(), 2);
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
#[cfg(feature = "domain-vocabs")]
#[test]
fn fingerprint_ist_festgehalten() {
    assert_eq!(contextra_text::ANALYZER_VERSION, 5);
    let hex: String = analyzer_fingerprint(&AnalyzerConfig::default())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(hex, "47fa4cb7b6272bbfa998c74cf9d777b6");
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

/// `PS-F03`: Anfrage- und Dokumentform treffen sich auf mindestens einem Term.
#[test]
fn pflichtbegriffe_teilen_einen_term_mit_dem_dokument() {
    let doc =
        de("Die Kündigungsfrist im Haftpflichtversicherungsvertrag steht in der Müllerstraße 5.");
    for begriff in [
        "Müllerstrasse",
        "Muellerstrasse",
        "Haftpflicht",
        "Versicherungsvertrag",
        "Kündigungsfristen",
    ] {
        let q = de(begriff);
        assert!(
            q.iter().any(|t| doc.contains(t)),
            "{begriff}: {q:?} / {doc:?}"
        );
    }
}

#[test]
fn kurze_teile_werden_nicht_indiziert() {
    let terms = de("Haustür Bauamt");
    assert!(
        !terms
            .iter()
            .any(|t| t == "tuer" || t == "amt" || t == "bau"),
        "{terms:?}"
    );
}

#[test]
fn tail_entfernen_und_umschluesseln() {
    use contextra_text::tail::PostingSource;
    use contextra_text::tail::{TextTail, TextTailLimits};
    use contextra_types::ChunkSlot;

    let cfg = AnalyzerConfig::default();
    let mut tail = TextTail::new(TextTailLimits::default());
    let mut out = Analysis::default();
    for (slot, text) in [(0, "zebra apfel"), (1, "apfel"), (2, "apfel zebra")] {
        analyze(text, &cfg, &mut out).unwrap();
        tail.insert(ChunkSlot(slot), &out).unwrap();
    }
    let apfel = analyze_query("apfel", &cfg).unwrap();
    let apfel = apfel.first().unwrap();
    let slots =
        |t: &TextTail| -> Vec<u32> { t.postings(apfel).unwrap().map(|(s, _)| s.0).collect() };
    let bytes = tail.approx_bytes();

    let dead: roaring::RoaringBitmap = [1u32].into_iter().collect();
    tail.remove(&dead);
    assert_eq!(slots(&tail), [0, 2]);
    assert_eq!(tail.totals().n, 2);
    assert!(tail.doc_len(ChunkSlot(1)).is_none());
    assert!(tail.approx_bytes() < bytes);

    // Reihenfolge der Ziel-Slots ist beliebig; die Listen bleiben aufsteigend.
    let moved = tail.remap(&[(0, 7), (2, 3)].into_iter().collect()).unwrap();
    assert_eq!(slots(&moved), [3, 7]);
    assert_eq!(moved.totals(), tail.totals());
}

/// TX-5: Wörter unter 128 Byte, die an `max_depth = 8` scheitern, zählen in `splitter_limit_hits`.
#[test]
fn segmentgrenze_wird_in_splitter_limit_hits_gezaehlt() {
    let mut out = Analysis::default();
    // 9 bekannte Wörter aus `german_words.txt`, zusammen 34 Byte (< 128).
    analyze(
        "armdachglashaushofholzradtorwand",
        &AnalyzerConfig::default(),
        &mut out,
    )
    .unwrap();
    assert_eq!(out.splitter_limit_hits, 1);
    assert_eq!(out.terms.len(), 1);
    assert_eq!(
        out.terms.first().unwrap().as_str(),
        "armdachglashaushofholzradtorwand"
    );
}

/// S2a / TG-21: Golden-Liste deutscher Komposita (>= 500) und Negativfälle (>= 100) mit BLAKE3-Pin.
/// Bekannte Abweichungen des Zerlegers stehen getrennt in `golden/compounds_de_deviations.tsv`.
#[test]
fn komposita_golden_liste_und_abweichungen() {
    use contextra_text::morphology::{GermanCompoundSplitter, MorphologicalTokenizer};
    use std::collections::BTreeMap;

    const GOLDEN_RAW: &str = include_str!("golden/compounds_de.tsv");
    const DEVIATIONS_RAW: &str = include_str!("golden/compounds_de_deviations.tsv");
    const EXPECTED_GOLDEN_BLAKE3: &str =
        "d04c8bf11fa0a892277fd705533542157f687e7dd2106b568c5ea1571f3a659c";

    let actual_hash = blake3::hash(GOLDEN_RAW.as_bytes()).to_hex();
    assert_eq!(
        actual_hash.as_str(),
        EXPECTED_GOLDEN_BLAKE3,
        "Golden-Liste verändert! Aktueller BLAKE3: {}",
        actual_hash
    );

    let mut deviations: BTreeMap<&str, &str> = BTreeMap::new();
    for line in DEVIATIONS_RAW.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let (word, actual) = trimmed.split_once('\t').expect("TSV-Format Wort\\tIst");
        assert!(
            deviations.insert(word, actual).is_none(),
            "doppelte Abweichung: {word}"
        );
    }

    let splitter = GermanCompoundSplitter::new();
    let mut compounds = 0usize;
    let mut negatives = 0usize;
    let mut unexpected = Vec::new();

    for line in GOLDEN_RAW.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let (word, expected) = trimmed
            .split_once('\t')
            .expect("TSV-Format Wort\\tErwartet");
        if expected.contains('+') {
            compounds += 1;
        } else {
            assert_eq!(
                word, expected,
                "Negativfall muss auf sich selbst zeigen: {word}"
            );
            negatives += 1;
        }
        let got = splitter.decompose(word).join("+");
        // Alle Abweichungen sammeln, damit ein Lauf die ganze Liste nennt.
        if let Some(&known_got) = deviations.get(word) {
            if got == expected {
                unexpected.push(format!(
                    "{word}\tbehoben, aus der Abweichungsliste entfernen"
                ));
            } else if got != known_got {
                unexpected.push(format!("{word}\t{got}\t(bekannte Abweichung: {known_got})"));
            }
        } else if got != expected {
            unexpected.push(format!("{word}\t{got}\t(erwartet: {expected})"));
        }
    }

    assert!(compounds >= 500, "zu wenige Komposita: {compounds}");
    assert!(negatives >= 100, "zu wenige Negativfälle: {negatives}");
    assert!(
        unexpected.is_empty(),
        "unerwartete Abweichungen ({}):\n{}",
        unexpected.len(),
        unexpected.join("\n")
    );
}

/// B-403: Jeder verhaltensrelevante Eingang geht in den Abdruck ein; Grenzen nicht.
#[test]
fn fingerprint_reagiert_auf_jeden_eingang() {
    let basis = AnalyzerConfig::default();
    let fp = analyzer_fingerprint(&basis);
    assert_eq!(fp, analyzer_fingerprint(&basis), "deterministisch");

    let en = AnalyzerConfig {
        lang: Lang::En,
        ..basis
    };
    assert_ne!(fp, analyzer_fingerprint(&en), "Sprache");

    let legal = AnalyzerConfig {
        domains: DomainSet {
            legal: true,
            medical: false,
        },
        ..basis
    };
    let medical = AnalyzerConfig {
        domains: DomainSet {
            legal: false,
            medical: true,
        },
        ..basis
    };
    let beide = AnalyzerConfig {
        domains: DomainSet {
            legal: true,
            medical: true,
        },
        ..basis
    };
    let alle = [
        fp,
        analyzer_fingerprint(&legal),
        analyzer_fingerprint(&medical),
        analyzer_fingerprint(&beide),
    ];
    for (i, a) in alle.iter().enumerate() {
        for b in alle.iter().skip(i + 1) {
            assert_ne!(a, b, "DomainSet");
        }
    }

    let mut grenzen = basis;
    grenzen.limits.max_terms = basis.limits.max_terms.saturating_sub(1);
    assert_eq!(
        fp,
        analyzer_fingerprint(&grenzen),
        "Grenzen ändern keine Terme"
    );
}

fn terme(text: &str) -> Vec<String> {
    run(text, &AnalyzerConfig::default()).0
}

/// B-404: Kennungen bleiben als ganzes Token und werden zusätzlich zerlegt.
#[test]
fn kennung_bleibt_als_ganzes_token() {
    let t = terme("ERR-4021");
    assert!(
        ["err-4021", "err", "4021"]
            .iter()
            .all(|x| t.iter().any(|y| y == x)),
        "{t:?}"
    );
    let t = terme("base_link");
    assert!(
        ["base_link", "base", "link"]
            .iter()
            .all(|x| t.iter().any(|y| y == x)),
        "{t:?}"
    );
    let t = terme("/arm/joint_3");
    assert!(
        ["/arm/joint_3", "arm", "joint", "3"]
            .iter()
            .all(|x| t.iter().any(|y| y == x)),
        "{t:?}"
    );
    let t = terme("/arm/joint");
    assert!(
        ["/arm/joint", "arm", "joint"]
            .iter()
            .all(|x| t.iter().any(|y| y == x)),
        "{t:?}"
    );
    // Anfrage und Dokument treffen sich auf dem ganzen Token.
    let q = analyze_query("ERR-4021", &AnalyzerConfig::default()).unwrap();
    assert!(q.iter().any(|x| x.as_str() == "err-4021"));
}

/// Gewöhnliche Wörter ohne Kennungsform bleiben unverändert.
#[test]
fn gewoehnliche_woerter_sind_keine_kennung() {
    assert_eq!(terme("Haus Hof"), ["haus", "hof"]);
    let t = terme("Haus");
    assert!(!t.iter().any(|x| x.contains('_') || x.contains('/')));
}

#[test]
fn englisch_zerlegt_keine_komposita() {
    let en = AnalyzerConfig {
        lang: Lang::En,
        ..AnalyzerConfig::default()
    };
    assert_eq!(
        run("Bundesverfassungsgericht", &en).0,
        ["bundesverfassungsgericht"]
    );
}

/// Jede Vokabularauswahl hat ihr eigenes Lexikon; keines darf das andere überschreiben.
#[cfg(feature = "domain-vocabs")]
#[test]
fn vokabulare_wirken_einzeln() {
    use contextra_text::{DomainVocabulary, LegalDomainVocabulary, MedicalDomainVocabulary};
    for (domains, vocabulary) in [
        (
            DomainSet {
                legal: true,
                medical: false,
            },
            &LegalDomainVocabulary as &dyn DomainVocabulary,
        ),
        (
            DomainSet {
                legal: false,
                medical: true,
            },
            &MedicalDomainVocabulary as &dyn DomainVocabulary,
        ),
    ] {
        let cfg = AnalyzerConfig {
            domains,
            ..AnalyzerConfig::default()
        };
        for term in vocabulary.protected_terms() {
            assert!(!run(term, &cfg).0.is_empty(), "{term} wurde verworfen");
        }
    }
}
