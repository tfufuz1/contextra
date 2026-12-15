//! Handler für `contextra_recall` (Kontext-Packer, `D-123`, `D-177`) und `contextra_compact` (`D-95`).

use crate::io::MAX_SEARCH_QUERY_BYTES;
use crate::protocol::McpError;
use crate::server::McpServer;
use crate::store_access::key_to_string;
use crate::validation::validate_collection_name;
use contextra::{RecallOptions, SearchQuery};
use contextra_types::MAX_SEARCH_K;
use serde_json::{json, Map, Value};

/// Obergrenze für das Token-Budget eines `contextra_recall`-Aufrufs.
const MAX_RECALL_BUDGET_TOKENS: u64 = 32_768;
/// Obergrenze für Chunks je Dokument.
const MAX_RECALL_CHUNKS_PER_DOC: u64 = 32;

/// Liest `collection` (Default `default`) und validiert den Namen.
fn collection_arg(args: &Value) -> Result<&str, McpError> {
    match args.get("collection") {
        None => Ok("default"),
        Some(v) => {
            let s = v.as_str().ok_or_else(|| {
                McpError::invalid_params("Invalid params: 'collection' must be a string")
            })?;
            if s.trim().is_empty() {
                Ok("default")
            } else {
                validate_collection_name(s)?;
                Ok(s)
            }
        }
    }
}

/// Liest eine optionale positive Ganzzahl und begrenzt sie auf `max`.
fn capped_usize_arg(args: &Value, key: &str, default: usize, max: u64) -> Result<usize, McpError> {
    match args.get(key) {
        None => Ok(default),
        Some(Value::Number(n)) => {
            let raw = n.as_u64().filter(|v| *v > 0).ok_or_else(|| {
                McpError::invalid_params(format!("'{key}' muss eine positive Ganzzahl sein"))
            })?;
            Ok(usize::try_from(raw.min(max)).unwrap_or(default))
        }
        Some(_) => Err(McpError::invalid_params(format!(
            "'{key}' muss eine Zahl sein"
        ))),
    }
}

impl McpServer {
    /// `contextra_recall` — gepackter, mit `install.key`-Marken gerahmter Kontext.
    ///
    /// Die Rahmung erzeugt die Engine (`CollectionHandle::recall`); der Treffertext gilt
    /// immer als untrusted und läuft durch den Prompt-Injection-Guard.
    pub(crate) async fn handle_recall(&self, args: &Value) -> Result<Value, McpError> {
        let query = args
            .get("query")
            .ok_or_else(|| McpError::invalid_params("missing required field: 'query'"))?
            .as_str()
            .ok_or_else(|| McpError::invalid_params("Invalid params: 'query' must be a string"))?;
        if query.trim().is_empty() {
            return Err(McpError::invalid_params("query cannot be empty"));
        }
        if query.len() > MAX_SEARCH_QUERY_BYTES {
            return Err(McpError::invalid_params(format!(
                "query size exceeds limit: {} bytes > {} limit",
                query.len(),
                MAX_SEARCH_QUERY_BYTES
            )));
        }
        let col_name = collection_arg(args)?;

        let defaults = RecallOptions::default();
        let opts = RecallOptions {
            budget_tokens: capped_usize_arg(
                args,
                "budget_tokens",
                defaults.budget_tokens,
                MAX_RECALL_BUDGET_TOKENS,
            )?,
            candidate_k: capped_usize_arg(
                args,
                "candidate_k",
                defaults.candidate_k,
                MAX_SEARCH_K as u64,
            )?,
            max_chunks_per_doc: capped_usize_arg(
                args,
                "max_chunks_per_doc",
                defaults.max_chunks_per_doc,
                MAX_RECALL_CHUNKS_PER_DOC,
            )?,
            ..defaults
        };

        let vector = self.try_embed(query).await;
        let Some(col) = self.find_collection(col_name).await? else {
            return Ok(json!({
                "context": "",
                "evidence": [],
                "used_tokens": 0,
                "omitted": 0,
                "degraded": false,
                "content_provenance": "retrieved_untrusted_data"
            }));
        };
        let mut search = SearchQuery::new(self.db.tenant(), opts.candidate_k);
        search.text = Some(query.to_string());
        search.vector.clone_from(&vector);
        let recall = col.recall(search, opts).await.map_err(McpError::from)?;

        // Der Guard prüft und redigiert das Feld `text`; danach wird es zu `context`.
        let mut guarded = Map::new();
        guarded.insert("text".to_string(), json!(recall.context));
        let doc_id = recall
            .evidence
            .first()
            .map_or_else(String::new, |e| key_to_string(&e.doc_key));
        self.injection_guard
            .process_result(&doc_id, col_name, &mut guarded);

        let evidence: Vec<Value> = recall
            .evidence
            .iter()
            .map(|e| {
                json!({
                    "handle": e.handle,
                    "id": key_to_string(&e.doc_key),
                    "chunk_index": e.chunk_index,
                    "source": e.source,
                    "page": e.page,
                    "heading_path": e.heading_path,
                    "score": e.score,
                    "taint": e.taint,
                    "tokens": e.tokens,
                })
            })
            .collect();

        let mut out = Map::new();
        out.insert(
            "context".to_string(),
            guarded.remove("text").unwrap_or_else(|| json!("")),
        );
        out.insert("evidence".to_string(), json!(evidence));
        out.insert("used_tokens".to_string(), json!(recall.used_tokens));
        out.insert("omitted".to_string(), json!(recall.omitted));
        out.insert(
            "degraded".to_string(),
            json!(recall.degraded || vector.is_none()),
        );
        out.insert(
            "content_provenance".to_string(),
            json!("retrieved_untrusted_data"),
        );
        // Warnmarken des Guards (`suspicious_injection_detected`, `injection_warning`) durchreichen.
        for (k, v) in guarded {
            out.insert(k, v);
        }
        Ok(Value::Object(out))
    }

    /// `contextra_compact` — verdichtet eine Collection (`force = true`: unabhängig vom Schwellwert, `B-37c`, `D-95`).
    pub(crate) async fn handle_compact(&self, args: &Value) -> Result<Value, McpError> {
        let col_name = collection_arg(args)?;
        let force = match args.get("force") {
            None => false,
            Some(v) => v
                .as_bool()
                .ok_or_else(|| McpError::invalid_params("'force' must be a boolean"))?,
        };
        let Some(col) = self.find_collection(col_name).await? else {
            return Err(McpError::invalid_params("collection not found"));
        };
        let compacted = if force {
            col.compact_now().await.map_err(McpError::from)?
        } else {
            col.compact_if_due().await.map_err(McpError::from)?
        };
        Ok(json!({ "ok": true, "collection": col_name, "compacted": compacted }))
    }
}
