//! B-52 (`D-183`, `SPEC §5.1`): Geht der Sektor mit dem WAL-Header verloren, während spätere
//! Frame-Sektoren stehen, verweigert der Store das Öffnen (fail-closed) und lässt die Datei
//! unverändert, damit kein bestätigter Commit still verworfen wird.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::{RealFs, StoreIo};
use contextra_types::TxId;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tempfile::TempDir;

fn config(dir: &Path) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        env: contextra_store::StoreEnv::with_io(StoreIo::new(Arc::new(RealFs))),
        ..Default::default()
    }
}

/// Jüngstes WAL-Segment (`wal_NNNNNN.wal`) im Verzeichnis.
fn last_wal_segment(dir: &Path) -> PathBuf {
    let mut names: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("read dir")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("wal_") && n.ends_with(".wal"))
        })
        .collect();
    names.sort();
    names.pop().expect("a WAL segment must exist")
}

#[tokio::test]
async fn zeroed_wal_header_with_frames_stays_fail_closed() {
    let dir = TempDir::new().expect("create temp dir");
    {
        let storage = LsmStorage::open(config(dir.path())).await.expect("open");
        let tx = TxId::new(1);
        storage.put(tx, b"k1", b"v1").await.expect("put");
        storage.commit(tx).await.expect("commit");
        drop(storage);
    }

    // Vorbedingung: Das Segment hat Frames hinter dem 24-Byte-Header.
    let seg = last_wal_segment(dir.path());
    let mut bytes = std::fs::read(&seg).expect("read segment");
    assert!(
        bytes
            .get(24..)
            .is_some_and(|rest| rest.iter().any(|&b| b != 0)),
        "Vorbedingung: Frames hinter dem Header"
    );
    // Header-Sektor verloren: die ersten 24 Byte genullt, der Rest bleibt.
    bytes.get_mut(..24).expect("header").fill(0);
    std::fs::write(&seg, &bytes).expect("write segment");

    let reopened = LsmStorage::open(config(dir.path())).await;
    assert!(
        reopened.is_err(),
        "genullter Header mit Nutzframes dahinter muss fail-closed bleiben (D-183)"
    );
    assert_eq!(
        std::fs::read(&seg).expect("read segment after fail"),
        bytes,
        "WAL-Segment darf bei fail-closed nicht verändert oder gelöscht werden"
    );
}
