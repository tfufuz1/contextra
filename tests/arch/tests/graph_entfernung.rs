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

/// Pfade entfallener Graph-Module (graph `G2`, `D-134`, angepasst an EPAG `D-200`/`D-202`:
/// `hyperedge.rs` und `percolation.rs` wurden laut SPEC §3.2/§7.1 wiederhergestellt).
const ENTFALLENE_PFADE: [&str; 5] = [
    "crates/contextra-graph/src/community",
    "crates/contextra-graph/src/community.rs",
    "crates/contextra-graph/src/path_rag",
    "crates/contextra-graph/src/cascade.rs",
    "crates/contextra-ports/src/graph.rs",
];

/// Port-Symbole entfallener Module; geprüft in `contextra-ports`, `contextra-testkit`, `contextra-graph`.
const ENTFALLENE_PORT_SYMBOLE: [&str; 4] = [
    "GraphCollectionMutation",
    "CommunityResolver",
    "path_rag_at",
    "graph-connectivity-health",
];

#[test]
fn g2_entfallene_graph_module_fehlen() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut verstoesse: Vec<String> = ENTFALLENE_PFADE
        .iter()
        .filter(|p| root.join(p).exists())
        .map(|p| format!("vorhanden: {p}"))
        .collect();
    for krate in ["contextra-ports", "contextra-testkit", "contextra-graph"] {
        let mut dateien = Vec::new();
        rs_dateien(&root.join("crates").join(krate), &mut dateien);
        dateien.push(root.join("crates").join(krate).join("Cargo.toml"));
        for datei in dateien {
            let Ok(src) = std::fs::read_to_string(&datei) else {
                continue;
            };
            let sauber = if datei.extension().is_some_and(|e| e == "rs") {
                strip_comments_and_strings(&src)
            } else {
                src
            };
            for sym in ENTFALLENE_PORT_SYMBOLE {
                if sauber.contains(sym) {
                    verstoesse.push(format!("{}: {sym}", datei.display()));
                }
            }
        }
    }
    if verstoesse.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "entfallene Graph-Module (D-134, graph G2): {verstoesse:#?}"
        ))
    }
}

/// Sperrklinke für die öffentliche Oberfläche von `contextra-graph` (graph `G2`, `GX-8`).
/// Nach EPAG-Wiederherstellung von `hyperedge.rs`, `percolation.rs` und `session_dag.rs`
/// (`D-200`, `D-202`, SPEC §3.2/§7.1) auf 107 eingerastet. Nur senken, nie unkontrolliert anheben.
const GRAPH_PUB_FN_MAX: usize = 107;

fn zaehle_pub_fn(src: &str) -> usize {
    strip_comments_and_strings(src)
        .lines()
        .map(str::trim_start)
        .filter(|z| z.starts_with("pub fn ") || z.starts_with("pub async fn "))
        .count()
}

#[test]
fn g2_graph_pub_fn_sperrklinke() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/contextra-graph/src");
    let mut dateien = Vec::new();
    rs_dateien(&root, &mut dateien);
    let mut summe = 0;
    for datei in &dateien {
        let rel = datei.strip_prefix(&root).map_err(|e| e.to_string())?;
        if rel.components().any(|c| c.as_os_str() == "tests") {
            continue;
        }
        let src = std::fs::read_to_string(datei)
            .map_err(|e| format!("{} nicht lesbar: {e}", datei.display()))?;
        summe += zaehle_pub_fn(&src);
    }
    if summe > GRAPH_PUB_FN_MAX {
        return Err(format!(
            "contextra-graph hat {summe} pub fn, erlaubt {GRAPH_PUB_FN_MAX} (GX-8)"
        ));
    }
    Ok(())
}

/// `bincode` (`RUSTSEC-2025-0141`) und `arc-swap` entfallen im Graph (graph `G3`, `D-33`, `D-134`).
const G3_VERBOTENE_ABHAENGIGKEITEN: [&str; 2] = ["bincode", "arc-swap"];

