//! Gate VEC-WP-00: Jede Datei `tests/*.rs` läuft in der CI.
//!
//! `autotests = false` bleibt (ein konsolidiertes Binary, R0.1). Deshalb muss
//! jede Testdatei entweder als `[[test]]` in `Cargo.toml` stehen oder per
//! `#[path = "…"]` in `tests/integration.rs` eingebunden sein. Sonst wird sie
//! still nie übersetzt, wie es die 50 Dateien unter `ports-compat` waren
//! (Befund `VEC-F01`).
// Integrationstest: expect/Indexierung/Casts erlaubt
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use std::path::Path;

fn unregistered(dir: &Path) -> Vec<String> {
    let cargo = std::fs::read_to_string(dir.join("Cargo.toml")).expect("Cargo.toml lesbar");
    let integration =
        std::fs::read_to_string(dir.join("tests/integration.rs")).expect("integration.rs lesbar");
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(dir.join("tests")).expect("tests/ lesbar") {
        let path = entry.expect("Eintrag lesbar").path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .expect("UTF-8-Dateiname")
            .to_owned();
        let in_cargo = cargo.contains(&format!("path = \"tests/{name}\""));
        let in_integration = integration.contains(&format!("#[path = \"{name}\"]"));
        if !in_cargo && !in_integration {
            missing.push(name);
        }
    }
    missing.sort();
    missing
}

#[test]
fn every_test_file_is_registered() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let missing = unregistered(dir);
    assert!(
        missing.is_empty(),
        "Testdateien ohne Registrierung (weder [[test]] noch Modul in integration.rs): {missing:?}"
    );
}

#[test]
fn feature_gated_test_files_are_rejected() {
    // Eine ganze Datei hinter einem Feature-`cfg` übersetzt still zu nichts,
    // sobald das Feature entfällt (so verschwanden die `ports-compat`-Tests).
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut gated = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("tests/ lesbar") {
        let path = entry.expect("Eintrag lesbar").path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("Datei lesbar");
        if text
            .lines()
            .any(|l| l.trim_start().starts_with("#![cfg(feature"))
        {
            gated.push(path.display().to_string());
        }
    }
    assert!(gated.is_empty(), "Dateiweite Feature-Gates: {gated:?}");
}

#[test]
fn pub_fn_and_file_budget() {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut rs_files = 0usize;
    let mut pub_fns = 0usize;
    let mut stack = vec![src_dir];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("src/ lesbar") {
            let path = entry.expect("Eintrag lesbar").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                rs_files += 1;
                let text = std::fs::read_to_string(&path).expect("Datei lesbar");
                for line in text.lines() {
                    let trimmed = line.trim_start();
                    if trimmed.starts_with("pub fn ") || trimmed.starts_with("pub unsafe fn ") {
                        pub_fns += 1;
                    }
                }
            }
        }
    }
    assert!(rs_files <= 70, "src/ hat {rs_files} Dateien (> 70)");
    assert!(pub_fns <= 120, "src/ hat {pub_fns} pub fn (> 120)");
}
