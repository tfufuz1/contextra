#![allow(
    clippy::disallowed_methods,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

#[cfg(test)]
use crate::protocol::{JsonRpcRequest, JsonRpcResponse};
use crate::McpServer;
use contextra_ports::BoxFuture;
use serde_json::{json, Value};
use std::sync::Arc;
use tempfile::TempDir;

#[derive(Debug)]
struct MockEmbedder {
    dimension: usize,
}

impl contextra_ports::EmbeddingProvider for MockEmbedder {
    fn provider_name(&self) -> &str {
        "mock"
    }

    fn embed<'a>(
        &'a self,
        _text: &'a str,
    ) -> BoxFuture<'a, std::result::Result<Vec<f32>, contextra_ports::EmbeddingError>> {
        Box::pin(async move { Ok(vec![0.1f32; self.dimension]) })
    }

    fn embedding_dim(&self) -> usize {
        self.dimension
    }

    fn embed_batch<'a>(
        &'a self,
        texts: &'a [&'a str],
    ) -> BoxFuture<'a, std::result::Result<Vec<Vec<f32>>, contextra_ports::EmbeddingError>> {
        Box::pin(async move { Ok(vec![vec![0.1f32; self.dimension]; texts.len()]) })
    }
}

async fn create_mock_server() -> (Arc<McpServer>, TempDir) {
    create_mock_server_with_write_and_egress(true, true).await
}

async fn create_mock_server_with_write(allow_db_writes: bool) -> (Arc<McpServer>, TempDir) {
    create_mock_server_with_write_and_egress(allow_db_writes, false).await
}

async fn create_mock_server_with_write_and_egress(
    allow_db_writes: bool,
    allow_cloud_egress: bool,
) -> (Arc<McpServer>, TempDir) {
    use crate::sandbox::{McpSandbox, SandboxPolicy};
    let tmp = TempDir::new().expect("temp dir"); // expect
    let db = contextra::open(tmp.path()).await.expect("open db"); // expect
    let dim = 384;
    let embedder = Arc::new(MockEmbedder { dimension: dim });
    let policy = SandboxPolicy {
        allow_db_reads: true,
        allow_db_writes,
        allow_code_execution: false,
        allow_cloud_egress,
        max_execution_ms: 60_000,
    };
    let sandbox = Arc::new(McpSandbox::new(policy));
    let mut server = McpServer::with_sandbox(Arc::new(db), embedder, sandbox);
    server.tenant_id = contextra_types::TenantId::try_new(1).ok();
    (Arc::new(server), tmp)
}

fn make_request(method: &str, params: Value) -> JsonRpcRequest {
    JsonRpcRequest {
        jsonrpc: "2.0".into(),
        id: Some(json!(1)),
        method: method.into(),
        params,
    }
}

#[tokio::test]
async fn test_tools_list_returns_all_tools() {
    let (server, _tmp) = create_mock_server().await;
    let req = make_request("tools/list", json!({}));
    let response = server.handle(req).await;
    assert_eq!(response.jsonrpc, "2.0");
    let tools = response.result.unwrap()["tools"] // unwrap
        .as_array()
        .unwrap() // unwrap
        .clone();
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    assert_eq!(tools.len(), 15);
    assert!(names.contains(&"contextra_search"));
    assert!(names.contains(&"contextra_insert"));
    assert!(names.contains(&"contextra_get"));
    assert!(!names.contains(&"contextra_forget"));
    assert!(names.contains(&"contextra_collections"));
    assert!(names.contains(&"contextra_explain"));
    assert!(names.contains(&"contextra_upsert"));
    assert!(names.contains(&"contextra_delete"));
    assert!(names.contains(&"contextra_create_collection"));
    assert!(names.contains(&"contextra_drop_collection"));
    assert!(names.contains(&"contextra_erase"));
    assert!(names.contains(&"contextra_purge"));
    assert!(names.contains(&"contextra_erase_status"));
    assert!(names.contains(&"contextra_erase_dry_run"));
    assert!(names.contains(&"contextra_recall"));
    assert!(names.contains(&"contextra_compact"));

    // Dynamic assertion: every tool returned in tools/list MUST NOT classify as CodeExecution (INV-MCP-CLASSIFY-1)
    for name in &names {
        let cat = crate::sandbox::McpSandbox::try_classify_method(name).expect("registered tool");
        assert_ne!(
            cat,
            crate::sandbox::ToolCategory::CodeExecution,
            "Tool '{name}' listed in tools/list classified as CodeExecution"
        );
    }
}

/// Verification Test: Confirms that an unregistered method classifies as CodeExecution fallback
/// and is rejected fail-closed under default SandboxPolicy.
#[tokio::test]
async fn test_unknown_method_rejected_via_code_execution_fail_closed_path() {
    use crate::sandbox::{McpSandbox, SandboxPolicy, ToolCategory};

    // 1. Direct classification of unlisted method yields CodeExecution fallback
    let unknown_method = "unlisted_arbitrary_eval";
    #[allow(deprecated)]
    let legacy_cat = McpSandbox::classify_method(unknown_method);
    assert_eq!(
        legacy_cat,
        ToolCategory::CodeExecution,
        "Unknown method must fall back to CodeExecution category"
    );

    // 2. Under default policy (allow_code_execution = false), validation rejects unknown method
    let default_sandbox = McpSandbox::new(SandboxPolicy::default());
    let val_res = default_sandbox.validate_tool_call(unknown_method, &json!({}));
    assert!(val_res.is_err());
    let err_msg = val_res.unwrap_err().to_string();
    assert!(
        err_msg.contains("unknown tool") || err_msg.contains("Code-Ausführung ist gesperrt"),
        "Expected unknown tool / code execution rejection, got: '{err_msg}'"
    );

    // 3. RPC server invocation of unknown method via tools/call returns isError in tool execution
    let (server, _tmp) = create_mock_server().await;
    let req = make_request(
        "tools/call",
        json!({
            "name": unknown_method,
            "arguments": {}
        }),
    );
    let resp = server.handle(req).await;
    let res_val = serde_json::to_value(&resp).unwrap();
    assert_eq!(res_val["result"]["isError"], true);
    let text = res_val["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains("unknown tool") || text.contains("Code-Ausführung"),
        "Expected unknown tool error text in tools/call response, got: '{text}'"
    );
}

/// Inv-MCP-CLASSIFY-1 Verification Test: Iterates over tools/list and asserts explicit classification.
#[tokio::test]
async fn test_inv_mcp_classify_1_tools_list_classification_completeness_and_mapping() {
    use crate::sandbox::ToolCategory;

    // bei neuem Tool hier ergänzen
    const EXPECTED_TOOLS: &[(&str, ToolCategory)] = &[
        ("contextra_search", ToolCategory::DatabaseRead),
        ("contextra_insert", ToolCategory::DatabaseWrite),
        ("contextra_get", ToolCategory::DatabaseRead),
        ("contextra_collections", ToolCategory::DatabaseRead),
        ("contextra_explain", ToolCategory::DatabaseRead),
        ("contextra_upsert", ToolCategory::DatabaseWrite),
        ("contextra_delete", ToolCategory::DatabaseWrite),
        ("contextra_create_collection", ToolCategory::DatabaseWrite),
        ("contextra_drop_collection", ToolCategory::DatabaseWrite),
        ("contextra_erase", ToolCategory::DatabaseErase),
        ("contextra_purge", ToolCategory::DatabaseErase),
        ("contextra_erase_status", ToolCategory::DatabaseRead),
        ("contextra_erase_dry_run", ToolCategory::DatabaseRead),
        ("contextra_recall", ToolCategory::DatabaseRead),
        ("contextra_compact", ToolCategory::DatabaseWrite),
    ];

    let (server, _tmp) = create_mock_server().await;
    let req = make_request("tools/list", json!({}));
    let response = server.handle(req).await;
    assert_eq!(response.jsonrpc, "2.0");

    let tools = response.result.expect("result expected")["tools"]
        .as_array()
        .expect("tools array expected")
        .clone();

    // Verification 1: Registry length matches expected list (fails if new tool added without classification update)
    assert_eq!(
        tools.len(),
        EXPECTED_TOOLS.len(),
        "Mismatch between tools/list count ({}) and EXPECTED_TOOLS count ({}). Bei neuem Tool hier ergänzen!",
        tools.len(),
        EXPECTED_TOOLS.len()
    );

    let expected_map: std::collections::BTreeMap<&str, ToolCategory> =
        EXPECTED_TOOLS.iter().cloned().collect();

    for tool in &tools {
        let name = tool["name"].as_str().expect("tool name must be a string");

        // (a) Prüfen, dass es eine ToolCategory ungleich eines impliziten Fallbacks (CodeExecution) trägt
        let try_cat = crate::sandbox::McpSandbox::try_classify_method(name).unwrap_or_else(|_| {
            panic!("Tool '{name}' from tools/list was not found in TOOL_REGISTRY")
        });

        assert_ne!(
            try_cat,
            ToolCategory::CodeExecution,
            "Tool '{name}' must not rely on CodeExecution fallback"
        );

        // (b) Prüfen, dass diese Kategorie mit der Zuordnungstabelle übereinstimmt
        let expected_cat = expected_map
            .get(name)
            .unwrap_or_else(|| panic!("Tool '{name}' missing from EXPECTED_TOOLS list"));

        assert_eq!(
            &try_cat, expected_cat,
            "Tool '{name}' category mismatch: expected {:?}, got {:?}",
            expected_cat, try_cat
        );

        let reg = crate::sandbox::TOOL_REGISTRY
            .iter()
            .find(|t| t.name == name)
            .expect("tool in TOOL_REGISTRY");
        assert_eq!(tool["description"].as_str(), Some(reg.description));
        assert_eq!(tool["inputSchema"], (reg.input_schema)());
    }
}

