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
        "contextra purge",
        "--key-file",
        "--profile",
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

#[cfg(unix)]
#[test]
fn key_file_encrypts_and_store_refuses_without_it() {
    use std::os::unix::fs::PermissionsExt;
    let base = tempfile::tempdir().unwrap();
    let (data, key) = (base.path().join("data"), base.path().join("key"));
    let docs = tempfile::tempdir().unwrap();
    std::fs::write(docs.path().join("a.txt"), "klartext-kanarie-key-4711").unwrap();
    std::fs::write(&key, "ein-geheimnis-mit-mindestens-32-bytes-laenge").unwrap();
    std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o600)).unwrap();
    let (d, k, s) = (
        data.to_str().unwrap(),
        key.to_str().unwrap(),
        docs.path().to_str().unwrap(),
    );

    let out = run(&["ingest", s, "--data-dir", d, "--key-file", k]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        std::fs::metadata(&data).unwrap().permissions().mode() & 0o077,
        0
    );
    let scan = run(&[
        "verify-erased",
        "--bytes",
        "klartext-kanarie-key-4711",
        "--data-dir",
        d,
        "--json",
    ]);
    let v: Value = serde_json::from_slice(&scan.stdout).unwrap();
    assert_eq!((&v["hits"], &v["encrypted"]), (&0.into(), &true.into()));

    let out = run(&["search", "kanarie", "--data-dir", d]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("verschlüsselt"));
    let out = run(&["search", "kanarie", "--data-dir", d, "--key-file", k]);
    assert!(out.status.success(), "{out:?}");

    // Verschlüsselt sagt keine Bytesuche etwas: `purged` allein aus dem Siegel (`D-226`).
    let source = std::fs::canonicalize(docs.path().join("a.txt")).unwrap();
    let source = source.to_str().unwrap();
    let out = run(&["erase", source, "--data-dir", d, "--key-file", k]);
    assert!(out.status.success(), "{out:?}");
    let out = run(&[
        "verify-erased",
        source,
        "--data-dir",
        d,
        "--key-file",
        k,
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["evidence"], "purged");
    assert_eq!(v["basis"], "seal");
    assert_eq!(v["stage"], "purged");
}

#[test]
fn purge_removes_retired_bytes() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let file = docs.path().join("a.txt");
    std::fs::write(&file, "klartext-kanarie-purge-90210").unwrap();
    let (d, s) = (data.path().to_str().unwrap(), docs.path().to_str().unwrap());
    ingest(d, s);
    let source = std::fs::canonicalize(&file).unwrap();
    let out = run(&[
        "erase",
        source.to_str().unwrap(),
        "--stage",
        "retired",
        "--data-dir",
        d,
    ]);
    assert!(out.status.success(), "{out:?}");

    let out = run(&["purge", "--data-dir", d, "--json"]);
    assert!(out.status.success(), "{out:?}");
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["stage"], "Purged");
    assert_eq!(v["disk_check"], "sample_clean");
    let scan = run(&[
        "verify-erased",
        "--bytes",
        "klartext-kanarie-purge-90210",
        "--data-dir",
        d,
    ]);
    assert_eq!(scan.status.code(), Some(0), "{scan:?}");
}

/// Uhr weit in der Vergangenheit.
struct AlteUhr;

impl contextra::Clock for AlteUhr {
    fn now_unix_nanos(&self) -> u64 {
        1_000_000 * 1_000_000_000
    }
    fn monotonic_nanos(&self) -> u64 {
        0
    }
}

/// `L-4`: Ein kurzlebiger Aufruf holt eine überschrittene Löschfrist nach; `doctor` nennt den
/// Rückstand und verändert nichts.
#[tokio::test]
async fn kurzlebiger_aufruf_holt_die_ueberschrittene_frist_nach() {
    const MARKE: &str = "klartext-kanarie-frist-88213";
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("a.txt");
    std::fs::write(&datei, format!("Notiz {MARKE}")).unwrap();
    std::fs::write(docs.path().join("b.txt"), "bleibt").unwrap();
    let col = contextra::CollectionName::try_new("default".to_string()).unwrap();
    let db = contextra::builder(data.path())
        .with_clock(std::sync::Arc::new(AlteUhr))
        .build()
        .await
        .unwrap();
    db.ingest_path(&col, docs.path()).await.unwrap();
    db.delete_source(&col, datei.to_str().unwrap(), true)
        .await
        .unwrap();
    db.close().await.unwrap();
    let hits = || contextra::scan_bytes(data.path(), MARKE).unwrap().hits;
    let d = data.path().to_str().unwrap();

    let out = run(&["doctor", "--data-dir", d, "--json"]);
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["retired_records"], 1, "{v}");
    assert_eq!(v["oldest_retired_at_ms"], 1_000_000_000_u64, "{v}");
    assert!(hits() > 0, "doctor bereinigt nicht");

    let out = run(&["search", "bleibt", "--data-dir", d, "--embedder", "none"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(hits(), 0);
}

/// Feste Uhr auf einen frei wählbaren Unix-Zeitstempel (Sekunden).
struct FesteUhr(u64);

impl contextra::Clock for FesteUhr {
    fn now_unix_nanos(&self) -> u64 {
        self.0.saturating_mul(1_000_000_000)
    }
    fn monotonic_nanos(&self) -> u64 {
        0
    }
}

/// `B-598`, `B-812`: `--profile regulated` und `CONTEXTRA_PROFILE=regulated` erzwingen
/// 24-Stunden-Löschfrist bei `doctor`, während `standard` 7 Tage zulässt; unbekanntes
/// Profil endet mit Exit `2`.
#[tokio::test]
async fn b598_b812_cli_profile_regulated_enforces_24h_deadline() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("a.txt");
    std::fs::write(&datei, "Notiz kanarie-regulated-24h-7c3e").unwrap();
    let col = contextra::CollectionName::try_new("default".to_string()).unwrap();

    // Retire-Zeitpunkt 25 Stunden in der Vergangenheit: > 24 h (Regulated), < 7 d (Standard).
    let vor_25h_s = contextra::unix_timestamp_s().saturating_sub(25 * 3600);
    let db = contextra::builder(data.path())
        .with_clock(std::sync::Arc::new(FesteUhr(vor_25h_s)))
        .build()
        .await
        .unwrap();
    db.ingest_path(&col, docs.path()).await.unwrap();
    db.delete_source(&col, datei.to_str().unwrap(), true)
        .await
        .unwrap();
    db.close().await.unwrap();
    let d = data.path().to_str().unwrap();

    let std_out = run(&[
        "doctor",
        "--profile",
        "standard",
        "--data-dir",
        d,
        "--embedder",
        "none",
        "--json",
    ]);
    assert_eq!(std_out.status.code(), Some(0), "{std_out:?}");

    let reg_out = run(&[
        "--profile",
        "regulated",
        "doctor",
        "--data-dir",
        d,
        "--embedder",
        "none",
        "--json",
    ]);
    assert_eq!(reg_out.status.code(), Some(7), "{reg_out:?}");

    let env_reg = Command::new(env!("CARGO_BIN_EXE_contextra"))
        .env("CONTEXTRA_PROFILE", "regulated")
        .args(["doctor", "--data-dir", d, "--embedder", "none", "--json"])
        .output()
        .unwrap();
    assert_eq!(env_reg.status.code(), Some(7), "{env_reg:?}");

    let bad = run(&[
        "doctor",
        "--profile",
        "unbekannt",
        "--data-dir",
        d,
        "--embedder",
        "none",
    ]);
    assert_eq!(bad.status.code(), Some(2), "{bad:?}");
}
