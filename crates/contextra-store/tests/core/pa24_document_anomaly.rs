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

use bytes::Bytes;
use contextra_ports::{CommitApplier, CommitOutcome, CommitRequest, StagedOp, StorageEngine};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::{CatalogColId, CollectionName, DocKey, TenantId, TxId};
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

/// `D-83` / `PA-24`: Mit `expected_version`-FCW wird T2 gegen die überholte Version 1
/// abgewiesen, und zwar samt seiner Chunk-Löschungen. Kein Manifest verschwindet, während
/// der von T1 angelegte Chunk verwaist zurückbleibt.
#[tokio::test]
async fn pa24_expected_version_fcw_prevents_ghost_chunk() {
    let dir = tempdir().unwrap();
    let storage = LsmStorage::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    })
    .await
    .unwrap();
    let tenant = TenantId::try_new(1).unwrap();
    let col = CatalogColId(1);
    let doc_key = DocKey::try_new(b"doc1".to_vec()).unwrap();
    let submit = |ops| storage.submit_commit(CommitRequest::SubmitBatch { ops });
    let manifest = |expected_version, bytes: &'static [u8]| StagedOp::PutManifest {
        tenant,
        col,
        expected_version,
        doc_key: doc_key.clone(),
        manifest_bytes: Bytes::from_static(bytes),
    };
    let put = |key: &'static [u8]| StagedOp::KvPut {
        key: Bytes::from_static(key),
        value: Bytes::from_static(b"c"),
    };
    let delete = |key: &'static [u8]| StagedOp::KvDelete {
        key: Bytes::from_static(key),
    };

    let created = storage
        .submit_commit(CommitRequest::CreateCollection {
            tenant,
            name: CollectionName::try_new("docs").unwrap(),
            expected_dim: None,
            fingerprint_bytes: None,
        })
        .await;
    assert!(
        matches!(created, CommitOutcome::Committed(_)),
        "{created:?}"
    );
    let v1 = submit(vec![
        manifest(None, b"v1"),
        put(b"doc1:chunk:0"),
        put(b"doc1:chunk:1"),
    ])
    .await;
    assert!(matches!(v1, CommitOutcome::Committed(_)), "{v1:?}");

    // T1: Upsert auf Version 2 mit drittem Chunk.
    let t1 = submit(vec![manifest(Some(1), b"v2"), put(b"doc1:chunk:2")]).await;
    assert!(matches!(t1, CommitOutcome::Committed(_)), "{t1:?}");

    // T2: Löschen auf dem Stand von v1.
    let t2 = submit(vec![
        delete(b"doc1:chunk:0"),
        delete(b"doc1:chunk:1"),
        StagedOp::DeleteManifest {
            tenant,
            col,
            expected_version: 1,
            doc_key: doc_key.clone(),
        },
    ])
    .await;
    assert!(matches!(t2, CommitOutcome::Rejected(_)), "{t2:?}");

    for key in [b"doc1:chunk:0", b"doc1:chunk:1", b"doc1:chunk:2"] {
        assert!(storage.get(key).await.unwrap().is_some(), "{key:?}");
    }
    assert!(storage
        .get(&contextra_store::record::manifest_key(
            tenant, col, &doc_key
        ))
        .await
        .unwrap()
        .is_some());
    storage.close().await.unwrap();
}