#[tokio::test]
async fn test_contextra_forget_removed_and_rejected() {
    use crate::sandbox::McpSandbox;

    // 1. Removed alias must not classify as a registered tool
    assert!(
        McpSandbox::try_classify_method("contextra_forget").is_err(),
        "contextra_forget must no longer be registered in TOOL_REGISTRY"
    );

    let (server, _tmp) = create_mock_server_with_write(true).await;

    // 2. Direct RPC method dispatch must return -32601 Method not found
    let direct_req = make_request(
        "contextra_forget",
        json!({ "collection": "default", "id": "doc_1" }),
    );
    let direct_resp = server.handle(direct_req).await;
    let err = direct_resp
        .error
        .expect("expected -32601 error for removed contextra_forget");
    assert_eq!(err.code, -32601);

    // 3. tools/call dispatch must fail closed with isError = true
    let call_req = make_request(
        "tools/call",
        json!({
            "name": "contextra_forget",
            "arguments": { "collection": "default", "id": "doc_1" }
        }),
    );
    let call_resp = server.handle(call_req).await;
    let call_val = serde_json::to_value(&call_resp).unwrap();
    assert_eq!(call_val["result"]["isError"], true);
}

#[tokio::test]
async fn test_malformed_json_returns_parse_error() {
    let parse_res = serde_json::from_str::<Value>("{ invalid }");
    assert!(parse_res.is_err());
    let err_resp = JsonRpcResponse::err(None, -32700, "Parse error");
    assert_eq!(err_resp.jsonrpc, "2.0");
    assert_eq!(err_resp.error.unwrap().code, -32700); // unwrap
}

#[tokio::test]
async fn test_invalid_rpc_request_returns_invalid_request_code() {
    let invalid_rpc = json!({
        "id": 1,
        "method": "initialize"
        // "jsonrpc": "2.0" is missing
    });
    let req_res = serde_json::from_value::<JsonRpcRequest>(invalid_rpc);
    assert!(req_res.is_err());
    let err_resp = JsonRpcResponse::err(Some(json!(1)), -32600, "Invalid Request");
    assert_eq!(err_resp.jsonrpc, "2.0");
    assert_eq!(err_resp.error.unwrap().code, -32600); // unwrap
}

#[tokio::test]
async fn test_request_id_echo_roundtrip() {
    let (server, _tmp) = create_mock_server().await;

    // String ID
    let req1 = JsonRpcRequest {
        jsonrpc: "2.0".into(),
        id: Some(json!("abc-123")),
        method: "ping".into(),
        params: json!({}),
    };
    let resp1 = server.handle(req1).await;
    assert_eq!(resp1.id, Some(json!("abc-123")));
    assert_eq!(resp1.jsonrpc, "2.0");

    // Numeric ID
    let req2 = JsonRpcRequest {
        jsonrpc: "2.0".into(),
        id: Some(json!(42)),
        method: "ping".into(),
        params: json!({}),
    };
    let resp2 = server.handle(req2).await;
    assert_eq!(resp2.id, Some(json!(42)));
    assert_eq!(resp2.jsonrpc, "2.0");
}

#[tokio::test]
async fn test_unknown_method_returns_method_not_found() {
    let (server, _tmp) = create_mock_server().await;
    let req = make_request("nonexistent/method", json!({}));
    let response = server.handle(req).await;
    assert_eq!(response.jsonrpc, "2.0");
    assert_eq!(response.id, Some(json!(1)));
    let err = response.error.expect("error object expected"); // expect
    assert_eq!(err.code, -32601);
}

#[tokio::test]
async fn test_missing_required_param_returns_invalid_params_32602() {
    let (server, _tmp) = create_mock_server().await;
    let req = JsonRpcRequest {
        jsonrpc: "2.0".into(),
        id: Some(json!(101)),
        method: "contextra_insert".into(),
        params: json!({
            // missing required "id" field
            "collection": "default",
            "text": "some text"
        }),
    };
    let response = server.handle(req).await;
    assert_eq!(response.id, Some(json!(101)));
    let err = response
        .error
        .expect("error expected for missing required param"); // expect
    assert_eq!(err.code, -32602);
    assert!(err.message.contains("id"));
}

#[tokio::test]
async fn test_internal_error_returns_32603() {
    use crate::protocol::{response_from_error, McpError};
    let err = McpError::internal_error("storage layer failure");
    assert_eq!(err.code(), -32603);
    let resp = response_from_error(Some(json!(102)), err);
    assert_eq!(resp.id, Some(json!(102)));
    let err_obj = resp.error.expect("error expected"); // expect
    assert_eq!(err_obj.code, -32603);
    assert_eq!(err_obj.message, "storage layer failure");
}

#[tokio::test]
async fn test_notification_expects_no_response() {
    let (server, _tmp) = create_mock_server().await;
    let req = JsonRpcRequest {
        jsonrpc: "2.0".into(),
        id: None,
        method: "initialized".into(),
        params: json!({}),
    };
    assert!(req.id.is_none());
    let response = server.handle(req).await;
    assert_eq!(response.id, None);
}

#[tokio::test]
async fn test_read_line_bounded_enforces_limit() {
    use crate::{read_line_bounded, MAX_RPC_BYTES};
    use std::io::Cursor;
    use tokio::io::BufReader;

    assert_eq!(MAX_RPC_BYTES, 4 * 1024 * 1024);

    // 1. Normal line within limit
    let data = "{\"jsonrpc\":\"2.0\",\"id\":1}\n";
    let mut reader = BufReader::new(Cursor::new(data));
    let mut buf = String::new();
    let res = read_line_bounded(&mut reader, &mut buf, MAX_RPC_BYTES).await;
    assert!(res.is_ok());
    assert_eq!(buf, data);

    // 2. Line exceeding limit (e.g. 100 bytes when limit is 50), followed by valid line
    let oversized = "A".repeat(100) + "\n" + "{\"jsonrpc\":\"2.0\",\"id\":2}\n";
    let mut oversized_reader = BufReader::new(Cursor::new(oversized));
    let mut buf2 = String::new();
    let res_err = read_line_bounded(&mut oversized_reader, &mut buf2, 50).await;
    assert!(res_err.is_err());
    let err = res_err.unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    assert!(err.to_string().contains("limit exceeded"));

    // 3. Verify line-draining: next call reads the second valid line
    let mut buf3 = String::new();
    let res_ok = read_line_bounded(&mut oversized_reader, &mut buf3, 50).await;
    assert!(res_ok.is_ok());
    assert_eq!(buf3, "{\"jsonrpc\":\"2.0\",\"id\":2}\n");
}

#[tokio::test]
async fn test_read_line_bounded_idle_timeout_soft_reset() {
    use crate::read_line_bounded;
    use tokio::io::{AsyncWriteExt, BufReader};
    use tokio::time::{timeout, Duration};

    let (mut client_tx, server_rx) = tokio::io::duplex(1024);
    let mut reader = BufReader::new(server_rx);
    let mut line_buf = String::new();

    // 1. Reader times out when client is idle (soft timeout simulation)
    let timed_out = timeout(
        Duration::from_millis(10),
        read_line_bounded(&mut reader, &mut line_buf, 1024),
    )
    .await;
    assert!(
        timed_out.is_err(),
        "Expected timeout error when reader receives no input"
    );

    // 2. Client sends valid line after idle period
    client_tx
        .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n")
        .await
        .unwrap();

    // 3. Reader resumes normally on next iteration without connection termination
    let res = timeout(
        Duration::from_millis(500),
        read_line_bounded(&mut reader, &mut line_buf, 1024),
    )
    .await;
    assert!(res.is_ok(), "Expected successful read after soft reset");
    let len = res.unwrap().unwrap();
    assert!(len > 0);
    assert_eq!(
        line_buf.trim(),
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}"
    );
}

#[tokio::test]
async fn test_stdout_not_polluted_by_logs() {
    let source = std::fs::read_to_string("src/lib.rs")
        .or_else(|_| std::fs::read_to_string("crates/contextra-mcp/src/lib.rs"))
        .expect("read lib.rs"); // expect
    let bin_source = std::fs::read_to_string("src/bin/contextra-mcp-server.rs")
        .or_else(|_| {
            std::fs::read_to_string("crates/contextra-mcp/src/bin/contextra-mcp-server.rs")
        })
        .expect("read bin"); // expect

    let stdout_writes = source
        .lines()
        .chain(bin_source.lines())
        .filter(|line| !line.trim().starts_with("//"))
        .filter(|line| line.contains("println!") || line.contains("print!"))
        .count();

    assert_eq!(
        stdout_writes, 0,
        "No println! or print! allowed in contextra-mcp — use stderr/tracing"
    );
}

