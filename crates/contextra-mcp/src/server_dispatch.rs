use crate::protocol::{response_from_error, JsonRpcRequest, JsonRpcResponse, McpError};
use crate::sandbox::{McpSandbox, ToolCategory};
use crate::server::McpServer;
use serde_json::{json, Value};

/// Serialisiert eine Antwort. Scheitert das, erhält der Client einen festen
/// `-32603`-Fehler statt keiner Antwort (sonst wartet er unbegrenzt).
pub(crate) fn response_value(resp: JsonRpcResponse) -> Value {
    let id = resp.id.clone();
    match serde_json::to_value(resp) {
        Ok(v) => v,
        Err(e) => {
            tracing::error!("JSON-RPC-Antwort nicht serialisierbar: {e}");
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {"code": -32603, "message": "Internal error: response serialization failed"}
            })
        }
    }
}

/// Obergrenze der gesammelten Antworten eines Batches im Speicher.
const MAX_BATCH_RESPONSE_BYTES: usize = 32 * 1024 * 1024;

/// Zählt die serialisierte Länge, ohne sie zu puffern.
struct ByteCount(usize);

impl std::io::Write for ByteCount {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0 = self.0.saturating_add(buf.len());
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn serialized_len(value: &Value) -> usize {
    let mut count = ByteCount(0);
    match serde_json::to_writer(&mut count, value) {
        Ok(()) => count.0,
        // Nicht messbar zählt als voll: danach wird nichts mehr ausgeführt.
        Err(_) => usize::MAX,
    }
}

impl McpServer {
    /// Führt ein Werkzeug aus. Das Zeitlimit gilt nur für lesende Werkzeuge: Ein Abbruch
    /// mitten in einem Schreib- oder Löschauftrag ließe dessen Ausgang offen, und der Client
    /// bekäme einen Fehler für etwas, das teilweise oder ganz geschehen ist.
    async fn run_tool(&self, name: &str, args: &Value) -> Result<Value, McpError> {
        match McpSandbox::try_classify_method(name) {
            Ok(ToolCategory::DatabaseWrite | ToolCategory::DatabaseErase) => {
                self.call_tool(name, args).await
            }
            _ => {
                self.sandbox
                    .execute_with_timeout(name, self.call_tool(name, args))
                    .await
            }
        }
    }
    /// Verarbeitet einen Parsed JSON-RPC 2.0 Request (Einzelanfrage, Notification oder Batch Array).
    /// Gibt `Some(Value)` zurück, falls eine Antwort nach stdout gesendet werden muss,
    /// oder `None`, falls der Client eine Notification war (keine Antwort erforderlich).
    pub async fn handle_value(&self, val: Value) -> Option<Value> {
        if let Err(depth_err) =
            crate::protocol::validate_json_depth(&val, crate::protocol::MAX_JSON_DEPTH)
        {
            let resp = JsonRpcResponse::err(None, depth_err.code(), depth_err.to_string());
            return Some(response_value(resp));
        }

        if let Some(arr) = val.as_array() {
            if arr.is_empty() {
                return Some(response_value(JsonRpcResponse::err(
                    None,
                    -32600,
                    "Invalid Request: empty batch array",
                )));
            }

            if arr.len() > crate::protocol::MAX_BATCH_SIZE {
                return Some(response_value(JsonRpcResponse::err(
                    None,
                    -32600,
                    format!(
                        "Invalid Request: batch size {} exceeds maximum allowed limit of {}",
                        arr.len(),
                        crate::protocol::MAX_BATCH_SIZE
                    ),
                )));
            }

            self.handle_batch(arr, MAX_BATCH_RESPONSE_BYTES).await
        } else if val.is_object() {
            let req_id = val.get("id").cloned();
            match serde_json::from_value::<JsonRpcRequest>(val) {
                Ok(req) => {
                    if req.id.is_none() || req.id == Some(Value::Null) {
                        self.handle_notification(req).await;
                        None
                    } else {
                        let resp = self.handle(req).await;
                        Some(response_value(resp))
                    }
                }
                Err(e) => {
                    let resp =
                        JsonRpcResponse::err(req_id, -32600, format!("Invalid Request: {e}"));
                    Some(response_value(resp))
                }
            }
        } else {
            let resp = JsonRpcResponse::err(None, -32600, "Invalid Request");
            Some(response_value(resp))
        }
    }