/// Liefert die verbotenen Abhängigkeiten aus den `[dependencies]`-Abschnitten eines Manifests.
fn verbotene_abhaengigkeiten(manifest: &str) -> Vec<&'static str> {
    let mut in_deps = false;
    let mut treffer = Vec::new();
    for zeile in manifest.lines().map(str::trim) {
        if zeile.starts_with('[') {
            in_deps = zeile == "[dependencies]" || zeile == "[dev-dependencies]";
            continue;
        }
        if !in_deps {
            continue;
        }
        let name = zeile.split(['=', ' ', '.']).next().unwrap_or("");
        for dep in G3_VERBOTENE_ABHAENGIGKEITEN {
            if name == dep && !treffer.contains(&dep) {
                treffer.push(dep);
            }
        }
    }
    treffer
}

#[test]
fn g3_graph_ohne_bincode_und_arc_swap() -> Result<(), String> {
    let manifest =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/contextra-graph/Cargo.toml");
    let src = std::fs::read_to_string(&manifest).map_err(|e| e.to_string())?;
    let treffer = verbotene_abhaengigkeiten(&src);
    if treffer.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "contextra-graph hängt ab von {treffer:?} (graph G3)"
        ))
    }
}

/// types `F1.5` Schritt 4 (`D-126`, `W-53`): `contextra-types` ohne `bincode`, auch nicht in Tests.
#[test]
fn f15_types_ohne_bincode() -> Result<(), String> {
    let manifest =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/contextra-types/Cargo.toml");
    let src = std::fs::read_to_string(&manifest).map_err(|e| e.to_string())?;
    let treffer = verbotene_abhaengigkeiten(&src);
    if treffer.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "contextra-types hängt ab von {treffer:?} (types F1.5)"
        ))
    }
}

#[test]
fn g3_selbsttest_abhaengigkeitssuche() {
    let probe = "[dependencies]\nbincode = { workspace = true }\narc-swap = \"1.7\"\n[features]\nbincode = []\n";
    assert_eq!(
        verbotene_abhaengigkeiten(probe),
        vec!["bincode", "arc-swap"]
    );
    assert!(verbotene_abhaengigkeiten("[features]\nbincode = []\n").is_empty());
}

/// Liefert die Einträge der Liste `default-members` aus dem Root-Manifest.
fn default_members(manifest: &str) -> Vec<String> {
    let Some(start) = manifest.find("default-members") else {
        return Vec::new();
    };
    let rest = manifest.get(start..).unwrap_or_default();
    let Some(ende) = rest.find(']') else {
        return Vec::new();
    };
    rest.get(..ende)
        .unwrap_or_default()
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// `I-GRA-1`/`D-73` (graph `G4`): der Graph ist kein `default-member`.
#[test]
fn g4_graph_nicht_in_default_members() -> Result<(), String> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");
    let src = std::fs::read_to_string(&manifest).map_err(|e| e.to_string())?;
    let members = default_members(&src);
    if members.is_empty() {
        return Err("Root-Manifest ohne `default-members`".into());
    }
    if members.iter().any(|m| m.ends_with("contextra-graph")) {
        return Err("contextra-graph steht in `default-members` (graph G4, D-73)".into());
    }
    Ok(())
}

#[test]
fn g4_selbsttest_default_members() {
    let probe = "[workspace]\nmembers = [\"a\"]\ndefault-members = [\n    \"crates/x\",\n    \"crates/contextra-graph\",\n]\n";
    assert_eq!(
        default_members(probe),
        vec!["crates/x", "crates/contextra-graph"]
    );
}

/// Dateien, die den `GraphIndex`-Vertrag definieren oder implementieren (`I-GRA-4`).
const GRAPH_TRAIT_DATEIEN: [&str; 2] = [
    "crates/contextra-ports/src/graph_index.rs",
    "crates/contextra-graph/src/csr/graph_index/mod.rs",
];

/// Liefert die Verstöße gegen `I-GRA-4`: `async`, `.await`, `BoxFuture` oder `tokio` im Code.
fn async_spuren(src: &str) -> Vec<&'static str> {
    let code = strip_comments_and_strings(src);
    ["async ", ".await", "BoxFuture", "tokio"]
        .into_iter()
        .filter(|m| code.contains(m))
        .collect()
}