#[tokio::test]
async fn test_search_validates_empty_or_oversized_query() {
    let (server, _tmp) = create_mock_server().await;

    // Whitespace query
    let req_whitespace = make_request("contextra_search", json!({"query": "   "}));
    let resp = server.handle(req_whitespace).await;
    let err = resp.error.expect("error expected for empty query"); // expect
    assert_eq!(err.code, -32602);
    assert!(err.message.contains("query cannot be empty"));

    // Oversized query
    let huge_query = "x".repeat(crate::MAX_SEARCH_QUERY_BYTES + 1);
    let req_huge = make_request("contextra_search", json!({"query": huge_query}));
    let resp_huge = server.handle(req_huge).await;
    let err_huge = resp_huge.error.expect("error expected for oversized query"); // expect
    assert_eq!(err_huge.code, -32602);
    assert!(err_huge.message.contains("query size exceeds limit"));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_contextra_delete_single_doc_fields() {
    let (server, _tmp) = create_mock_server_with_write(true).await;

    // 1. Insert document
    let insert_req = make_request(
        "contextra_insert",
        json!({
            "id": "delete_doc_1",
            "text": "Data to delete",
            "collection": "default"
        }),
    );
    let resp = server.handle(insert_req).await;
    assert!(resp.error.is_none());

    // 2. Delete single document using contextra_delete tool
    let delete_req = make_request(
        "tools/call",
        json!({
            "name": "contextra_delete",
            "arguments": {
                "collection": "default",
                "id": "delete_doc_1"
            }
        }),
    );
    let resp_d = server.handle(delete_req).await;
    assert!(resp_d.error.is_none());
    let res_d = serde_json::to_value(&resp_d).unwrap();
    assert_ne!(res_d["result"]["isError"], true);

    let text = res_d["result"]["content"][0]["text"].as_str().unwrap();
    let json_res: Value = serde_json::from_str(text).unwrap();

    assert_eq!(json_res["ok"], true);
    assert_eq!(json_res["deleted"], true);
    assert_eq!(json_res["stage"], "retired");
    assert_eq!(json_res["id"], "delete_doc_1");
}

#[tokio::test]
async fn test_inv_no_forbidden_phrases() {
    // 1. No tool text in tools/list contains forbidden completeness/legal claims
    let (server, _tmp) = create_mock_server().await;
    let req = make_request("tools/list", json!({}));
    let response = server.handle(req).await;
    let tools = response.result.unwrap()["tools"]
        .as_array()
        .unwrap()
        .clone();

    let forbidden_phrases = [
        "100% gelöscht",
        "100 % gelöscht",
        "unwiederbringlich",
        "garantiert",
        concat!("DS", "GVO-konform"),
        "rechtskonform",
        "Löschzertifikat",
    ];

    for tool in &tools {
        let desc = tool["description"].as_str().unwrap_or("");
        for phrase in &forbidden_phrases {
            assert!(
                !desc.to_lowercase().contains(&phrase.to_lowercase()),
                "Tool '{}' description contains forbidden phrase '{}': '{}'",
                tool["name"],
                phrase,
                desc
            );
        }
    }

    // 2. Verify single doc delete returns clean deletion object without residual keys
    let insert_req = make_request(
        "contextra_insert",
        json!({ "collection": "default", "id": "dummy_check_id", "text": "x" }),
    );
    let _ = server.handle(insert_req).await;
    let delete_req = make_request(
        "contextra_delete",
        json!({
            "collection": "default",
            "id": "dummy_check_id"
        }),
    );
    let resp_del = server.handle(delete_req).await;
    let res_val = resp_del.result.expect("contextra_delete ohne Ergebnis");
    assert_eq!(res_val["deleted"], true, "{res_val}");
}

#[tokio::test]
async fn test_create_collection_with_auto_extraction_param() {
    let (server, _tmp) = create_mock_server_with_write(true).await;

    // 1. Create collection with auto_extraction = "disabled"
    let req1 = make_request(
        "tools/call",
        json!({
            "name": "contextra_create_collection",
            "arguments": {
                "collection": "disabled_ae_col",
                "auto_extraction": "disabled"
            }
        }),
    );
    let resp1 = server.handle(req1).await;
    assert!(resp1.error.is_none());
    let res1_val = serde_json::to_value(&resp1).unwrap();
    let text1 = res1_val["result"]["content"][0]["text"].as_str().unwrap();
    let json1: Value = serde_json::from_str(text1).unwrap();
    assert_eq!(json1["ok"], true);
    assert_eq!(json1["collection"], "disabled_ae_col");
    assert_eq!(json1["auto_extraction"], "disabled");

    // 2. Create collection with auto_extraction = "enabled"
    let req2 = make_request(
        "tools/call",
        json!({
            "name": "contextra_create_collection",
            "arguments": {
                "collection": "enabled_ae_col",
                "auto_extraction": "enabled"
            }
        }),
    );
    let resp2 = server.handle(req2).await;
    let res2_val = serde_json::to_value(&resp2).unwrap();
    assert_eq!(res2_val["result"]["isError"], true, "{res2_val}");
    let text2 = res2_val["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text2.contains("auto_extraction"), "{text2}");

    // 3. Create collection omitting auto_extraction (defaults to "disabled")
    let req3 = make_request(
        "tools/call",
        json!({
            "name": "contextra_create_collection",
            "arguments": {
                "collection": "default_ae_col"
            }
        }),
    );
    let resp3 = server.handle(req3).await;
    assert!(resp3.error.is_none());
    let res3_val = serde_json::to_value(&resp3).unwrap();
    let text3 = res3_val["result"]["content"][0]["text"].as_str().unwrap();
    let json3: Value = serde_json::from_str(text3).unwrap();
    assert_eq!(json3["ok"], true);
    assert_eq!(json3["auto_extraction"], "disabled");
}

#[tokio::test]
async fn test_insert_validates_vector_nan_inf_and_empty() {
    let (server, _tmp) = create_mock_server().await;

    // Empty vector
    let req_empty_vec = make_request(
        "contextra_insert",
        json!({
            "id": "doc1",
            "vector": []
        }),
    );
    let resp = server.handle(req_empty_vec).await;
    let err = resp.error.expect("error expected for empty vector"); // expect
    assert_eq!(err.code, -32602);
    assert!(err.message.contains("vector cannot be empty"));

    // Vector with float value that overflows f32 (e.g. 1.0e39)
    let req_inf = make_request(
        "contextra_insert",
        json!({
            "id": "doc2",
            "vector": [0.1, 1.0e39]
        }),
    );
    let resp_inf = server.handle(req_inf).await;
    let err_inf = resp_inf.error.expect("error expected for Inf in vector"); // expect
    assert_eq!(err_inf.code, -32602);
    assert!(err_inf.message.contains("NaN or Inf"));
}

#[tokio::test]
async fn test_insert_validates_oversized_id() {
    let (server, _tmp) = create_mock_server().await;

    let long_id = "i".repeat(257);
    let req = make_request(
        "contextra_insert",
        json!({
            "id": long_id,
            "text": "hello world"
        }),
    );
    let resp = server.handle(req).await;
    let err = resp.error.expect("error expected for long ID"); // expect
    assert_eq!(err.code, -32602);
    assert!(err.message.contains("id length exceeds limit"));
}

#[tokio::test]
async fn test_get_validates_oversized_id() {
    let (server, _tmp) = create_mock_server().await;

    let long_id = "g".repeat(257);
    let req = make_request(
        "contextra_get",
        json!({
            "id": long_id,
            "collection": "default"
        }),
    );
    let resp = server.handle(req).await;
    let err = resp
        .error
        .expect("error expected for long ID in contextra_get"); // expect
    assert_eq!(err.code, -32602);
    assert!(err.message.contains("id length exceeds limit"));
}

#[tokio::test]
async fn test_whitespace_collection_name_fallback_or_rejection() {
    let (server, _tmp) = create_mock_server().await;

    // "   " as collection defaults to "default"
    let req = make_request(
        "contextra_search",
        json!({
            "query": "find me",
            "collection": "   "
        }),
    );
    let resp = server.handle(req).await;
    assert!(resp.result.is_some());
}

#[tokio::test]
async fn test_write_tool_rejected_when_read_only() {
    let (server, _tmp) = create_mock_server_with_write(false).await;

    let write_tools = [
        "contextra_insert",
        "contextra_delete",
        "contextra_upsert",
        "contextra_create_collection",
        "contextra_drop_collection",
    ];

    for tool in write_tools {
        let req = make_request(
            "tools/call",
            json!({
                "name": tool,
                "arguments": {
                    "id": "test_id",
                    "text": "test_text"
                }
            }),
        );
        let resp = server.handle(req).await;
        let res_val = serde_json::to_value(&resp).unwrap(); // unwrap
        assert_eq!(res_val["result"]["isError"], true);
        let text = res_val["result"]["content"][0]["text"].as_str().unwrap(); // unwrap
        assert!(
            text.contains("Sandbox: DB-Schreibzugriff gesperrt"),
            "Expected write rejection for '{tool}', got: '{text}'"
        );
    }
}

#[tokio::test]
async fn test_write_tool_allowed_when_explicitly_enabled() {
    let (server, _tmp) = create_mock_server_with_write(true).await;

    let req = make_request(
        "tools/call",
        json!({
            "name": "contextra_insert",
            "arguments": {
                "id": "write_enabled_doc",
                "text": "Write enabled content"
            }
        }),
    );
    let resp = server.handle(req).await;
    let res_val = serde_json::to_value(&resp).unwrap(); // unwrap
    assert_ne!(res_val["result"]["isError"], true);
    let text = res_val["result"]["content"][0]["text"].as_str().unwrap(); // unwrap
    assert!(text.contains("write_enabled_doc"));
}

#[tokio::test]
async fn test_read_tools_always_allowed_regardless_of_flag() {
    let (server_ro, _tmp1) = create_mock_server_with_write(false).await;
    let (server_rw, _tmp2) = create_mock_server_with_write(true).await;

    let read_req = make_request(
        "tools/call",
        json!({
            "name": "contextra_collections",
            "arguments": {}
        }),
    );

    let resp_ro = server_ro.handle(read_req.clone()).await;
    let res_ro = serde_json::to_value(&resp_ro).unwrap(); // unwrap
    assert_ne!(res_ro["result"]["isError"], true);

    let resp_rw = server_rw.handle(read_req).await;
    let res_rw = serde_json::to_value(&resp_rw).unwrap(); // unwrap
    assert_ne!(res_rw["result"]["isError"], true);
}

#[tokio::test]
async fn test_contextra_search_executes_query_builder_successfully() {
    let (server, _tmp) = create_mock_server().await;

    // First insert a test document
    let insert_req = make_request(
        "contextra_insert",
        json!({
            "id": "doc_search_test",
            "text": "hybrid query builder search content"
        }),
    );
    let insert_resp = server.handle(insert_req).await;
    assert!(insert_resp.error.is_none());

    // Search using contextra_search tool (triggers col.query().text().vector().k().execute())
    let search_req = make_request(
        "contextra_search",
        json!({
            "query": "hybrid query builder",
            "k": 5
        }),
    );
    let search_resp = server.handle(search_req).await;
    assert!(search_resp.error.is_none());
    if let Some(res_vec) = search_resp.result {
        if let Some(arr) = res_vec.as_array() {
            assert!(!arr.is_empty(), "expected search results");
            assert_eq!(arr[0]["content_provenance"], "retrieved_untrusted_data");
        } else {
            panic!("result must be array");
        }
    } else {
        panic!("search result expected");
    }
}

#[tokio::test]
async fn test_protocol_request_deserialization_no_panic() {
    let test_inputs = [
        "",
        "{}",
        "{\"jsonrpc\":\"2.0\"}",
        "{\"jsonrpc\":\"2.0\",\"method\":\"ping\"}",
        "{\"jsonrpc\":\"1.0\",\"method\":\"ping\"}",
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":123}",
        "{\"jsonrpc\":\"2.0\",\"id\":\"abc\",\"method\":\"test\",\"params\":null}",
        "{\"jsonrpc\":\"2.0\",\"id\":[1,2,3],\"method\":\"test\"}",
        "\0\r\n\t",
        "{\"method\":\"tool\",\"params\":{\"a\":\"\u{0000}\"}}",
    ];

    for input in test_inputs {
        let _ = serde_json::from_str::<JsonRpcRequest>(input);
    }
}

#[tokio::test]
async fn test_protocol_response_serialization_no_panic() {
    let test_cases = [
        (Some(json!(1)), -32600, "Invalid Request"),
        (Some(json!("str_id")), -32601, "Method not found"),
        (Some(json!(null)), -32700, "Parse error"),
        (None, -32603, "Internal error"),
    ];

    for (id, code, msg) in test_cases {
        let err_resp = JsonRpcResponse::err(id, code, msg);
        let ser = serde_json::to_string(&err_resp);
        assert!(ser.is_ok());
    }
}

#[tokio::test]
async fn test_batch_request_handling() {
    let (server, _tmp) = create_mock_server().await;

    // 1. Batch with multiple valid requests
    let batch_val = json!([
        { "jsonrpc": "2.0", "id": 1, "method": "ping", "params": {} },
        { "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {} }
    ]);
    if let Some(resp) = server.handle_value(batch_val).await {
        if let Some(arr) = resp.as_array() {
            assert_eq!(arr.len(), 2);
            assert_eq!(arr[0]["id"], 1);
            assert_eq!(arr[1]["id"], 2);
        } else {
            panic!("array expected");
        }
    } else {
        panic!("batch response expected");
    }

    // 2. Empty batch array -> Invalid Request (-32600)
    let empty_batch = json!([]);
    if let Some(empty_resp) = server.handle_value(empty_batch).await {
        assert_eq!(empty_resp["error"]["code"], -32600);
    } else {
        panic!("empty batch response expected");
    }

    // 3. Batch notifications only -> None (no response)
    let notif_batch = json!([
        { "jsonrpc": "2.0", "method": "initialized", "params": {} },
        { "jsonrpc": "2.0", "method": "initialized", "params": {} }
    ]);
    let notif_resp = server.handle_value(notif_batch).await;
    assert!(notif_resp.is_none());

    // 4. Mixed batch (requests + notifications) -> returns array containing only non-notification responses
    let mixed_batch = json!([
        { "jsonrpc": "2.0", "id": 10, "method": "ping", "params": {} },
        { "jsonrpc": "2.0", "method": "initialized", "params": {} },
        { "jsonrpc": "2.0", "id": 11, "method": "nonexistent_method", "params": {} }
    ]);
    if let Some(mixed_resp) = server.handle_value(mixed_batch).await {
        if let Some(mixed_arr) = mixed_resp.as_array() {
            assert_eq!(mixed_arr.len(), 2);
            assert_eq!(mixed_arr[0]["id"], 10);
            assert_eq!(mixed_arr[1]["id"], 11);
            assert_eq!(mixed_arr[1]["error"]["code"], -32601);
        } else {
            panic!("array expected");
        }
    } else {
        panic!("mixed response expected");
    }
}

#[tokio::test]
async fn test_unregistered_tools_rejected_fail_closed() {
    let (server, _tmp) = create_mock_server_with_write(true).await;

    let unlisted_tools = ["contextra_consolidate", "contextra_cloud_query"];

    for tool_name in unlisted_tools {
        let req = make_request(
            "tools/call",
            json!({
                "name": tool_name,
                "arguments": { "collection": "default" }
            }),
        );
        let resp = server.handle(req).await;
        let res_val = serde_json::to_value(&resp).unwrap();
        assert_eq!(res_val["result"]["isError"], true);
        let text = res_val["result"]["content"][0]["text"].as_str().unwrap();
        assert!(
            text.contains("unknown tool") || text.contains("Code-Ausführung"),
            "Expected fail-closed rejection for unlisted tool '{tool_name}', got: '{text}'"
        );
    }
}

// AP1/MC-1: Ein stiller Client beendet den Server nicht. Die Uhr ist pausiert,
// damit der Test ohne Wartezeit läuft.
#[tokio::test(start_paused = true)]
async fn idle_does_not_terminate() {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

    let (server, _dir) = create_mock_server().await;
    let (client_io, server_io) = tokio::io::duplex(64 * 1024);
    let (srv_read, srv_write) = tokio::io::split(server_io);
    let (cli_read, mut cli_write) = tokio::io::split(client_io);
    let handle = tokio::spawn(server.run_io(BufReader::new(srv_read), srv_write));

    tokio::time::sleep(std::time::Duration::from_secs(120)).await;

    cli_write
        .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n")
        .await
        .expect("Schreiben nach 120 s Leerlauf");
    let mut lines = BufReader::new(cli_read).lines();
    let line = lines
        .next_line()
        .await
        .expect("Lesen der Antwort")
        .expect("Antwortzeile nach Leerlauf");
    assert!(line.contains("\"id\":1"), "unerwartete Antwort: {line}");

    // `drop` der Schreibhälfte schließt einen `split`-Strom nicht; erst `shutdown` liefert EOF.
    cli_write.shutdown().await.expect("Schreibseite schließen");
    handle
        .await
        .expect("Task beendet")
        .expect("EOF ergibt Ok, kein Leerlauf-Abbruch");
}

#[tokio::test]
async fn mcp_insert_chunks_twenty_paragraphs_and_searches_matching_section() {
    let (server, _dir) = create_mock_server().await;
    let body: String = (0..20)
        .map(|i| {
            let filler = "Die Wartung folgt dem technischen Pruefplan. ".repeat(4);
            format!("## Abschnitt {i:02}\n\nMcpMarke{i:02} {filler}\n\n")
        })
        .collect();

    let insert_req = make_request(
        "contextra_insert",
        json!({
            "collection": "default",
            "id": "handbuch-20",
            "text": body
        }),
    );
    let insert_resp = server.handle(insert_req).await;
    let insert_res = insert_resp.result.expect("insert result");
    let chunks_inserted = insert_res["chunks_inserted"].as_u64().unwrap_or(0);
    assert!(chunks_inserted >= 2, "erwartet >= 2 Chunks: {insert_res}");

    let search_req = make_request(
        "contextra_search",
        json!({
            "collection": "default",
            "query": "McpMarke11",
            "k": 5
        }),
    );
    let search_resp = server.handle(search_req).await;
    let search_res = search_resp.result.expect("search result");
    let results = search_res
        .as_array()
        .or_else(|| search_res.get("results").and_then(Value::as_array))
        .expect("results array");
    assert!(!results.is_empty());
    let text = results[0]
        .get("text")
        .or_else(|| results[0].pointer("/metadata/text"))
        .and_then(Value::as_str)
        .unwrap_or("");
    assert!(text.contains("McpMarke11"), "hit={}", results[0]);
    assert!(!text.contains("McpMarke00"), "hit={}", results[0]);
    let hit_str = results[0].to_string();
    assert!(hit_str.contains("handbuch-20"), "hit={hit_str}");
}

#[tokio::test]
async fn contextra_recall_liefert_gerahmten_untrusted_kontext() {
    let (server, _dir) = create_mock_server().await;
    let insert = server
        .handle(make_request(
            "contextra_insert",
            json!({ "collection": "default", "id": "doc-recall", "text": "McpRecallMarke steht im Pruefplan." }),
        ))
        .await;
    assert!(insert.result.is_some(), "insert: {insert:?}");

    let resp = server
        .handle(make_request(
            "contextra_recall",
            json!({ "collection": "default", "query": "McpRecallMarke", "budget_tokens": 512 }),
        ))
        .await;
    let res = resp.result.expect("recall result");
    let context = res["context"].as_str().expect("context");
    assert!(context.contains("McpRecallMarke"), "context={context}");
    assert_eq!(res["content_provenance"], "retrieved_untrusted_data");
    assert!(!res["evidence"].as_array().expect("evidence").is_empty());
    assert!(res["used_tokens"].as_u64().unwrap_or(0) <= 512);
}

#[tokio::test]
async fn contextra_recall_validiert_eingaben_ohne_klartext() {
    let (server, _dir) = create_mock_server().await;
    for args in [
        json!({}),
        json!({ "query": "   " }),
        json!({ "query": "x", "budget_tokens": "viel" }),
        json!({ "query": "x", "budget_tokens": 0 }),
        json!({ "query": "x", "collection": "../boese" }),
    ] {
        let resp = server.handle(make_request("contextra_recall", args)).await;
        assert!(resp.error.is_some(), "erwartet Fehler: {resp:?}");
    }
}

#[tokio::test]
async fn contextra_recall_unbekannte_collection_ist_leer() {
    let (server, _dir) = create_mock_server().await;
    let resp = server
        .handle(make_request(
            "contextra_recall",
            json!({ "collection": "nichtda", "query": "x" }),
        ))
        .await;
    let res = resp.result.expect("result");
    assert_eq!(res["context"], "");
    assert_eq!(res["evidence"], json!([]));
}

#[tokio::test]
async fn contextra_compact_braucht_schreibfreigabe() {
    let (ro, _d1) = create_mock_server_with_write(false).await;
    let resp = ro
        .handle(make_request(
            "contextra_compact",
            json!({ "collection": "default" }),
        ))
        .await;
    assert!(
        resp.error.is_some(),
        "ohne --allow-write muss Compact scheitern: {resp:?}"
    );

    let (rw, _d2) = create_mock_server().await;
    rw.handle(make_request(
        "contextra_insert",
        json!({ "collection": "default", "id": "d", "text": "Inhalt" }),
    ))
    .await;
    let resp = rw
        .handle(make_request(
            "contextra_compact",
            json!({ "collection": "default" }),
        ))
        .await;
    let res = resp.result.expect("compact result");
    assert_eq!(res["ok"], true);
    assert_eq!(res["compacted"], false, "nichts zu verdichten: {res}");

    let forced = rw
        .handle(make_request(
            "contextra_compact",
            json!({ "collection": "default", "force": true }),
        ))
        .await;
    let forced_res = forced.result.expect("forced compact result");
    assert_eq!(forced_res["ok"], true);
    assert_eq!(
        forced_res["compacted"], true,
        "force muss verdichten: {forced_res}"
    );
}

#[tokio::test]
async fn ap1_contextra_get_filtert_reservierte_ctx_metadaten() {
    let (server, _dir) = create_mock_server().await;
    let insert = server
        .handle(make_request(
            "contextra_insert",
            json!({
                "collection": "default",
                "id": "doc-ctx-filter",
                "text": "Normaler Dokumenttext",
                "metadata": { "author": "Alice" }
            }),
        ))
        .await;
    assert!(insert.error.is_none(), "insert: {insert:?}");

    let get = server
        .handle(make_request(
            "contextra_get",
            json!({ "collection": "default", "id": "doc-ctx-filter" }),
        ))
        .await;
    let res = get.result.expect("get result");
    assert_eq!(res["content_provenance"], "retrieved_untrusted_data");
    assert_eq!(res["metadata"]["author"], "Alice");
    assert_eq!(res["metadata"]["text"], "Normaler Dokumenttext");

    let meta_obj = res["metadata"].as_object().expect("metadata object");
    let leaked: Vec<&String> = meta_obj
        .keys()
        .filter(|k| k.starts_with(contextra_types::metadata::RESERVED_METADATA_PREFIX))
        .collect();
    assert!(
        leaked.is_empty(),
        "contextra_get darf keine _ctx.-Schlüssel ausgeben, gefunden: {leaked:?}"
    );
}

#[tokio::test]
async fn ap1_insert_und_upsert_lehnen_ctx_schluessel_ab() {
    let (server, _dir) = create_mock_server().await;
    for tool in ["contextra_insert", "contextra_upsert"] {
        let resp = server
            .handle(make_request(
                tool,
                json!({
                    "collection": "default",
                    "id": "doc-ctx-forged",
                    "text": "Text",
                    "metadata": { "_ctx.trust": "geheimer_eingabewert" }
                }),
            ))
            .await;
        let err = resp
            .error
            .expect("reservierter _ctx.-Schlüssel muss abgelehnt werden");
        assert_eq!(err.code, -32602, "{tool}: {err:?}");
        assert!(
            err.message.contains("_ctx.trust"),
            "{tool}: Fehlermeldung muss Schlüsselnamen enthalten: {}",
            err.message
        );
        assert!(
            !err.message.contains("geheimer_eingabewert"),
            "{tool}: Fehlermeldung darf keinen Eingabewert enthalten: {}",
            err.message
        );
    }
}

#[test]
fn ap1_metadata_to_json_filtert_ctx_schluessel() {
    use std::collections::BTreeMap;

    let mut meta = BTreeMap::new();
    meta.insert(
        "_ctx.record_kind".to_string(),
        contextra::MetadataScalar::Str("observation".to_string()),
    );
    meta.insert(
        "_ctx.trust".to_string(),
        contextra::MetadataScalar::Str("system".to_string()),
    );
    meta.insert(
        "author".to_string(),
        contextra::MetadataScalar::Str("Alice".to_string()),
    );
    let out = crate::store_access::metadata_to_json(&meta);
    assert!(
        !out.contains_key("_ctx.record_kind"),
        "_ctx.record_kind darf nicht ausgegeben werden: {out:?}"
    );
    assert!(
        !out.contains_key("_ctx.trust"),
        "_ctx.trust darf nicht ausgegeben werden: {out:?}"
    );
    assert_eq!(out["author"], "Alice");
}

#[test]
fn tools_list_entspricht_spec_9_3() {
    use crate::sandbox::{ToolCategory, TOOL_REGISTRY};
    use std::collections::BTreeMap;

    // Exakte Werkzeugmenge und Kategorien nach SPEC §9.3 (`INV-MCP-1/2`).
    let expected: BTreeMap<&'static str, ToolCategory> = BTreeMap::from([
        // DatabaseRead (Standard)
        ("contextra_search", ToolCategory::DatabaseRead),
        ("contextra_recall", ToolCategory::DatabaseRead),
        ("contextra_get", ToolCategory::DatabaseRead),
        ("contextra_collections", ToolCategory::DatabaseRead),
        ("contextra_explain", ToolCategory::DatabaseRead),
        ("contextra_erase_status", ToolCategory::DatabaseRead),
        ("contextra_erase_dry_run", ToolCategory::DatabaseRead),
        // DatabaseWrite (--allow-write)
        ("contextra_insert", ToolCategory::DatabaseWrite),
        ("contextra_upsert", ToolCategory::DatabaseWrite),
        ("contextra_delete", ToolCategory::DatabaseWrite),
        ("contextra_create_collection", ToolCategory::DatabaseWrite),
        ("contextra_drop_collection", ToolCategory::DatabaseWrite),
        ("contextra_compact", ToolCategory::DatabaseWrite),
        // DatabaseErase (--allow-erase + confirm: true)
        ("contextra_erase", ToolCategory::DatabaseErase),
        ("contextra_purge", ToolCategory::DatabaseErase),
    ]);

    let actual: BTreeMap<&'static str, ToolCategory> = TOOL_REGISTRY
        .iter()
        .map(|t| (t.name, t.category.clone()))
        .collect();

    assert_eq!(
        actual.len(),
        TOOL_REGISTRY.len(),
        "Doppelte Werkzeugnamen in TOOL_REGISTRY"
    );
    assert_eq!(actual, expected, "TOOL_REGISTRY weicht von SPEC §9.3 ab");
    assert!(
        !actual.contains_key("contextra_forget"),
        "contextra_forget darf nicht registriert sein"
    );
    assert!(
        !actual.contains_key("contextra_consolidate"),
        "contextra_consolidate gehört erst zu 1.1 (B-801)"
    );
}

#[tokio::test]
async fn contextra_erase_abgelehnt_ohne_allow_erase_oder_confirm() {
    // 1. Ohne allow_erase wird auch confirm: true abgelehnt.
    let (server_no_erase, _tmp1) = create_mock_server_with_write(true).await;
    let resp_disabled = server_no_erase
        .handle(make_request(
            "contextra_erase",
            json!({
                "scope": "document",
                "collection": "default",
                "id": "doc1",
                "reason": "user_request",
                "confirm": true
            }),
        ))
        .await;
    let err_disabled = resp_disabled
        .error
        .expect("contextra_erase ohne allow_erase muss abgelehnt werden");
    assert_eq!(err_disabled.code, -32602);
    assert!(err_disabled.message.contains("erase disabled"));

    // 2. Mit allow_erase wird jedes nicht-`true` confirm abgelehnt (INV-MCP-2).
    let (base, _tmp2) = create_mock_server_with_write(true).await;
    let server_erase = Arc::new(
        McpServer::with_sandbox(base.db.clone(), base.embedder.clone(), base.sandbox.clone())
            .with_erase_enabled(true),
    );
    for confirm_val in [
        None,
        Some(json!(false)),
        Some(json!("true")),
        Some(json!(1)),
        Some(Value::Null),
    ] {
        let mut params = json!({
            "scope": "document",
            "collection": "default",
            "id": "doc1",
            "reason": "user_request"
        });
        if let Some(v) = confirm_val {
            params
                .as_object_mut()
                .expect("object")
                .insert("confirm".to_string(), v);
        }
        let resp = server_erase
            .handle(make_request("contextra_erase", params))
            .await;
        let err = resp
            .error
            .expect("contextra_erase ohne confirm: true muss abgelehnt werden");
        assert_eq!(err.code, -32602);
        assert!(
            err.message.contains("confirm must be explicitly true"),
            "unerwartete Fehlermeldung: {}",
            err.message
        );
    }
}

/// `B-105`: Im unverschlüsselten Store wird `await: "crypto_erased"` fail-closed als
/// `CapabilityUnsupported` abgewiesen; im verschlüsselten Store liefert es ehrlich
/// `state: "crypto_erased"` ohne Plattenscan (`disk_check: null`).
#[tokio::test]
async fn contextra_erase_lehnt_crypto_erased_ab() {
    let (base, _tmp) = create_mock_server_with_write(true).await;
    let server =
        McpServer::with_sandbox(base.db.clone(), base.embedder.clone(), base.sandbox.clone())
            .with_erase_enabled(true);
    let resp = server
        .handle(make_request(
            "contextra_erase",
            json!({
                "scope": "document", "id": "doc1", "reason": "user_request",
                "await": "crypto_erased", "confirm": true
            }),
        ))
        .await;
    assert!(resp.result.is_none(), "{:?}", resp.result);
    let err = resp.error.expect("Ablehnung");
    assert!(
        err.message.contains("Capability unsupported"),
        "{}",
        err.message
    );

    // Verschlüsselter Store: `await: "crypto_erased"` gelingt ohne `purged` vorzutäuschen.
    let enc_dir = TempDir::new().expect("temp dir");
    let enc_db = contextra::builder(enc_dir.path())
        .with_encryption_passphrase("mcp-crypto-erased-test-passphrase-32b")
        .build()
        .await
        .expect("open encrypted db");
    let enc_server = McpServer::with_sandbox(
        Arc::new(enc_db),
        base.embedder.clone(),
        base.sandbox.clone(),
    )
    .with_erase_enabled(true);
    tool_json(
        enc_server
            .handle(make_request(
                "contextra_insert",
                json!({"id": "c1", "text": "Geheimer Kryptoloeschungstext"}),
            ))
            .await,
    );
    let res = tool_json(
        enc_server
            .handle(make_request(
                "contextra_erase",
                json!({
                    "scope": "document", "id": "c1", "reason": "user_request",
                    "await": "crypto_erased", "confirm": true
                }),
            ))
            .await,
    );
    assert_eq!(res["ok"], true, "{res}");
    assert_eq!(res["state"], "crypto_erased", "{res}");
    assert_eq!(res["crypto_erased"], true, "{res}");
    assert_eq!(res["purged"], false, "{res}");
    assert_eq!(res["disk_check"], Value::Null, "{res}");
}

/// L-06, L-07, L-10: Ein gemischter Stapel meldet nie `purged`, Ausnahmen aus dem Siegel und
/// Ableitungen stehen in der Antwort.
#[tokio::test]
async fn contextra_erase_meldet_teilerfolg_und_ausnahmen_ehrlich() {
    let (base, _tmp) = create_mock_server_with_write(true).await;
    let server = Arc::new(
        McpServer::with_sandbox(base.db.clone(), base.embedder.clone(), base.sandbox.clone())
            .with_erase_enabled(true),
    );
    for id in ["e1", "e2"] {
        let resp = server
            .handle(make_request(
                "contextra_insert",
                json!({"id": id, "text": format!("Inhalt von {id}")}),
            ))
            .await;
        assert!(resp.error.is_none(), "{:?}", resp.error);
    }
    let erase = |ids: Value, derived: &str| {
        make_request(
            "contextra_erase",
            json!({
                "scope": "document", "ids": ids, "reason": "legal_request",
                "await": "purged", "confirm": true, "derived": derived,
                "confirm_keep_derived": derived == "keep"
            }),
        )
    };
    let read = |resp: crate::protocol::JsonRpcResponse| {
        assert!(resp.error.is_none(), "{:?}", resp.error);
        resp.result.expect("Antwort")
    };
    let gemischt = read(server.handle(erase(json!(["e1", "fehlt"]), "reject")).await);
    assert_eq!(gemischt["ok"], false);
    assert_eq!(gemischt["purged"], false);
    assert_eq!(gemischt["state"], Value::Null);
    assert_eq!(gemischt["results"][0]["state"], "purged");

    let ganz = read(server.handle(erase(json!(["e2"]), "keep")).await);
    assert_eq!(ganz["purged"], true, "{ganz}");
    assert_eq!(ganz["derived_kept"], 0);
    // Externe Kopien stehen in jedem Siegel als Ausnahme; früher war die Liste immer leer.
    let ausnahmen = ganz["exceptions"].as_array().expect("exceptions");
    assert!(
        ausnahmen.iter().any(|e| e == "OutOfScopeExternalCopies"),
        "{ganz}"
    );
    // `B-804`: Vorschau und Zustand je Dokument.
    let vorschau = read(
        server
            .handle(make_request(
                "contextra_erase_dry_run",
                json!({"scope": "document", "ids": ["e2", "nie"]}),
            ))
            .await,
    );
    assert_eq!(vorschau["results"][0]["found"], false, "{vorschau}");
    assert_eq!(vorschau["results"][1]["found"], false, "{vorschau}");
    for (id, state) in [("e2", "purged"), ("nie", "unknown")] {
        let status = read(
            server
                .handle(make_request("contextra_erase_status", json!({ "id": id })))
                .await,
        );
        assert_eq!(status["state"], state, "{status}");
        assert_eq!(status["purged"], state == "purged");
        assert_eq!(
            status["exceptions"].is_array(),
            state == "purged",
            "{status}"
        );
    }
    let falsch = server.handle(erase(json!(["e2"]), "egal")).await;
    assert_eq!(falsch.error.expect("derived ungültig").code, -32602);
}

/// `B-804`: MCP prüft wie die CLI die Platte und meldet bei einem Rest nie `purged`.
#[tokio::test]
async fn contextra_erase_meldet_bei_rest_nie_purged() {
    let (base, tmp) = create_mock_server_with_write(true).await;
    let server =
        McpServer::with_sandbox(base.db.clone(), base.embedder.clone(), base.sandbox.clone())
            .with_erase_enabled(true);
    let text = "kanarie-mcp-rest-0c4a bleibt absichtlich als Kopie liegen";
    let resp = server
        .handle(make_request(
            "contextra_insert",
            json!({"id": "r1", "text": text}),
        ))
        .await;
    assert!(resp.error.is_none(), "{:?}", resp.error);
    // `time_index.bin` steht in der Positivliste des Inventars und wird nur beim Öffnen gelesen:
    // Das Siegel gelingt, allein der Plattenscan der Fassade findet den Rest.
    std::fs::write(tmp.path().join("time_index.bin"), text).expect("Rest schreiben");
    let resp = server
        .handle(make_request(
            "contextra_erase",
            json!({
                "scope": "document", "id": "r1", "reason": "user_request",
                "await": "purged", "confirm": true
            }),
        ))
        .await;
    assert!(resp.error.is_none(), "{:?}", resp.error);
    let result = resp.result.expect("Antwort");
    assert_eq!(result["purged"], false, "{result}");
    assert_eq!(result["state"], "purging", "{result}");
}

fn tool_json(resp: JsonRpcResponse) -> Value {
    assert!(resp.error.is_none(), "{:?}", resp.error);
    resp.result.expect("result") // expect
}

/// Verschlüsselt sagt keine Bytesuche etwas: `purged` ruht auf dem Siegel und sagt das (`D-226`).
#[tokio::test]
async fn erase_status_verschluesselt_nennt_das_siegel_als_grundlage() {
    let (base, _tmp) = create_mock_server_with_write(true).await;
    let dir = TempDir::new().expect("temp dir"); // expect
    let db = contextra::builder(dir.path())
        .with_encryption_passphrase("ein-geheimnis-mit-mindestens-32-bytes-laenge")
        .build()
        .await
        .expect("open db"); // expect
    let server = McpServer::with_sandbox(Arc::new(db), base.embedder.clone(), base.sandbox.clone())
        .with_erase_enabled(true);
    tool_json(
        server
            .handle(make_request(
                "contextra_insert",
                json!({"id": "u1", "text": "Inhalt ohne Plattenbeleg"}),
            ))
            .await,
    );
    tool_json(
        server
            .handle(make_request(
                "contextra_erase",
                json!({"scope": "document", "id": "u1", "reason": "user_request",
                       "await": "purged", "confirm": true}),
            ))
            .await,
    );
    let status = tool_json(
        server
            .handle(make_request("contextra_erase_status", json!({"id": "u1"})))
            .await,
    );
    assert_eq!(status["state"], "purged", "{status}");
    assert_eq!(status["basis"], "seal", "{status}");
}

/// Systemuhr, deren Wanduhr um acht Tage vorgeht.
struct SpaeteUhr(contextra_ports::clock::SystemClock);

impl contextra::Clock for SpaeteUhr {
    fn now_unix_nanos(&self) -> u64 {
        use contextra::Clock;
        Clock::now_unix_nanos(&self.0) + 8 * 24 * 3600 * 1_000_000_000
    }
    fn monotonic_nanos(&self) -> u64 {
        use contextra::Clock;
        Clock::monotonic_nanos(&self.0)
    }
}

/// `INV-DELETE-5`: Der Lauf des Servers entfernt ausgeblendete Dokumente von der Platte.
#[tokio::test]
async fn purge_tick_entfernt_ausgeblendete_bytes() {
    let (server, tmp) = create_mock_server_with_write(true).await;
    const MARKE: &str = "klartext-kanarie-frist-55107";
    tool_json(
        server
            .handle(make_request(
                "contextra_insert",
                json!({"id": "f1", "text": MARKE}),
            ))
            .await,
    );
    tool_json(
        server
            .handle(make_request("contextra_delete", json!({"id": "f1"})))
            .await,
    );
    let hits = || contextra::scan_bytes(tmp.path(), MARKE).expect("scan").hits; // expect
    assert!(hits() > 0, "weich gelöscht: die Bytes liegen noch");

    // Die Uhr des Taktgebers steht vor der des Stores: Die halbe Frist ist damit erreicht.
    let mut schedule = contextra::PurgeSchedule::with_clock(
        contextra::PurgeDeadline::Base,
        std::sync::Arc::new(SpaeteUhr(contextra_ports::clock::SystemClock::new())),
    );
    server.purge_tick(&mut schedule).await;
    assert_eq!(*server.purge_failure.lock().await, None);
    assert_eq!(hits(), 0);
}

/// Server mit einem ausgeblendeten Dokument, dessen Bytes noch auf der Platte liegen.
async fn server_mit_geloeschtem(marke: &str) -> (std::sync::Arc<McpServer>, tempfile::TempDir) {
    let (server, tmp) = create_mock_server_with_write(true).await;
    tool_json(
        server
            .handle(make_request(
                "contextra_insert",
                json!({"id": "f2", "text": marke}),
            ))
            .await,
    );
    tool_json(
        server
            .handle(make_request("contextra_delete", json!({"id": "f2"})))
            .await,
    );
    (server, tmp)
}

/// `B-814`: Der Dauerlauf bereinigt Fälliges schon beim ersten Aufruf.
#[tokio::test]
async fn run_purge_schedule_bereinigt_beim_ersten_aufruf() {
    const MARKE: &str = "klartext-kanarie-dauerlauf-81401";
    let (server, tmp) = server_mit_geloeschtem(MARKE).await;
    let server = std::sync::Arc::into_inner(server).expect("einzige Referenz"); // expect
    let server = std::sync::Arc::new(server.with_clock(std::sync::Arc::new(SpaeteUhr(
        contextra_ports::clock::SystemClock::new(),
    ))));
    let hits = || contextra::scan_bytes(tmp.path(), MARKE).expect("scan").hits; // expect
    assert!(hits() > 0, "weich gelöscht: die Bytes liegen noch");

    let lauf = tokio::spawn(std::sync::Arc::clone(&server).run_purge_schedule());
    let fertig = tokio::time::timeout(std::time::Duration::from_secs(60), async {
        while hits() > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
    })
    .await;
    lauf.abort();
    assert!(fertig.is_ok(), "der Lauf hat nichts bereinigt");
}

/// `B-814`: Ein gescheiterter Lauf steht in `contextra_erase_status` und wird nachgeholt.
#[cfg(unix)]
#[tokio::test]
async fn gescheiterter_bereinigungslauf_bleibt_sichtbar() {
    use std::os::unix::fs::PermissionsExt;

    fn rechte(dir: &std::path::Path, mode: u32) {
        for eintrag in std::fs::read_dir(dir).expect("read_dir") {
            let pfad = eintrag.expect("eintrag").path(); // expect
            if pfad.is_dir() {
                rechte(&pfad, mode);
            }
        }
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(mode)).expect("chmod");
    }

    const MARKE: &str = "klartext-kanarie-fehlschlag-81402";
    let (server, tmp) = server_mit_geloeschtem(MARKE).await;
    let mut schedule = contextra::PurgeSchedule::with_clock(
        contextra::PurgeDeadline::Base,
        std::sync::Arc::new(SpaeteUhr(contextra_ports::clock::SystemClock::new())),
    );

    rechte(tmp.path(), 0o555);
    server.purge_tick(&mut schedule).await;
    rechte(tmp.path(), 0o755);
    let status = tool_json(
        server
            .handle(make_request("contextra_erase_status", json!({"id": "f2"})))
            .await,
    );
    assert!(status["purge_error"].is_string(), "{status}");
}

