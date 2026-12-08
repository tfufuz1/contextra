#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
//! `PA-24`-Belegtest (`D-83`): Dokument-Anomalie ohne Konfliktprüfung.
//!
//! Zeigt am konkreten Beispiel, dass konkurrierendes `upsert` und `delete` auf demselben
//! Dokument **ohne** SSI (`get_tracked`) und **ohne** `expected_version`-FCW einen
//! verwaisten Ghost-Chunk hinterlassen kann.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use tempfile::tempdir;

/// Belegtest (`D-83` / `PA-24`): Ohne Konfliktprüfung (`get_tracked` oder `expected_version`-FCW)
/// hinterlässt ein konkurrierendes `upsert` (T1, 3 Chunks) + `delete` (T2, das v1 mit 2 Chunks las)
/// das Manifest gelöscht, aber `doc1:chunk:2` als verwaisten Ghost-Chunk im Store.
#[tokio::test]
async fn pa24_without_conflict_check_produces_ghost_chunk_anomaly() {
    let dir = tempdir().unwrap();
    let storage = LsmStorage::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    })
    .await
    .unwrap();

    // Ausgangszustand v1: doc1 mit 2 Chunks
    let init_tx = TxId::new(1);
    storage
        .put(init_tx, b"doc1:dm", b"v1:chunks=2")
        .await
        .unwrap();
    storage.put(init_tx, b"doc1:chunk:0", b"c0").await.unwrap();
    storage.put(init_tx, b"doc1:chunk:1", b"c1").await.unwrap();
    storage.commit(init_tx).await.unwrap();

    // T1 (Upsert v2 mit 3 Chunks) und T2 (Delete auf Basis von v1 = 2 Chunks)
    // lesen denselben Snapshot s_v1 ohne Konfliktprüfung (kein get_tracked, kein FCW).
    let s_v1 = storage.last_seq_no().await.unwrap();
    let t2_saw_dm = storage.get_at_seq(b"doc1:dm", s_v1).await.unwrap();
    assert_eq!(t2_saw_dm.as_deref(), Some(&b"v1:chunks=2"[..]));

    // T1 committet v2 zuerst
    let t1 = TxId::new(2);
    storage.put(t1, b"doc1:dm", b"v2:chunks=3").await.unwrap();
    storage.put(t1, b"doc1:chunk:2", b"c2-ghost").await.unwrap();
    storage.commit(t1).await.unwrap();

    // T2 löscht die in v1 gelesenen Chunks + Manifest ohne FCW-Prüfung
    let t2 = TxId::new(3);
    storage.delete(t2, b"doc1:chunk:0").await.unwrap();
    storage.delete(t2, b"doc1:chunk:1").await.unwrap();
    storage.delete(t2, b"doc1:dm").await.unwrap();
    storage.commit(t2).await.unwrap();

    // Anomalie-Nachweis: Manifest ist gelöscht, aber Chunk 2 aus T1 überlebt als Ghost-Chunk.
    assert!(
        storage.get(b"doc1:dm").await.unwrap().is_none(),
        "manifest was deleted by T2"
    );
    assert_eq!(
        storage.get(b"doc1:chunk:2").await.unwrap().as_deref(),
        Some(&b"c2-ghost"[..]),
        "PA-24 anomaly confirmed: chunk 2 survived T2 delete without FCW"
    );

    storage.close().await.unwrap();
}

/// Rot-Erwartung für `V3` (`D-83`): Sobald Dokument-Manifest-`expected_version`-FCW aktiv ist,
/// darf T2 gegen v1 (stale `expected_version = 1`) nicht mehr still committen und keinen Ghost-Chunk
/// hinterlassen.
#[tokio::test]
#[ignore = "V3: S-0 Rot-Test — Dokument-Manifest-expected_version-FCW noch nicht implementiert (D-83)"]
async fn v0_red_pa24_expected_version_fcw_prevents_ghost_chunk() {
    let dir = tempdir().unwrap();
    let storage = LsmStorage::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    })
    .await
    .unwrap();

    let init_tx = TxId::new(1);
    storage
        .put(init_tx, b"doc1:dm", b"v1:chunks=2")
        .await
        .unwrap();
    storage.put(init_tx, b"doc1:chunk:0", b"c0").await.unwrap();
    storage.put(init_tx, b"doc1:chunk:1", b"c1").await.unwrap();
    storage.commit(init_tx).await.unwrap();

    let t1 = TxId::new(2);
    storage.put(t1, b"doc1:dm", b"v2:chunks=3").await.unwrap();
    storage.put(t1, b"doc1:chunk:2", b"c2-ghost").await.unwrap();
    storage.commit(t1).await.unwrap();

    let t2 = TxId::new(3);
    storage.delete(t2, b"doc1:chunk:0").await.unwrap();
    storage.delete(t2, b"doc1:chunk:1").await.unwrap();
    storage.delete(t2, b"doc1:dm").await.unwrap();
    let t2_res = storage.commit(t2).await;

    assert!(
        t2_res.is_err() || storage.get(b"doc1:chunk:2").await.unwrap().is_none(),
        "PA-24: without FCW, T2 succeeded and left doc1:chunk:2 as an orphaned ghost chunk"
    );

    storage.close().await.unwrap();
}
