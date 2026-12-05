//! Lösch-Invariante je Quelldokument (`P4`): Ersetzen und Löschen erfassen alle Chunks,
//! auch über einen Neustart.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use contextra_engine::{ChunkWrite, Contextra, ContextraConfig};
use serde_json::{json, Map};

fn chunk(id: &str, text: &str, embedding: Option<Vec<f32>>) -> ChunkWrite {
    ChunkWrite {
        id: id.to_string(),
        embedding,
        metadata: Map::from_iter([("text".to_string(), json!(text))]),
    }
}

fn config() -> ContextraConfig {
    ContextraConfig {
        dimension: 4,
        ..ContextraConfig::default()
    }
}

fn vector() -> Option<Vec<f32>> {
    Some(vec![1.0, 0.0, 0.0, 0.0])
}

#[tokio::test]
async fn delete_document_removes_every_chunk_across_restart() {
    let dir = tempfile::tempdir().unwrap();
    {
        let db = Contextra::open_with_config(dir.path(), config())
            .await
            .unwrap();
        let col = db.collection("default").await.unwrap();
        col.replace_document(
            "doc",
            &[
                chunk("doc:chunk:0", "bekassine eins", vector()),
                chunk("doc:chunk:1", "bekassine zwei", None),
            ],
        )
        .await
        .unwrap();
        // Fremdes Dokument mit gleichem Präfix bleibt unberührt.
        col.replace_document("doc2", &[chunk("doc2", "kiebitz", vector())])
            .await
            .unwrap();

        assert_eq!(col.delete_document("doc").await.unwrap(), 2);
        assert_eq!(col.delete_document("doc").await.unwrap(), 0);
    }
    let db = Contextra::open_with_config(dir.path(), config())
        .await
        .unwrap();
    let col = db.collection("default").await.unwrap();
    assert!(col.get("doc:chunk:0").await.unwrap().is_none());
    assert!(col.get("doc:chunk:1").await.unwrap().is_none());
    assert!(col.get("doc2").await.unwrap().is_some());
    let hits = col.query().text("bekassine").k(5).execute().await.unwrap();
    assert!(hits.is_empty(), "gelöschte Chunks sind noch auffindbar");
    assert!(col.pending_documents(10).await.unwrap().is_empty());
}

#[tokio::test]
async fn replace_document_drops_stale_chunks_and_is_all_or_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let db = Contextra::open_with_config(dir.path(), config())
        .await
        .unwrap();
    let col = db.collection("default").await.unwrap();
    col.replace_document(
        "doc",
        &[
            chunk("doc:chunk:0", "alt null", vector()),
            chunk("doc:chunk:1", "alt eins", vector()),
        ],
    )
    .await
    .unwrap();

    // Ungültiger zweiter Chunk: nichts darf sich ändern.
    let bad = col
        .replace_document(
            "doc",
            &[
                chunk("doc", "neu", vector()),
                chunk("doc:chunk:9", "kaputt", Some(vec![1.0])),
            ],
        )
        .await;
    assert!(bad.is_err());
    assert_eq!(
        col.document_chunk_ids("doc").await.unwrap(),
        ["doc:chunk:0", "doc:chunk:1"]
    );

    col.replace_document("doc", &[chunk("doc", "neu", vector())])
        .await
        .unwrap();
    assert_eq!(col.document_chunk_ids("doc").await.unwrap(), ["doc"]);
    let hits = col.query().text("alt").k(5).execute().await.unwrap();
    assert!(hits.is_empty(), "veraltete Chunks sind noch auffindbar");
}

#[tokio::test]
async fn get_reads_latest_committed_state() {
    let dir = tempfile::tempdir().unwrap();
    let db = Contextra::open_with_config(dir.path(), config())
        .await
        .unwrap();
    let col = db.collection("default").await.unwrap();
    col.replace_document("doc", &[chunk("doc", "eins", vector())])
        .await
        .unwrap();
    col.replace_document("doc", &[chunk("doc", "zwei", None)])
        .await
        .unwrap();
    let doc = col.get("doc").await.unwrap().unwrap();
    assert_eq!(doc.metadata.unwrap().get("text"), Some(&json!("zwei")));
}
