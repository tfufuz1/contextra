//! Ein beschädigtes oder fehlendes `MANIFEST` verhindert das Öffnen und verändert nichts.
//!
//! Dass jeder einzelne Bitfehler und jede Länge auffällt, prüft `src/manifest/v3/tests.rs`. Hier
//! geht es darum, dass der Store den Befund nicht umgeht, etwa durch Neuanlage oder Aufräumen.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use contextra_ports::StorageEngine;
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{ContextraError, TxId};
use std::collections::BTreeMap;
use std::path::Path;
use tempfile::{tempdir, TempDir};

fn config(dir: &Path) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        ..Default::default()
    }
}

/// Zwei SSTables und ein Commit, der nur im WAL steht.
async fn closed_store() -> TempDir {
    let dir = tempdir().unwrap();
    let store = LsmStorage::open(config(dir.path())).await.unwrap();
    for (tx, key) in [(1, b"a"), (2, b"b"), (3, b"c")] {
        store.put(TxId::new(tx), key, b"wert").await.unwrap();
        store.commit(TxId::new(tx)).await.unwrap();
        if tx < 3 {
            store.force_flush().await.unwrap();
        }
    }
    store.close().await.unwrap();
    dir
}

/// Alle Dateien außer der Sperre, die das Öffnen anlegen darf.
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap())
        .filter(|e| e.file_type().unwrap().is_file())
        .map(|e| (e.file_name().into_string().unwrap(), e.path()))
        .filter(|(name, _)| !name.to_ascii_lowercase().contains("lock"))
        .map(|(name, path)| (name, std::fs::read(path).unwrap()))
        .collect()
}

async fn assert_refused(dir: &Path, what: &str) -> ContextraError {
    let before = files(dir);
    let error = match LsmStorage::open(config(dir)).await {
        Ok(_) => panic!("{what}: Store öffnet trotz Schaden"),
        Err(error) => error,
    };
    let after = files(dir);
    for (name, bytes) in &before {
        assert_eq!(after.get(name), Some(bytes), "{what}: {name} verändert");
    }
    error
}

#[tokio::test]
async fn damaged_manifest_blocks_opening_and_keeps_all_files() {
    let dir = closed_store().await;
    let path = dir.path().join("MANIFEST");
    let intact = std::fs::read(&path).unwrap();
    for at in (0..intact.len()).step_by(29) {
        let mut damaged = intact.clone();
        damaged[at] ^= 0x40;
        std::fs::write(&path, damaged).unwrap();
        assert_refused(dir.path(), &format!("Bitfehler bei {at}")).await;
    }
    for len in [0, 3, 8, intact.len() / 2, intact.len() - 1] {
        std::fs::write(&path, &intact[..len]).unwrap();
        assert_refused(dir.path(), &format!("gekürzt auf {len}")).await;
    }

    std::fs::write(&path, intact).unwrap();
    let store = LsmStorage::open(config(dir.path())).await.unwrap();
    for key in [b"a", b"b", b"c"] {
        assert!(store.get(key).await.unwrap().is_some());
    }
    store.close().await.unwrap();
}

/// Ohne `MANIFEST` ist nicht zu erkennen, welche SSTables gelten. Neu anlegen hieße, die
/// vorhandenen Daten stillschweigend aufzugeben.
#[tokio::test]
async fn data_without_manifest_is_refused() {
    let dir = closed_store().await;
    std::fs::remove_file(dir.path().join("MANIFEST")).unwrap();
    let error = assert_refused(dir.path(), "MANIFEST fehlt").await;
    assert!(
        matches!(error, ContextraError::UnsupportedStoreVersion { .. }),
        "{error:?}"
    );
}
