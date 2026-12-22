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

/// Jedes Stück bleibt unter der Obergrenze, nichts fehlt, gleiche Eingabe ergibt gleiches.
fn assert_vollstaendig_und_begrenzt(doc: &str) -> Vec<Section> {
    let s = markdown(doc);
    assert_eq!(s, markdown(doc), "nicht deterministisch");
    assert!(s.iter().all(|c| c.text.chars().count() <= MAX_CHARS));
    let ohne_leerraum = |t: &str| t.split_whitespace().collect::<String>();
    let teile: String = s.iter().map(|c| ohne_leerraum(&c.text)).collect();
    assert_eq!(teile, ohne_leerraum(doc), "Text fehlt oder ist doppelt");
    s
}

#[test]
fn ueberschrift_im_codeblock_setzt_keine_grenze() {
    let s = markdown("# Echt\n\n~~~rust\n## Keine Überschrift\n~~~\n");
    assert_eq!(s.len(), 1, "{s:#?}");
    assert_eq!(path(&s[0]), ["Echt"]);
}

#[test]
fn grosser_codeblock_bleibt_vollstaendig_und_begrenzt() {
    let zeilen: String = (0..3000)
        .map(|i| format!("    print('Line {i}')\n"))
        .collect();
    let s = assert_vollstaendig_und_begrenzt(&format!("```python\n{zeilen}```"));
    assert!(s.len() > 1);
}

#[test]
fn grosse_tabelle_bleibt_vollstaendig_und_begrenzt() {
    let zeilen: String = (0..500)
        .map(|i| format!("| {i} | User_{i} | Role_{i} |\n"))
        .collect();
    let s =
        assert_vollstaendig_und_begrenzt(&format!("| ID | Name | Role |\n|---|---|---|\n{zeilen}"));
    assert!(s.len() > 1);
}

#[test]
fn nur_ueberschriften_bleiben_durchsuchbar() {
    assert_vollstaendig_und_begrenzt("# Title\n\n## Section 1\n\n### Sub 1");
}

#[test]
fn acht_mib_werden_vollstaendig_zerlegt() {
    let zeile = "Dies ist ein typischer Absatz. Er prüft große Dokumente.\n";
    assert_vollstaendig_und_begrenzt(&zeile.repeat((8 << 20) / zeile.len() + 1));
}

#[test]
fn lange_ueberschrift_wird_nicht_in_jeden_pfad_kopiert() {
    let titel = "T".repeat(100_000);
    let s = markdown(&format!("# {titel}\n\n{}", absatz("Absatz", 20_000)));
    assert!(s.len() > 10);
    assert!(s.iter().all(|c| path(c)[0].chars().count() <= 200));
    assert!(s.iter().all(|c| c.text.chars().count() <= MAX_CHARS));
}
