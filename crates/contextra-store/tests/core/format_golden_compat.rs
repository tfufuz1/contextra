//! Golden-Fixtures der Persistenzformate (WP-F1, AGENTS.md Regel 3).
//!
//! Die Dateien unter `tests/fixtures/golden/` sind **unveränderlich**: sie belegen, dass
//! der aktuelle Leser Daten früherer Stände liest. Schlägt ein Test hier fehl, ist der
//! Leser zu korrigieren, nicht die Fixture. Neue Formate bekommen neue Dateien plus
//! Zeile in `CHECKSUMS.blake3`. Alle Tests arbeiten auf Kopien.
//!
//! `wal_integrity.key` (32 × `0x42`) und die Passphrase unten sind öffentliche
//! Testwerte, kein Schlüsselmaterial. `sst_mfst_legacy.sst` ist nach dem Layout des
//! Lesers von Hand gebaut: Es gibt keinen Schreiber für `MFST` mehr.

use contextra_store::manifest::{Manifest, ManifestEntry};
use contextra_store::sstable::{BlockCache, SstableReader};
use contextra_store::wal::{KeyManager, Wal, WalOp, WalVersion};
use contextra_types::{Result, TxId};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tempfile::TempDir;

const PASSPHRASE: &str = "golden-fixture-passphrase";
const SALT: [u8; 32] = [7; 32];

fn golden(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/golden")
        .join(name)
}

fn read_golden(name: &str) -> Vec<u8> {
    std::fs::read(golden(name)).expect("read fixture")
}

#[test]
fn format_golden_checksums_are_unchanged() {
    let sums = String::from_utf8(read_golden("CHECKSUMS.blake3")).expect("utf-8");
    let mut listed = Vec::new();
    for line in sums.lines() {
        let (hash, name) = line.split_once("  ").expect("`<hash>  <name>`");
        let actual = blake3::hash(&read_golden(name)).to_hex().to_string();
        assert_eq!(actual, hash, "fixture {name} wurde verändert");
        listed.push(name.to_owned());
    }
    let mut present: Vec<String> = std::fs::read_dir(golden(""))
        .expect("read_dir")
        .map(|e| e.expect("entry").file_name().into_string().expect("name"))
        .filter(|n| n != "CHECKSUMS.blake3")
        .collect();
    present.sort();
    assert_eq!(present, listed, "jede Fixture braucht eine Prüfsumme");
}

// ---------------------------------------------------------------- WAL

fn expected_ops() -> Vec<(u64, WalOp)> {
    let key = b"golden-k1".to_vec();
    vec![
        (
            1,
            WalOp::Put {
                tx_id: TxId::new(1),
                key: key.clone(),
                value: b"golden-v1".to_vec(),
            },
        ),
        (
            2,
            WalOp::TxEnd {
                tx_id: TxId::new(1),
                committed: true,
            },
        ),
        (
            3,
            WalOp::Delete {
                tx_id: TxId::new(2),
                key,
            },
        ),
        (
            4,
            WalOp::TxEnd {
                tx_id: TxId::new(2),
                committed: true,
            },
        ),
    ]
}

/// (Dateiname, erkannte Version, verschlüsselt)
const WALS: [(&str, WalVersion, bool); 3] = [
    ("wal_mfw2_plain.wal", WalVersion::V2, false),
    ("wal_mfw3_plain.wal", WalVersion::V3, false),
    ("wal_mfw3_encrypted.wal", WalVersion::V3, true),
];

fn install_wal(bytes: &[u8], encrypted: bool) -> (TempDir, PathBuf, Option<Arc<KeyManager>>) {
    let dir = TempDir::new().expect("tempdir");
    let path = dir.path().join("golden.wal");
    std::fs::write(&path, bytes).expect("write wal");
    let key_manager = if encrypted {
        // Der Dateischlüssel hängt an der persistierten WAL-UUID.
        std::fs::write(
            dir.path().join("golden.wal.uuid"),
            read_golden("wal_mfw3_encrypted.wal.uuid"),
        )
        .expect("write uuid");
        Some(Arc::new(
            KeyManager::try_new(PASSPHRASE, &SALT).expect("key manager"),
        ))
    } else {
        // Git bewahrt 0600 nicht; der Leser verlangt es.
        let key = dir.path().join(".wal_integrity_key");
        std::fs::write(&key, read_golden("wal_integrity.key")).expect("write key");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o600))
                .expect("chmod key");
        }
        None
    };
    (dir, path, key_manager)
}