/// `I-GRA-4` (graph `G4`, `D-72`): `GraphIndex` ist synchron und ohne I/O.
#[test]
fn g4_graph_index_synchron() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut verstoesse = Vec::new();
    for rel in GRAPH_TRAIT_DATEIEN {
        let src = std::fs::read_to_string(root.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
        let treffer = async_spuren(&src);
        if !treffer.is_empty() {
            verstoesse.push(format!("{rel}: {treffer:?}"));
        }
    }
    if verstoesse.is_empty() {
        Ok(())
    } else {
        Err(format!("I-GRA-4 verletzt (graph G4): {verstoesse:#?}"))
    }
}

#[test]
fn g4_selbsttest_async_spuren() {
    assert_eq!(
        async_spuren("fn a<'a>(&'a self) -> BoxFuture<'a, ()> { Box::pin(async move {}) }"),
        vec!["async ", "BoxFuture"]
    );
    assert!(async_spuren("// async BoxFuture tokio\nfn a(&self) -> usize { 1 }").is_empty());
}

/// Dateien, in denen `TxId` als Schreib-Transaktion oder Datenmodell-Metadatum erlaubt bleibt (`I-GRA-5`).
/// Der Persistenz-Adapter schreibt über `StorageEngine` (bis `G7`); `hyperedge.rs` und
/// `session_dag.rs` tragen `Option<TxId>` nur als Metadatenfeld, nicht als Sichtbarkeitsfilter.
const TXID_ERLAUBT: [&str; 4] = [
    "graph_persist.rs",
    "test_doubles.rs",
    "hyperedge.rs",
    "session_dag.rs",
];

/// Schneidet Testmodule (`#[cfg(test)] mod …`) ab und entfernt Kommentare und Zeichenketten.
fn produktionscode(src: &str) -> String {
    let code = strip_comments_and_strings(src);
    let ende = code
        .match_indices("#[cfg(test)]")
        .find(|(i, m)| {
            code.get(i + m.len()..)
                .is_some_and(|rest| rest.trim_start().starts_with("mod "))
        })
        .map_or(code.len(), |(i, _)| i);
    code.get(..ende).unwrap_or_default().to_string()
}

/// `I-GRA-5` (graph `G5`, `D-150`): keine Sichtbarkeitsentscheidung im Graph nutzt `TxId`.
#[test]
fn g5_graph_sichtbarkeit_ohne_txid() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/contextra-graph/src");
    let mut dateien = Vec::new();
    rs_dateien(&root, &mut dateien);
    if dateien.is_empty() {
        return Err(format!("keine Quellen unter {}", root.display()));
    }
    let mut verstoesse = Vec::new();
    for pfad in dateien {
        let name = pfad
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        // Nur relativ zur Wurzel prüfen: der Wurzelpfad selbst enthält `tests/arch`.
        let relativ = pfad.strip_prefix(&root).unwrap_or(&pfad);
        let ist_testdatei = relativ.components().any(|c| c.as_os_str() == "tests");
        if ist_testdatei || TXID_ERLAUBT.contains(&name) {
            continue;
        }
        let src = std::fs::read_to_string(&pfad).map_err(|e| format!("{}: {e}", pfad.display()))?;
        if produktionscode(&src).contains("TxId") {
            verstoesse.push(pfad.display().to_string());
        }
    }
    if verstoesse.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "I-GRA-5 verletzt (graph G5, D-150): {verstoesse:#?}"
        ))
    }
}

#[test]
fn g5_selbsttest_produktionscode() {
    assert!(produktionscode("fn a(t: TxId) {}").contains("TxId"));
    assert!(
        !produktionscode("// TxId\nfn a() {}\n#[cfg(test)]\nmod tests { use TxId; }")
            .contains("TxId")
    );
    // `#[cfg(test)]` an einer Funktion schneidet nicht ab.
    assert!(produktionscode("#[cfg(test)]\nfn h() {}\nfn a(t: TxId) {}").contains("TxId"));
}

/// `B-03` (`RUSTSEC-2025-0141`): `bincode` ist aus dem gesamten Abhängigkeitsbaum entfernt.
#[test]
fn b03_workspace_ohne_bincode() -> Result<(), String> {
    let lock = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
    let src = std::fs::read_to_string(&lock).map_err(|e| e.to_string())?;
    if src.lines().any(|zeile| zeile == "name = \"bincode\"") {
        Err("Cargo.lock enthält `bincode`".into())
    } else {
        Ok(())
    }
}