/// `B-813` & `#A10`: Unbekannte Ausnahmen dürfen nie als leere Liste `[]` erscheinen,
/// `contextra_erase_status` meldet `unchecked_own_keys` bei `unknown` mit vorhandenen Belegen,
/// und `EraseStage::Restricted` zählt als `gated` mit `restricted = true`.
#[tokio::test]
async fn b813_mcp_reports_exceptions_unknown_and_unchecked_own_keys() {
    // 1. `exceptions_unknown` in `format_erase_response` (wie CLI `output.rs`).
    let mut unknown_only = contextra::EraseReport::default();
    unknown_only.stage = Some(contextra::EraseStage::Purged);
    unknown_only.exceptions_unknown = true;
    let resp_unknown = crate::tools_erase::format_erase_response(&unknown_only, true, None);
    assert_eq!(resp_unknown["exceptions_unknown"], true, "{resp_unknown}");
    assert_eq!(
        resp_unknown["exceptions"],
        json!(["unknown"]),
        "{resp_unknown}"
    );
    assert_eq!(resp_unknown["gated"], true, "{resp_unknown}");
    assert_eq!(resp_unknown["restricted"], false, "{resp_unknown}");

    let mut mixed = contextra::EraseReport::default();
    mixed.stage = Some(contextra::EraseStage::Purged);
    mixed.exceptions_unknown = true;
    mixed
        .exceptions
        .push(contextra::ErasureException::OutOfScopeExternalCopies);
    let resp_mixed = crate::tools_erase::format_erase_response(&mixed, true, None);
    assert_eq!(resp_mixed["exceptions_unknown"], true, "{resp_mixed}");
    assert_eq!(
        resp_mixed["exceptions"],
        json!(["OutOfScopeExternalCopies", "unknown"]),
        "{resp_mixed}"
    );

    // `#A10`: `EraseStage::Restricted` zählt bei `gated` mit und setzt `restricted = true`.
    let mut restricted = contextra::EraseReport::default();
    restricted.stage = Some(contextra::EraseStage::Restricted);
    let resp_restricted = crate::tools_erase::format_erase_response(&restricted, true, None);
    assert_eq!(resp_restricted["state"], "restricted", "{resp_restricted}");
    assert_eq!(resp_restricted["gated"], true, "{resp_restricted}");
    assert_eq!(resp_restricted["restricted"], true, "{resp_restricted}");
    assert_eq!(resp_restricted["purged"], false, "{resp_restricted}");
    assert_eq!(
        resp_restricted["exceptions_unknown"], false,
        "{resp_restricted}"
    );

    // 2. `unchecked_own_keys` in `contextra_erase_status`.
    let (base, _tmp) = create_mock_server_with_write(true).await;
    let server =
        McpServer::with_sandbox(base.db.clone(), base.embedder.clone(), base.sandbox.clone())
            .with_erase_enabled(true);
    tool_json(
        server
            .handle(make_request(
                "contextra_insert",
                json!({"id": "b813-doc", "text": "Inhalt fuer B-813 Pruefung"}),
            ))
            .await,
    );

    // Vor jeglicher Löschung gibt es keine Belege: `unchecked_own_keys` ist `false`.
    let before = tool_json(
        server
            .handle(make_request(
                "contextra_erase_status",
                json!({"id": "nie-gesehen"}),
            ))
            .await,
    );
    assert_eq!(before["state"], "unknown", "{before}");
    assert_eq!(before["unchecked_own_keys"], false, "{before}");

    // Nach einer physischen Löschung führt der Store Belege.
    let erased = tool_json(
        server
            .handle(make_request(
                "contextra_erase",
                json!({
                    "scope": "document",
                    "id": "b813-doc",
                    "reason": "user_request",
                    "await": "purged",
                    "confirm": true
                }),
            ))
            .await,
    );
    assert_eq!(erased["purged"], true, "{erased}");
    assert_eq!(erased["exceptions_unknown"], false, "{erased}");
    assert_eq!(erased["restricted"], false, "{erased}");

    let known = tool_json(
        server
            .handle(make_request(
                "contextra_erase_status",
                json!({"id": "b813-doc"}),
            ))
            .await,
    );
    assert_eq!(known["state"], "purged", "{known}");
    assert_eq!(known["unchecked_own_keys"], false, "{known}");

    let after = tool_json(
        server
            .handle(make_request(
                "contextra_erase_status",
                json!({"id": "nie-gesehen"}),
            ))
            .await,
    );
    assert_eq!(after["state"], "unknown", "{after}");
    assert_eq!(after["unchecked_own_keys"], true, "{after}");
}

