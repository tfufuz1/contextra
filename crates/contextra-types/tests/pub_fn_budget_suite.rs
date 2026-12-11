//! Gate für PLAN Schritt 8 (`RP-4`): Die öffentliche Fläche von `contextra-types` bleibt
//! klein. Gezählt werden Zeilen, die nach Einrückung mit `pub fn ` beginnen, in allen
//! Rust-Dateien unter `src/` (Tests in `src` eingeschlossen; sie enthalten kein `pub fn`).

use std::path::Path;

/// Obergrenze aus PLAN §10 Schritt 8. Nicht anheben, um grün zu werden.
const PUB_FN_LIMIT: usize = 150;

fn count_pub_fns(dir: &Path) -> std::io::Result<usize> {
    let mut total = 0;
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            total += count_pub_fns(&path)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            total += std::fs::read_to_string(&path)?
                .lines()
                .filter(|l| l.trim_start().starts_with("pub fn "))
                .count();
        }
    }
    Ok(total)
}

#[test]
fn pub_fn_count_within_budget() -> std::io::Result<()> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let count = count_pub_fns(&src)?;
    assert!(
        count <= PUB_FN_LIMIT,
        "contextra-types hat {count} `pub fn`, erlaubt sind {PUB_FN_LIMIT}"
    );
    Ok(())
}