async fn replay(
    path: &Path,
    km: Option<Arc<KeyManager>>,
) -> Result<(Vec<(u64, WalOp)>, WalVersion)> {
    // Nur lesend: `open` würde ältere Formate sofort als V3 umschreiben.
    let wal = Wal::open_read_only(path, km).await?;
    let (entries, version) = wal.replay_mmap().await?;
    let ops: Vec<_> = entries.into_iter().map(|(s, e, _)| (s, e.op)).collect();
    Ok((ops, version))
}

#[tokio::test]
async fn format_golden_wal_replays() {
    for (name, version, encrypted) in WALS {
        let (_dir, path, km) = install_wal(&read_golden(name), encrypted);
        let (ops, found) = replay(&path, km).await.expect(name);
        assert_eq!(ops, expected_ops(), "{name}");
        assert_eq!(found, version, "{name}");
    }
}

#[tokio::test]
async fn format_golden_wal_torn_tail_keeps_a_prefix() {
    for (name, _, encrypted) in WALS {
        let mut bytes = read_golden(name);
        bytes.truncate(bytes.len() - 3);
        let (_dir, path, km) = install_wal(&bytes, encrypted);
        let (ops, _) = replay(&path, km).await.expect(name);
        // Mindestens die erste Gruppe bleibt, die abgerissene nie vollständig.
        assert!((2..4).contains(&ops.len()), "{name}: {}", ops.len());
        assert_eq!(
            Some(ops.as_slice()),
            expected_ops().get(..ops.len()),
            "{name}"
        );
    }
}

#[tokio::test]
async fn format_golden_wal_mid_file_corruption_fails_closed() {
    for (name, _, encrypted) in WALS {
        let mut bytes = read_golden(name);
        // Magic (4) + Längenfeld (4) + etwas Nutzlast des ersten Frames.
        *bytes.get_mut(20).expect("offset") ^= 0xFF;
        let (_dir, path, km) = install_wal(&bytes, encrypted);
        assert!(replay(&path, km).await.is_err(), "{name}");
    }
}

#[tokio::test]
async fn format_golden_wal_mfw2_migrates_to_v3_on_open() {
    let original = read_golden("wal_mfw2_plain.wal");
    let (dir, path, km) = install_wal(&original, false);
    drop(
        Wal::open_with_key_manager(&path, km.clone())
            .await
            .expect("open v2"),
    );
    assert_eq!(
        std::fs::read(&path).expect("read").get(..4),
        Some(b"MFW3".as_slice())
    );
    assert_eq!(
        std::fs::read(dir.path().join("golden.wal.v2.bak")).expect("backup"),
        original
    );
    let (ops, version) = replay(&path, km).await.expect("replay migrated");
    assert_eq!(ops, expected_ops());
    assert_eq!(version, WalVersion::V3);
}

// ---------------------------------------------------------------- Manifest

fn install_manifest(bytes: &[u8]) -> (TempDir, PathBuf) {
    let dir = TempDir::new().expect("tempdir");
    let path = dir.path().join("MANIFEST");
    std::fs::write(&path, bytes).expect("write manifest");
    (dir, path)
}

fn live(entries: &[ManifestEntry]) -> Vec<PathBuf> {
    Manifest::reconstruct_valid_sstables(entries)
        .into_iter()
        .map(|(path, _rank)| path)
        .collect()
}

fn expected_manifest() -> Vec<PathBuf> {
    vec![PathBuf::from("b.sst")]
}

fn has_add(entries: &[ManifestEntry], name: &str, tx: u64) -> bool {
    entries.iter().any(|e| {
        matches!(e, ManifestEntry::Add { path, max_tx }
            if path == Path::new(name) && *max_tx == tx)
    })
}

#[tokio::test]
async fn format_golden_manifest_v1_and_v2_load() {
    for name in ["manifest_mfmn_v1.bin", "manifest_cman_v2.bin"] {
        let (_dir, path) = install_manifest(&read_golden(name));
        let entries = Manifest::load(&path).await.expect(name);
        assert_eq!(live(&entries), expected_manifest(), "{name}");
        assert!(has_add(&entries, "b.sst", 2), "{name}: max_tx");
    }
}

