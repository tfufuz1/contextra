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

/// `B-105`, `B-851`: In einem unverschlüsselten Store wird `--stage crypto-erased` /
/// `--stage crypto_erased` fail-closed als `CapabilityUnsupported` (Exit `2`) abgelehnt.
#[test]
fn erase_stage_crypto_erased_ist_nicht_unterstuetzt() {
    for stage in ["crypto-erased", "crypto_erased"] {
        let data = tempfile::tempdir().unwrap();
        let docs = tempfile::tempdir().unwrap();
        let file = docs.path().join("a.txt");
        std::fs::write(&file, "klartext-crypto-erased-test").unwrap();
        let dir = data.path().to_str().unwrap();
        let docs_dir = docs.path().to_str().unwrap();
        assert!(
            run(&["ingest", docs_dir, "--data-dir", dir, "--embedder", "none"])
                .status
                .success()
        );
        let out = run(&[
            "erase",
            file.to_str().unwrap(),
            "--stage",
            stage,
            "--data-dir",
            dir,
        ]);
        assert_eq!(out.status.code(), Some(2), "{stage}: {out:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("Capability unsupported"),
            "{stage}: {out:?}"
        );
    }
}

/// `B-851`: `contextra delete` blendet ausschließlich logisch aus (`Retired`), entfernt keine
/// Bytes von der Platte (`verify-erased` → Exit `7`). Erst `contextra erase --stage purged`
/// löscht physisch und belegt `purged` (Exit `0`).
#[test]
fn b851_cli_delete_is_logical_retire_not_purge() {
    const CANARY: &str = "kanarie-b851-retire-vs-purge-4c9a";
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let out_dir = tempfile::tempdir().unwrap();
    let report = out_dir.path().join("retire-report.json");
    let a = docs.path().join("a.txt");
    std::fs::write(&a, format!("Vertrauliche Notiz: {CANARY}")).unwrap();
    std::fs::write(docs.path().join("bleibt.txt"), "Oeffentlicher Inhalt.").unwrap();

    let data_dir = data.path().to_str().unwrap();
    let docs_dir = docs.path().to_str().unwrap();
    let a_str = a.to_str().unwrap();

    let ing = run(&[
        "ingest",
        docs_dir,
        "--data-dir",
        data_dir,
        "--embedder",
        "none",
    ]);
    assert!(ing.status.success(), "{ing:?}");

    // 1. `contextra delete` -> logisches Retire (Exit 0, stage == retired).
    let del = run(&[
        "delete",
        a_str,
        "--data-dir",
        data_dir,
        "--report",
        report.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(del.status.code(), Some(0), "{del:?}");
    let del_json: Value = serde_json::from_slice(&del.stdout).unwrap();
    assert_eq!(
        del_json["stage"]
            .as_str()
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("retired"),
        "{del_json}"
    );
    let report_raw = std::fs::read_to_string(&report).unwrap();
    assert!(!report_raw.contains(CANARY), "{report_raw}");
    let report_json: Value = serde_json::from_str(&report_raw).unwrap();
    assert_eq!(report_json["stage"], "retired", "{report_json}");

    // 2. Nach `delete`: `verify-erased` meldet `retired` mit Exit 7, Bytes liegen noch auf Platte.
    let verify_after_delete = run(&["verify-erased", a_str, "--data-dir", data_dir, "--json"]);
    assert_eq!(
        verify_after_delete.status.code(),
        Some(7),
        "{verify_after_delete:?}"
    );
    let v_del: Value = serde_json::from_slice(&verify_after_delete.stdout).unwrap();
    assert_eq!(v_del["evidence"], "retired", "{v_del}");
    assert_eq!(v_del["stage"], "retired", "{v_del}");

    let scan_after_delete = run(&["verify-erased", "--bytes", CANARY, "--data-dir", data_dir]);
    assert_eq!(
        scan_after_delete.status.code(),
        Some(7),
        "logisches delete darf Bytes nicht physisch entfernen"
    );

    // 3. Erst `erase --stage purged` entfernt physisch -> Exit 0, `purged`, Bytes weg.
    let purged = run(&[
        "erase",
        a_str,
        "--stage",
        "purged",
        "--data-dir",
        data_dir,
        "--json",
    ]);
    assert_eq!(purged.status.code(), Some(0), "{purged:?}");
    let purged_json: Value = serde_json::from_slice(&purged.stdout).unwrap();
    assert_eq!(purged_json["stage"], "purged", "{purged_json}");

    let verify_after_purge = run(&["verify-erased", a_str, "--data-dir", data_dir, "--json"]);
    assert_eq!(
        verify_after_purge.status.code(),
        Some(0),
        "{verify_after_purge:?}"
    );
    let v_purge: Value = serde_json::from_slice(&verify_after_purge.stdout).unwrap();
    assert_eq!(v_purge["evidence"], "purged", "{v_purge}");
    assert_eq!(v_purge["stage"], "purged", "{v_purge}");

    let scan_after_purge = run(&[
        "verify-erased",
        "--bytes",
        CANARY,
        "--data-dir",
        data_dir,
        "--json",
    ]);
    assert_eq!(
        scan_after_purge.status.code(),
        Some(0),
        "{scan_after_purge:?}"
    );
    let scan_json: Value = serde_json::from_slice(&scan_after_purge.stdout).unwrap();
    assert_eq!(scan_json["hits"], 0, "{scan_json}");
}

/// `B-851`: `--stage crypto-erased` (kanonisch) und `--stage crypto_erased` werden akzeptiert,
/// lehnen unverschlüsselte Stores fail-closed (Exit `2`) ab und liefern im verschlüsselten Store
/// ehrlich `stage = "crypto_erased"` ohne Plattenscan (`disk_check = null`).
#[test]
fn b851_erase_stage_crypto_erased_accepts_hyphen_and_underscore() {
    for stage in ["crypto-erased", "crypto_erased"] {
        let data = tempfile::tempdir().unwrap();
        let dir = data.path().to_str().unwrap();
        let out = run(&["erase", "a", "--stage", stage, "--data-dir", dir]);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{stage} muss im unverschlüsselten Store CapabilityUnsupported (Input -> Exit 2) liefern: {out:?}"
        );
        assert!(
            !stderr.contains("Nutzung:"),
            "{stage} darf kein Usage-Fehler sein: {stderr}"
        );
        assert!(
            stderr.contains("Capability unsupported"),
            "{stage}: {out:?}"
        );
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for stage in ["crypto-erased", "crypto_erased"] {
            let base = tempfile::tempdir().unwrap();
            let data = base.path().join("data");
            let key = base.path().join("key");
            let docs = tempfile::tempdir().unwrap();
            let file = docs.path().join("geheim.txt");
            std::fs::write(&file, "Kryptoloeschungstest kanarie-crypto-erased-7711").unwrap();
            std::fs::write(&key, "crypto-erased-cli-geheimnis-mindestens-32-bytes").unwrap();
            std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o600)).unwrap();
            let d = data.to_str().unwrap();
            let k = key.to_str().unwrap();
            let s = docs.path().to_str().unwrap();
            let ing = run(&[
                "ingest",
                s,
                "--data-dir",
                d,
                "--key-file",
                k,
                "--embedder",
                "none",
            ]);
            assert!(ing.status.success(), "{stage}: {ing:?}");
            let source = std::fs::canonicalize(&file).unwrap();
            let out = run(&[
                "erase",
                source.to_str().unwrap(),
                "--stage",
                stage,
                "--data-dir",
                d,
                "--key-file",
                k,
                "--json",
            ]);
            assert_eq!(out.status.code(), Some(0), "{stage}: {out:?}");
            let v: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(v["stage"], "crypto_erased", "{stage}: {v}");
            assert_eq!(v["disk_check"], Value::Null, "{stage}: {v}");
        }
    }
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
    // im Beleg. Weder `erase` noch `erase --stage purged` dürfen dann Erfolg melden.
    for args in [
        vec!["erase", a.to_str().unwrap(), "--data-dir", data_dir],
        vec![
            "erase",
            a.to_str().unwrap(),
            "--stage",
            "purged",
            "--data-dir",
            data_dir,
        ],
    ] {
        let again = run(&args);
        assert_eq!(again.status.code(), Some(7), "{args:?}: {again:?}");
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

/// IEEE-CRC32 (identisch zu `crc32fast::hash`) für `erasure/pending-delete.list`.
#[cfg(unix)]
fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320u32 & mask);
        }
    }
    !crc
}

