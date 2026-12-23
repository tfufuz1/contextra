//! B-52 (`D-183`, `SPEC §5.1`): Geht der Sektor mit dem WAL-Header verloren und steht dahinter
//! noch ein Frame, verweigert der Store das Öffnen (fail-closed) und lässt die Datei unverändert,
//! damit kein bestätigter Commit still verworfen wird. Ist kein Frame mehr nachweisbar, gilt die
//! `WalTailPolicy`: ablehnen oder sichern und melden.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::mfw5::WalTailPolicy;
use contextra_store::{RealFs, StoreIo};
use contextra_types::{ContextraError, TxId};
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

/// Der ganze erste Sektor fehlt, vom einzigen Frame steht nur der Rest seiner Nutzdaten.
#[tokio::test]
async fn remains_without_header_and_frame_follow_the_tail_policy() {
    let dir = TempDir::new().expect("create temp dir");
    {
        let storage = LsmStorage::open(config(dir.path())).await.expect("open");
        let tx = TxId::new(1);
        storage.put(tx, b"k1", &[7; 2_000]).await.expect("put");
        storage.commit(tx).await.expect("commit");
        drop(storage);
    }
    let seg = last_wal_segment(dir.path());
    let mut bytes = std::fs::read(&seg).expect("read segment");
    bytes.get_mut(..512).expect("sector").fill(0);
    std::fs::write(&seg, &bytes).expect("write segment");
    let data_end = bytes.iter().rposition(|&b| b != 0).expect("Rest") + 1;

    let refused = LsmStorage::open(LsmConfig {
        wal_tail_policy: WalTailPolicy::Fail,
        ..config(dir.path())
    })
    .await;
    assert!(
        matches!(refused, Err(ContextraError::WalTailAmbiguous(_))),
        "{:?}",
        refused.map(|_| "geöffnet")
    );
    assert_eq!(std::fs::read(&seg).expect("read segment"), bytes);

    let storage = LsmStorage::open(config(dir.path())).await.expect("open");
    let report = storage.open_report();
    let loss = report.wal_tail_loss.as_ref().expect("Verlust gemeldet");
    assert_eq!((loss.offset, loss.bytes), (0, data_end));
    assert_eq!(
        std::fs::read(&loss.quarantine_path).expect("read quarantine"),
        bytes.get(..data_end).expect("Rest")
    );
    assert!(report.wal_torn_tail_total >= 1);
    let tx = TxId::new(2);
    storage.put(tx, b"k2", b"v2").await.expect("put");
    storage.commit(tx).await.expect("commit");
    storage.close().await.expect("close");
}
