//! `MFW4` im LSM-Pfad (`D-31`): neues Format, Weiterschreiben alter `MFW3`-Segmente,
//! Gap-Regel (`D-56`) und Abwehr eines Klartext-Downgrades.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::{Wal, WalConfig, WalOp};
use contextra_types::{Result, TxId};
use std::path::{Path, PathBuf};
use tempfile::tempdir;

fn config(dir: &Path) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        ..Default::default()
    }
}

async fn open(dir: &Path) -> Result<LsmStorage> {
    LsmStorage::new(config(dir)).await
}

async fn put(storage: &LsmStorage, tx: u64, key: &[u8]) {
    storage.put(TxId::new(tx), key, b"value").await.unwrap();
    storage.commit(TxId::new(tx)).await.unwrap();
}

async fn has(storage: &LsmStorage, key: &[u8]) -> bool {
    storage.get(key).await.unwrap().is_some()
}

fn wal_files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "log"))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("wal"))
        })
        .map(|p| {
            let bytes = std::fs::read(&p).unwrap();
            (p, bytes)
        })
        .filter(|(_, b)| !b.is_empty())
        .collect();
    files.sort();
    files
}

/// Legt ein `MFW3`-Segment an, wie es der Store vor `MFW4` geschrieben hat.
async fn write_v3_segment(dir: &Path, key: &[u8]) {
    // Erst initialisieren (SALT usw.), dann das leere Segment im alten Format füllen.
    drop(open(dir).await.unwrap());
    let wal = Wal::open(dir.join("wal.log")).await.unwrap();
    let tx_id = TxId::new(1);
    let ops = vec![
        (
            WalOp::Put {
                tx_id,
                key: key.to_vec(),
                value: b"value".to_vec(),
            },
            1,
        ),
        (
            WalOp::TxEnd {
                tx_id,
                committed: true,
            },
            2,
        ),
    ];
    let (batch, _) = wal.prepare_batch(ops).await.unwrap();
    wal.append_batch(batch).await.unwrap();
}

#[tokio::test]
async fn new_store_writes_mfw4_and_replays_it() {
    let dir = tempdir().unwrap();
    let storage = open(dir.path()).await.unwrap();
    put(&storage, 1, b"a").await;
    put(&storage, 2, b"b").await;
    drop(storage);

    let files = wal_files(dir.path());
    assert!(!files.is_empty());
    assert!(files.iter().all(|(_, b)| b.starts_with(b"MFW4")));

    let storage = open(dir.path()).await.unwrap();
    assert!(has(&storage, b"a").await && has(&storage, b"b").await);
}

async fn append_tx(wal: &Wal, tx: u64, seq: u64, key: &[u8]) {
    let tx_id = TxId::new(tx);
    let ops = vec![
        (
            WalOp::Put {
                tx_id,
                key: key.to_vec(),
                value: b"value".to_vec(),
            },
            seq,
        ),
        (
            WalOp::TxEnd {
                tx_id,
                committed: true,
            },
            seq + 1,
        ),
    ];
    let (batch, _) = wal.prepare_batch(ops).await.unwrap();
    wal.append_batch(batch).await.unwrap();
}

/// Das Dateiformat bestimmt das Segment, nicht die Konfiguration des Öffners.
#[tokio::test]
async fn segment_keeps_its_format_across_configs() {
    let dir = tempdir().unwrap();
    for (name, magic) in [("v3.wal", b"MFW3"), ("v4.wal", b"MFW4")] {
        let path = dir.path().join(name);
        let lsm = || Wal::open_with_config(&path, WalConfig::for_lsm(None, None));
        let direct = || Wal::open(&path);
        let create_lsm = magic == b"MFW4";
        let first = if create_lsm {
            lsm().await
        } else {
            direct().await
        }
        .unwrap();
        append_tx(&first, 1, 1, b"a").await;
        drop(first);
        let second = if create_lsm {
            direct().await
        } else {
            lsm().await
        }
        .unwrap();
        append_tx(&second, 2, 3, b"b").await;
        assert_eq!(second.replay().await.unwrap().len(), 4, "{name}");
        assert!(std::fs::read(&path).unwrap().starts_with(magic), "{name}");
    }
}

#[tokio::test]
async fn existing_mfw3_store_upgrades_to_mfw4() {
    let dir = tempdir().unwrap();
    write_v3_segment(dir.path(), b"old").await;

    let storage = open(dir.path()).await.unwrap();
    put(&storage, 2, b"fresh").await;
    drop(storage);
    assert!(wal_files(dir.path())
        .iter()
        .all(|(_, b)| b.starts_with(b"MFW4")));

    let storage = open(dir.path()).await.unwrap();
    assert!(has(&storage, b"old").await && has(&storage, b"fresh").await);
}

/// Der Manifest-Anker aus der `MFW3`-Zeit darf einen leergelaufenen Store nicht blockieren.
#[tokio::test]
async fn rollback_to_empty_after_upgrade_keeps_store_openable() {
    let dir = tempdir().unwrap();
    write_v3_segment(dir.path(), b"old").await;
    let storage = open(dir.path()).await.unwrap();
    storage.flush().await.unwrap();
    put(&storage, 2, b"new").await;
    storage.flush().await.unwrap();
    storage.rollback_to_tx(TxId::new(0)).await.unwrap();
    drop(storage);

    let storage = open(dir.path()).await.unwrap();
    assert!(!has(&storage, b"old").await && !has(&storage, b"new").await);
}

#[tokio::test]
async fn bit_flip_mid_segment_fails_open_and_torn_end_is_cut() {
    let dir = tempdir().unwrap();
    let storage = open(dir.path()).await.unwrap();
    put(&storage, 1, b"a").await;
    let first_len = wal_files(dir.path())[0].1.len();
    put(&storage, 2, b"b").await;
    drop(storage);
    let (path, original) = wal_files(dir.path()).remove(0);

    let mut flipped = original.clone();
    flipped[12] ^= 0x40;
    std::fs::write(&path, &flipped).unwrap();
    assert!(open(dir.path()).await.is_err(), "Korruption akzeptiert");
    assert_eq!(std::fs::read(&path).unwrap(), flipped, "Datei verändert");

    // Zweite Transaktion abgerissen: die erste (bestätigte) bleibt erhalten.
    std::fs::write(&path, &original[..first_len + 5]).unwrap();
    let storage = open(dir.path()).await.unwrap();
    assert!(has(&storage, b"a").await);
    assert!(!has(&storage, b"b").await);
}

#[cfg(feature = "encryption-at-rest")]
#[tokio::test]
async fn encrypted_store_refuses_plaintext_mfw4_segment() {
    let dir = tempdir().unwrap();
    let encrypted = || LsmConfig {
        encryption_passphrase: Some(std::sync::Arc::new(contextra_crypto::SecretString::new("passphrase".to_string()))),
        ..config(dir.path())
    };
    drop(LsmStorage::new(encrypted()).await.unwrap());
    let forged = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/golden/wal_v4.bin"),
    )
    .unwrap();
    std::fs::write(dir.path().join("wal.log"), forged).unwrap();
    assert!(LsmStorage::new(encrypted()).await.is_err());
}
