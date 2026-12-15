//! `D-48`: ohne Embedder BM25-only, Nachholen mit Embedder. Die Fingerprint-Prüfung hat in der
//! V3E-Engine kein Gegenstück und wird ehrlich abgewiesen (`FA-02`).

use contextra_mcp::protocol::JsonRpcRequest;
use contextra_mcp::{McpServer, NoEmbedder};
use contextra_ports::{BoxFuture, EmbeddingError, EmbeddingProvider};
use contextra_types::ContextraError;
use serde_json::{json, Value};
use std::sync::Arc;
use tempfile::TempDir;

struct FixedEmbedder;

impl EmbeddingProvider for FixedEmbedder {
    fn provider_name(&self) -> &str {
        "fixed"
    }

    fn embed<'a>(&'a self, _text: &'a str) -> BoxFuture<'a, Result<Vec<f32>, EmbeddingError>> {
        Box::pin(async { Ok(vec![0.5; 4]) })
    }

    fn embedding_dim(&self) -> usize {
        4
    }
}

async fn call(server: &McpServer, name: &str, arguments: Value) -> String {
    let request = JsonRpcRequest {
        jsonrpc: "2.0".into(),
        id: Some(json!(1)),
        method: "tools/call".into(),
        params: json!({ "name": name, "arguments": arguments }),
    };
    let response = serde_json::to_value(server.handle(request).await).expect("serialize");
    assert_ne!(response["result"]["isError"], true, "{response}");
    response.to_string()
}

#[tokio::test]
async fn degraded_insert_is_searchable_without_vector() {
    let tmp = TempDir::new().expect("temp dir");
    let db = Arc::new(contextra::open(tmp.path()).await.expect("open"));
    let server = McpServer::with_write_permission(Arc::clone(&db), NoEmbedder::shared(), true)
        .expect("server");
    let inserted = call(
        &server,
        "contextra_insert",
        json!({ "id": "doc", "text": "Quittenmarmelade im Regal" }),
    )
    .await;
    assert!(inserted.contains("degraded"), "{inserted}");
    let found = call(
        &server,
        "contextra_search",
        json!({ "query": "Quittenmarmelade" }),
    )
    .await;
    assert!(found.contains("Regal"), "{found}");
    assert!(found.contains("degraded"), "{found}");
    // Ohne Embedder gibt es nichts nachzuholen.
    assert_eq!(server.backfill_pending().await.expect("noop"), 0);
}

/// Ohne Embedder geschriebene Dokumente bekommen beim nächsten Start ihre Vektoren (`D-48`,
/// `D-73`), ohne Text, Metadaten oder Chunk-Zahl zu ändern.
#[tokio::test]
async fn backfill_embeds_pending_documents_once() {
    let tmp = TempDir::new().expect("temp dir");
    let db = Arc::new(contextra::open(tmp.path()).await.expect("open"));
    let degraded = McpServer::with_write_permission(Arc::clone(&db), NoEmbedder::shared(), true)
        .expect("server");
    call(
        &degraded,
        "contextra_insert",
        json!({
            "id": "doc",
            "text": "# Kapitel\n\nQuittenmarmelade im Regal",
            "metadata": { "ort": "Keller" }
        }),
    )
    .await;
    let before = call(&degraded, "contextra_get", json!({ "id": "doc" })).await;

    let server =
        McpServer::with_write_permission(db, Arc::new(FixedEmbedder), true).expect("server");
    assert_eq!(server.backfill_pending().await.expect("backfill"), 1);
    assert_eq!(server.backfill_pending().await.expect("idempotent"), 0);

    let found = call(
        &server,
        "contextra_search",
        json!({ "query": "Quittenmarmelade" }),
    )
    .await;
    assert!(found.contains("Regal"), "{found}");
    assert!(!found.contains("degraded"), "{found}");
    let after = call(&server, "contextra_get", json!({ "id": "doc" })).await;
    assert!(after.contains("Keller"), "{after}");
    // Nur die Version darf sich ändern.
    let flat = |r: &str| {
        r.replace("\\\"version\\\":1", "")
            .replace("\\\"version\\\":2", "")
    };
    assert_eq!(flat(&before), flat(&after));

    // Die nachträglich gebundene Collection nimmt neue Dokumente mit Vektor an.
    let inserted = call(
        &server,
        "contextra_insert",
        json!({ "id": "neu", "text": "zweite Notiz" }),
    )
    .await;
    assert!(!inserted.contains("degraded"), "{inserted}");
}

/// Eine ohne Embedder angelegte Collection lehnt den ersten Insert mit Embedder nicht ab.
#[tokio::test]
async fn embedder_insert_into_text_only_collection_succeeds() {
    let tmp = TempDir::new().expect("temp dir");
    let db = Arc::new(contextra::open(tmp.path()).await.expect("open"));
    let degraded = McpServer::with_write_permission(Arc::clone(&db), NoEmbedder::shared(), true)
        .expect("server");
    call(
        &degraded,
        "contextra_insert",
        json!({ "id": "a", "text": "erste Notiz" }),
    )
    .await;
    let server =
        McpServer::with_write_permission(db, Arc::new(FixedEmbedder), true).expect("server");
    call(
        &server,
        "contextra_insert",
        json!({ "id": "b", "text": "zweite Notiz" }),
    )
    .await;
}

/// Gate `F0.2c` ist offen (`FA-02`): die Prüfung darf keinen Erfolg vortäuschen.
#[tokio::test]
async fn fingerprint_check_is_rejected_as_unsupported() {
    let tmp = TempDir::new().expect("temp dir");
    let db = Arc::new(contextra::open(tmp.path()).await.expect("open"));
    let plain = McpServer::with_write_permission(Arc::clone(&db), Arc::new(FixedEmbedder), true)
        .expect("server");
    plain
        .check_fingerprints()
        .await
        .expect("ohne Fingerprint nichts zu prüfen");
    let bound = McpServer::with_write_permission(db, Arc::new(FixedEmbedder), true)
        .expect("server")
        .with_embedding_fingerprint(b"fixed:modell-a".to_vec());
    assert!(matches!(
        bound.check_fingerprints().await,
        Err(ContextraError::CapabilityUnsupported(_))
    ));
}

/// Mit Embedder wird die Collection mit dessen Dimension angelegt und vektoriell gefunden.
#[tokio::test]
async fn insert_with_embedder_is_found() {
    let tmp = TempDir::new().expect("temp dir");
    let db = Arc::new(contextra::open(tmp.path()).await.expect("open"));
    let server =
        McpServer::with_write_permission(db, Arc::new(FixedEmbedder), true).expect("server");
    let inserted = call(
        &server,
        "contextra_insert",
        json!({ "id": "a", "text": "erste Notiz" }),
    )
    .await;
    assert!(!inserted.contains("degraded"), "{inserted}");
    let found = call(&server, "contextra_search", json!({ "query": "Notiz" })).await;
    assert!(found.contains("erste"), "{found}");
    assert!(!found.contains("degraded"), "{found}");
}
