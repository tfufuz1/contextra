//! `contextra erase` mit mehreren Quellen: logisch und physisch klar getrennt (F-04, B-851).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::process::{Command, Output};

use serde_json::Value;

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_contextra"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn erase_mehrere_quellen_logisch_dann_physisch() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let data = data.path().to_str().unwrap();
    let a = docs.path().join("a.txt");
    let b = docs.path().join("b.txt");
    std::fs::write(&a, "kanarie-alpha-91c2 liegt hier").unwrap();
    std::fs::write(&b, "kanarie-beta-77f0 liegt hier").unwrap();
    let (a, b) = (a.to_str().unwrap(), b.to_str().unwrap());
    let docs = docs.path().to_str().unwrap();
    assert!(
        run(&["ingest", docs, "--data-dir", data, "--embedder", "none"])
            .status
            .success()
    );

    // Logisch: unsichtbar, aber noch auf der Platte.
    let soft = run(&["erase", a, "--stage", "retired", "--data-dir", data]);
    assert!(soft.status.success(), "{soft:?}");
    let scan = run(&["verify-erased", "kanarie-alpha-91c2", "--data-dir", data]);
    assert_eq!(
        scan.status.code(),
        Some(7),
        "logisch löschen entfernt nichts"
    );

    // Physisch, mit unbekannter Quelle: die bekannten werden trotzdem entfernt.
    let out = run(&[
        "erase",
        a,
        "/gibt/es/nicht",
        b,
        "--data-dir",
        data,
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(3), "{out:?}");
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["stage"], "purged");
    assert_eq!(json["hits"], 0);
    let ok: Vec<bool> = json["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["ok"].as_bool().unwrap())
        .collect();
    assert_eq!(ok, [true, false, true]);
    for canary in ["kanarie-alpha-91c2", "kanarie-beta-77f0"] {
        let scan = run(&["verify-erased", canary, "--data-dir", data]);
        assert_eq!(scan.status.code(), Some(0), "{canary}: {scan:?}");
    }
}
