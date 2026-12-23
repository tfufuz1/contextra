//! `B-405`: `contextra-text` bleibt synchron (Ring 0, `SPEC-IMPL-DR2` §2.4).

use std::path::{Path, PathBuf};

const VERBOTEN: [&str; 4] = ["async fn", ".await", "futures::", "tokio"];

fn rust_dateien(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry
            .map_err(|e| format!("{}: {e}", dir.display()))?
            .path();
        if path.is_dir() {
            rust_dateien(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

/// Weder Quellcode noch Manifest (auch nicht für Tests) bringen eine Async-Laufzeit mit.
#[test]
fn text_kein_async_im_kern() -> Result<(), String> {
    let krate = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/contextra-text");
    let mut dateien = vec![krate.join("Cargo.toml")];
    for dir in ["src", "tests", "benches"] {
        rust_dateien(&krate.join(dir), &mut dateien)?;
    }
    assert!(dateien.len() > 5, "Scan findet die Quellen nicht");
    let mut funde = Vec::new();
    for datei in dateien {
        let text =
            std::fs::read_to_string(&datei).map_err(|e| format!("{}: {e}", datei.display()))?;
        for (nr, zeile) in text.lines().enumerate() {
            let zeile = zeile.trim();
            if zeile.starts_with("//") || zeile.starts_with('#') {
                continue;
            }
            let manifest_futures = datei.ends_with("Cargo.toml") && zeile.starts_with("futures");
            if manifest_futures || VERBOTEN.iter().any(|v| zeile.contains(v)) {
                funde.push(format!("{}:{}: {zeile}", datei.display(), nr + 1));
            }
        }
    }
    assert!(funde.is_empty(), "Async im Textkern:\n{}", funde.join("\n"));
    Ok(())
}