/// Legt im Datenverzeichnis ein Verzeichnis `blocker/` (mit Datei) an und trägt `"blocker"`
/// in `erasure/pending-delete.list` ein. Unix-`remove_file` auf ein Verzeichnis scheitert
/// deterministisch mit `EISDIR`, sodass `close()` mit `Conflict` (Rest auf Platte) endet.
#[cfg(unix)]
fn install_pending_delete_blocker(data_dir: &std::path::Path) {
    let blocker = data_dir.join("blocker");
    std::fs::create_dir_all(&blocker).unwrap();
    std::fs::write(blocker.join("hold"), b"x").unwrap();

    let name = "blocker";
    let mut buf = b"CTXPDL01".to_vec();
    buf.extend_from_slice(&1u32.to_le_bytes());
    buf.extend_from_slice(&u16::try_from(name.len()).unwrap().to_le_bytes());
    buf.extend_from_slice(name.as_bytes());
    buf.extend_from_slice(&crc32_ieee(&buf).to_le_bytes());

    let erasure_dir = data_dir.join("erasure");
    std::fs::create_dir_all(&erasure_dir).unwrap();
    std::fs::write(erasure_dir.join("pending-delete.list"), buf).unwrap();
}

/// `B-859`: Scheitert `close()` nach gelungenem Auftrag an verbliebenen Resten (`Conflict`),
/// bleiben `--report`-Datei und `stdout`-Ausgabe erhalten, während `stderr` die Ursache nennt
/// und der Prozess mit Exit `7` endet.
#[cfg(unix)]
#[test]
fn b859_report_und_ausgabe_bleiben_bei_close_restfehler_erhalten() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let out_dir = tempfile::tempdir().unwrap();
    let report = out_dir.path().join("r.json");
    let a = docs.path().join("a.txt");
    std::fs::write(&a, "kanarie-b859-c41a liegt hier").unwrap();
    let data_dir = data.path().to_str().unwrap();
    let docs_dir = docs.path().to_str().unwrap();
    let a_str = a.to_str().unwrap();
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

    install_pending_delete_blocker(data.path());

    // 1. `purge --json` (noch nichts retired -> Auftrag gelingt, `close()` scheitert am Blocker).
    let purge_out = run(&["purge", "--data-dir", data_dir, "--json"]);
    assert_eq!(purge_out.status.code(), Some(7), "{purge_out:?}");
    let purge_json: Value = serde_json::from_slice(&purge_out.stdout)
        .unwrap_or_else(|e| panic!("ungültiges purge-JSON ({e}): {purge_out:?}"));
    assert_eq!(purge_json["chunks"], 0, "{purge_json}");
    assert!(
        String::from_utf8_lossy(&purge_out.stderr).contains("Geschriebenes ist dauerhaft"),
        "{purge_out:?}"
    );

    // 2. `doctor --json` (rein lesend -> Auftrag gelingt, `close()` scheitert am Blocker).
    let doctor_out = run(&[
        "doctor",
        "--data-dir",
        data_dir,
        "--embedder",
        "none",
        "--json",
    ]);
    assert_eq!(doctor_out.status.code(), Some(7), "{doctor_out:?}");
    let doctor_json: Value = serde_json::from_slice(&doctor_out.stdout)
        .unwrap_or_else(|e| panic!("ungültiges doctor-JSON ({e}): {doctor_out:?}"));
    assert_eq!(
        doctor_json["erasures"]["outstanding_files"], 1,
        "{doctor_json}"
    );
    assert!(
        String::from_utf8_lossy(&doctor_out.stderr).contains("Geschriebenes ist dauerhaft"),
        "{doctor_out:?}"
    );

    // 3. `erase <src> --stage retired --report <r.json> --json`: Bericht und JSON-Ausgabe
    //    müssen trotz `close()`-Fehler geschrieben werden.
    let erase_out = run(&[
        "erase",
        a_str,
        "--stage",
        "retired",
        "--data-dir",
        data_dir,
        "--report",
        report.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(erase_out.status.code(), Some(7), "{erase_out:?}");
    let erase_json: Value = serde_json::from_slice(&erase_out.stdout)
        .unwrap_or_else(|e| panic!("ungültiges erase-JSON ({e}): {erase_out:?}"));
    assert_eq!(erase_json["stage"], "retired", "{erase_json}");
    assert!(
        String::from_utf8_lossy(&erase_out.stderr).contains("Geschriebenes ist dauerhaft"),
        "{erase_out:?}"
    );
    let raw_report = std::fs::read_to_string(&report)
        .unwrap_or_else(|e| panic!("--report fehlt ({e}): {erase_out:?}"));
    assert!(!raw_report.contains("a.txt"), "{raw_report}");
    let written: Value = serde_json::from_str(&raw_report)
        .unwrap_or_else(|e| panic!("ungültiges --report-JSON ({e}): {raw_report}"));
    assert_eq!(written["stage"], "retired", "{written}");

    // 4. `erase --resume --json` und `verify-erased --json` erhalten ihre Ausgabe ebenfalls.
    let resume_out = run(&["erase", "--resume", "--data-dir", data_dir, "--json"]);
    assert_eq!(resume_out.status.code(), Some(7), "{resume_out:?}");
    let resume_json: Value = serde_json::from_slice(&resume_out.stdout)
        .unwrap_or_else(|e| panic!("ungültiges resume-JSON ({e}): {resume_out:?}"));
    assert_eq!(resume_json["outstanding_files"], 1, "{resume_json}");
    assert!(
        String::from_utf8_lossy(&resume_out.stderr).contains("Geschriebenes ist dauerhaft"),
        "{resume_out:?}"
    );

    let verify_out = run(&["verify-erased", a_str, "--data-dir", data_dir, "--json"]);
    assert_eq!(verify_out.status.code(), Some(7), "{verify_out:?}");
    let verify_json: Value = serde_json::from_slice(&verify_out.stdout)
        .unwrap_or_else(|e| panic!("ungültiges verify-erased-JSON ({e}): {verify_out:?}"));
    assert_eq!(verify_json["evidence"], "retired", "{verify_json}");
    assert!(
        String::from_utf8_lossy(&verify_out.stderr).contains("Geschriebenes ist dauerhaft"),
        "{verify_out:?}"
    );
}

/// `B-806`: `contextra mcp` schließt die Datenbank bei stdin-EOF geordnet über `close()` und
/// meldet verbliebene Löschreste ehrlich mit Exit `7`.
#[cfg(unix)]
#[test]
fn b806_mcp_eof_ruft_close_und_meldet_exit_7_bei_rest() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let a = docs.path().join("a.txt");
    std::fs::write(&a, "kanarie-b806-e90f liegt hier").unwrap();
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

    install_pending_delete_blocker(data.path());

    let out = Command::new(env!("CARGO_BIN_EXE_contextra"))
        .args(["mcp", "--data-dir", data_dir, "--embedder", "none"])
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(7), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("Geschriebenes ist dauerhaft"),
        "{out:?}"
    );

    // Kontrollfall ohne Blocker: Exit 0 (auch mit `--allow-write`) und sauberes Wiederöffnen.
    let clean = tempfile::tempdir().unwrap();
    let clean_dir = clean.path().to_str().unwrap();
    assert!(run(&[
        "ingest",
        docs_dir,
        "--data-dir",
        clean_dir,
        "--embedder",
        "none"
    ])
    .status
    .success());

    for extra in [&[][..], &["--allow-write"][..]] {
        let mut args = vec!["mcp", "--data-dir", clean_dir, "--embedder", "none"];
        args.extend_from_slice(extra);
        let ok = Command::new(env!("CARGO_BIN_EXE_contextra"))
            .args(&args)
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert_eq!(ok.status.code(), Some(0), "{args:?}: {ok:?}");
    }

    let doctor = run(&[
        "doctor",
        "--data-dir",
        clean_dir,
        "--embedder",
        "none",
        "--json",
    ]);
    assert_eq!(doctor.status.code(), Some(0), "{doctor:?}");
    let json: Value = serde_json::from_slice(&doctor.stdout).unwrap();
    assert_eq!(json["healthy"], true, "{json}");
}
