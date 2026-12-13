//! Golden-Tests des zeichenbasierten Abschnitts-Chunkers (PS §6.3, `D-159`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use contextra_ingest::format::FormatId;
use contextra_ingest::ir::{BlockKind, Boundary, DocumentIr, Locator};
use contextra_ingest::sections::{sections, Section, MAX_CHARS, TARGET_CHARS};

fn markdown(text: &str) -> Vec<Section> {
    let mut ir = DocumentIr::new(FormatId::Markdown);
    ir.push(BlockKind::Raw { text: text.into() }, Locator::default());
    sections(&ir)
}

fn path(s: &Section) -> Vec<&str> {
    s.heading_path.iter().map(String::as_str).collect()
}

fn absatz(wort: &str, zeichen: usize) -> String {
    let satz = format!("{wort} steht im Vertrag und gilt. ");
    satz.repeat(zeichen / satz.len() + 1)
}

#[test]
fn ueberschriften_setzen_harte_grenzen_und_tragen_den_pfad() {
    let doc = format!(
        "# Vertrag\n\n## Fristen\n\n{}\n\n## Kosten\n\n{}\n",
        absatz("Frist", 300),
        absatz("Kosten", 300)
    );
    let s = markdown(&doc);
    assert_eq!(s.len(), 2, "{s:#?}");
    assert_eq!(path(&s[0]), ["Vertrag", "Fristen"]);
    assert_eq!(path(&s[1]), ["Vertrag", "Kosten"]);
    // Die Überschriften bleiben durchsuchbar.
    assert!(s[0].text.starts_with("# Vertrag\n\n## Fristen\n\nFrist"));
    assert!(s[1].text.starts_with("## Kosten\n\n"));
}

#[test]
fn absaetze_werden_bis_zur_zielgroesse_gefuellt() {
    let doc = (0..10)
        .map(|_| absatz("Absatz", 300))
        .collect::<Vec<_>>()
        .join("\n\n");
    let s = markdown(&doc);
    assert!(s.len() >= 3);
    assert!(s.iter().all(|c| c.text.chars().count() <= TARGET_CHARS));
}

#[test]
fn ueberlaenge_wird_an_satzgrenzen_geteilt() {
    let s = markdown(&absatz("Überlänge", 6_000));
    assert!(s.len() >= 6);
    for c in &s {
        assert!(c.text.chars().count() <= MAX_CHARS);
        assert!(c.text.trim_end().ends_with('.'), "{:?}", c.text);
    }
}

#[test]
fn text_ohne_satz_und_wortgrenzen_haelt_die_obergrenze() {
    let s = markdown(&"ü".repeat(5_000));
    assert!(s.iter().all(|c| c.text.chars().count() <= MAX_CHARS));
    assert_eq!(
        s.iter().map(|c| c.text.chars().count()).sum::<usize>(),
        5_000
    );
}

#[test]
fn kurze_reste_werden_nur_im_selben_pfad_zusammengelegt() {
    let doc = format!(
        "# A\n\n{}\n\nKurzer Rest.\n\n# B\n\nAuch kurz.\n",
        absatz("Lang", 990)
    );
    let s = markdown(&doc);
    assert_eq!(s.len(), 2, "{s:#?}");
    assert!(s[0].text.ends_with("Kurzer Rest."));
    assert_eq!(path(&s[1]), ["B"]);
}

#[test]
fn ueberschriften_ab_ebene_vier_trennen_nicht() {
    let s = markdown("# A\n\nEins.\n\n#### Detail\n\nZwei.\n");
    assert_eq!(s.len(), 1);
    assert!(s[0].text.contains("#### Detail"));
}

#[test]
fn seiten_grenzen_tragen_die_seitenzahl() {
    let mut ir = DocumentIr::new(FormatId::Pdf);
    for n in 1..=2 {
        ir.push(
            BlockKind::Boundary(Boundary::Page { number: n }),
            Locator::default(),
        );
        ir.push(
            BlockKind::Paragraph {
                text: format!("Seite {n} Inhalt."),
            },
            Locator::default(),
        );
    }
    let pages: Vec<_> = sections(&ir).iter().map(|c| c.page).collect();
    assert_eq!(pages, [Some(1), Some(2)]);
}

#[test]
fn leeres_dokument_ergibt_keine_abschnitte() {
    assert!(markdown("").is_empty());
    assert!(markdown("\n\n---\n\n").is_empty());
}