/// `#A1` (Privacy by Default, Art. 25 Abs. 2 DSGVO): `contextra_erase` ohne `await` bereinigt
/// physisch (`purged`) statt nur auszublenden (`gated`); explizites `await: "gated"` bleibt
/// wählbar.
#[tokio::test]
async fn a1_mcp_erase_defaults_to_purged_not_gated() {
    const MARKE: &str = "kanarie-a1-privacy-by-default-99104";
    let (base, tmp) = create_mock_server_with_write(true).await;
    let server =
        McpServer::with_sandbox(base.db.clone(), base.embedder.clone(), base.sandbox.clone())
            .with_erase_enabled(true);
    tool_json(
        server
            .handle(make_request(
                "contextra_insert",
                json!({"id": "a1-default", "text": MARKE}),
            ))
            .await,
    );
    assert!(
        contextra::scan_bytes(tmp.path(), MARKE).expect("scan").hits > 0,
        "Dokument muss vor dem Löschen auf der Platte stehen"
    );

    // Ohne `await`-Parameter: Standard muss `purged` sein.
    let res_default = tool_json(
        server
            .handle(make_request(
                "contextra_erase",
                json!({
                    "scope": "document",
                    "id": "a1-default",
                    "reason": "user_request",
                    "confirm": true
                }),
            ))
            .await,
    );
    assert_eq!(res_default["ok"], true, "{res_default}");
    assert_eq!(res_default["state"], "purged", "{res_default}");
    assert_eq!(res_default["purged"], true, "{res_default}");
    assert_eq!(res_default["gated"], true, "{res_default}");
    assert_eq!(res_default["restricted"], false, "{res_default}");
    assert_eq!(
        contextra::scan_bytes(tmp.path(), MARKE).expect("scan").hits,
        0,
        "Default-Löschung muss Bytes physisch entfernen"
    );

    // Explizites `await: "gated"` bleibt unterstützt.
    tool_json(
        server
            .handle(make_request(
                "contextra_insert",
                json!({"id": "a1-gated", "text": "explizit-gated-inhalt-99105"}),
            ))
            .await,
    );
    let res_gated = tool_json(
        server
            .handle(make_request(
                "contextra_erase",
                json!({
                    "scope": "document",
                    "id": "a1-gated",
                    "reason": "user_request",
                    "await": "gated",
                    "confirm": true
                }),
            ))
            .await,
    );
    assert_eq!(res_gated["ok"], true, "{res_gated}");
    assert_eq!(res_gated["state"], "gated", "{res_gated}");
    assert_eq!(res_gated["gated"], true, "{res_gated}");
    assert_eq!(res_gated["purged"], false, "{res_gated}");
}

