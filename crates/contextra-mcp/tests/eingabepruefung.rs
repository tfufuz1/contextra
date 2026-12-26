//! Falsch getypte oder wirkungslose Eingaben werden abgewiesen, nie still ersetzt
//! (`B-815`, `B-818`).

use contextra_mcp::protocol::JsonRpcRequest;
use contextra_mcp::{McpServer, NoEmbedder};
use serde_json::{json, Value};
use std::sync::Arc;
use tempfile::TempDir;

async fn server() -> (McpServer, TempDir) {
    let tmp = TempDir::new().expect("temp dir");
    let db = Arc::new(contextra::open(tmp.path()).await.expect("open"));
    let server = McpServer::with_write_permission(db, NoEmbedder::shared(), true)
        .expect("server")
        .with_erase_enabled(true);
    (server, tmp)
}

async fn call(server: &McpServer, name: &str, arguments: Value) -> (bool, String) {
    let request = JsonRpcRequest {
        jsonrpc: "2.0".into(),
        id: Some(json!(1)),
        method: "tools/call".into(),
        params: json!({ "name": name, "arguments": arguments }),
    };
    let result = server.handle(request).await.result.expect("result");
    let text = result["content"][0]["text"].as_str().expect("text");
    (result["isError"] == true, text.to_string())
}

#[tokio::test]
async fn falsch_getypte_collection_trifft_nie_default() {
    let (server, _tmp) = server().await;
    let (failed, text) = call(
        &server,
        "contextra_insert",
        json!({ "id": "doc", "text": "Quittenmarmelade" }),
    )
    .await;
    assert!(!failed, "{text}");

    for bad in [json!(7), json!(["akten"]), json!(null)] {
        for (name, args) in [
            (
                "contextra_erase",
                json!({ "scope": "document", "id": "doc", "reason": "user_request",
                        "confirm": true, "collection": bad }),
            ),
            (
                "contextra_erase_dry_run",
                json!({ "scope": "document", "id": "doc", "collection": bad }),
            ),
            (
                "contextra_erase_status",
                json!({ "id": "doc", "collection": bad }),
            ),
        ] {
            let (failed, text) = call(&server, name, args).await;
            assert!(failed, "{name} {bad}: {text}");
            assert!(text.contains("'collection' must be a string"), "{text}");
        }
    }

    let (_, text) = call(&server, "contextra_get", json!({ "id": "doc" })).await;
    assert!(text.contains("Quittenmarmelade"), "{text}");
}

#[tokio::test]
async fn nicht_objekte_werden_abgewiesen_statt_verworfen() {
    let (server, _tmp) = server().await;

    let (failed, text) = call(
        &server,
        "contextra_insert",
        json!({ "id": "doc", "text": "Text", "metadata": "akte=7" }),
    )
    .await;
    assert!(failed && text.contains("'metadata'"), "{text}");

    for arguments in [json!("force"), json!([1])] {
        let (failed, text) = call(&server, "contextra_compact", arguments).await;
        assert!(failed && text.contains("'arguments'"), "{text}");
    }
}

/// Ganzzahlen jenseits von `i64` behalten jede Stelle.
#[tokio::test]
async fn grosse_ganzzahl_in_metadaten_bleibt_stellengenau() {
    let (server, _tmp) = server().await;
    let (failed, text) = call(
        &server,
        "contextra_insert",
        json!({ "id": "doc", "text": "Text", "metadata": { "nummer": u64::MAX } }),
    )
    .await;
    assert!(!failed, "{text}");
    let (_, text) = call(&server, "contextra_get", json!({ "id": "doc" })).await;
    assert!(text.contains(&u64::MAX.to_string()), "{text}");
}
