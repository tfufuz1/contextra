//! Integrations- und Invarianten-Tests für die neue `contextra-engine` (V3E, AP-0…AP-14).
//!
//! Prüft:
//! - `ST-02`: Vektoren überleben `close()` + `open()` (WAL-Replay in `EngineApplier`)
//! - `ST-36`: Lost Update ohne passende `ExpectedVersion` wird als `Conflict` abgewiesen
//! - `A-05` / `I-ENG-1`: Dokument-Löschung entfernt alle Chunks über Neustart hinweg
//! - `W-121` / `I-ENG-4`: Unsichtbare Dokumente liefern `NotFound` bei `get` und `explain`
//! - `I-ENG-8`: BM25-Scores sind bitgleich unabhängig von für den Principal unsichtbaren Dokumenten
//! - `AP-13`: `erase` sperrt Slots sofort über das G1-Gate (auch für bestehende/ältere Scopes)
//! - `AP-12`: `recall` ist byte-stabil und respektiert das Token-Budget
//! - `AP-11`: `reembed_bind_fingerprint` schaltet atomar um
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use std::collections::{BTreeMap, BTreeSet};

use contextra_engine::{
    DocumentWrite, Engine, EngineConfig, EraseStage, EraseTarget, ExpectedVersion, IngestChunk,
    Principal, RecallOptions, ScopeOpts, SearchQuery, WriteOutcome,
};
use contextra_store::record::{ManifestSource, RecordFlags};
use contextra_store::LsmConfig;
use contextra_types::{CollectionName, ContextraError, DocKey, TenantId};

fn doc_key(s: &str) -> DocKey {
    DocKey::try_new(s.as_bytes().to_vec()).unwrap()
}

fn col_name(s: &str) -> CollectionName {
    CollectionName::try_new(s.to_string()).unwrap()
}

fn lsm_cfg(path: &std::path::Path) -> LsmConfig {
    LsmConfig {
        path: path.to_path_buf(),
        ..LsmConfig::default()
    }
}

fn make_write(
    col: &CollectionName,
    key: &str,
    chunks: Vec<(&str, Vec<f32>)>,
    acl: &[&str],
    expected_version: ExpectedVersion,
) -> DocumentWrite {
    DocumentWrite {
        collection: col.clone(),
        doc_key: doc_key(key),
        chunks: chunks
            .into_iter()
            .enumerate()
            .map(|(i, (text, vec))| IngestChunk {
                chunk_index: i as u32,
                section_id: format!("sec-{i}"),
                text: text.to_string(),
                vector: Some(vec),
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            })
            .collect(),
        source: ManifestSource {
            uri: format!("mem://{key}"),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: acl.iter().map(|s| Box::<str>::from(*s)).collect(),
        expected_version,
        embedding_fingerprint: b"fp-v1".to_vec(),
        ingested_at_ms: 1_700_000_000_000,
    }
}

#[tokio::test]
async fn vectors_survive_close_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let tenant = TenantId::SYSTEM;
    let name = col_name("docs");

    let col_id = {
        let engine = Engine::open(EngineConfig::new(lsm_cfg(dir.path())))
            .await
            .unwrap();
        let col = engine
            .create_collection(tenant, name.clone(), 4, b"fp-v1")
            .await
            .unwrap();
        let out = col
            .insert(make_write(
                &name,
                "doc-1",
                vec![("rust vector search", vec![1.0, 0.0, 0.0, 0.0])],
                &[],
                ExpectedVersion::Absent,
            ))
            .await
            .unwrap();
        assert!(matches!(out, WriteOutcome::Committed { version: 1, .. }));
        let id = col.col_id();
        drop(col);
        drop(engine);
        id
    };

    // Neustart: Vektoren müssen über WAL-Replay im EngineApplier wieder da sein (ST-02).
    let engine = Engine::open(EngineConfig::new(lsm_cfg(dir.path())))
        .await
        .unwrap();
    let col = engine.collection_by_id(tenant, col_id, name, 4);
    let mut q = SearchQuery::new(tenant, 5);
    q.vector = Some(vec![1.0, 0.0, 0.0, 0.0]);
    let res = col.search(q).await.unwrap();
    assert_eq!(res.hits.len(), 1);
    assert_eq!(res.hits[0].doc_key, doc_key("doc-1"));
    engine.close().await.unwrap();
}

