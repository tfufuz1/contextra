//! `B-573`, `D-229` Teilschritt 2: neue verschlüsselte Stores führen die Schlüsselregistratur
//! (`keys.hdr` v2, `keys/subjects.kdb`); Bestände mit `keys.hdr` v1 bleiben, wie sie sind.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::RealFs;
use contextra_types::{ContextraError, TxId};
use std::path::Path;
use std::sync::Arc;

const ALT: &str = "alte-passphrase-kanarie-7731";
const NEU: &str = "neue-passphrase-kanarie-9942";
const WERT: &[u8] = b"wert-kanarie-5513-wert-kanarie-5513";
/// Länge eines Platzes in `keys/subjects.kdb`.
const SLOT: usize = 65_536;

fn secret(s: &str) -> contextra_crypto::SecretString {
    contextra_crypto::SecretString::new(s.to_string())
}

fn config(dir: &Path, passphrase: &str) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        encryption_passphrase: Some(Arc::new(secret(passphrase))),
        ..Default::default()
    }
}

fn file(dir: &Path, name: &str) -> Vec<u8> {
    std::fs::read(dir.join(name)).unwrap()
}

/// `(keys.hdr-Epoche, MANIFEST-Epoche)`.
fn epochs(dir: &Path) -> (u64, u64) {
    let word = |bytes: &[u8], at: usize| u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
    (
        word(&file(dir, "keys.hdr"), 32),
        word(&file(dir, "MANIFEST"), 112),
    )
}

/// Genau ein Platz der Wurzel ist genullt, der andere nicht.
fn one_slot_zeroed(dir: &Path) -> bool {
    let kdb = file(dir, "keys/subjects.kdb");
    let zero = |slot: &[u8]| slot.iter().all(|&b| b == 0);
    zero(&kdb[..SLOT]) != zero(&kdb[SLOT..])
}

/// Alle Dateien unter `dir`, rekursiv und nach Name geordnet.
fn tree(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            out.extend(
                tree(&path)
                    .into_iter()
                    .map(|(n, b)| (format!("{name}/{n}"), b)),
            );
        } else {
            out.push((name, contextra_testkit::canary::read_file(&path).unwrap()));
        }
    }
    out.sort();
    out
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

async fn write(store: &LsmStorage, key: &[u8]) {
    let tx = TxId::new(1);
    store.put(tx, key, WERT).await.unwrap();
    store.commit(tx).await.unwrap();
}

async fn read(store: &LsmStorage, key: &[u8]) -> Option<Vec<u8>> {
    store.get(key).await.unwrap().map(|b| b.to_vec())
}

/// Schreibt einen Wert in eine SSTable und einen ins WAL und schließt.
async fn fill(dir: &Path) {
    let store = LsmStorage::open(config(dir, ALT)).await.unwrap();
    write(&store, b"sst").await;
    store.force_flush().await.unwrap();
    write(&store, b"wal").await;
    store.close().await.unwrap();
}

async fn assert_readable(dir: &Path, passphrase: &str) {
    let store = LsmStorage::open(config(dir, passphrase)).await.unwrap();
    for key in [b"sst", b"wal"] {
        assert_eq!(read(&store, key).await.as_deref(), Some(WERT));
    }
    store.close().await.unwrap();
}

/// Ein Bestand, wie ihn ältere Programmstände anlegten.
fn create_v1(dir: &Path) {
    contextra_crypto::KeyManager::create(
        &RealFs,
        dir,
        &secret(ALT),
        &contextra_crypto::KdfParams::DEFAULT,
    )
    .unwrap();
}

#[tokio::test]
async fn neuer_store_fuehrt_die_registratur() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    fill(dir).await;

    let header = file(dir, "keys.hdr");
    assert!(header.starts_with(b"CKH2"), "keys.hdr muss v2 sein");
    assert_eq!(header[16..32], file(dir, "MANIFEST")[32..48], "store_id");
    assert_eq!(epochs(dir), (1, 1), "Epoche steht im MANIFEST");
    assert!(one_slot_zeroed(dir));
    for (name, bytes) in tree(dir) {
        assert!(!contains(&bytes, WERT), "Klartext in {name}");
        assert!(!contains(&bytes, ALT.as_bytes()), "Passphrase in {name}");
    }
    assert_readable(dir, ALT).await;
}

#[tokio::test]
async fn bestand_mit_v1_oeffnet_unveraendert() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    create_v1(dir);
    let header = file(dir, "keys.hdr");
    fill(dir).await;
    assert_readable(dir, ALT).await;

    assert_eq!(file(dir, "keys.hdr"), header, "keine stille Übernahme");
    assert!(!dir.join("keys").exists());
    assert_eq!(file(dir, "MANIFEST")[112..120], [0u8; 8]);
}

