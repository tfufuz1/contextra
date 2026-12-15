//! Gehärteter stdio JSON-RPC 2.0 MCP-Server (`contextra-dev mcp`).
//!
//! Hält ADR-010 strikt ein: ausschließlich `stdio`-Transport, keine HTTP-Server-Abhängigkeiten,
//! deterministische Nachrichtenbegrenzung (`MAX_RPC_LINE_BYTES`), Logging strikt nach `stderr`.

use crate::engine::{ContextraDevEngine, HybridHit};
use crate::ollama::{LocalOllamaClient, LocalOllamaEmbedder, LocalOllamaGenerator, QueryRewriter};
use anyhow::Result;
use contextra_ports::{LlmTextGenerator, ScoredEntry};
use serde_json::{json, Value};
use std::path::PathBuf;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

const MAX_RPC_LINE_BYTES: usize = 2 * 1024 * 1024;

pub struct DevMcpServer {
    repo_root: PathBuf,
    engine: ContextraDevEngine,
    ollama: LocalOllamaClient,
    embedder: LocalOllamaEmbedder,
    default_chat_model: String,
    rewriter_model: String,
}

impl DevMcpServer {
    pub fn new(
        repo_root: PathBuf,
        engine: ContextraDevEngine,
        ollama: LocalOllamaClient,
        embedder: LocalOllamaEmbedder,
        default_chat_model: String,
        rewriter_model: String,
    ) -> Self {
        Self {
            repo_root,
            engine,
            ollama,
            embedder,
            default_chat_model,
            rewriter_model,
        }
    }

    pub async fn run_stdio(&self) -> Result<()> {
        let stdin = tokio::io::stdin();
        let mut stdout = tokio::io::stdout();
        let mut reader = BufReader::new(stdin);

        loop {
            let mut buf = Vec::new();
            let n = reader.read_until(b'\n', &mut buf).await?;
            if n == 0 {
                break;
            }
            if buf.len() > MAX_RPC_LINE_BYTES {
                let err_resp = rpc_error(
                    Value::Null,
                    -32600,
                    "JSON-RPC Nachricht überschreitet MAX_RPC_LINE_BYTES",
                );
                write_json_line(&mut stdout, &err_resp).await?;
                continue;
            }
            let line = String::from_utf8_lossy(&buf);
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            let req: Value = match serde_json::from_str(trimmed) {
                Ok(v) => v,
                Err(e) => {
                    let err_resp = rpc_error(Value::Null, -32700, &format!("Parse error: {e}"));
                    write_json_line(&mut stdout, &err_resp).await?;
                    continue;
                }
            };

            if let Some(resp) = self.dispatch(req).await {
                write_json_line(&mut stdout, &resp).await?;
            }
        }
        Ok(())
    }

    async fn dispatch(&self, req: Value) -> Option<Value> {
        let id_opt = req.get("id").cloned();
        let method = req
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

        // JSON-RPC Notifications (ohne id) erwarten keine Antwort
        if id_opt.is_none() || method.starts_with("notifications/") {
            return None;
        }
        let id = id_opt.unwrap_or(Value::Null);

        match method {
            "initialize" => {
                let client_proto = params
                    .get("protocolVersion")
                    .and_then(Value::as_str)
                    .unwrap_or("2024-11-05");
                Some(rpc_ok(
                    id,
                    json!({
                        "protocolVersion": client_proto,
                        "capabilities": {
                            "tools": { "listChanged": false }
                        },
                        "serverInfo": {
                            "name": "contextra-local-dev",
                            "version": "0.1.0"
                        }
                    }),
                ))
            }
            "ping" => Some(rpc_ok(id, json!({}))),
            "tools/list" => Some(rpc_ok(id, json!({ "tools": tool_definitions() }))),
            "tools/call" => {
                let tool_name = params
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                let result = self.call_tool(tool_name, args).await;
                match result {
                    Ok(text) => Some(rpc_ok(
                        id,
                        json!({
                            "content": [{ "type": "text", "text": text }],
                            "isError": false
                        }),
                    )),
                    Err(e) => Some(rpc_ok(
                        id,
                        json!({
                            "content": [{ "type": "text", "text": format!("Fehler: {e}") }],
                            "isError": true
                        }),
                    )),
                }
            }
            other => Some(rpc_error(
                id,
                -32601,
                &format!("Unbekannte JSON-RPC Methode: {other}"),
            )),
        }
    }