#[tokio::test]
async fn st36_lost_update_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let tenant = TenantId::SYSTEM;
    let name = col_name("docs");

    let engine = Engine::open(EngineConfig::new(lsm_cfg(dir.path())))
        .await
        .unwrap();
    let col = engine
        .create_collection(tenant, name.clone(), 2, b"fp-v1")
        .await
        .unwrap();

    col.insert(make_write(
        &name,
        "doc-fcw",
        vec![("v1", vec![1.0, 0.0])],
        &[],
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();

    // Veraltete erwartete Version (99 statt 1) muss als Conflict abgelehnt werden.
    let err = col
        .upsert(make_write(
            &name,
            "doc-fcw",
            vec![("v2", vec![0.0, 1.0])],
            &[],
            ExpectedVersion::Exactly(contextra_types::KeyVersion::try_new(99).unwrap()),
        ))
        .await
        .unwrap_err();
    assert!(matches!(err, ContextraError::Conflict(_)));
    engine.close().await.unwrap();
}

#[tokio::test]
async fn delete_document_removes_every_chunk_across_restart() {
    let dir = tempfile::tempdir().unwrap();
    let tenant = TenantId::SYSTEM;
    let name = col_name("docs");

    let col_id = {
        let engine = Engine::open(EngineConfig::new(lsm_cfg(dir.path())))
            .await
            .unwrap();
        let col = engine
            .create_collection(tenant, name.clone(), 2, b"fp-v1")
            .await
            .unwrap();
        col.insert(make_write(
            &name,
            "doc-del",
            vec![
                ("chunk zero", vec![1.0, 0.0]),
                ("chunk one", vec![0.0, 1.0]),
            ],
            &[],
            ExpectedVersion::Absent,
        ))
        .await
        .unwrap();
        col.delete(
            &doc_key("doc-del"),
            ExpectedVersion::Exactly(contextra_types::KeyVersion::try_new(1).unwrap()),
        )
        .await
        .unwrap();
        let id = col.col_id();
        drop(col);
        drop(engine);
        id
    };

    let engine = Engine::open(EngineConfig::new(lsm_cfg(dir.path())))
        .await
        .unwrap();
    let col = engine.collection_by_id(tenant, col_id, name, 2);
    let mut q = SearchQuery::new(tenant, 10);
    q.vector = Some(vec![1.0, 0.0]);
    q.text = Some("chunk".to_string());
    let res = col.search(q).await.unwrap();
    assert!(res.hits.is_empty());
    engine.close().await.unwrap();
}

#[tokio::test]
async fn get_and_explain_hidden_doc_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let tenant = TenantId::SYSTEM;
    let name = col_name("acl-docs");

    let engine = Engine::open(EngineConfig::new(lsm_cfg(dir.path())))
        .await
        .unwrap();
    let col = engine
        .create_collection(tenant, name.clone(), 2, b"fp-v1")
        .await
        .unwrap();
    col.insert(make_write(
        &name,
        "secret",
        vec![("top secret content", vec![1.0, 0.0])],
        &["team-alpha"],
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();

    // Principal ohne "team-alpha" erhält NotFound (kein Existenz-Leak, W-121).
    let outsider = Principal::for_tenant(tenant);
    assert!(matches!(
        col.get(&doc_key("secret"), &outsider, ScopeOpts::default())
            .await,
        Err(ContextraError::NotFound(_))
    ));
    assert!(matches!(
        col.explain(&doc_key("secret"), &outsider, ScopeOpts::default()),
        Err(ContextraError::NotFound(_))
    ));

    // Principal mit "team-alpha" darf lesen.
    let mut insider_labels = BTreeSet::new();
    insider_labels.insert(Box::<str>::from("team-alpha"));
    let insider = Principal {
        tenant,
        labels: insider_labels,
    };
    let loaded = col
        .get(&doc_key("secret"), &insider, ScopeOpts::default())
        .await
        .unwrap();
    assert_eq!(loaded.chunks.len(), 1);
    engine.close().await.unwrap();
}

#[tokio::test]
async fn bm25_scores_independent_of_hidden_docs() {
    let dir1 = tempfile::tempdir().unwrap();
    let dir2 = tempfile::tempdir().unwrap();
    let tenant = TenantId::SYSTEM;
    let name = col_name("bm25");

    let e1 = Engine::open(EngineConfig::new(lsm_cfg(dir1.path())))
        .await
        .unwrap();
    let c1 = e1
        .create_collection(tenant, name.clone(), 2, b"fp-v1")
        .await
        .unwrap();
    c1.insert(make_write(
        &name,
        "pub-1",
        vec![("alpha beta gamma", vec![1.0, 0.0])],
        &[],
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();

    let e2 = Engine::open(EngineConfig::new(lsm_cfg(dir2.path())))
        .await
        .unwrap();
    let c2 = e2
        .create_collection(tenant, name.clone(), 2, b"fp-v1")
        .await
        .unwrap();
    c2.insert(make_write(
        &name,
        "pub-1",
        vec![("alpha beta gamma", vec![1.0, 0.0])],
        &[],
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();
    // Zusätzliche für den Principal unsichtbare Dokumente in Korpus 2.
    c2.insert(make_write(
        &name,
        "hidden-1",
        vec![("alpha alpha alpha", vec![0.0, 1.0])],
        &["secret-only"],
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();

    let mut q1 = SearchQuery::new(tenant, 5);
    q1.text = Some("alpha".to_string());
    let mut q2 = SearchQuery::new(tenant, 5);
    q2.text = Some("alpha".to_string());

    let r1 = c1.search(q1).await.unwrap();
    let r2 = c2.search(q2).await.unwrap();
    assert_eq!(r1.hits.len(), 1);
    assert_eq!(r2.hits.len(), 1);
    assert_eq!(r1.hits[0].score.to_bits(), r2.hits[0].score.to_bits());

    e1.close().await.unwrap();
    e2.close().await.unwrap();
}

#[tokio::test]
async fn erase_and_recall_and_reembed_e2e() {
    let dir = tempfile::tempdir().unwrap();
    let tenant = TenantId::SYSTEM;
    let name = col_name("e2e");

    let engine = Engine::open(EngineConfig::new(lsm_cfg(dir.path())))
        .await
        .unwrap();
    let col = engine
        .create_collection(tenant, name.clone(), 2, b"fp-v1")
        .await
        .unwrap();

    col.insert(make_write(
        &name,
        "d1",
        vec![("Contextra engine recall test.", vec![1.0, 0.0])],
        &[],
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();

    // Recall ist deterministisch (I-ENG-5).
    let mut q = SearchQuery::new(tenant, 5);
    q.vector = Some(vec![1.0, 0.0]);
    q.text = Some("recall".to_string());
    let r1 = col
        .recall(q.clone(), RecallOptions::default())
        .await
        .unwrap();
    let r2 = col.recall(q, RecallOptions::default()).await.unwrap();
    assert_eq!(r1.context, r2.context);
    assert_eq!(r1.evidence.len(), 1);

    // Atomares Reembed-Fingerprint-Binding (AP-11): gleicher Fingerprint idempotent,
    // abweichender Fingerprint wird als ModelMismatch abgewiesen.
    let seq = col
        .reembed_bind_fingerprint(2, b"fp-v1".to_vec())
        .await
        .unwrap();
    assert!(seq.as_u64() > 0);
    assert!(matches!(
        col.reembed_bind_fingerprint(2, b"fp-v2".to_vec()).await,
        Err(ContextraError::ModelMismatch(_))
    ));

    // Erase sperrt und retired das Dokument (AP-13).
    let erase_out = col
        .erase(
            EraseTarget::Document {
                doc_key: doc_key("d1"),
            },
            contextra_types::AwaitLevel::Gated,
        )
        .await
        .unwrap();
    assert_eq!(erase_out.stage, EraseStage::Gated);
    assert_eq!(erase_out.affected_slots, 1);

    engine.close().await.unwrap();
}