    /// Arbeitet einen Batch der Reihe nach ab. Sobald die Antworten `max_bytes` erreichen,
    /// werden weitere Anfragen mit `id` nicht mehr ausgeführt und als solche gemeldet.
    async fn handle_batch(&self, items: &[Value], max_bytes: usize) -> Option<Value> {
        let mut responses = Vec::new();
        let mut used = 0usize;
        for item in items {
            let req_id = item.get("id").cloned();
            let response = match serde_json::from_value::<JsonRpcRequest>(item.clone()) {
                Ok(req) if req.id.is_none() || req.id == Some(Value::Null) => {
                    self.handle_notification(req).await;
                    continue;
                }
                Ok(_) if used >= max_bytes => JsonRpcResponse::err(
                    req_id,
                    -32000,
                    "Batch response limit reached: request not executed, send it separately",
                ),
                Ok(req) => self.handle(req).await,
                Err(e) => JsonRpcResponse::err(req_id, -32600, format!("Invalid Request: {e}")),
            };
            let value = response_value(response);
            used = used.saturating_add(serialized_len(&value));
            responses.push(value);
        }
        (!responses.is_empty()).then_some(Value::Array(responses))
    }

    /// Notifications bekommen keine Antwort; ein Fehler steht nur im Log.
    async fn handle_notification(&self, req: JsonRpcRequest) {
        // `notifications/*` des MCP-Lebenszyklus braucht keine Aktion.
        if req.method.starts_with("notifications/") {
            return;
        }
        let method = req.method.clone();
        if let Some(err) = self.handle(req).await.error {
            tracing::warn!(
                method = %method,
                code = err.code,
                error = %err.message,
                "MCP notification handling returned error"
            );
        }
    }

