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
        "contextra drop-collection",
        "contextra erase-tenant",
        "--confirm-keep-derived",
        "contextra purge",
        "contextra verify-proof",
        "--proof-out",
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

/// `T-10` / `B-851` (`AP5`): Verschlüsselter Store: `ingest` -> `erase --stage purged` ->
/// `doctor --json` liefert `store_id` + `proof_verifying_key` -> `verify-erased --proof-out`
/// -> `verify-proof` besteht (Exit `0`, sowohl mit Hex als auch mit Schlüsseldatei) und lehnt
/// 1-Bit-Manipulation, falschen Schlüssel und falsche `store_id` jeweils mit Exit `8` ab.
#[cfg(unix)]
#[test]
fn t10_cli_verify_proof_besteht_und_lehnt_manipulation_mit_exit_8_ab() {
    use std::os::unix::fs::PermissionsExt;

    let base = tempfile::tempdir().unwrap();
    let data = base.path().join("data");
    let key = base.path().join("key");
    let proof_file = base.path().join("beleg.tlv");
    let pubkey_hex_file = base.path().join("pubkey.hex");
    let pubkey_raw_file = base.path().join("pubkey.bin");
    let docs = tempfile::tempdir().unwrap();
    let file = docs.path().join("t10_geheim.txt");
    std::fs::write(&file, "Vertraulicher T10 Inhalt kanarie-t10-verify-proof").unwrap();
    std::fs::write(&key, "t10-cli-verify-proof-geheimnis-mindestens-32-bytes").unwrap();
    std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o600)).unwrap();

    let d = data.to_str().unwrap();
    let k = key.to_str().unwrap();
    let s = docs.path().to_str().unwrap();
    let p = proof_file.to_str().unwrap();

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
    assert!(ing.status.success(), "{ing:?}");

    let source = std::fs::canonicalize(&file).unwrap();
    let source = source.to_str().unwrap();

    let erase = run(&[
        "erase",
        source,
        "--stage",
        "purged",
        "--data-dir",
        d,
        "--key-file",
        k,
        "--json",
    ]);
    assert_eq!(erase.status.code(), Some(0), "{erase:?}");

    let doctor = run(&[
        "doctor",
        "--data-dir",
        d,
        "--key-file",
        k,
        "--embedder",
        "none",
        "--json",
    ]);
    assert_eq!(doctor.status.code(), Some(0), "{doctor:?}");
    let doc_json: Value = serde_json::from_slice(&doctor.stdout).unwrap();
    let store_id = doc_json["store_id"]
        .as_str()
        .expect("doctor --json muss store_id liefern");
    let pubkey_hex = doc_json["proof_verifying_key"]
        .as_str()
        .expect("doctor --json muss proof_verifying_key liefern");
    assert_eq!(store_id.len(), 32, "{store_id}");
    assert_eq!(pubkey_hex.len(), 64, "{pubkey_hex}");

    let verify_erased = run(&[
        "verify-erased",
        source,
        "--proof-out",
        p,
        "--data-dir",
        d,
        "--key-file",
        k,
        "--json",
    ]);
    assert_eq!(verify_erased.status.code(), Some(0), "{verify_erased:?}");
    let proof_bytes = std::fs::read(&proof_file).unwrap();
    assert!(proof_bytes.len() >= 271, "len={}", proof_bytes.len());

    // 1. Offline-Prüfung mit --pubkey als 64-Hex-String -> Exit 0.
    let ok_json = run(&[
        "verify-proof",
        p,
        "--pubkey",
        pubkey_hex,
        "--store-id",
        store_id,
        "--json",
    ]);
    assert_eq!(ok_json.status.code(), Some(0), "{ok_json:?}");
    let proof_json: Value = serde_json::from_slice(&ok_json.stdout).unwrap();
    assert_eq!(proof_json["valid"], true, "{proof_json}");
    assert_eq!(proof_json["version"], 4, "{proof_json}");
    assert_eq!(proof_json["store_id"], store_id, "{proof_json}");
    assert!(
        proof_json["key_epoch"].as_u64().unwrap() >= 1,
        "{proof_json}"
    );
    assert!(
        proof_json["gated_seq"].as_u64().unwrap() <= proof_json["purged_seq"].as_u64().unwrap(),
        "{proof_json}"
    );
    let flags = u32::try_from(proof_json["guarantee_flags"].as_u64().unwrap()).unwrap();
    assert_ne!(flags & contextra::GUARANTEE_GATED, 0, "{proof_json}");
    assert_ne!(flags & contextra::GUARANTEE_PURGED, 0, "{proof_json}");
    assert_ne!(
        flags & contextra::GUARANTEE_CRYPTO_ERASED,
        0,
        "{proof_json}"
    );
    assert!(proof_json["exceptions"].is_array(), "{proof_json}");

    // 1b. Offline-Prüfung mit --pubkey als 64-Hex-Datei und als 32-Rohbyte-Datei -> Exit 0.
    std::fs::write(&pubkey_hex_file, format!("{pubkey_hex}\n")).unwrap();
    let ok_hex_file = run(&[
        "verify-proof",
        p,
        "--pubkey",
        pubkey_hex_file.to_str().unwrap(),
        "--store-id",
        store_id,
    ]);
    assert_eq!(ok_hex_file.status.code(), Some(0), "{ok_hex_file:?}");
    let ok_text = String::from_utf8_lossy(&ok_hex_file.stdout);
    assert!(ok_text.contains("valid=true"), "{ok_text}");
    assert!(ok_text.contains("version=4"), "{ok_text}");

    let raw_key: Vec<u8> = (0..32)
        .map(|i| u8::from_str_radix(&pubkey_hex[i * 2..i * 2 + 2], 16).unwrap())
        .collect();
    std::fs::write(&pubkey_raw_file, &raw_key).unwrap();
    let ok_raw_file = run(&[
        "verify-proof",
        p,
        "--pubkey",
        pubkey_raw_file.to_str().unwrap(),
        "--store-id",
        store_id,
    ]);
    assert_eq!(ok_raw_file.status.code(), Some(0), "{ok_raw_file:?}");

    // 2. 1 Bit im Beleg kippen -> Exit 8 (EXIT_PROOF_INVALID).
    let tampered_file = base.path().join("beleg_manipuliert.tlv");
    let mut tampered = proof_bytes.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0x01;
    std::fs::write(&tampered_file, &tampered).unwrap();
    let bad_bit = run(&[
        "verify-proof",
        tampered_file.to_str().unwrap(),
        "--pubkey",
        pubkey_hex,
        "--store-id",
        store_id,
    ]);
    assert_eq!(bad_bit.status.code(), Some(8), "{bad_bit:?}");

    // 3. Falscher Prüfschlüssel -> Exit 8.
    let flipped_first = if pubkey_hex.starts_with('0') {
        '1'
    } else {
        '0'
    };
    let wrong_pubkey = format!("{flipped_first}{}", &pubkey_hex[1..]);
    let bad_key = run(&[
        "verify-proof",
        p,
        "--pubkey",
        &wrong_pubkey,
        "--store-id",
        store_id,
    ]);
    assert_eq!(bad_key.status.code(), Some(8), "{bad_key:?}");

    // 4. Falsche store_id -> Exit 8.
    let flipped_sid = if store_id.starts_with('0') { '1' } else { '0' };
    let wrong_sid = format!("{flipped_sid}{}", &store_id[1..]);
    let bad_sid = run(&[
        "verify-proof",
        p,
        "--pubkey",
        pubkey_hex,
        "--store-id",
        &wrong_sid,
    ]);
    assert_eq!(bad_sid.status.code(), Some(8), "{bad_sid:?}");
}

