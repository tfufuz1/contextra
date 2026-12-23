//! Gate „eine `clippy.toml`-Quelle“ (graph `G0`, Befund `GX-1`).
//!
//! Clippy liest nur die nächstgelegene `clippy.toml` und führt nichts zusammen.
//! Eine crate-eigene Datei verdeckt deshalb still die P28-Verbotsliste und die
//! D-93-Regeln der Root-Datei (SPEC §4). Erlaubt ist nur die Root-Datei.

use std::path::{Path, PathBuf};

const KONFIG_NAMEN: [&str; 2] = ["clippy.toml", ".clippy.toml"];
const UEBERSPRINGEN: [&str; 4] = ["target", ".git", "node_modules", "fuzz/target"];

/// Liefert alle Clippy-Konfigurationen unterhalb von `root` außer der Root-Datei.
fn fremde_konfigs(root: &Path) -> Vec<PathBuf> {
    let mut treffer = Vec::new();
    let mut offen = vec![root.to_path_buf()];
    while let Some(dir) = offen.pop() {
        let Ok(eintraege) = std::fs::read_dir(&dir) else {
            continue;
        };
        for eintrag in eintraege.flatten() {
            let pfad = eintrag.path();
            let name = eintrag.file_name().to_string_lossy().into_owned();
            if pfad.is_dir() {
                let rel = pfad.strip_prefix(root).unwrap_or(&pfad);
                let rel = rel.to_string_lossy().replace('\\', "/");
                if !UEBERSPRINGEN
                    .iter()
                    .any(|s| rel == *s || rel.ends_with(&format!("/{s}")))
                {
                    offen.push(pfad);
                }
            } else if KONFIG_NAMEN.contains(&name.as_str()) && dir != root {
                treffer.push(pfad);
            }
        }
    }
    treffer.sort();
    treffer
}

fn repo_root() -> Result<PathBuf, String> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| format!("Repo-Wurzel nicht auflösbar: {e}"))
}

#[test]
fn g0_nur_eine_clippy_konfiguration() -> Result<(), String> {
    let root = repo_root()?;
    if !root.join("clippy.toml").is_file() {
        return Err("Root-clippy.toml fehlt".into());
    }
    let fremde = fremde_konfigs(&root);
    if fremde.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "crate-eigene Clippy-Konfiguration verdeckt die Root-Verbotsliste (GX-1); \
             Regeln in die Root-clippy.toml heben: {fremde:?}"
        ))
    }
}

/// Selbsttest: Das Gate erkennt eine verschachtelte Datei und ignoriert Root und `target`.
#[test]
fn g0_selbsttest_erkennt_crate_konfig() -> Result<(), String> {
    let io = |e: std::io::Error| e.to_string();
    let tmp = std::env::temp_dir().join(format!("arch-clippy-selbsttest-{}", std::process::id()));
    if tmp.exists() {
        std::fs::remove_dir_all(&tmp).map_err(io)?;
    }
    std::fs::create_dir_all(tmp.join("crates/a")).map_err(io)?;
    std::fs::create_dir_all(tmp.join("target/x")).map_err(io)?;
    std::fs::write(tmp.join("clippy.toml"), "").map_err(io)?;
    std::fs::write(tmp.join("target/x/clippy.toml"), "").map_err(io)?;
    let ohne = fremde_konfigs(&tmp);

    std::fs::write(tmp.join("crates/a/.clippy.toml"), "").map_err(io)?;
    let mit = fremde_konfigs(&tmp);
    std::fs::remove_dir_all(&tmp).map_err(io)?;

    if !ohne.is_empty() {
        return Err(format!("Root und target dürfen nicht zählen: {ohne:?}"));
    }
    if mit.len() != 1 {
        return Err(format!(
            "verschachtelte Konfiguration muss auffallen: {mit:?}"
        ));
    }
    Ok(())
}
