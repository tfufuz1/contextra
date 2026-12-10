//! Gate „entfallene Graph-Module bleiben draußen“ (graph `G1`, `F1.7`, `D-134`).
//!
//! Community-Erkennung, Perkolation, PathRAG, Hyperkanten und Kaskaden-Invalidierung
//! entfallen. Engine, Fassade, CLI und MCP dürfen keines dieser Symbole nutzen.
//! Kommentare und Zeichenketten zählen nicht (`strip_comments_and_strings`).

use contextra_arch_tests::strip_comments_and_strings;
use std::path::{Path, PathBuf};

/// Verbotene Symbole entfallener Graph-Module.
const VERBOTEN: [&str; 10] = [
    "contextra_graph::cascade",
    "contextra_graph::hyperedge",
    "contextra_graph::community",
    "contextra_graph::percolation",
    "contextra_graph::path_rag",
    "cascade_invalidate",
    "HyperEdge",
    "detect_communities",
    "compute_percolation",
    "path_rag",
];

/// Verzeichnisse, die geprüft werden (Engine, Fassade, CLI, MCP).
const GEPRUEFT: [&str; 4] = [
    "crates/contextra-engine/src",
    "crates/contextra/src",
    "crates/contextra-cli/src",
    "crates/contextra-mcp/src",
];

/// Liefert `(Symbol, Zeile)` für jeden Treffer in bereinigtem Quelltext.
fn treffer_in_quelle(src: &str) -> Vec<(&'static str, usize)> {
    let sauber = strip_comments_and_strings(src);
    let mut treffer = Vec::new();
    for (nr, zeile) in sauber.lines().enumerate() {
        for sym in VERBOTEN {
            if zeile.contains(sym) {
                treffer.push((sym, nr + 1));
            }
        }
    }
    treffer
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
fn g1_entfallene_graph_symbole_bleiben_draussen() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut verstoesse = Vec::new();
    for rel in GEPRUEFT {
        let dir = root.join(rel);
        if !dir.is_dir() {
            return Err(format!("geprüftes Verzeichnis fehlt: {rel}"));
        }
        let mut dateien = Vec::new();
        rs_dateien(&dir, &mut dateien);
        for datei in dateien {
            let src = std::fs::read_to_string(&datei)
                .map_err(|e| format!("{} nicht lesbar: {e}", datei.display()))?;
            for (sym, zeile) in treffer_in_quelle(&src) {
                verstoesse.push(format!("{}:{zeile}: {sym}", datei.display()));
            }
        }
    }
    if verstoesse.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "entfallene Graph-Module (D-134, graph G1) werden genutzt: {verstoesse:#?}"
        ))
    }
}

/// Selbsttest: Treffer im Code zählen, in Kommentaren und Zeichenketten nicht.
#[test]
fn g1_selbsttest_symbolsuche() -> Result<(), String> {
    let sauber = "// HyperEdge im Kommentar\nlet s = \"path_rag\";\n";
    if !treffer_in_quelle(sauber).is_empty() {
        return Err("Kommentar oder Zeichenkette als Treffer gezählt".into());
    }
    let roh = "use contextra_graph::hyperedge::HyperEdge;\n";
    let t = treffer_in_quelle(roh);
    if t.len() != 2 || t.iter().any(|(_, z)| *z != 1) {
        return Err(format!("erwartet 2 Treffer in Zeile 1, war {t:?}"));
    }
    Ok(())
}