#[tokio::test]
async fn passphrasenwechsel_verankert_die_epoche_und_nullt_den_alten_platz() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    fill(dir).await;

    let store = LsmStorage::open(config(dir, ALT)).await.unwrap();
    let before = tree(dir);
    for (old, new) in [("falsch", NEU), (ALT, "")] {
        let err = store
            .change_passphrase(secret(old), secret(new))
            .await
            .unwrap_err();
        assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");
    }
    assert_eq!(file(dir, "keys.hdr"), before_of(&before, "keys.hdr"));
    store
        .change_passphrase(secret(ALT), secret(NEU))
        .await
        .unwrap();
    assert_eq!(epochs(dir), (2, 2));
    assert!(one_slot_zeroed(dir), "alter Schlüsselplatz bleibt lesbar");
    // Ein zweiter Wechsel im selben Prozess: Die erste Rotation ist wirklich beendet.
    store
        .change_passphrase(secret(NEU), secret(ALT))
        .await
        .unwrap();
    store
        .change_passphrase(secret(ALT), secret(NEU))
        .await
        .unwrap();
    assert_eq!(epochs(dir), (4, 4));
    store.close().await.unwrap();

    let err = LsmStorage::open(config(dir, ALT)).await.err().unwrap();
    assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");
    assert_readable(dir, NEU).await;
}

fn before_of(files: &[(String, Vec<u8>)], name: &str) -> Vec<u8> {
    files.iter().find(|(n, _)| n == name).unwrap().1.clone()
}

#[tokio::test]
async fn passphrasenwechsel_im_bestand_bleibt_v1() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    create_v1(dir);
    fill(dir).await;
    let store = LsmStorage::open(config(dir, ALT)).await.unwrap();
    store
        .change_passphrase(secret(ALT), secret(NEU))
        .await
        .unwrap();
    store.close().await.unwrap();
    assert!(file(dir, "keys.hdr").starts_with(b"CKH1"));
    assert_readable(dir, NEU).await;
}

#[tokio::test]
async fn alter_leser_und_oeffnen_ohne_passphrase_lehnen_ab() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    fill(dir).await;
    let before = tree(dir);

    // Der Leseweg älterer Programmstände für `keys.hdr`.
    let old = contextra_crypto::KeyManager::unlock(&RealFs, dir, &secret(ALT));
    assert!(old.is_err(), "alter Leser darf v2 nicht öffnen");
    let plain = LsmStorage::open(LsmConfig {
        path: dir.to_path_buf(),
        ..Default::default()
    })
    .await;
    assert!(plain.is_err());
    assert!(before == tree(dir), "Ablehnung hat Dateien verändert");
}

#[tokio::test]
async fn zurueckgespielte_v1_datei_wird_abgelehnt() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    create_v1(dir);
    let v1 = file(dir, "keys.hdr");
    fill(dir).await;
    LsmStorage::migrate_keys_v1(config(dir, ALT)).await.unwrap();
    assert_readable(dir, ALT).await;

    std::fs::write(dir.join("keys.hdr"), v1).unwrap();
    let err = LsmStorage::open(config(dir, ALT)).await.err().unwrap();
    assert!(matches!(err, ContextraError::Crypto(_)), "{err:?}");
}

#[tokio::test]
async fn ausdrueckliche_uebernahme_eines_v1_bestands() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    create_v1(dir);
    fill(dir).await;
    let before = tree(dir);

    let err = LsmStorage::migrate_keys_v1(config(dir, "falsch"))
        .await
        .unwrap_err();
    assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");
    let open = LsmStorage::open(config(dir, ALT)).await.unwrap();
    let mut locked = config(dir, ALT);
    locked.dir_lock_wait = std::time::Duration::ZERO;
    let err = LsmStorage::migrate_keys_v1(locked).await.unwrap_err();
    assert!(
        matches!(err, ContextraError::AlreadyLocked { .. }),
        "{err:?}"
    );
    open.close().await.unwrap();
    drop(open);
    assert_eq!(file(dir, "keys.hdr"), before_of(&before, "keys.hdr"));

    LsmStorage::migrate_keys_v1(config(dir, ALT)).await.unwrap();
    assert!(file(dir, "keys.hdr").starts_with(b"CKH2"));
    assert_readable(dir, ALT).await;
    assert_eq!(epochs(dir), (1, 1));
    let err = LsmStorage::migrate_keys_v1(config(dir, ALT))
        .await
        .unwrap_err();
    assert!(
        matches!(err, ContextraError::UnsupportedStoreVersion { .. }),
        "{err:?}"
    );
}