    async fn call_tool(&self, name: &str, args: Value) -> Result<String> {
        match name {
            "contextra_dev_search" => {
                let query = args
                    .get("query")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim();
                if query.is_empty() {
                    anyhow::bail!("Parameter 'query' darf nicht leer sein");
                }
                let k = args
                    .get("k")
                    .and_then(Value::as_u64)
                    .unwrap_or(6)
                    .clamp(1, 25) as usize;
                let hits = self.engine.search_hybrid(query, &self.embedder, k).await?;
                Ok(format_hits_markdown(query, &hits))
            }
            "contextra_dev_ask" => {
                let question = args
                    .get("question")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim();
                if question.is_empty() {
                    anyhow::bail!("Parameter 'question' darf nicht leer sein");
                }
                let model = args
                    .get("model")
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(&self.default_chat_model);
                let k = args
                    .get("k")
                    .and_then(Value::as_u64)
                    .unwrap_or(6)
                    .clamp(1, 15) as usize;
                let use_rewrite = args
                    .get("rewrite")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);

                answer_with_contextra_rag(
                    &self.engine,
                    &self.ollama,
                    &self.embedder,
                    RagQueryOptions {
                        question,
                        chat_model: model,
                        rewriter_model: &self.rewriter_model,
                        k,
                        use_rewrite,
                    },
                )
                .await
            }
            "contextra_dev_reindex" => {
                let summary = self
                    .engine
                    .index_workspace(&self.repo_root, &self.embedder)
                    .await?;
                Ok(serde_json::to_string_pretty(&summary)?)
            }
            "contextra_dev_status" => {
                let status = self.engine.status().await?;
                let running = self.ollama.list_running().await.unwrap_or_default();
                let models = self.ollama.list_models().await.unwrap_or_default();
                Ok(serde_json::to_string_pretty(&json!({
                    "contextra_engine": status,
                    "ollama_endpoint": self.ollama.base_url(),
                    "embed_model": self.embedder.model(),
                    "default_chat_model": self.default_chat_model,
                    "loaded_in_vram_or_ram": running,
                    "installed_models_count": models.len(),
                }))?)
            }
            other => anyhow::bail!("Unbekanntes MCP-Tool: {other}"),
        }
    }
}

pub struct RagQueryOptions<'a> {
    pub question: &'a str,
    pub chat_model: &'a str,
    pub rewriter_model: &'a str,
    pub k: usize,
    pub use_rewrite: bool,
}

pub async fn answer_with_contextra_rag(
    engine: &ContextraDevEngine,
    ollama: &LocalOllamaClient,
    embedder: &LocalOllamaEmbedder,
    opts: RagQueryOptions<'_>,
) -> Result<String> {
    let RagQueryOptions {
        question,
        chat_model,
        rewriter_model,
        k,
        use_rewrite,
    } = opts;
    let mut hits = engine.search_hybrid(question, embedder, k).await?;

    if use_rewrite {
        let rewriter = LocalOllamaGenerator::new(ollama.clone(), rewriter_model);
        let current_entries: Vec<ScoredEntry> = hits
            .iter()
            .take(3)
            .map(|h| ScoredEntry {
                id: format!("{}: {}", h.chunk.rel_path, h.chunk.title),
                final_score: h.rrf_score,
                metadata: None,
            })
            .collect();
        if let Ok(sub_queries) = rewriter.rewrite(question, &current_entries).await {
            for sq in sub_queries.iter().take(2) {
                if let Ok(extra_hits) = engine.search_hybrid(sq, embedder, 3).await {
                    for eh in extra_hits {
                        if !hits.iter().any(|x| x.chunk.doc_id == eh.chunk.doc_id) {
                            hits.push(eh);
                        }
                    }
                }
            }
            hits.truncate(k.saturating_add(2));
        }
    }

    let mut context_block = String::new();
    for (idx, hit) in hits.iter().enumerate() {
        context_block.push_str(&format!(
            "[Quelle {}] {}:{}-{} ({})\n{}\n\n",
            idx + 1,
            hit.chunk.rel_path,
            hit.chunk.start_line,
            hit.chunk.end_line,
            hit.chunk.title,
            hit.chunk.content
        ));
    }

    let prompt = format!(
        "Beantworte die folgende Entwicklungs- oder Architekturfrage zu Contextra präzise auf Deutsch anhand der abgerufenen Contextra-Quellen.\nZitiere relevante Dateipfade und Zeilenbereiche (`Datei:Start-Ende`). Erfinde keine Fakten außerhalb des Kontexts.\n\n=== ABGERUFENER CONTEXTRA-KONTEXT ===\n{context_block}\n=== FRAGE ===\n{question}"
    );

    let generator = LocalOllamaGenerator::new(ollama.clone(), chat_model).with_max_tokens(768);
    let answer = generator
        .generate(&prompt)
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))?;

    let mut sources_summary =
        String::from("\n\n---\n**Verwendete Contextra-Quellen (BM25 + HNSW + RRF):**\n");
    for hit in &hits {
        sources_summary.push_str(&format!(
            "- `{}:{}-{}` (RRF={:.4}, BM25={:?}, Vec={:?})\n",
            hit.chunk.rel_path,
            hit.chunk.start_line,
            hit.chunk.end_line,
            hit.rrf_score,
            hit.bm25_rank,
            hit.vector_rank
        ));
    }

    Ok(format!("{answer}{sources_summary}"))
}