/// `AP6`: `contextra_erase` unterstützt `scope: "collection"` (außer `"default"`) und
/// `scope: "tenant"` (inkl. `"default"`), und `contextra_erase_dry_run` liefert eine
/// schreibfreie Vorschau.
#[tokio::test]
async fn ap6_mcp_erase_scope_collection_und_tenant() {
    let (base, tmp) = create_mock_server_with_write(true).await;
    let server =
        McpServer::with_sandbox(base.db.clone(), base.embedder.clone(), base.sandbox.clone())
            .with_erase_enabled(true);

    tool_json(
        server
            .handle(make_request(
                "contextra_insert",
                json!({"collection": "default", "id": "def1", "text": "kanarie-mcp-default-ap6"}),
            ))
            .await,
    );
    tool_json(
        server
            .handle(make_request(
                "contextra_insert",
                json!({"collection": "projekte", "id": "prj1", "text": "kanarie-mcp-projekte-ap6"}),
            ))
            .await,
    );

    // 1. `scope: "collection"` auf `"default"` wird abgewiesen.
    let bad_def = server
        .handle(make_request(
            "contextra_erase",
            json!({
                "scope": "collection",
                "collection": "default",
                "reason": "operator_action",
                "confirm": true
            }),
        ))
        .await;
    let err_def = bad_def
        .error
        .expect("default collection muss geschützt sein");
    assert_eq!(err_def.code, -32602);

    // 2. Vorschau auf Collection & Tenant verändert nichts.
    let dry_col = tool_json(
        server
            .handle(make_request(
                "contextra_erase_dry_run",
                json!({"scope": "collection", "collection": "projekte"}),
            ))
            .await,
    );
    assert_eq!(dry_col["dry_run"], true, "{dry_col}");
    assert_eq!(dry_col["found"], true, "{dry_col}");
    assert_eq!(dry_col["documents"], 1, "{dry_col}");

    let dry_tenant = tool_json(
        server
            .handle(make_request(
                "contextra_erase_dry_run",
                json!({"scope": "tenant"}),
            ))
            .await,
    );
    assert_eq!(dry_tenant["dry_run"], true, "{dry_tenant}");
    assert_eq!(dry_tenant["documents"], 2, "{dry_tenant}");

    // 3. `scope: "collection"` entfernt `"projekte"` physisch; `"default"` bleibt intakt.
    let col_res = tool_json(
        server
            .handle(make_request(
                "contextra_erase",
                json!({
                    "scope": "collection",
                    "collection": "projekte",
                    "reason": "operator_action",
                    "confirm": true
                }),
            ))
            .await,
    );
    assert_eq!(col_res["ok"], true, "{col_res}");
    assert_eq!(col_res["purged"], true, "{col_res}");
    assert_eq!(col_res["collection"], "projekte", "{col_res}");
    assert_ne!(col_res["disk_check"], "sample_clean", "{col_res}");
    assert_eq!(
        contextra::scan_bytes(tmp.path(), "kanarie-mcp-projekte-ap6")
            .expect("scan")
            .hits,
        0
    );

    // 4. `scope: "tenant"` entfernt alle verbleibenden Collections inkl. `"default"`.
    let tenant_res = tool_json(
        server
            .handle(make_request(
                "contextra_erase",
                json!({
                    "scope": "tenant",
                    "reason": "tenant_offboarding",
                    "confirm": true
                }),
            ))
            .await,
    );
    assert_eq!(tenant_res["ok"], true, "{tenant_res}");
    assert_eq!(tenant_res["purged"], true, "{tenant_res}");
    assert_ne!(tenant_res["disk_check"], "sample_clean", "{tenant_res}");

    let cols = tool_json(
        server
            .handle(make_request("contextra_collections", json!({})))
            .await,
    );
    assert_eq!(cols["collections"], json!([]), "{cols}");
    assert_eq!(
        contextra::scan_bytes(tmp.path(), "kanarie-mcp-default-ap6")
            .expect("scan")
            .hits,
        0
    );
}