/// `AP6`: `contextra drop-collection` entfernt eine benannte Collection physisch (und schützt
/// `"default"`), `contextra erase-tenant` entfernt den gesamten Mandanten inkl. `"default"`.
#[test]
fn ap6_cli_drop_collection_und_erase_tenant() {
    let data = tempfile::tempdir().unwrap();
    let docs_def = tempfile::tempdir().unwrap();
    let docs_prj = tempfile::tempdir().unwrap();
    std::fs::write(
        docs_def.path().join("def.txt"),
        "kanarie-cli-default-ap6-1010",
    )
    .unwrap();
    std::fs::write(
        docs_prj.path().join("prj.txt"),
        "kanarie-cli-projekte-ap6-2020",
    )
    .unwrap();
    let d = data.path().to_str().unwrap();

    assert!(run(&[
        "ingest",
        docs_def.path().to_str().unwrap(),
        "--collection",
        "default",
        "--data-dir",
        d,
        "--embedder",
        "none",
    ])
    .status
    .success());
    assert!(run(&[
        "ingest",
        docs_prj.path().to_str().unwrap(),
        "--collection",
        "projekte",
        "--data-dir",
        d,
        "--embedder",
        "none",
    ])
    .status
    .success());

    // `"default"` darf nicht einzeln gedroppt werden -> Exit 2 (InvalidInput).
    let drop_def = run(&["drop-collection", "default", "--data-dir", d]);
    assert_eq!(drop_def.status.code(), Some(2), "{drop_def:?}");

    // `drop-collection projekte` -> Exit 0, Bytes weg, `"default"` bleibt intakt.
    let drop_prj = run(&[
        "drop-collection",
        "projekte",
        "--reason",
        "operator_action",
        "--data-dir",
        d,
        "--json",
    ]);
    assert_eq!(drop_prj.status.code(), Some(0), "{drop_prj:?}");
    let prj_json: Value = serde_json::from_slice(&drop_prj.stdout).unwrap();
    assert_eq!(prj_json["stage"], "Purged", "{prj_json}");
    assert_ne!(prj_json["disk_check"], "sample_clean", "{prj_json}");

    let scan_prj = run(&[
        "verify-erased",
        "--bytes",
        "kanarie-cli-projekte-ap6-2020",
        "--data-dir",
        d,
    ]);
    assert_eq!(scan_prj.status.code(), Some(0), "{scan_prj:?}");

    let search_def = run(&[
        "search",
        "kanarie-cli-default-ap6-1010",
        "--collection",
        "default",
        "--data-dir",
        d,
        "--embedder",
        "none",
        "--json",
    ]);
    assert!(search_def.status.success(), "{search_def:?}");
    let hits: Value = serde_json::from_slice(&search_def.stdout).unwrap();
    assert_eq!(hits["results"].as_array().unwrap().len(), 1, "{hits}");

    // `erase-tenant` entfernt auch `"default"` vollständig.
    let tenant = run(&[
        "erase-tenant",
        "--reason",
        "tenant_offboarding",
        "--data-dir",
        d,
        "--json",
    ]);
    assert_eq!(tenant.status.code(), Some(0), "{tenant:?}");
    let tenant_json: Value = serde_json::from_slice(&tenant.stdout).unwrap();
    assert_eq!(tenant_json["stage"], "Purged", "{tenant_json}");
    assert_ne!(tenant_json["disk_check"], "sample_clean", "{tenant_json}");

    let scan_def = run(&[
        "verify-erased",
        "--bytes",
        "kanarie-cli-default-ap6-1010",
        "--data-dir",
        d,
    ]);
    assert_eq!(scan_def.status.code(), Some(0), "{scan_def:?}");
}

