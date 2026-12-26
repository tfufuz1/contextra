//! Ausgabeziele, Datenverzeichnis und Exit-Codes (`B-863` bis `B-869`): nie Erfolg ohne
//! Nachweis, und kein Zielpfad beschädigt den Store.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::process::{Command, Output};

use serde_json::Value;
use tempfile::TempDir;

fn command(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_contextra"));
    command.args(args);
    command
}

fn run(args: &[&str]) -> Output {
    command(args).output().unwrap()
}

/// Datenverzeichnis mit einer eingelesenen Quelle.
struct Store {
    data: TempDir,
    docs: TempDir,
}

impl Store {
    fn new() -> Self {
        let data = tempfile::tempdir().unwrap();
        let docs = tempfile::tempdir().unwrap();
        std::fs::write(docs.path().join("a.txt"), "kanarie-ausgabe-5512 liegt hier").unwrap();
        let store = Self { data, docs };
        let out = run(&[
            "ingest",
            store.docs.path().to_str().unwrap(),
            "--data-dir",
            store.dir(),
            "--embedder",
            "none",
        ]);
        assert!(out.status.success(), "{out:?}");
        store
    }

    fn dir(&self) -> &str {
        self.data.path().to_str().unwrap()
    }

    fn source(&self) -> String {
        std::fs::canonicalize(self.docs.path().join("a.txt"))
            .unwrap()
            .to_str()
            .unwrap()
            .to_string()
    }

    fn verify(&self) -> Option<i32> {
        run(&["verify-erased", &self.source(), "--data-dir", self.dir()])
            .status
            .code()
    }
}

#[test]
fn ausgabeziel_im_datenverzeichnis_wird_vor_dem_loeschen_abgelehnt() {
    let store = Store::new();
    let source = store.source();
    let inside = store.data.path().join("bericht.json");
    let inside = inside.to_str().unwrap();
    for args in [
        ["erase", &source, "--report", inside],
        ["delete", &source, "--report", inside],
        ["verify-erased", &source, "--proof-out", inside],
    ] {
        let out = run(&[&args[..], &["--data-dir", store.dir()]].concat());
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
        assert!(!std::path::Path::new(inside).exists(), "{args:?}");
    }
    // Nichts wurde gelöscht oder ausgeblendet.
    let out = run(&["search", "kanarie-ausgabe-5512", "--data-dir", store.dir()]);
    assert!(
        String::from_utf8_lossy(&out.stdout).contains(&source),
        "{out:?}"
    );
}

#[cfg(unix)]
#[test]
fn ausgabeziel_auf_der_schluesseldatei_wird_abgelehnt() {
    use std::os::unix::fs::PermissionsExt;
    let base = tempfile::tempdir().unwrap();
    let (data, key) = (base.path().join("data"), base.path().join("key"));
    let secret = b"ein-geheimnis-mit-mindestens-32-bytes-laenge";
    std::fs::write(&key, secret).unwrap();
    std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o600)).unwrap();
    std::fs::create_dir(&data).unwrap();
    let (data, key_arg) = (data.to_str().unwrap(), key.to_str().unwrap());
    let out = run(&[
        "erase",
        "x",
        "--report",
        key_arg,
        "--data-dir",
        data,
        "--key-file",
        key_arg,
    ]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert_eq!(std::fs::read(&key).unwrap(), secret);
}

/// Die Löschung ist geschehen: Die Ausgabe bleibt, der fehlende Bericht ist kein Erfolg.
#[cfg(target_os = "linux")]
#[test]
fn gescheiterter_bericht_behaelt_die_ausgabe() {
    let store = Store::new();
    let out = run(&[
        "erase",
        &store.source(),
        "--report",
        "/dev/full",
        "--data-dir",
        store.dir(),
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["stage"], "purged", "{json}");
    assert_eq!(store.verify(), Some(0));
}

#[cfg(target_os = "linux")]
#[test]
fn volles_stdout_endet_ohne_panik() {
    let store = Store::new();
    for args in [vec!["--help"], vec!["doctor", "--data-dir", store.dir()]] {
        let full = std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .unwrap();
        let out = command(&args).stdout(full).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{args:?}: {out:?}");
    }
}

#[test]
fn loeschbefehle_legen_keinen_store_an() {
    let base = tempfile::tempdir().unwrap();
    let missing = base.path().join("vertippt");
    let dir = missing.to_str().unwrap();
    for args in [
        vec!["erase", "a"],
        vec!["erase", "--resume"],
        vec!["delete", "a"],
        vec!["purge"],
        vec!["verify-erased", "a"],
        vec!["verify-erased", "--bytes", "a"],
    ] {
        let out = run(&[&args[..], &["--data-dir", dir]].concat());
        assert_eq!(out.status.code(), Some(3), "{args:?}: {out:?}");
        assert!(!missing.exists(), "{args:?}");
    }
}

#[test]
fn bytesuche_ohne_geprueften_inhalt_ist_kein_erfolg() {
    let empty = tempfile::tempdir().unwrap();
    let out = run(&[
        "verify-erased",
        "--bytes",
        "x",
        "--data-dir",
        empty.path().to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(7), "{out:?}");
}

/// `B-863`: Der Prüfbericht und sein Code bleiben, auch wenn kein Beleg entsteht.
#[test]
fn proof_out_ohne_beleg_behaelt_bericht_und_code() {
    let store = Store::new();
    let target = tempfile::tempdir().unwrap();
    let proof = target.path().join("beleg.tlv");
    let export = || {
        run(&[
            "verify-erased",
            &store.source(),
            "--proof-out",
            proof.to_str().unwrap(),
            "--data-dir",
            store.dir(),
            "--json",
        ])
    };
    let evidence = |out: &Output| -> Value {
        let json: Value = serde_json::from_slice(&out.stdout).unwrap();
        json["evidence"].clone()
    };

    let active = export();
    assert_eq!(active.status.code(), Some(7), "{active:?}");
    assert_eq!(evidence(&active), "active");

    let out = run(&["erase", &store.source(), "--data-dir", store.dir()]);
    assert!(out.status.success(), "{out:?}");
    // Unverschlüsselt gibt es keinen signierten Beleg.
    let unsigned = export();
    assert_eq!(unsigned.status.code(), Some(3), "{unsigned:?}");
    assert_eq!(evidence(&unsigned), "purged");
    assert!(!proof.exists());
}

#[test]
fn verify_proof_liest_fremddateien_begrenzt() {
    let dir = tempfile::tempdir().unwrap();
    let big = dir.path().join("gross");
    std::fs::write(&big, vec![0u8; 70_000]).unwrap();
    let big = big.to_str().unwrap();
    let key = "0".repeat(64);
    let store_id = "0".repeat(32);
    let out = run(&[
        "verify-proof",
        big,
        "--pubkey",
        &key,
        "--store-id",
        &store_id,
    ]);
    assert_eq!(out.status.code(), Some(8), "{out:?}");
    let out = run(&[
        "verify-proof",
        big,
        "--pubkey",
        big,
        "--store-id",
        &store_id,
    ]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
}
