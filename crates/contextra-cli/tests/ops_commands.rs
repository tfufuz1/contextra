//! `B-32` (CLI): `doctor`, `wal inspect`, `wal repair`, `reembed` gegen das Binary.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::process::{Command, Output};

use serde_json::Value;

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_contextra"))
        .args(args)
        .output()
        .unwrap()
}

fn ingest(data: &str, docs: &str) {
    let out = run(&["ingest", docs, "--data-dir", data, "--embedder", "none"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn help_lists_new_commands() {
    let out = run(&["--help"]);
    let text = String::from_utf8_lossy(&out.stdout);
    for needle in [
        "contextra doctor",
        "contextra wal inspect",
        "contextra wal repair",
        "contextra reembed",
    ] {
        assert!(text.contains(needle), "{needle} fehlt");
    }
}

#[test]
fn wal_inspect_is_read_only_and_leaks_no_plaintext() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    std::fs::write(docs.path().join("a.txt"), "klartext-kanarie-ops-31337").unwrap();
    let (d, s) = (data.path().to_str().unwrap(), docs.path().to_str().unwrap());
    ingest(d, s);

    let out = run(&["wal", "inspect", "--data-dir", d, "--json"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("klartext-kanarie"));
    let v: Value = serde_json::from_str(&stdout).unwrap();
    assert!(v["segments"].is_array());
    let expected = if v["findings"] == true { 7 } else { 0 };
    assert_eq!(out.status.code(), Some(expected));
}

#[test]
fn wal_inspect_missing_dir_is_not_found() {
    let base = tempfile::tempdir().unwrap();
    let missing = base.path().join("fehlt");
    let out = run(&["wal", "inspect", "--data-dir", missing.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(3));
    assert!(
        !missing.exists(),
        "rein lesender Befehl darf nichts anlegen"
    );
}

#[test]
fn wal_repair_and_reembed_refuse_honestly() {
    let data = tempfile::tempdir().unwrap();
    let d = data.path().to_str().unwrap();
    for args in [
        vec!["wal", "repair", "--data-dir", d],
        vec!["wal", "repair", "--data-dir", d, "--confirm"],
        vec!["reembed", "--data-dir", d],
    ] {
        let out = run(&args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(out.stdout.is_empty(), "kein Erfolg auf stdout: {args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("nicht verfügbar"));
    }
}

#[test]
fn doctor_reports_unchecked_items_and_exit_code() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    std::fs::write(docs.path().join("a.txt"), "inhalt").unwrap();
    let (d, s) = (data.path().to_str().unwrap(), docs.path().to_str().unwrap());
    ingest(d, s);

    let out = run(&["doctor", "--data-dir", d, "--embedder", "none", "--json"]);
    let v: Value = serde_json::from_str(&String::from_utf8_lossy(&out.stdout)).unwrap();
    assert_eq!(v["free_space"], "nicht_geprueft");
    assert_eq!(v["provider"], "deaktiviert");
    let expected = if v["wal_findings"] == true { 7 } else { 0 };
    assert_eq!(out.status.code(), Some(expected));
}
