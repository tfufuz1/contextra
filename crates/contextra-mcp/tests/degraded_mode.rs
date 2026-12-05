//! `D-48`: ohne Embedder BM25-only und `pending`, mit Embedder wird nachgeholt.

use contextra::{Contextra, ContextraConfig};
use contextra_mcp::protocol::JsonRpcRequest;
use contextra_mcp::{McpServer, NoEmbedder};
use contextra_ports::{BoxFuture, EmbeddingError, EmbeddingProvider};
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
async fn degraded_insert_is_searchable_and_backfilled() {
    let tmp = TempDir::new().expect("temp dir");
    let query = json!({ "query": "Quittenmarmelade" });

    let db = Contextra::open_text_only(tmp.path(), ContextraConfig::default())
        .await
        .expect("open");
    let db = Arc::new(db);
    let server = McpServer::with_write_permission(Arc::clone(&db), NoEmbedder::shared(), true)
        .expect("server");
    let inserted = call(
        &server,
        "contextra_insert",
        json!({ "id": "doc", "text": "Quittenmarmelade im Regal" }),
    )
    .await;
    assert!(inserted.contains("pending_chunks"), "{inserted}");
    let found = call(&server, "contextra_search", query.clone()).await;
    assert!(found.contains("Regal"), "{found}");
    assert!(found.contains("degraded"), "{found}");
    assert_eq!(server.backfill_pending().await.expect("noop"), 0);
    drop(server);
    Arc::into_inner(db)
        .expect("einziger Besitzer")
        .close()
        .await
        .expect("close");

    let config = ContextraConfig {
        dimension: 4,
        ..ContextraConfig::default()
    };
    let db = Contextra::open_with_config(tmp.path(), config)
        .await
        .expect("reopen");
    let server = McpServer::with_write_permission(Arc::new(db), Arc::new(FixedEmbedder), true)
        .expect("server");
    assert_eq!(server.backfill_pending().await.expect("backfill"), 1);
    assert_eq!(server.backfill_pending().await.expect("idempotent"), 0);
    let found = call(&server, "contextra_search", query).await;
    assert!(found.contains("Regal"), "{found}");
    assert!(!found.contains("degraded"), "{found}");
}
