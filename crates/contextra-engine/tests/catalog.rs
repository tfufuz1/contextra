//! Katalog der Engine: `CatalogColId` stammt vom Store-Aktor, Collections überleben einen Neustart.
//!
//! Rot vor der Korrektur, weil `Engine::create_collection` die Id lokal als `len() + 1`
//! vergab und `Engine::collection` nur einen flüchtigen Zwischenspeicher kannte.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use std::collections::{BTreeMap, BTreeSet};

use contextra_engine::{
    DocumentWrite, Engine, EngineConfig, ExpectedVersion, IngestChunk, SearchQuery, WriteOutcome,
};
use contextra_store::record::{ManifestSource, RecordFlags};
use contextra_store::LsmConfig;
use contextra_types::{CollectionName, ContextraError, DocKey, TenantId};

fn cfg(path: &std::path::Path) -> EngineConfig {
    EngineConfig::new(LsmConfig {
        path: path.to_path_buf(),
        ..LsmConfig::default()
    })
}

fn name(s: &str) -> CollectionName {
    CollectionName::try_new(s.to_string()).unwrap()
}

fn write(col: &CollectionName, key: &str, vector: Vec<f32>) -> DocumentWrite {
    DocumentWrite {
        collection: col.clone(),
        doc_key: DocKey::try_new(key.as_bytes().to_vec()).unwrap(),
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "s0".to_string(),
            text: format!("text of {key}"),
            vector: Some(vector),
            metadata: BTreeMap::new(),
            flags: RecordFlags::new(false, 0),
        }],
        source: ManifestSource {
            uri: format!("mem://{key}"),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: BTreeSet::new(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: b"fp-a".to_vec(),
        ingested_at_ms: 1,
    }
}

/// Zwei Mandanten mit je einer Collection: der Aktor zählt Ids je Mandant, die Engine
/// muss dieselbe Id verwenden, sonst landen Schreibvorgänge in einer fremden Collection.
#[tokio::test]
async fn second_tenant_collection_accepts_writes() {
    let dir = tempfile::tempdir().unwrap();
    let engine = Engine::open(cfg(dir.path())).await.unwrap();
    let a = engine
        .create_collection(TenantId(1), name("docs"), 2, b"fp-a")
        .await
        .unwrap();
    let b = engine
        .create_collection(TenantId(2), name("docs"), 2, b"fp-a")
        .await
        .unwrap();
    assert_eq!(a.col_id(), b.col_id(), "Aktor vergibt Ids je Mandant");

    let out = b
        .upsert(write(&name("docs"), "d1", vec![1.0, 0.0]))
        .await
        .unwrap();
    assert!(matches!(out, WriteOutcome::Committed { .. }));
    engine.close().await.unwrap();
}

/// Nach einem Neustart findet `collection` die Collection über den Store-Katalog.
#[tokio::test]
async fn collection_is_found_after_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let tenant = TenantId::SYSTEM;
    let id = {
        let engine = Engine::open(cfg(dir.path())).await.unwrap();
        let col = engine
            .create_collection(tenant, name("docs"), 2, b"fp-a")
            .await
            .unwrap();
        col.upsert(write(&name("docs"), "d1", vec![1.0, 0.0]))
            .await
            .unwrap();
        let id = col.col_id();
        drop(col);
        engine.close().await.unwrap();
        id
    };

    let engine = Engine::open(cfg(dir.path())).await.unwrap();
    let col = engine.collection(tenant, &name("docs")).await.unwrap();
    assert_eq!(col.col_id(), id);
    let mut q = SearchQuery::new(tenant, 3);
    q.vector = Some(vec![1.0, 0.0]);
    assert_eq!(col.search(q).await.unwrap().hits.len(), 1);

    let names = engine.collections(tenant).await.unwrap();
    assert_eq!(names, vec![name("docs")]);
    engine.close().await.unwrap();
}

/// Ein anderer Fingerprint auf derselben Collection wird abgewiesen (`D-48`).
#[tokio::test]
async fn other_fingerprint_is_model_mismatch() {
    let dir = tempfile::tempdir().unwrap();
    let engine = Engine::open(cfg(dir.path())).await.unwrap();
    engine
        .create_collection(TenantId::SYSTEM, name("docs"), 2, b"fp-a")
        .await
        .unwrap();
    let err = engine
        .create_collection(TenantId::SYSTEM, name("docs"), 2, b"fp-b")
        .await
        .err()
        .unwrap();
    assert!(matches!(err, ContextraError::ModelMismatch(_)), "{err:?}");
    engine.close().await.unwrap();
}

/// Unbekannte Collection liefert `NotFound`, auch ohne Zwischenspeicher-Eintrag.
#[tokio::test]
async fn unknown_collection_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let engine = Engine::open(cfg(dir.path())).await.unwrap();
    let err = engine
        .collection(TenantId::SYSTEM, &name("nope"))
        .await
        .err()
        .unwrap();
    assert!(matches!(err, ContextraError::NotFound(_)), "{err:?}");
    engine.close().await.unwrap();
}

/// ACL-Bitmaps entstehen nach `close` + Reopen aus den Manifesten neu: ein Dokument mit
/// Label bleibt für einen Principal ohne Label unsichtbar, mit Label sichtbar (`D-54`).
#[tokio::test]
async fn acl_survives_clean_reopen() {
    use contextra_engine::{Principal, ScopeOpts};
    let dir = tempfile::tempdir().unwrap();
    let tenant = TenantId::SYSTEM;
    {
        let engine = Engine::open(cfg(dir.path())).await.unwrap();
        let col = engine
            .create_collection(tenant, name("docs"), 2, b"fp-a")
            .await
            .unwrap();
        let mut w = write(&name("docs"), "secret", vec![1.0, 0.0]);
        w.acl_labels.insert("hr".into());
        col.upsert(w).await.unwrap();
        col.upsert(write(&name("docs"), "open", vec![0.0, 1.0]))
            .await
            .unwrap();
        drop(col);
        engine.close().await.unwrap();
    }

    let engine = Engine::open(cfg(dir.path())).await.unwrap();
    let col = engine.collection(tenant, &name("docs")).await.unwrap();
    let key = DocKey::try_new(b"secret".to_vec()).unwrap();

    let anon = Principal::for_tenant(tenant);
    let err = col
        .get(&key, &anon, ScopeOpts::default())
        .await
        .err()
        .unwrap();
    assert!(matches!(err, ContextraError::NotFound(_)), "{err:?}");
    let open = DocKey::try_new(b"open".to_vec()).unwrap();
    assert_eq!(
        col.get(&open, &anon, ScopeOpts::default())
            .await
            .unwrap()
            .chunks
            .len(),
        1
    );

    let mut hr = Principal::for_tenant(tenant);
    hr.labels.insert("hr".into());
    assert_eq!(
        col.get(&key, &hr, ScopeOpts::default())
            .await
            .unwrap()
            .chunks
            .len(),
        1
    );
    engine.close().await.unwrap();
}