/// `B-765`: `--keep-derived` ohne `--confirm-keep-derived` scheitert mit Exit `10`
/// (`EXIT_POLICY`); mit `--confirm-keep-derived` gelingt der Aufruf.
#[test]
fn b765_cli_keep_derived_erfordert_bestaetigung() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let file = docs.path().join("a.txt");
    std::fs::write(&file, "kanarie-b765-cli-keep-derived").unwrap();
    let d = data.path().to_str().unwrap();
    let s = docs.path().to_str().unwrap();
    ingest(d, s);
    let source = std::fs::canonicalize(&file).unwrap();
    let source_str = source.to_str().unwrap();

    // 1. `erase --keep-derived` ohne `--confirm-keep-derived` -> Exit 10 (PolicyViolation).
    let no_confirm = run(&["erase", source_str, "--keep-derived", "--data-dir", d]);
    assert_eq!(no_confirm.status.code(), Some(10), "{no_confirm:?}");
    assert!(
        String::from_utf8_lossy(&no_confirm.stderr).contains("confirm_keep_derived"),
        "{no_confirm:?}"
    );

    // 2. `drop-collection` und `erase-tenant` mit `--keep-derived` ohne Bestätigung -> Exit 10.
    let drop_no_confirm = run(&[
        "drop-collection",
        "andere",
        "--keep-derived",
        "--data-dir",
        d,
    ]);
    assert_eq!(
        drop_no_confirm.status.code(),
        Some(10),
        "{drop_no_confirm:?}"
    );

    let tenant_no_confirm = run(&["erase-tenant", "--keep-derived", "--data-dir", d]);
    assert_eq!(
        tenant_no_confirm.status.code(),
        Some(10),
        "{tenant_no_confirm:?}"
    );

    // 3. `erase --keep-derived --confirm-keep-derived` -> Exit 0.
    let ok = run(&[
        "erase",
        source_str,
        "--keep-derived",
        "--confirm-keep-derived",
        "--data-dir",
        d,
        "--json",
    ]);
    assert_eq!(ok.status.code(), Some(0), "{ok:?}");
    let v: Value = serde_json::from_slice(&ok.stdout).unwrap();
    assert_eq!(v["stage"], "purged", "{v}");
}
