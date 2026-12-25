use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use std::time::Duration;
use tempfile::TempDir;

#[tokio::test]
async fn test_encrypted_db_roundtrip() {
    let tmp = TempDir::new().expect("temp dir");
    let config = LsmConfig {
        path: tmp.path().to_path_buf(),
        memtable_size_limit: 1024,
        max_ram_mb: 64,
        tx_timeout: Duration::from_secs(60),
        encryption_passphrase: Some(std::sync::Arc::new(contextra_crypto::SecretString::new(
            "super-secret".to_string(),
        ))),
        ..Default::default()
    };

    // 1. Write data to encrypted DB
    {
        let storage = LsmStorage::new(config.clone())
            .await
            .expect("create storage");
        let tx = TxId::new(1);
        storage.put(tx, b"key1", b"val1").await.expect("put");
        storage.commit(tx).await.expect("commit");

        // Force flush to SSTable
        storage.force_flush().await.expect("flush");

        let val = storage.get(b"key1").await.expect("get");
        assert_eq!(val, Some(bytes::Bytes::from_static(b"val1")));
    }

    // 2. Re-open with same passphrase
    {
        let storage = LsmStorage::new(config.clone())
            .await
            .expect("reopen storage");
        let val = storage.get(b"key1").await.expect("get after reopen");
        assert_eq!(val, Some(bytes::Bytes::from_static(b"val1")));
    }
}

#[tokio::test]
async fn test_wrong_passphrase_fails() {
    let tmp = TempDir::new().expect("temp dir");
    let mut config = LsmConfig {
        path: tmp.path().to_path_buf(),
        memtable_size_limit: 1024,
        max_ram_mb: 64,
        tx_timeout: Duration::from_secs(60),
        encryption_passphrase: Some(std::sync::Arc::new(contextra_crypto::SecretString::new(
            "correct-pass".to_string(),
        ))),
        ..Default::default()
    };

    // 1. Write data
    {
        let storage = LsmStorage::new(config.clone())
            .await
            .expect("create storage");
        let tx = TxId::new(1);
        storage.put(tx, b"key1", b"val1").await.expect("put");
        storage.commit(tx).await.expect("commit");
        storage.force_flush().await.expect("flush");
    }

    // 2. Re-open with WRONG passphrase
    config.encryption_passphrase = Some(std::sync::Arc::new(contextra_crypto::SecretString::new(
        "wrong-pass".to_string(),
    )));
    let result = LsmStorage::new(config).await;

    // Replay or SSTable open should fail
    assert!(result.is_err(), "Opening with wrong passphrase should fail");
}

#[tokio::test]
async fn test_encrypted_db_unreadable_as_plaintext() {
    let tmp = TempDir::new().expect("temp dir");
    let config = LsmConfig {
        path: tmp.path().to_path_buf(),
        memtable_size_limit: 1024,
        max_ram_mb: 64,
        tx_timeout: Duration::from_secs(60),
        encryption_passphrase: Some(std::sync::Arc::new(contextra_crypto::SecretString::new(
            "secret".to_string(),
        ))),
        ..Default::default()
    };

    // 1. Write known string
    let secret_val = b"THIS_IS_A_SECRET_VALUE_THAT_SHOULD_NOT_BE_IN_PLAINTEXT";
    {
        let storage = LsmStorage::new(config).await.expect("create storage");
        let tx = TxId::new(1);
        storage.put(tx, b"key1", secret_val).await.expect("put");
        storage.commit(tx).await.expect("commit");
        storage.force_flush().await.expect("flush");
    }

    // 2. Scan files for the secret string
    let mut found = false;
    let mut entries = std::fs::read_dir(tmp.path()).expect("read dir");
    while let Some(Ok(entry)) = entries.next() {
        if entry.path().is_file() {
            let content = contextra_testkit::canary::read_file(&entry.path()).expect("read file");
            // Simple sub-slice search
            if content
                .windows(secret_val.len())
                .any(|window| window == secret_val)
            {
                found = true;
                break;
            }
        }
    }

    assert!(
        !found,
        "Secret value was found in plaintext in the database files!"
    );
}

// ---- WPS-09 Teil A: `keys.hdr` statt `SALT`/`KDF` ----

fn secret(s: &str) -> Option<std::sync::Arc<contextra_crypto::SecretString>> {
    Some(std::sync::Arc::new(contextra_crypto::SecretString::new(
        s.to_string(),
    )))
}

fn enc_config(dir: &std::path::Path, pw: &str) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        memtable_size_limit: 1024,
        max_ram_mb: 64,
        tx_timeout: Duration::from_secs(60),
        encryption_passphrase: secret(pw),
        ..Default::default()
    }
}

