//! `contextra erase` mit mehreren Quellen: logisch und physisch klar getrennt (F-04, B-851).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic
)]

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
    let scan = run(&[
        "verify-erased",
        "--bytes",
        "kanarie-alpha-91c2",
        "--data-dir",
        data,
    ]);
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
    // L-06: Eine gescheiterte Quelle darf nicht als gelöscht erscheinen.
    assert_eq!(json["stage"], Value::Null);
    assert_eq!(json["hits"], 0);
    let ok: Vec<bool> = json["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["ok"].as_bool().unwrap())
        .collect();
    assert_eq!(ok, [true, false, true]);
    for canary in ["kanarie-alpha-91c2", "kanarie-beta-77f0"] {
        let scan = run(&["verify-erased", "--bytes", canary, "--data-dir", data]);
        assert_eq!(scan.status.code(), Some(0), "{canary}: {scan:?}");
    }
}

/// L-02: Betreiber setzen offene Löschungen fort und sehen sie in `doctor`.
#[test]
fn resume_und_doctor_nennen_den_rueckstand() {
    let data = tempfile::tempdir().unwrap();
    let data = data.path().to_str().unwrap();
    let resume = run(&["erase", "--resume", "--data-dir", data, "--json"]);
    assert_eq!(resume.status.code(), Some(0), "{resume:?}");
    let json: Value = serde_json::from_slice(&resume.stdout).unwrap();
    assert_eq!(json["open_erasures"], 0);
    let doctor = run(&["doctor", "--data-dir", data, "--embedder", "none", "--json"]);
    let json: Value = serde_json::from_slice(&doctor.stdout).unwrap();
    assert_eq!(json["erasures"]["pending_documents"], 0, "{json}");
}

/// Prozessabbruch (SIGKILL) während des Löschens: Der nächste Start führt angenommene
/// Löschungen ohne Testfeatures zu Ende. Jede Quelle ist danach entweder unberührt oder
/// belegt gelöscht, nie halb.
#[cfg(unix)]
#[test]
fn kill_waehrend_des_loeschens_wird_fortgesetzt() {
    let mut unterbrochen = 0;
    for runde in 0..8u64 {
        let data = tempfile::tempdir().unwrap();
        let docs = tempfile::tempdir().unwrap();
        let data = data.path().to_str().unwrap();
        for i in 0..20 {
            std::fs::write(
                docs.path().join(format!("d{i}.txt")),
                format!("kanarie-kill-{runde}-{i} ").repeat(200),
            )
            .unwrap();
        }
        let quelle = docs.path().join("d0.txt");
        let quelle = quelle.to_str().unwrap();
        let docs = docs.path().to_str().unwrap();
        assert!(
            run(&["ingest", docs, "--data-dir", data, "--embedder", "none"])
                .status
                .success()
        );
        let mut child = Command::new(env!("CARGO_BIN_EXE_contextra"))
            .args(["erase", quelle, "--data-dir", data])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(15 + runde * 15));
        child.kill().unwrap();
        if child.wait().unwrap().code().is_none() {
            unterbrochen += 1;
        }

        let resume = run(&["erase", "--resume", "--data-dir", data, "--json"]);
        assert_eq!(resume.status.code(), Some(0), "Runde {runde}: {resume:?}");
        let marke = format!("kanarie-kill-{runde}-0 ");
        let scan = run(&["verify-erased", "--bytes", &marke, "--data-dir", data]);
        let beleg = run(&["verify-erased", quelle, "--data-dir", data, "--json"]);
        let json: Value = serde_json::from_slice(&beleg.stdout).unwrap();
        match json["evidence"].as_str() {
            Some("purged") => assert_eq!(scan.status.code(), Some(0), "Runde {runde}"),
            Some("active") => assert_eq!(scan.status.code(), Some(7), "Runde {runde}"),
            other => panic!("Runde {runde}: halber Zustand {other:?}"),
        }
    }
    assert!(unterbrochen > 0, "kein Lauf wurde abgebrochen");
}