/// `B-765`: `derived: "keep"` ohne `confirm_keep_derived: true` wird bei `contextra_erase`
/// und `contextra_drop_collection` mit `-32602` (`PolicyViolation`) abgewiesen; mit
/// `confirm_keep_derived: true` gelingt der Aufruf.
#[tokio::test]
async fn b765_mcp_keep_derived_erfordert_bestaetigung() {
    let (base, _tmp) = create_mock_server_with_write(true).await;
    let server =
        McpServer::with_sandbox(base.db.clone(), base.embedder.clone(), base.sandbox.clone())
            .with_erase_enabled(true);
    tool_json(
        server
            .handle(make_request(
                "contextra_insert",
                json!({"id": "k1", "text": "B765 MCP Testdokument"}),
            ))
            .await,
    );
    tool_json(
        server
            .handle(make_request(
                "contextra_create_collection",
                json!({"collection": "b765_col"}),
            ))
            .await,
    );

    let err_erase = server
        .handle(make_request(
            "contextra_erase",
            json!({
                "scope": "document",
                "id": "k1",
                "reason": "user_request",
                "derived": "keep",
                "confirm": true
            }),
        ))
        .await
        .error
        .expect("derived=keep ohne confirm_keep_derived muss abgelehnt werden");
    assert_eq!(err_erase.code, -32602);
    assert!(
        err_erase.message.contains("confirm_keep_derived"),
        "{}",
        err_erase.message
    );

    let err_drop = server
        .handle(make_request(
            "contextra_drop_collection",
            json!({
                "collection": "b765_col",
                "derived": "keep",
                "confirm": true
            }),
        ))
        .await
        .error
        .expect("drop_collection mit derived=keep ohne confirm_keep_derived muss abgelehnt werden");
    assert_eq!(err_drop.code, -32602);
    assert!(
        err_drop.message.contains("confirm_keep_derived"),
        "{}",
        err_drop.message
    );

    // Mit `confirm_keep_derived: true` gelingen beide Aufrufe.
    let ok_erase = tool_json(
        server
            .handle(make_request(
                "contextra_erase",
                json!({
                    "scope": "document",
                    "id": "k1",
                    "reason": "user_request",
                    "derived": "keep",
                    "confirm_keep_derived": true,
                    "confirm": true
                }),
            ))
            .await,
    );
    assert_eq!(ok_erase["purged"], true, "{ok_erase}");

    let ok_drop = tool_json(
        server
            .handle(make_request(
                "contextra_drop_collection",
                json!({
                    "collection": "b765_col",
                    "derived": "keep",
                    "confirm_keep_derived": true,
                    "confirm": true
                }),
            ))
            .await,
    );
    assert_eq!(ok_drop["ok"], true, "{ok_drop}");
    assert_eq!(ok_drop["stage"], "purged", "{ok_drop}");
}