/// Inhalt aller Dateien (rekursiv) für den Bit-Vergleich.
fn snapshot(dir: &std::path::Path) -> std::collections::BTreeMap<std::path::PathBuf, Vec<u8>> {
    let mut out = std::collections::BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).expect("read_dir") {
            let p = e.expect("entry").path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.insert(
                    p.clone(),
                    contextra_testkit::canary::read_file(&p).expect("read"),
                );
            }
        }
    }
    out
}

async fn write_one(cfg: LsmConfig) {
    let storage = LsmStorage::new(cfg).await.expect("open");
    let tx = TxId::new(1);
    storage.put(tx, b"k", b"v").await.expect("put");
    storage.commit(tx).await.expect("commit");
    storage.force_flush().await.expect("flush");
}

/// T-ENC-2: verschlüsselter Bestand ohne `keys.hdr` ⇒ `UnsupportedStoreVersion`, nichts geschrieben.
#[tokio::test]
async fn store_without_keys_hdr_rejected() {
    let tmp = TempDir::new().expect("temp dir");
    write_one(enc_config(tmp.path(), "pw")).await;
    std::fs::remove_file(tmp.path().join("keys.hdr")).expect("rm keys.hdr");
    let vorher = snapshot(tmp.path());
    let err = LsmStorage::new(enc_config(tmp.path(), "pw"))
        .await
        .err()
        .expect("muss abgelehnt werden");
    assert!(
        matches!(
            err,
            contextra_types::ContextraError::UnsupportedStoreVersion { .. }
        ),
        "falscher Fehler: {err:?}"
    );
    assert_eq!(
        snapshot(tmp.path()),
        vorher,
        "Verzeichnis muss bit-identisch bleiben"
    );
}

/// `B-574`: Auch ohne Passphrase fällt verschlüsselter Bestand ohne `keys.hdr` vor jeder
/// Änderung auf.
#[tokio::test]
async fn ciphertext_without_keys_hdr_and_passphrase_rejected() {
    let tmp = TempDir::new().expect("temp dir");
    write_one(enc_config(tmp.path(), "pw")).await;
    std::fs::remove_file(tmp.path().join("keys.hdr")).expect("rm keys.hdr");
    let vorher = snapshot(tmp.path());
    let cfg = LsmConfig {
        encryption_passphrase: None,
        ..enc_config(tmp.path(), "pw")
    };
    let err = LsmStorage::new(cfg)
        .await
        .err()
        .expect("muss abgelehnt werden");
    assert!(
        matches!(
            err,
            contextra_types::ContextraError::UnsupportedStoreVersion { .. }
        ),
        "falscher Fehler: {err:?}"
    );
    assert_eq!(snapshot(tmp.path()), vorher);
}

/// `B-563`: Ein neuer `Micro`-Store trägt die Kosten aus `KdfParams::MICRO` in `keys.hdr`
/// (v2: `p:u8` an Byte 41, `m_kib:u32` ab 44, `t_cost:u32` ab 48, `D-215`).
#[tokio::test]
async fn new_micro_store_uses_micro_kdf_params() {
    let tmp = TempDir::new().expect("temp dir");
    let cfg = LsmConfig {
        profile: Some(contextra_types::DeploymentProfile::Micro),
        ..enc_config(tmp.path(), "pw")
    };
    write_one(cfg).await;
    let header = std::fs::read(tmp.path().join("keys.hdr")).expect("keys.hdr");
    let micro = contextra_crypto::KdfParams::MICRO;
    assert!(header.starts_with(b"CKH2"));
    assert_eq!(header[44..48], micro.m_kib.to_le_bytes());
    assert_eq!(header[48..52], micro.t_cost.to_le_bytes());
    assert_eq!(u32::from(header[41]), micro.p_cost);
}

/// Falsche Passphrase: typisierter Fehler, kein Schreibzugriff.
#[tokio::test]
async fn wrong_passphrase_is_typed_and_writes_nothing() {
    let tmp = TempDir::new().expect("temp dir");
    write_one(enc_config(tmp.path(), "richtig")).await;
    let vorher = snapshot(tmp.path());
    let err = LsmStorage::new(enc_config(tmp.path(), "falsch"))
        .await
        .err()
        .expect("muss scheitern");
    assert!(
        matches!(err, contextra_types::ContextraError::InvalidInput(_)),
        "falscher Fehler: {err:?}"
    );
    assert_eq!(
        snapshot(tmp.path()),
        vorher,
        "Verzeichnis muss bit-identisch bleiben"
    );
}

