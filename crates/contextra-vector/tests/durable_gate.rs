// FILE-CONTEXT
// ZWECK: `contextra-vector` schreibt selbst nichts dauerhaft (`B-356`); `rename` und
// fsync-Aufrufe gehören in Store und `contextra-sys`.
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
fn no_raw_durability_calls() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rs_files(&src, &mut files);
    let forbidden = ["fs::rename(", ".sync_all(", ".sync_data("];
    let mut violations = Vec::new();
    for f in files {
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
        "rohe Durability-Aufrufe im Crate:\n{}",
        violations.join("\n")
    );
}
