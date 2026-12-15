use crate::protocol::{response_from_error, JsonRpcRequest, JsonRpcResponse};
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

impl McpServer {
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

            let mut responses = Vec::new();
            for item in arr {
                let req_id = item.get("id").cloned();
                match serde_json::from_value::<JsonRpcRequest>(item.clone()) {
                    Ok(req) => {
                        if req.id.is_none() || req.id == Some(Value::Null) {
                            let method = req.method.clone();
                            let resp = self.handle(req).await;
                            if let Some(err) = resp.error {
                                tracing::warn!(
                                    method = %method,
                                    code = err.code,
                                    error = %err.message,
                                    "MCP notification handling returned error"
                                );
                            }
                        } else {
                            let resp = self.handle(req).await;
                            if let Ok(v) = serde_json::to_value(resp) {
                                responses.push(v);
                            }
                        }
                    }
                    Err(e) => {
                        let resp =
                            JsonRpcResponse::err(req_id, -32600, format!("Invalid Request: {e}"));
                        if let Ok(v) = serde_json::to_value(resp) {
                            responses.push(v);
                        }
                    }
                }
            }

            if responses.is_empty() {
                None
            } else {
                Some(Value::Array(responses))
            }
        } else if val.is_object() {
            let req_id = val.get("id").cloned();
            match serde_json::from_value::<JsonRpcRequest>(val) {
                Ok(req) => {
                    if req.id.is_none() || req.id == Some(Value::Null) {
                        let method = req.method.clone();
                        let resp = self.handle(req).await;
                        if let Some(err) = resp.error {
                            tracing::warn!(
                                method = %method,
                                code = err.code,
                                error = %err.message,
                                "MCP notification handling returned error"
                            );
                        }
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
                    "serverInfo": { "name": "contextra", "version": "0.1.0" }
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

                let dispatch_res = if tool_name == "contextra_explain" {
                    self.sandbox
                        .execute_with_timeout(tool_name, self.handle_explain(&args))
                        .await
                } else {
                    self.sandbox
                        .execute_with_timeout(tool_name, self.call_tool(tool_name, &args))
                        .await
                };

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
            | "contextra_upsert"
            | "contextra_delete"
            | "contextra_create_collection"
            | "contextra_drop_collection"
            | "contextra_erase"
            | "contextra_erase_status"
            | "contextra_erase_dry_run"
            | "contextra_recall"
            | "contextra_compact" => {
                let tool_name = req.method.as_str();
                match self
                    .sandbox
                    .execute_with_timeout(tool_name, self.call_tool(tool_name, &req.params))
                    .await
                {
                    Ok(res) => JsonRpcResponse::ok(id, res),
                    Err(e) => response_from_error(id, e),
                }
            }

            "contextra_explain" => {
                match self
                    .sandbox
                    .execute_with_timeout("contextra_explain", self.handle_explain(&req.params))
                    .await
                {
                    Ok(res) => JsonRpcResponse::ok(id, res),
                    Err(e) => response_from_error(id, e),
                }
            }

            // ── Ping ───────────────────────────────────────────────────────────
            "ping" => JsonRpcResponse::ok(id, json!({})),

            // ── Unbekannte Methode ──────────────────────────────────────────────
            other => JsonRpcResponse::err(id, -32601, format!("Method not found: {other}")),
        }
    }
}
