//! WP4 & Akzeptanz 4: CLI-Nachweis `contextra erase --report` und `contextra verify-erased`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::process::Command;

use serde_json::Value;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_contextra")
}

#[test]
fn delete_report_and_verify_erased_cli_roundtrip() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let report_dir = tempfile::tempdir().unwrap();

    let secret = "geheimer-canary-inhalt-wp4-7a9b3c";
    let file_path = docs.path().join("geheim.txt");
    std::fs::write(&file_path, format!("Vertraulicher Text: {secret}")).unwrap();
    std::fs::write(docs.path().join("bleibt.txt"), "Oeffentlicher Inhalt.").unwrap();

    // 1. Ingest
    let ingest = Command::new(bin())
        .args([
            "ingest",
            docs.path().to_str().unwrap(),
            "--data-dir",
            data.path().to_str().unwrap(),
            "--embedder",
            "none",
        ])
        .output()
        .unwrap();
    assert!(
        ingest.status.success(),
        "ingest failed: {}",
        String::from_utf8_lossy(&ingest.stderr)
    );

    // 2. Vor delete: verify-erased findet Canary -> Exit 7, hits > 0.
    let before = Command::new(bin())
        .args([
            "verify-erased",
            "--bytes",
            secret,
            "--data-dir",
            data.path().to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(
        before.status.code(),
        Some(7),
        "Erwartete Exit 7 vor delete, erhalten: {:?} / stdout={}",
        before.status.code(),
        String::from_utf8_lossy(&before.stdout)
    );
    let before_json: Value = serde_json::from_slice(&before.stdout).unwrap();
    assert!(before_json.get("hits").and_then(Value::as_u64).unwrap() > 0);

    // L-04: Die lebende Quelle gilt nicht als gelöscht, ein Phantasieziel nicht als bekannt.
    for (ziel, code) in [(file_path.to_str().unwrap(), 7), ("/gibt/es/nicht", 3)] {
        let out = Command::new(bin())
            .args(["verify-erased", ziel, "--data-dir"])
            .arg(data.path())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{ziel}: {out:?}");
    }

    // 3. erase --report r.json (`delete` blendet seit `B-851` nur logisch aus)
    let report_path = report_dir.path().join("r.json");
    let del = Command::new(bin())
        .args([
            "erase",
            file_path.to_str().unwrap(),
            "--data-dir",
            data.path().to_str().unwrap(),
            "--report",
            report_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        del.status.success(),
        "erase failed: {}",
        String::from_utf8_lossy(&del.stderr)
    );

    let report_raw = std::fs::read_to_string(&report_path).unwrap();
    assert!(
        !report_raw.contains(secret),
        "Bericht darf keinen Klartext enthalten: {report_raw}"
    );
    let report_json: Value = serde_json::from_str(&report_raw).unwrap();
    let zahl = |feld: &str| report_json.get(feld).and_then(Value::as_u64).unwrap();
    assert_eq!(
        report_json.get("stage").and_then(Value::as_str),
        Some("purged")
    );
    assert_eq!(zahl("hits"), 0);
    // `D-222` Nr. 8: weder Klartext noch ungeschlüsselter Hash der Quelle.
    assert!(report_json.get("source_hash").is_none());
    assert!(!report_raw.contains("geheim.txt"));
    assert!(zahl("files_scanned") > 0);
    assert!(zahl("bytes_scanned") > 0);
    assert!(zahl("timestamp") > 0);

    // 4. verify-erased nach delete -> Exit 0, hits = 0.
    let after_file = Command::new(bin())
        .args([
            "verify-erased",
            file_path.to_str().unwrap(),
            "--data-dir",
            data.path().to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(
        after_file.status.code(),
        Some(0),
        "verify-erased (file) failed: {}",
        String::from_utf8_lossy(&after_file.stderr)
    );
    let after_json: Value = serde_json::from_slice(&after_file.stdout).unwrap();
    assert_eq!(
        after_json.get("stage").and_then(Value::as_str),
        Some("purged")
    );
    assert_eq!(
        after_json.get("evidence").and_then(Value::as_str),
        Some("purged")
    );
    assert_eq!(
        after_json.get("remaining_records").and_then(Value::as_u64),
        Some(0)
    );

    let after_bytes = Command::new(bin())
        .args([
            "verify-erased",
            "--bytes",
            secret,
            "--data-dir",
            data.path().to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(after_bytes.status.code(), Some(0));
    let after_bytes_json: Value = serde_json::from_slice(&after_bytes.stdout).unwrap();
    assert_eq!(
        after_bytes_json.get("hits").and_then(Value::as_u64),
        Some(0)
    );
}