pub fn format_hits_markdown(query: &str, hits: &[HybridHit]) -> String {
    let mut out = format!(
        "### Contextra Hybride Suche (`BM25 + HNSW + RRF`) für: `{query}` ({} Treffer)\n\n",
        hits.len()
    );
    for (idx, h) in hits.iter().enumerate() {
        out.push_str(&format!(
            "{}. **`{}:{}-{}`** — _{}_\n   - Scores: `RRF={:.4}` | `BM25 Rang={:?}` | `HNSW Rang={:?}`\n```text\n{}\n```\n\n",
            idx + 1,
            h.chunk.rel_path,
            h.chunk.start_line,
            h.chunk.end_line,
            h.chunk.title,
            h.rrf_score,
            h.bm25_rank,
            h.vector_rank,
            h.chunk.content.chars().take(900).collect::<String>()
        ));
    }
    out
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "contextra_dev_search",
            "description": "Hybride Suche (Contextra LsmStorage + BM25 + HNSW + RRF-Fusion) über Spezifikation (SPEC.md, AGENTS.md) und Rust-Quellcode von Contextra.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Suchanfrage (Begriffe, Invarianten, Rust-Typen oder Architekturfrage)" },
                    "k": { "type": "integer", "description": "Maximale Trefferanzahl (Standard: 6, Max: 25)" }
                },
                "required": ["query"]
            }
        },
        {
            "name": "contextra_dev_ask",
            "description": "Beantwortet Entwicklungs- und Architekturfragen zu Contextra lokal über das Vulkan-beschleunigte Ollama-Modell, fundiert durch Contextra Hybrid-Retrieval.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "question": { "type": "string", "description": "Frage zur Architektur, Spezifikation oder Implementierung von Contextra" },
                    "model": { "type": "string", "description": "Lokales Modellprofil: contextra-coder (Standard), contextra-architect oder contextra-fast" },
                    "k": { "type": "integer", "description": "Anzahl abzurufender Quellenabschnitte (Standard: 6)" },
                    "rewrite": { "type": "boolean", "description": "Aktiviert mehrstufiges Query-Rewriting über QueryRewriter-Port" }
                },
                "required": ["question"]
            }
        },
        {
            "name": "contextra_dev_reindex",
            "description": "Aktualisiert den persistenten Contextra-Index (inkrementell per BLAKE3-Datei-Hash) für alle geänderten Doku- und Rust-Dateien.",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "contextra_dev_status",
            "description": "Liefert Statusmetriken der eingebetteten Contextra-Engine (LSM-Segmente, Chunks, HNSW-Vektoren) und der lokalen Vulkan-Ollama-Laufzeit.",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        }
    ])
}

fn rpc_ok(id: Value, result: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    })
}

fn rpc_error(id: Value, code: i32, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message
        }
    })
}

async fn write_json_line(stdout: &mut tokio::io::Stdout, val: &Value) -> Result<()> {
    let mut s = serde_json::to_string(val)?;
    s.push('\n');
    stdout.write_all(s.as_bytes()).await?;
    stdout.flush().await?;
    Ok(())
}
