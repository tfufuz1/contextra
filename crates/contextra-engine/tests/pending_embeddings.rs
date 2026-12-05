//! `pending`-Dokumente ohne Vektor (`D-48`, `F0.2b-E`).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use contextra_engine::{Contextra, ContextraConfig};
use serde_json::{json, Map, Value};

fn text_meta(text: &str) -> Map<String, Value> {
    Map::from_iter([("text".to_string(), json!(text))])
}

fn config(dimension: usize) -> ContextraConfig {
    ContextraConfig {
        dimension,
        ..ContextraConfig::default()
    }
}

#[tokio::test]
async fn pending_survives_restart_and_dimension_is_fixed_later() {
    let dir = tempfile::tempdir().unwrap();
    {
        let db = Contextra::open_text_only(dir.path(), config(768))
            .await
            .unwrap();
        let col = db.collection("default").await.unwrap();
        col.insert_pending("a", text_meta("bekassine"))
            .await
            .unwrap();
        // Ohne close(): Neustart muss aus dem WAL wiederherstellen.
    }
    {
        // Erster Start mit Embedder legt die Dimension fest (4, nicht 768).
        let db = Contextra::open_with_config(dir.path(), config(4))
            .await
            .unwrap();
        let col = db.collection("default").await.unwrap();
        let pending = col.pending_documents(10).await.unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending.first().map(|p| p.0.as_str()), Some("a"));

        let hits = col.query().text("bekassine").k(5).execute().await.unwrap();
        assert_eq!(hits.len(), 1, "BM25 muss pending-Dokumente finden");

        col.insert(
            "a",
            &[1.0, 0.0, 0.0, 0.0],
            Some(Value::Object(text_meta("bekassine"))),
        )
        .await
        .unwrap();
        assert!(col.pending_documents(10).await.unwrap().is_empty());
    }
    // Degradierter Neustart übernimmt die gespeicherte Dimension.
    let db = Contextra::open_text_only(dir.path(), config(768))
        .await
        .unwrap();
    assert_eq!(db.collection("default").await.unwrap().dimension(), 4);
}

#[tokio::test]
async fn pending_overwrite_removes_old_vector() {
    let dir = tempfile::tempdir().unwrap();
    let db = Contextra::open_with_config(dir.path(), config(4))
        .await
        .unwrap();
    let col = db.collection("default").await.unwrap();
    let vector = [1.0, 0.0, 0.0, 0.0];
    col.insert("a", &vector, Some(Value::Object(text_meta("alt"))))
        .await
        .unwrap();
    col.insert_pending("a", text_meta("neu")).await.unwrap();
    let hits = col.query().vector(vector).k(5).execute().await.unwrap();
    assert!(hits.is_empty(), "alter Vektor noch im Index: {hits:?}");
}

#[tokio::test]
async fn late_vector_never_revives_deleted_or_overwritten_document() {
    let dir = tempfile::tempdir().unwrap();
    let db = Contextra::open_with_config(dir.path(), config(4))
        .await
        .unwrap();
    let col = db.collection("default").await.unwrap();
    let vector = [1.0, 0.0, 0.0, 0.0];
    col.insert_pending("weg", text_meta("bekassine"))
        .await
        .unwrap();
    col.insert_pending("neu", text_meta("alt")).await.unwrap();
    let snapshot = col.pending_documents(10).await.unwrap();

    // Während des (simulierten) Embedding-Aufrufs ändert sich der Bestand.
    col.delete("weg").await.unwrap();
    col.insert_pending("neu", text_meta("frisch"))
        .await
        .unwrap();

    for (id, meta) in &snapshot {
        assert!(!col.complete_pending(id, meta, &vector).await.unwrap());
    }
    assert!(col
        .query()
        .vector(vector)
        .k(5)
        .execute()
        .await
        .unwrap()
        .is_empty());
    let pending = col.pending_documents(10).await.unwrap();
    assert_eq!(pending.len(), 1);
    for (id, meta) in &pending {
        assert_eq!(meta.get("text"), Some(&json!("frisch")));
        assert!(col.complete_pending(id, meta, &vector).await.unwrap());
    }
    assert_eq!(
        col.query()
            .vector(vector)
            .k(5)
            .execute()
            .await
            .unwrap()
            .len(),
        1
    );
}