    // AI-TAG[SMELL][RESOLVED] audit-APM-38-mcp: Replay-Schutz für stdio-JSON-RPC
    // explizit geprüft am 2026-09-11. Alle zustandsverändernden Handler (contextra_insert)
    // delegieren an contextra-engine (col.insert), die über deterministische DocId/Key-Ableitung
    // zustandslos-idempotent ist und in contextra-store (wal.rs) tx_id/seq_no-gebunden
    // HMAC-verifiziert wird (siehe audit-APM-38). MCP selbst hält keinen Session- oder
    // Verbindungszustand, der diese Bindung umgehen könnte.
    pub async fn handle(&self, req: JsonRpcRequest) -> JsonRpcResponse {
        let id = req.id.clone();
        if req.jsonrpc != "2.0" {
            return JsonRpcResponse::err(
                id,
                -32600,
                format!(
                    "Invalid Request: jsonrpc version must be '2.0', got '{}'",
                    req.jsonrpc
                ),
            );
        }
        match req.method.as_str() {
            // ── Lifecycle ──────────────────────────────────────────────────────
            "initialize" => JsonRpcResponse::ok(
                id,
                json!({
                    "protocolVersion": "2024-11-05",
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "contextra", "version": env!("CARGO_PKG_VERSION") }
                }),
            ),
            // Notification — Client bestätigt erfolgte Initialisierung; keine Antwort nötig,
            // aber wir senden ein leeres ok damit kein Parse-Fehler im Client entsteht.
            "initialized" => JsonRpcResponse::ok(id, json!({})),

            // ── Tool-Discovery ─────────────────────────────────────────────────
            "tools/list" => {
                let tools: Vec<Value> = crate::sandbox::TOOL_REGISTRY
                    .iter()
                    .map(|t| {
                        json!({
                            "name": t.name,
                            "description": t.description,
                            "inputSchema": (t.input_schema)(),
                        })
                    })
                    .collect();
                JsonRpcResponse::ok(id, json!({ "tools": tools }))
            }

            // ── Tool-Dispatch ──────────────────────────────────────────────────
            "tools/call" => {
                let tool_name = match req.params.get("name").and_then(|v| v.as_str()) {
                    Some(name) if !name.is_empty() => name,
                    _ => {
                        return JsonRpcResponse::err(
                            id,
                            -32602,
                            "Invalid params: missing or empty tool 'name'",
                        );
                    }
                };
                let args = req.params.get("arguments").cloned().unwrap_or_default();

                let dispatch_res = self.run_tool(tool_name, &args).await;

                match dispatch_res {
                    Ok(content) => JsonRpcResponse::ok(
                        id,
                        json!({
                            "content": [{ "type": "text", "text": content.to_string() }]
                        }),
                    ),
                    Err(e) => JsonRpcResponse::ok(
                        id,
                        json!({
                            "isError": true,
                            "content": [{ "type": "text", "text": e.to_string() }]
                        }),
                    ),
                }
            }

            "contextra_search"
            | "contextra_insert"
            | "contextra_get"
            | "contextra_collections"
            | "contextra_explain"
            | "contextra_upsert"
            | "contextra_delete"
            | "contextra_create_collection"
            | "contextra_drop_collection"
            | "contextra_erase"
            | "contextra_purge"
            | "contextra_erase_status"
            | "contextra_erase_dry_run"
            | "contextra_recall"
            | "contextra_compact" => match self.run_tool(&req.method, &req.params).await {
                Ok(res) => JsonRpcResponse::ok(id, res),
                Err(e) => response_from_error(id, e),
            },

            // ── Ping ───────────────────────────────────────────────────────────
            "ping" => JsonRpcResponse::ok(id, json!({})),

            // ── Unbekannte Methode ──────────────────────────────────────────────
            other => JsonRpcResponse::err(id, -32601, format!("Method not found: {other}")),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod batch_tests {
    use super::*;
    use crate::NoEmbedder;

    #[tokio::test]
    async fn b820_batch_fuehrt_ueber_der_antwortgrenze_nichts_mehr_aus() {
        let dir = tempfile::tempdir().unwrap();
        let db = std::sync::Arc::new(contextra::open(dir.path()).await.unwrap());
        let server = McpServer::with_write_permission(db, NoEmbedder::shared(), true).unwrap();
        let items = [
            json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "contextra_create_collection",
                   "params": {"collection": "spaet"}}),
        ];

        let out = server.handle_batch(&items, 1).await.unwrap();

        assert!(out[0]["error"].is_null(), "{out}");
        assert_eq!(out[1]["id"], 2);
        assert_eq!(out[1]["error"]["code"], -32000, "{out}");
        assert!(server.find_collection("spaet").await.unwrap().is_none());
    }

    /// Ein Zeitlimit von 0 ms darf keinen Schreibauftrag abbrechen (`B-817`).
    #[tokio::test]
    async fn b817_zeitlimit_bricht_schreibende_werkzeuge_nicht_ab() {
        let dir = tempfile::tempdir().unwrap();
        let db = std::sync::Arc::new(contextra::open(dir.path()).await.unwrap());
        let sandbox = McpSandbox::new(crate::sandbox::SandboxPolicy {
            allow_db_writes: true,
            max_execution_ms: 0,
            ..Default::default()
        });
        let server =
            McpServer::with_sandbox(db, NoEmbedder::shared(), std::sync::Arc::new(sandbox));

        let out = server
            .run_tool("contextra_insert", &json!({"id": "d", "text": "Quitte"}))
            .await
            .unwrap();

        assert_eq!(out["ok"], true, "{out}");
    }
}
