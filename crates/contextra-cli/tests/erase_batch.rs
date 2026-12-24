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

/// `B-105`: Eine noch nicht umgesetzte Stufe wird abgelehnt, bevor der Store geöffnet wird.
#[test]
fn erase_stage_crypto_erased_ist_nicht_unterstuetzt() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().to_str().unwrap();
    let out = run(&["erase", "a", "--stage", "crypto_erased", "--data-dir", dir]);
    assert!(!out.status.success(), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("cli.erase_crypto"),
        "{out:?}"
    );
    assert_eq!(std::fs::read_dir(data.path()).unwrap().count(), 0);
}

/// `B-854`: Ein Rest ergibt Exit 7, keine Stufe `purged` und im Bericht weder Quelle noch Hash.
#[test]
fn rest_meldet_nie_purged_und_bericht_ohne_quelle() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let out_dir = tempfile::tempdir().unwrap();
    let report = out_dir.path().join("r.json");
    let text = "kanarie-rest-5d1e bleibt absichtlich als Kopie liegen";
    let a = docs.path().join("a.txt");
    std::fs::write(&a, text).unwrap();
    let data_dir = data.path().to_str().unwrap();
    let docs_dir = docs.path().to_str().unwrap();
    assert!(run(&[
        "ingest",
        docs_dir,
        "--data-dir",
        data_dir,
        "--embedder",
        "none"
    ])
    .status
    .success());
    // Kopie in der Sperrdatei: Das Inventar lässt die Datei zu, ihr Inhalt wird beim Öffnen
    // weder gelesen noch geräumt (anders als Temp-Reste, `B-597`).
    std::fs::write(data.path().join(".dirlock"), text).unwrap();

    let out = run(&[
        "erase",
        a.to_str().unwrap(),
        "/gibt/es/nicht",
        "--data-dir",
        data_dir,
        "--report",
        report.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(7), "{out:?}");
    let json: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_ne!(json["stage"], "purged");
    let raw = std::fs::read_to_string(&report).unwrap();
    assert!(!raw.contains("a.txt") && !raw.contains("gibt/es"), "{raw}");
    let written: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(written["sources"][1]["position"], 2);

    // `D-230`: Die Wiederholung sucht nicht erneut und findet nichts, der Rest bleibt aber
    // im Beleg. Weder `erase` noch `delete` dürfen dann Erfolg melden.
    for befehl in ["erase", "delete"] {
        let again = run(&[befehl, a.to_str().unwrap(), "--data-dir", data_dir]);
        assert_eq!(again.status.code(), Some(7), "{befehl}: {again:?}");
    }
}

/// `B-854`: `--resume` endet mit 7, solange eine Datei einen zweiten Namen hat.
#[cfg(unix)]
#[test]
fn resume_meldet_hardlink() {
    let data = tempfile::tempdir().unwrap();
    let data_dir = data.path().to_str().unwrap();
    let resume = || run(&["erase", "--resume", "--data-dir", data_dir]);
    assert_eq!(resume().status.code(), Some(0));
    let original = data.path().join("fremd.bin");
    std::fs::write(&original, b"x").unwrap();
    std::fs::hard_link(&original, data.path().join("zweiter-name.bin")).unwrap();
    assert_eq!(resume().status.code(), Some(7));
}

/// `B-854`: Die Vorschau verändert nichts; der Beleg nennt danach Ausnahmen.
#[test]
fn vorschau_und_beleg() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let a = docs.path().join("a.txt");
    std::fs::write(&a, "kanarie-vorschau-3b9c liegt hier").unwrap();
    let data = data.path().to_str().unwrap();
    let a = a.to_str().unwrap();
    let docs = docs.path().to_str().unwrap();
    assert!(
        run(&["ingest", docs, "--data-dir", data, "--embedder", "none"])
            .status
            .success()
    );

    let out = run(&["erase", a, "--dry-run", "--data-dir", data, "--json"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["sources"][0]["found"], true, "{json}");
    let verify = || run(&["verify-erased", a, "--data-dir", data, "--json"]);
    assert_eq!(
        verify().status.code(),
        Some(7),
        "Vorschau darf nicht löschen"
    );

    assert!(run(&["erase", a, "--data-dir", data]).status.success());
    let out = verify();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    let exceptions = json["exceptions"].as_array().unwrap();
    assert!(exceptions.iter().any(|e| e == "OutOfScopeExternalCopies"));
    assert_eq!(json["derived_kept"], 0);
    assert_eq!(json["unchecked_own_keys"], false);

    // `B-763`: Unbekanntes Ziel bei vorhandenen Belegen ist kein Nachweis des Nichts.
    let unknown = ["verify-erased", "/gibt/es/nicht", "--data-dir", data];
    let out = run(&unknown);
    assert_eq!(out.status.code(), Some(3), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("unchecked_own_keys=true"),
        "{out:?}"
    );
    let out = run(&[&unknown[..], &["--json"]].concat());
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["unchecked_own_keys"], true, "{json}");
}

/// `D-230`: Besteht gelöschter Inhalt unter einem zweiten Namen fort, meldet weder `erase`
/// noch `verify-erased` Erfolg.
#[cfg(unix)]
#[test]
fn hardlink_ist_kein_erfolg() {
    fn link_tree(from: &std::path::Path, to: &std::path::Path) {
        for entry in std::fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                std::fs::create_dir(&target).unwrap();
                link_tree(&entry.path(), &target);
            } else {
                std::fs::hard_link(entry.path(), target).unwrap();
            }
        }
    }
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let extern_dir = tempfile::tempdir().unwrap();
    let a = docs.path().join("a.txt");
    std::fs::write(&a, "kanarie-hardlink-8a2f liegt hier").unwrap();
    let data_dir = data.path().to_str().unwrap();
    let a = a.to_str().unwrap();
    let docs = docs.path().to_str().unwrap();
    assert!(
        run(&["ingest", docs, "--data-dir", data_dir, "--embedder", "none"])
            .status
            .success()
    );
    link_tree(data.path(), extern_dir.path());

    // Entfernte Dateien hatten einen zweiten Namen: Ausnahme im Beleg.
    let out = run(&["erase", a, "--data-dir", data_dir, "--json"]);
    assert_eq!(out.status.code(), Some(7), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("ExternalHardlink"),
        "{out:?}"
    );
    let verify = || run(&["verify-erased", a, "--data-dir", data_dir, "--json"]);
    assert_eq!(verify().status.code(), Some(7), "Ausnahme im Beleg");

    // Ohne Ausnahme im Beleg, aber mit zweitem Namen einer Datei im Datenverzeichnis.
    let clean = tempfile::tempdir().unwrap();
    let clean_dir = clean.path().to_str().unwrap();
    assert!(run(&[
        "ingest",
        docs,
        "--data-dir",
        clean_dir,
        "--embedder",
        "none"
    ])
    .status
    .success());
    assert!(run(&["erase", a, "--data-dir", clean_dir]).status.success());
    let verify = || run(&["verify-erased", a, "--data-dir", clean_dir]);
    assert_eq!(verify().status.code(), Some(0));
    std::fs::write(clean.path().join("fremd.bin"), b"x").unwrap();
    std::fs::hard_link(
        clean.path().join("fremd.bin"),
        clean.path().join("zweiter-name.bin"),
    )
    .unwrap();
    let out = verify();
    assert_eq!(out.status.code(), Some(7), "{out:?}");
}