/// `B-810`: `contextra_purge` ist ohne `--allow-erase` und im Read-Only-Modus gesperrt,
/// verlangt `confirm: true` und entfernt weich gelöschte Daten physisch.
#[tokio::test]
async fn b810_mcp_contextra_purge_berechtigung_bestaetigung_und_lauf() {
    const MARKE: &str = "kanarie-b810-mcp-purge-71829";

    // 1. Im Read-Only-Modus gesperrt (selbst wenn allow_erase irrtümlich gesetzt wäre).
    let (ro_base, _tmp_ro) = create_mock_server_with_write(false).await;
    let ro_server = McpServer::with_sandbox(
        ro_base.db.clone(),
        ro_base.embedder.clone(),
        ro_base.sandbox.clone(),
    )
    .with_erase_enabled(true);
    let ro_err = ro_server
        .handle(make_request("contextra_purge", json!({"confirm": true})))
        .await
        .error
        .expect("Read-Only muss contextra_purge sperren");
    assert_eq!(ro_err.code, -32602);
    assert!(
        ro_err.message.contains("erase disabled"),
        "{}",
        ro_err.message
    );

    // 2. Ohne `--allow-erase` gesperrt.
    let (no_erase, _tmp_ne) = create_mock_server_with_write(true).await;
    let ne_err = no_erase
        .handle(make_request("contextra_purge", json!({"confirm": true})))
        .await
        .error
        .expect("ohne allow_erase muss contextra_purge abgelehnt werden");
    assert_eq!(ne_err.code, -32602);
    assert!(
        ne_err.message.contains("erase disabled"),
        "{}",
        ne_err.message
    );

    // 3. Mit `--allow-write` + `--allow-erase`, aber ohne `confirm: true` abgelehnt.
    let (base, tmp) = create_mock_server_with_write(true).await;
    let server =
        McpServer::with_sandbox(base.db.clone(), base.embedder.clone(), base.sandbox.clone())
            .with_erase_enabled(true);
    for bad_params in [
        json!({}),
        json!({"confirm": false}),
        json!({"confirm": "true"}),
    ] {
        let err = server
            .handle(make_request("contextra_purge", bad_params))
            .await
            .error
            .expect("ohne confirm: true muss contextra_purge abgelehnt werden");
        assert_eq!(err.code, -32602);
        assert!(
            err.message.contains("confirm must be explicitly true"),
            "{}",
            err.message
        );
    }

    // 4. Mit `--allow-write` + `--allow-erase` + `confirm: true`: entfernt weich gelöschtes Dokument physisch.
    tool_json(
        server
            .handle(make_request(
                "contextra_insert",
                json!({"id": "p1", "text": MARKE}),
            ))
            .await,
    );
    tool_json(
        server
            .handle(make_request("contextra_delete", json!({"id": "p1"})))
            .await,
    );
    assert!(
        contextra::scan_bytes(tmp.path(), MARKE).expect("scan").hits > 0,
        "nach delete müssen Bytes noch vorliegen"
    );

    let purged = tool_json(
        server
            .handle(make_request("contextra_purge", json!({"confirm": true})))
            .await,
    );
    assert_eq!(purged["ok"], true, "{purged}");
    assert_eq!(purged["stage"], "purged", "{purged}");
    assert_eq!(purged["chunks"], 1, "{purged}");
    assert_eq!(purged["derived_erased"], 0, "{purged}");
    assert_eq!(purged["derived_kept"], 0, "{purged}");
    assert!(purged["exceptions"].is_array(), "{purged}");
    assert_eq!(purged["disk_check"], "sample_clean", "{purged}");
    assert_eq!(
        contextra::scan_bytes(tmp.path(), MARKE).expect("scan").hits,
        0,
        "nach contextra_purge müssen alle Bytes entfernt sein"
    );
}
