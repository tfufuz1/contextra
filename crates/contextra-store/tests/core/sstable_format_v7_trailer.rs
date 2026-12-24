//! SSTable V7 (`DR1-13`): Prüfwert über den Footer, mit Dateischlüssel ein MAC.
//!
//! `max_seq` ordnet die Tabellen und entscheidet, welche Version ein Leser sieht. Bis V6 blieb
//! ein gekipptes Bit darin unbemerkt.

use contextra_store::sstable::{create_block_cache, SstableBuilder, SstableReader};
use contextra_store::wal::KeyManager;
use contextra_types::{ContextraError, Result};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tempfile::TempDir;

const TRAILER: usize = 71;
/// Felder und `bloom_hash_id`, dahinter steht der Prüfwert.
const FIELDS: usize = 49;

async fn build(dir: &Path, version: u16) -> (PathBuf, Vec<u8>) {
    build_with(dir, version, None).await
}

async fn build_with(dir: &Path, version: u16, key: Option<Arc<KeyManager>>) -> (PathBuf, Vec<u8>) {
    let path = dir.join(format!("v{version}.sst"));
    let mut builder = SstableBuilder::create_with_key_manager(&path, key)
        .await
        .unwrap();
    builder.set_format_version(version);
    for i in 0..200u64 {
        let key = format!("k{i:04}");
        builder
            .add(key.as_bytes(), &[7; 100], i + 1, 1)
            .await
            .unwrap();
    }
    builder.finish().await.unwrap();
    let bytes = std::fs::read(&path).unwrap();
    (path, bytes)
}

async fn open(path: &Path, bytes: &[u8]) -> Result<SstableReader> {
    open_with(path, bytes, None).await
}

async fn open_with(
    path: &Path,
    bytes: &[u8],
    key: Option<Arc<KeyManager>>,
) -> Result<SstableReader> {
    std::fs::write(path, bytes).unwrap();
    SstableReader::open_with_key_manager(path, create_block_cache(1), key).await
}

/// Setzt den Prüfwert, den jeder ohne Schlüssel berechnen kann.
fn retag(bytes: &mut [u8]) {
    let start = bytes.len() - TRAILER;
    let mut covered = bytes[start..start + FIELDS].to_vec();
    covered.extend_from_slice(&7u16.to_le_bytes());
    let tag = blake3::hash(&covered);
    bytes[start + FIELDS..start + FIELDS + 16].copy_from_slice(&tag.as_bytes()[..16]);
}

#[tokio::test]
async fn jedes_gekippte_bit_im_footer_verhindert_das_oeffnen() {
    let dir = TempDir::new().unwrap();
    let (path, bytes) = build(dir.path(), 7).await;
    assert_eq!(open(&path, &bytes).await.unwrap().metadata().max_seq, 200);
    for at in bytes.len() - TRAILER..bytes.len() {
        for bit in 0..8 {
            let mut flipped = bytes.clone();
            flipped[at] ^= 1 << bit;
            assert!(
                open(&path, &flipped).await.is_err(),
                "Byte {} vor dem Ende, Bit {bit}",
                bytes.len() - at
            );
        }
    }

    // Gegenprobe: V6 öffnet mit verfälschtem `max_seq` (Feld 24..32 von 55 Bytes).
    let (path, mut bytes) = build(dir.path(), 6).await;
    let at = bytes.len() - 55 + 24;
    bytes[at] ^= 1 << 6;
    assert_ne!(open(&path, &bytes).await.unwrap().metadata().max_seq, 200);
}

/// Unsinnige Offsets mit gültigem Prüfwert: Fehler statt Panik oder riesiger Reservierung.
#[tokio::test]
async fn groessenbomben_mit_gueltigem_pruefwert_werden_abgelehnt() {
    let dir = TempDir::new().unwrap();
    let (path, bytes) = build(dir.path(), 7).await;
    let start = bytes.len() - TRAILER;
    let len = bytes.len() as u64;
    // 32: `bloom_offset`, 40: `index_offset`.
    for field in [32, 40] {
        for bomb in [0, len - TRAILER as u64, len, len + 1, 1 << 40, u64::MAX] {
            let mut bad = bytes.clone();
            bad[start + field..start + field + 8].copy_from_slice(&bomb.to_le_bytes());
            retag(&mut bad);
            assert!(
                open(&path, &bad).await.is_err(),
                "Feld {field}, Wert {bomb}"
            );
        }
    }
}

/// Eine abgeschnittene Tabelle öffnet nie, auch wenn der Rest zufällig lang genug ist.
#[tokio::test]
async fn abgeschnittener_footer_wird_abgelehnt() {
    let dir = TempDir::new().unwrap();
    let (path, bytes) = build(dir.path(), 7).await;
    for cut in 1..=TRAILER {
        assert!(
            open(&path, &bytes[..bytes.len() - cut]).await.is_err(),
            "{cut} Bytes fehlen"
        );
    }
}

/// Rest aus `B-574`: Wer die Datei ändern kann, aber den Schlüssel nicht hat, kann weder die
/// Reihenfolge der Tabellen fälschen noch auf ein Format ohne Prüfwert zurückgehen.
#[tokio::test]
async fn footer_verschluesselter_tabellen_ist_nicht_faelschbar() {
    let dir = TempDir::new().unwrap();
    let key = Arc::new(KeyManager::try_new("footer-test", &[7; 32]).unwrap());
    let (path, bytes) = build_with(dir.path(), 7, Some(key.clone())).await;
    let reader = open_with(&path, &bytes, Some(key.clone())).await.unwrap();
    assert_eq!(reader.metadata().max_seq, 200);
    drop(reader);

    let denied = |name: &str, bytes: Vec<u8>| {
        let (path, key, name) = (path.clone(), key.clone(), name.to_owned());
        async move {
            let result = open_with(&path, &bytes, Some(key)).await;
            assert!(
                matches!(result, Err(ContextraError::Crypto(_))),
                "{name}: {:?}",
                result.err()
            );
        }
    };

    let start = bytes.len() - TRAILER;
    let mut forged = bytes.clone();
    forged[start + 24..start + 32].copy_from_slice(&9_999u64.to_le_bytes());
    denied("alter MAC", forged.clone()).await;
    retag(&mut forged);
    denied("Prüfwert ohne Schlüssel", forged.clone()).await;
    forged[start + FIELDS..start + FIELDS + 16].fill(0);
    denied("Prüfwert genullt", forged.clone()).await;

    // Rückstufung auf ein Format ohne Prüfwert: Seit V6 steht die Version in der AAD jedes
    // Blocks, davor gab es keine AAD. Der erste Block lässt sich also nicht mehr öffnen.
    for version in 1..=6u16 {
        let fields = if version >= 5 { FIELDS } else { FIELDS - 1 };
        let mut downgraded = forged[..start + fields].to_vec();
        downgraded.extend_from_slice(&version.to_le_bytes());
        downgraded.extend_from_slice(&forged[forged.len() - 4..]);
        denied(&format!("als V{version}"), downgraded).await;
    }

    // Ohne Schlüssel öffnet die Tabelle gar nicht erst.
    assert!(open(&path, &bytes).await.is_err());
}
