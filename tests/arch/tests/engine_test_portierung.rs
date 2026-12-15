//! Ratsche `ENGINE_TEST_PORTIERUNG` (Wurzel-PLAN P0.2, Anhang C, RF-6; engine `PLAN.md` Schritt 7).
//!
//! Jede `.rs`-Datei unter `crates/contextra-engine/tests/` ist genau eines von:
//! eigenes `[[test]]`-Ziel in `Cargo.toml`, per `#[path]` in `integration.rs` eingebunden,
//! oder Eintrag in [`ENGINE_TEST_PORTIERUNG`]. Die Liste darf nur schrumpfen: Wer eine Datei
//! portiert, entfernt den Eintrag und senkt [`OBERGRENZE`]. Klassen nach Anhang C:
//! `L` entferntes Feature, `C` Crash, `T` Alt-Transaktionen, `S` Suche, `G` Graph,
//! `K` Kernverhalten.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

struct Eintrag {
    datei: &'static str,
    klasse: char,
    ziel: &'static str,
    seit: &'static str,
}

/// Nicht portierte Testdateien der Engine. Nur sinkend.
const ENGINE_TEST_PORTIERUNG: &[Eintrag] = &[];

/// Obergrenze der Liste (Ratsche). Nach jeder Portierung senken, nie anheben.
const OBERGRENZE: usize = 0;

fn tests_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/contextra-engine/tests")
}

/// Dateinamen aus `path = "tests/x.rs"` (Cargo.toml) und `#[path = "x.rs"]` (integration.rs).
fn eingebunden(cargo: &str, integration: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for zeile in cargo.lines() {
        if let Some(rest) = zeile.trim().strip_prefix("path = \"tests/") {
            set.insert(rest.trim_end_matches('"').to_string());
        }
    }
    for zeile in integration.lines() {
        if let Some(rest) = zeile.trim().strip_prefix("#[path = \"") {
            set.insert(rest.trim_end_matches("\"]").to_string());
        }
    }
    set
}

/// Liefert alle Verstöße; leer heißt grün.
fn pruefe(
    vorhanden: &BTreeSet<String>,
    eingebunden: &BTreeSet<String>,
    liste: &[Eintrag],
    obergrenze: usize,
) -> Vec<String> {
    let mut fehler = Vec::new();
    let mut gelistet = BTreeSet::new();
    for e in liste {
        if !"LCTSGKE".contains(e.klasse) || e.ziel.is_empty() || e.seit.len() != 10 {
            fehler.push(format!("{}: Klasse, Ziel oder Datum ungültig", e.datei));
        }
        if !gelistet.insert(e.datei.to_string()) {
            fehler.push(format!("{}: doppelt gelistet", e.datei));
        }
        if !vorhanden.contains(e.datei) {
            fehler.push(format!(
                "{}: gelistet, aber nicht vorhanden; Eintrag streichen",
                e.datei
            ));
        }
        if eingebunden.contains(e.datei) {
            fehler.push(format!(
                "{}: eingebunden und gelistet; Eintrag streichen",
                e.datei
            ));
        }
    }
    for d in vorhanden {
        if !eingebunden.contains(d) && !gelistet.contains(d) {
            fehler.push(format!(
                "{d}: weder Testziel noch in ENGINE_TEST_PORTIERUNG"
            ));
        }
    }
    if liste.len() > obergrenze {
        fehler.push(format!("Liste wächst: {} > {obergrenze}", liste.len()));
    }
    fehler
}

#[test]
fn engine_test_portierung_ratsche() -> Result<(), String> {
    let dir = tests_dir();
    let io = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    let mut vorhanden = BTreeSet::new();
    for eintrag in std::fs::read_dir(&dir).map_err(|e| io(&dir, e))? {
        let name = eintrag.map_err(|e| io(&dir, e))?.file_name();
        let name = name.to_string_lossy().into_owned();
        if name.ends_with(".rs") {
            vorhanden.insert(name);
        }
    }
    let lies = |p: PathBuf| std::fs::read_to_string(&p).map_err(|e| io(&p, e));
    let cargo = lies(dir.join("../Cargo.toml"))?;
    let integration = lies(dir.join("integration.rs"))?;
    let fehler = pruefe(
        &vorhanden,
        &eingebunden(&cargo, &integration),
        ENGINE_TEST_PORTIERUNG,
        OBERGRENZE,
    );
    assert!(
        fehler.is_empty(),
        "ENGINE_TEST_PORTIERUNG:\n{}",
        fehler.join("\n")
    );
    Ok(())
}

/// Rot-Probe (R-12): verwaiste Datei, wachsende Liste und veralteter Eintrag fallen auf.
#[test]
fn engine_test_portierung_rot_probe() {
    let vorhanden: BTreeSet<String> = ["a.rs", "b.rs"].map(String::from).into();
    let eingebunden: BTreeSet<String> = ["a.rs"].map(String::from).into();
    let leer: &[Eintrag] = &[];
    assert_eq!(
        pruefe(&vorhanden, &eingebunden, leer, 0).len(),
        1,
        "verwaiste Datei"
    );
    let liste = [
        Eintrag {
            datei: "b.rs",
            klasse: 'K',
            ziel: "x",
            seit: "2026-12-11",
        },
        Eintrag {
            datei: "weg.rs",
            klasse: 'K',
            ziel: "x",
            seit: "2026-12-11",
        },
    ];
    let f = pruefe(&vorhanden, &eingebunden, &liste, 1);
    assert!(f.iter().any(|m| m.contains("weg.rs")), "{f:?}");
    assert!(f.iter().any(|m| m.contains("wächst")), "{f:?}");
    assert!(pruefe(&vorhanden, &eingebunden, &liste[..1], 1).is_empty());
}
