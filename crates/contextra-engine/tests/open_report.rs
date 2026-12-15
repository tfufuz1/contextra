//! `B-700` (`D-183`): Die Engine gibt den `OpenReport` des Stores heraus, damit ein Produkt
//! von gekürzten WAL-Enden und verworfenen Schreibresten erfährt.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use std::path::{Path, PathBuf};

use contextra_engine::{Engine, ExpectedVersion};
use support::*;

/// Neuestes WAL-Segment im Datenverzeichnis (höchster Dateiname mit Endung `.wal`).
fn newest_wal(dir: &Path) -> PathBuf {
    let mut wals: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "wal"))
        .collect();
    wals.sort();
    wals.pop()
        .unwrap_or_else(|| panic!("kein WAL-Segment in {dir:?}"))
}

#[tokio::test]
async fn sauberer_start_meldet_keinen_verlust() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.upsert(write("d1", "eins", 2, ExpectedVersion::Any))
        .await
        .unwrap();
    engine.close().await.unwrap();

    let engine = Engine::open(disk_cfg(dir.path())).await.unwrap();
    let report = engine.open_report();
    assert!(!report.recovered_with_loss);
    assert!(report.wal_tail_loss.is_none());
    assert_eq!(report.wal_torn_tail_total, 0);
    assert_eq!(report.cleanup_failed_total, 0);
    engine.close().await.unwrap();
}

#[tokio::test]
async fn gekuerztes_wal_ende_wird_herausgegeben() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    for i in 0..3 {
        col.upsert(write(&format!("d{i}"), "text", 2, ExpectedVersion::Any))
            .await
            .unwrap();
    }
    // Absturz statt `close()`: Ein sauberes Schließen räumt das WAL per Checkpoint weg.
    drop(col);
    drop(engine);

    let wal = newest_wal(dir.path());
    // Segmente sind vorgefüllt: Der Riss muss in den letzten echten Frame fallen, nicht ins Nullpolster.
    let bytes = std::fs::read(&wal).unwrap();
    let ende = bytes
        .iter()
        .rposition(|b| *b != 0)
        .expect("WAL ohne Inhalt")
        + 1;
    assert!(ende > 40, "WAL zu kurz für den Test: {ende}");
    let file = std::fs::OpenOptions::new().write(true).open(&wal).unwrap();
    file.set_len((ende - 3) as u64).unwrap();
    drop(file);

    let engine = Engine::open(disk_cfg(dir.path())).await.unwrap();
    let report = engine.open_report();
    let verlust = report.recovered_with_loss
        || report.wal_tail_loss.is_some()
        || report.wal_torn_tail_total > 0;
    assert!(verlust, "gekürztes WAL-Ende nicht gemeldet: {report:?}");
    engine.close().await.unwrap();
}