/// `keys.hdr` liegt mit 0600 (`D-123`), `SALT`/`KDF` gibt es nicht mehr.
#[cfg(unix)]
#[tokio::test]
async fn keys_hdr_is_private_and_no_salt_files() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = TempDir::new().expect("temp dir");
    write_one(enc_config(tmp.path(), "pw")).await;
    let mode = std::fs::metadata(tmp.path().join("keys.hdr"))
        .expect("keys.hdr")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    assert!(!tmp.path().join("SALT").exists());
    assert!(!tmp.path().join("KDF").exists());
}

/// Absturz nach dem Schreiben von `keys.hdr`, vor `sync_dir` und vor jedem Datenschreiben:
/// beide möglichen Plattenzustände (Header da / Header weg) öffnen wieder sauber.
#[tokio::test]
async fn crash_between_keys_hdr_write_and_sync_dir_recovers() {
    // Zustand 1: Header überlebt, sonst nichts im Verzeichnis.
    let tmp = TempDir::new().expect("temp dir");
    let vfs = contextra_store::io_seam::RealFs;
    contextra_crypto::KeyManager::create(
        &vfs,
        tmp.path(),
        &contextra_crypto::SecretString::new("pw".to_string()),
        &contextra_crypto::KdfParams::DEFAULT,
    )
    .expect("create");
    write_one(enc_config(tmp.path(), "pw")).await;
    let storage = LsmStorage::new(enc_config(tmp.path(), "pw"))
        .await
        .expect("reopen");
    assert_eq!(
        storage.get(b"k").await.expect("get"),
        Some(bytes::Bytes::from_static(b"v"))
    );
    drop(storage);
    // Mit dem Header aus Zustand 1 passt nur die damalige Passphrase.
    assert!(LsmStorage::new(enc_config(tmp.path(), "anders"))
        .await
        .is_err());

    // Zustand 2: Header verloren, Verzeichnis leer ⇒ frisch anlegen.
    let tmp2 = TempDir::new().expect("temp dir");
    write_one(enc_config(tmp2.path(), "pw")).await;
    assert!(tmp2.path().join("keys.hdr").exists());
}

/// `keys.hdr` ohne Passphrase: Ablehnung statt Klartext neben verschlüsselten Daten.
#[tokio::test]
async fn keys_hdr_without_passphrase_rejected() {
    let tmp = TempDir::new().expect("temp dir");
    write_one(enc_config(tmp.path(), "pw")).await;
    let vorher = snapshot(tmp.path());
    let mut cfg = enc_config(tmp.path(), "pw");
    cfg.encryption_passphrase = None;
    assert!(LsmStorage::new(cfg).await.is_err());
    assert_eq!(snapshot(tmp.path()), vorher);
}

/// B-21 (`SB-22`): Mit Verschlüsselung stehen Schlüsselgrenzen (SST-Index) und Bloom nicht im
/// Klartext in der SST-Datei. Ohne Verschlüsselung stehen sie dort (Kontrollprobe, R-12).
#[tokio::test]
async fn sst_index_keys_not_plaintext_when_encrypted() {
    async fn run(passphrase: Option<&str>) -> bool {
        let tmp = TempDir::new().expect("temp dir");
        let config = LsmConfig {
            path: tmp.path().to_path_buf(),
            memtable_size_limit: 1024,
            max_ram_mb: 64,
            tx_timeout: Duration::from_secs(60),
            encryption_passphrase: passphrase
                .map(|p| std::sync::Arc::new(contextra_crypto::SecretString::new(p.to_string()))),
            ..Default::default()
        };
        let marker = b"GEHEIMER-SCHLUESSEL-MARKER";
        {
            let storage = LsmStorage::new(config.clone()).await.expect("create");
            for i in 1..=20u64 {
                let tx = TxId::new(i);
                let mut key = marker.to_vec();
                key.extend_from_slice(format!("-{i:03}").as_bytes());
                storage.put(tx, &key, b"wert").await.expect("put");
                storage.commit(tx).await.expect("commit");
            }
            storage.force_flush().await.expect("flush");
        }
        let mut found = false;
        let mut ssts = 0;
        for e in std::fs::read_dir(tmp.path()).expect("dir") {
            let p = e.expect("entry").path();
            if p.extension().is_some_and(|x| x == "sst") {
                ssts += 1;
                let data = contextra_testkit::canary::read_file(&p).expect("read");
                found |= data.windows(marker.len()).any(|w| w == marker);
            }
        }
        assert!(ssts > 0, "keine SSTable geschrieben");
        found
    }
    assert!(
        run(None).await,
        "Kontrollprobe: Klartext-Store zeigt den Schlüssel"
    );
    assert!(
        !run(Some("geheim")).await,
        "verschlüsselter Store legt Schlüssel im Klartext ab"
    );
}
