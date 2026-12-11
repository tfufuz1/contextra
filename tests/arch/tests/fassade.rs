//! Gate Fassade (arch Schritt 4, `F0.2`, `D-141`; Gegenstück `contextra` Schritt 1).
//!
//! - **I-FAS-1:** `cli` und `mcp` kommen ohne Kante zu `engine`, `store` und
//!   `infer-http` aus; sie komponieren ausschließlich über die Fassade `contextra`.
//! - **I-FAS-2:** `impl Contextra` hat höchstens 20 öffentliche Methoden;
//!   Verwaltung liegt hinter `admin()`.

use contextra_arch_tests::{load_crates, strip_comments_and_strings};
use std::path::{Path, PathBuf};

/// Nutzer der Fassade.
const NUTZER: [&str; 2] = ["contextra-cli", "contextra-mcp"];
/// Crates, die nur die Fassade selbst einbinden darf.
const HINTER_FASSADE: [&str; 3] = [
    "contextra-engine",
    "contextra-store",
    "contextra-infer-http",
];
/// Obergrenze öffentlicher Methoden auf `Contextra` (I-FAS-2).
const MAX_PUB_FN: usize = 20;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Verbotene Kanten `(nutzer, ziel)` für die gegebene Abhängigkeitsliste.
fn verbotene_kanten<'a>(nutzer: &'a str, deps: &'a [String]) -> Vec<String> {
    deps.iter()
        .filter(|d| HINTER_FASSADE.contains(&d.as_str()))
        .map(|d| format!("{nutzer} → {d}"))
        .collect()
}

/// Zählt `pub fn`/`pub async fn` in allen `impl Contextra {…}`-Blöcken.
fn pub_fn_in_impl_contextra(src: &str) -> usize {
    let sauber = strip_comments_and_strings(src);
    let mut anzahl = 0;
    let mut rest = sauber.as_str();
    while let Some(pos) = rest.find("impl Contextra {") {
        let block = rest.get(pos + "impl Contextra {".len()..).unwrap_or("");
        let mut tiefe = 1usize;
        let mut ende = block.len();
        for (i, c) in block.char_indices() {
            match c {
                '{' => tiefe += 1,
                '}' => {
                    tiefe -= 1;
                    if tiefe == 0 {
                        ende = i;
                        break;
                    }
                }
                _ => {}
            }
        }
        let inhalt = block.get(..ende).unwrap_or("");
        anzahl += inhalt.matches("pub fn ").count() + inhalt.matches("pub async fn ").count();
        rest = block.get(ende..).unwrap_or("");
    }
    anzahl
}

fn rs_dateien(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(eintraege) = std::fs::read_dir(dir) else {
        return;
    };
    for eintrag in eintraege.flatten() {
        let pfad = eintrag.path();
        if pfad.is_dir() {
            rs_dateien(&pfad, out);
        } else if pfad.extension().is_some_and(|e| e == "rs") {
            out.push(pfad);
        }
    }
}

#[test]
fn fas1_nutzer_ohne_kante_hinter_die_fassade() -> Result<(), String> {
    let crates = load_crates(&root())?;
    let mut verstoesse = Vec::new();
    for nutzer in NUTZER {
        let krate = crates
            .iter()
            .find(|k| k.name == nutzer)
            .ok_or_else(|| format!("Crate {nutzer} fehlt im Workspace"))?;
        verstoesse.extend(verbotene_kanten(nutzer, &krate.deps));
    }
    if verstoesse.is_empty() {
        Ok(())
    } else {
        Err(format!("I-FAS-1 verletzt: {verstoesse:?}"))
    }
}

#[test]
fn fas2_contextra_hoechstens_20_pub_fn() -> Result<(), String> {
    let mut dateien = Vec::new();
    rs_dateien(&root().join("crates/contextra/src"), &mut dateien);
    let mut summe = 0;
    for datei in &dateien {
        let src = std::fs::read_to_string(datei)
            .map_err(|e| format!("{} nicht lesbar: {e}", datei.display()))?;
        summe += pub_fn_in_impl_contextra(&src);
    }
    if summe == 0 {
        return Err("kein `impl Contextra` gefunden; Gate prüft ins Leere".into());
    }
    if summe > MAX_PUB_FN {
        return Err(format!(
            "I-FAS-2 verletzt: {summe} pub fn auf Contextra (≤ {MAX_PUB_FN})"
        ));
    }
    Ok(())
}

/// Rot-Probe (R-12): beide Prüfungen erkennen Verstöße.
#[test]
fn fassaden_gate_erkennt_verstoesse() {
    let deps = vec!["contextra".to_string(), "contextra-infer-http".to_string()];
    assert_eq!(
        verbotene_kanten("contextra-cli", &deps),
        vec!["contextra-cli → contextra-infer-http".to_string()]
    );
    let src = "impl Contextra {\n    pub fn a(&self) { if x { } }\n    pub async fn b(&self) {}\n    fn privat() {}\n}\n\
               impl Other { pub fn c() {} }\n// pub fn kommentar()\n";
    assert_eq!(pub_fn_in_impl_contextra(src), 2);
    let viele: String = (0..=MAX_PUB_FN)
        .map(|i| format!("pub fn f{i}() {{}}\n"))
        .collect();
    assert!(pub_fn_in_impl_contextra(&format!("impl Contextra {{\n{viele}}}")) > MAX_PUB_FN);
}
