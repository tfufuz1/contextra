// FILE-CONTEXT
// ZWECK: Strukturgate für INV-VEC-FSYNC-1 / WP-2: Es gibt genau eine Stelle für
// `rename` und fsync-Aufrufe (`persistence/durable.rs`).
// Invariante: keine rohen `fs::rename`, `.sync_all()`, `.sync_data()` außerhalb von durable.rs.
// Integration test: unwrap permitted
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn raw_durability_calls_only_in_durable_rs() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rs_files(&src, &mut files);
    let forbidden = ["fs::rename(", ".sync_all(", ".sync_data("];
    let mut violations = Vec::new();
    for f in files {
        if f.ends_with("persistence/durable.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&f).unwrap();
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if forbidden.iter().any(|pat| code.contains(pat)) {
                violations.push(format!("{}:{}: {}", f.display(), n + 1, line.trim()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "rohe Durability-Aufrufe außerhalb von persistence/durable.rs:\n{}",
        violations.join("\n")
    );
}