#[tokio::test]
async fn format_golden_manifest_v1_migrates_to_v2_on_open() {
    let original = read_golden("manifest_mfmn_v1.bin");
    let (dir, path) = install_manifest(&original);
    drop(Manifest::open(&path).await.expect("open v1"));
    let migrated = std::fs::read(&path).expect("read migrated");
    assert_eq!(migrated.get(..5), Some(b"CMAN\x02".as_slice()));
    assert_eq!(
        std::fs::read(dir.path().join("MANIFEST.v1.bak")).expect("backup"),
        original
    );
    let entries = Manifest::load(&path).await.expect("load migrated");
    assert_eq!(live(&entries), expected_manifest());
    assert!(has_add(&entries, "b.sst", 2));
}

#[tokio::test]
async fn format_golden_manifest_torn_tail_and_corruption() {
    for name in ["manifest_mfmn_v1.bin", "manifest_cman_v2.bin"] {
        let mut torn = read_golden(name);
        torn.truncate(torn.len() - 3);
        let (_dir, path) = install_manifest(&torn);
        let entries = Manifest::load(&path).await.expect(name);
        // Der letzte Eintrag (`Remove a.sst`) ist abgerissen.
        assert_eq!(
            live(&entries),
            vec![PathBuf::from("a.sst"), PathBuf::from("b.sst")],
            "{name}"
        );

        let mut corrupt = read_golden(name);
        // Header (5) + Längenfeld (4) + CRC: erstes Byte des ersten Frames danach.
        *corrupt.get_mut(13).expect("offset") ^= 0xFF;
        let (_dir, path) = install_manifest(&corrupt);
        assert!(Manifest::load(&path).await.is_err(), "{name}");
    }
}

// ---------------------------------------------------------------- SSTable

async fn open_sst(path: &Path) -> Result<SstableReader> {
    SstableReader::open(path, Arc::new(BlockCache::new(10))).await
}

fn install_sst(bytes: &[u8]) -> (TempDir, PathBuf) {
    let dir = TempDir::new().expect("tempdir");
    let path = dir.path().join("golden.sst");
    std::fs::write(&path, bytes).expect("write sst");
    (dir, path)
}

/// (Dateiname, Version, Anzahl, Schlüssel eines Eintrags, Wert dazu)
const SSTS: [(&str, u16, usize, &str, &str); 3] = [
    (
        "sst_mfsx_v5.sst",
        5,
        200,
        "golden-key-0123",
        "golden-value-0123",
    ),
    (
        "sst_mfsx_v4.sst",
        4,
        200,
        "golden-key-0123",
        "golden-value-0123",
    ),
    (
        "sst_mfst_legacy.sst",
        0,
        8,
        "legacy-key-5",
        "legacy-value-5",
    ),
];

#[tokio::test]
async fn format_golden_sstables_read() {
    for (name, version, count, key, value) in SSTS {
        let (_dir, path) = install_sst(&read_golden(name));
        let reader = open_sst(&path).await.expect(name);
        assert_eq!(reader.format_version, version, "{name}");
        assert_eq!(reader.iter().await.expect(name).len(), count, "{name}");
        let (found, ..) = reader
            .get(key.as_bytes())
            .await
            .expect(name)
            .expect("key present");
        assert_eq!(found.as_ref(), value.as_bytes(), "{name}");
    }
}

#[tokio::test]
async fn format_golden_sstables_truncated_fail_to_open() {
    for (name, ..) in SSTS {
        let mut bytes = read_golden(name);
        bytes.truncate(bytes.len() - 3);
        let (_dir, path) = install_sst(&bytes);
        assert!(open_sst(&path).await.is_err(), "{name}");
    }
}

#[tokio::test]
async fn format_golden_sstable_v4_block_corruption_is_detected() {
    // Nur v4 trägt Block-CRCs; `MFST` hat keinen Integritätsschutz je Block.
    let mut bytes = read_golden("sst_mfsx_v4.sst");
    *bytes.get_mut(10).expect("offset") ^= 0xFF;
    let (_dir, path) = install_sst(&bytes);
    let result = match open_sst(&path).await {
        Ok(reader) => reader.iter().await.map(|_| ()),
        Err(e) => Err(e),
    };
    assert!(result.is_err());
}
