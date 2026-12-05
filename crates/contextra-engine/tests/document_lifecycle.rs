//! Lösch-Invariante je Quelldokument (`P4`): Ersetzen und Löschen erfassen alle Chunks,
//! auch über einen Neustart.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use contextra_engine::{ChunkWrite, Contextra, ContextraConfig};
use contextra_types::domain::LinkRelation;
use contextra_types::DocId;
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

#[tokio::test]
async fn supersedes_filter_uses_query_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let db = Contextra::open_with_config(dir.path(), config())
        .await
        .unwrap();
    let col = db.collection("default").await.unwrap();
    col.replace_document("old", &[chunk("old", "bekassine", vector())])
        .await
        .unwrap();
    col.replace_document("new", &[chunk("new", "kiebitz", vector())])
        .await
        .unwrap();
    let before_link = col.snapshot_seq().await.unwrap();
    col.link_memories(
        DocId::from_key("new").unwrap(),
        DocId::from_key("old").unwrap(),
        LinkRelation::Supersedes,
    )
    .await
    .unwrap();

    // "new" muss im Ergebnis liegen, damit seine Links überhaupt betrachtet werden.
    let hits = col
        .query()
        .text("bekassine kiebitz")
        .seq(before_link)
        .k(5)
        .execute()
        .await
        .unwrap();
    assert!(
        hits.iter().any(|h| h.id == "old"),
        "spätere Verdrängung darf den älteren Snapshot nicht ändern"
    );
}

#[tokio::test]
async fn supersedes_filter_does_not_shrink_result_below_k() {
    let dir = tempfile::tempdir().unwrap();
    let db = Contextra::open_with_config(dir.path(), config())
        .await
        .unwrap();
    let col = db.collection("default").await.unwrap();
    // Kleines Vektorgewicht: die Texttreffer (fast alle verdrängt) füllen die erste Seite,
    // "rest" trifft nur im Vektorsignal und landet dahinter.
    for (id, body) in [
        ("new", "kiebitz"),
        ("old1", "kiebitz a"),
        ("old2", "kiebitz a b"),
        ("old3", "kiebitz a b c"),
        ("old4", "kiebitz a b c d"),
        ("old5", "kiebitz a b c d e"),
        ("rest", "uhu"),
    ] {
        let embedding = if id.starts_with("old") {
            Some(vec![0.6, 0.8, 0.0, 0.0])
        } else {
            vector()
        };
        col.replace_document(id, &[chunk(id, body, embedding)])
            .await
            .unwrap();
    }
    for old in ["old1", "old2", "old3", "old4", "old5"] {
        col.link_memories(
            DocId::from_key("new").unwrap(),
            DocId::from_key(old).unwrap(),
            LinkRelation::Supersedes,
        )
        .await
        .unwrap();
    }

    let hits = col
        .query()
        .text("kiebitz")
        .vector(vector().unwrap())
        .fusion_weights(contextra_types::FusionWeights::new(0.05, 0.95, 0.0).unwrap())
        .k(2)
        .execute()
        .await
        .unwrap();
    let ids: Vec<_> = hits.iter().map(|h| h.id.as_str()).collect();
    assert_eq!(ids, ["new", "rest"]);
}
