//! Lösch-Invariante je Quelldokument (`P4`): Ersetzen und Löschen erfassen alle Chunks,
//! auch über einen Neustart.
//!
//! Portiert von der Alt-API (`Contextra`, `replace_document`, `delete_document`) auf
//! `Engine`/`CollectionHandle` (engine `PLAN.md` Schritt 7). Die beiden Fälle zu
//! `SUPERSEDES` liegen in `supersedes_semantics.rs` und `search::supersede`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;

use contextra_engine::{
    CollectionHandle, DocumentWrite, Engine, EngineConfig, ExpectedVersion, IngestChunk, Principal,
    ScopeOpts, SearchQuery,
};
use contextra_store::record::{ManifestSource, RecordFlags};
use contextra_store::LsmConfig;
use contextra_types::{CollectionName, ContextraError, DocKey, TenantId};

const DIM: u32 = 4;

fn name() -> CollectionName {
    CollectionName::try_new("default".to_string()).unwrap()
}

fn key(s: &str) -> DocKey {
    DocKey::try_new(s.as_bytes().to_vec()).unwrap()
}

fn vector() -> Option<Vec<f32>> {
    Some(vec![1.0, 0.0, 0.0, 0.0])
}

fn chunk(index: u32, text: &str, vector: Option<Vec<f32>>) -> IngestChunk {
    IngestChunk {
        chunk_index: index,
        section_id: format!("sec-{index}"),
        text: text.to_string(),
        vector,
        metadata: BTreeMap::new(),
        flags: RecordFlags::new(false, 0),
    }
}

fn write(doc: &str, chunks: Vec<IngestChunk>, expected: ExpectedVersion) -> DocumentWrite {
    DocumentWrite {
        collection: name(),
        doc_key: key(doc),
        chunks,
        source: ManifestSource {
            uri: format!("mem://{doc}"),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: Default::default(),
        expected_version: expected,
        embedding_fingerprint: b"fp-v1".to_vec(),
        ingested_at_ms: 1_700_000_000_000,
    }
}

fn cfg(dir: &std::path::Path) -> EngineConfig {
    EngineConfig::new(LsmConfig {
        path: dir.to_path_buf(),
        ..LsmConfig::default()
    })
}

async fn open(dir: &std::path::Path) -> (Engine, CollectionHandle) {
    let engine = Engine::open(cfg(dir)).await.unwrap();
    let col = engine
        .create_collection(TenantId::SYSTEM, name(), DIM, b"fp-v1")
        .await
        .unwrap();
    (engine, col)
}

fn principal() -> Principal {
    Principal::for_tenant(TenantId::SYSTEM)
}

async fn get_texts(col: &CollectionHandle, doc: &str) -> Result<Vec<String>, ContextraError> {
    let loaded = col
        .get(&key(doc), &principal(), ScopeOpts::default())
        .await?;
    Ok(loaded.chunks.into_iter().map(|c| c.text).collect())
}

async fn text_hits(col: &CollectionHandle, text: &str) -> Vec<DocKey> {
    let mut q = SearchQuery::new(TenantId::SYSTEM, 5);
    q.text = Some(text.to_string());
    let res = col.search(q).await.unwrap();
    res.hits.into_iter().map(|h| h.doc_key).collect()
}

#[tokio::test]
async fn delete_document_removes_every_chunk_across_restart() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (engine, col) = open(dir.path()).await;
        col.insert(write(
            "doc",
            vec![
                chunk(0, "bekassine eins", vector()),
                chunk(1, "bekassine zwei", None),
            ],
            ExpectedVersion::Absent,
        ))
        .await
        .unwrap();
        // Fremdes Dokument mit gleichem Präfix bleibt unberührt.
        col.insert(write(
            "doc2",
            vec![chunk(0, "kiebitz", vector())],
            ExpectedVersion::Absent,
        ))
        .await
        .unwrap();

        col.delete(&key("doc"), ExpectedVersion::Any).await.unwrap();
        let again = col.delete(&key("doc"), ExpectedVersion::Any).await;
        assert!(
            matches!(again, Err(ContextraError::NotFound(_))),
            "{again:?}"
        );
        drop(col);
        engine.close().await.unwrap();
    }

    let engine = Engine::open(cfg(dir.path())).await.unwrap();
    let col = engine.collection(TenantId::SYSTEM, &name()).await.unwrap();
    let gone = get_texts(&col, "doc").await;
    assert!(matches!(gone, Err(ContextraError::NotFound(_))), "{gone:?}");
    assert_eq!(get_texts(&col, "doc2").await.unwrap(), ["kiebitz"]);
    assert!(
        text_hits(&col, "bekassine").await.is_empty(),
        "gelöschte Chunks sind noch auffindbar"
    );
    drop(col);
    engine.close().await.unwrap();
}

#[tokio::test]
async fn replace_document_drops_stale_chunks_and_is_all_or_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open(dir.path()).await;
    col.insert(write(
        "doc",
        vec![
            chunk(0, "alt null", vector()),
            chunk(1, "alt eins", vector()),
        ],
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();

    // Ungültiger zweiter Chunk (falsche Dimension): nichts darf sich ändern.
    let bad = col
        .upsert(write(
            "doc",
            vec![
                chunk(0, "neu", vector()),
                chunk(1, "kaputt", Some(vec![1.0])),
            ],
            ExpectedVersion::Any,
        ))
        .await;
    assert!(bad.is_err(), "{bad:?}");
    assert_eq!(
        get_texts(&col, "doc").await.unwrap(),
        ["alt null", "alt eins"]
    );

    col.upsert(write(
        "doc",
        vec![chunk(0, "neu", vector())],
        ExpectedVersion::Any,
    ))
    .await
    .unwrap();
    assert_eq!(get_texts(&col, "doc").await.unwrap(), ["neu"]);
    assert!(
        text_hits(&col, "alt").await.is_empty(),
        "veraltete Chunks sind noch auffindbar"
    );
    drop(col);
    engine.close().await.unwrap();
}

#[tokio::test]
async fn get_reads_latest_committed_state() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open(dir.path()).await;
    col.insert(write(
        "doc",
        vec![chunk(0, "eins", vector())],
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();
    col.upsert(write(
        "doc",
        vec![chunk(0, "zwei", None)],
        ExpectedVersion::Any,
    ))
    .await
    .unwrap();
    assert_eq!(get_texts(&col, "doc").await.unwrap(), ["zwei"]);
    drop(col);
    engine.close().await.unwrap();
}
