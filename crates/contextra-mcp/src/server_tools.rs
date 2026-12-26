use crate::io::MAX_SEARCH_QUERY_BYTES;
use crate::protocol::McpError;
use crate::server::McpServer;
use crate::store_access::{
    chunked_write, collection_name, doc_key, document_to_json, hit_to_json, metadata_from_json,
};
use crate::validation::{collection_arg, id_arg};
use contextra::{DegradedSignal, SearchQuery};
use contextra_types::MAX_SEARCH_K;
use serde_json::{json, Value};

fn signal_label(signal: DegradedSignal) -> &'static str {
    match signal {
        DegradedSignal::AdmissionQueue => "admission_queue",
        DegradedSignal::Scope => "scope",
        DegradedSignal::Text => "text",
        DegradedSignal::Vector => "vector_search",
        DegradedSignal::Graph => "graph",
        DegradedSignal::Embedder => "embedder",
        DegradedSignal::Hydration => "hydration",
        DegradedSignal::IndexCatchingUp => "index_catching_up",
        _ => "other",
    }
}

/// Ohne Einschränkung ist die Antwort eine Liste; sonst nennt sie, warum Treffer fehlen
/// können (`INV-SEARCH-2`): Leer heißt dann „unbekannt“, nicht „nichts vorhanden“.
fn search_payload(
    results: Vec<Value>,
    signals: Vec<&str>,
    degraded: bool,
    security_index_rebuilding: bool,
    deadline_hit: bool,
) -> Value {
    if signals.is_empty() && !degraded && !security_index_rebuilding && !deadline_hit {
        return Value::Array(results);
    }
    json!({
        "results": results,
        "degraded": signals,
        "security_index_rebuilding": security_index_rebuilding,
        "deadline_hit": deadline_hit
    })
}

impl McpServer {
    pub(crate) async fn call_tool(&self, name: &str, args: &Value) -> Result<Value, McpError> {
        self.sandbox
            .validate_tool_call(name, args)
            .map_err(McpError::from)?;
        // Sonst läse jedes `args.get` `None` und das Werkzeug liefe mit Vorgabewerten.
        if !(args.is_object() || args.is_null()) {
            return Err(McpError::invalid_params(
                "Invalid params: 'arguments' must be an object",
            ));
        }
        match name {
            "contextra_search" => {
                let query = match args.get("query") {
                    Some(v) => {
                        let s = v.as_str().ok_or_else(|| {
                            McpError::invalid_params("Invalid params: 'query' must be a string")
                        })?;
                        if s.trim().is_empty() {
                            return Err(McpError::invalid_params("query cannot be empty"));
                        }
                        if s.len() > MAX_SEARCH_QUERY_BYTES {
                            return Err(McpError::invalid_params(format!(
                                "query size exceeds limit: {} bytes > {} limit",
                                s.len(),
                                MAX_SEARCH_QUERY_BYTES
                            )));
                        }
                        s
                    }
                    None => {
                        return Err(McpError::invalid_params("missing required field: 'query'"));
                    }
                };

                let col_name = collection_arg(args)?;

                let k_val = args.get("k").or_else(|| args.get("limit"));
                let k_raw = match k_val {
                    Some(Value::Number(n)) => {
                        let raw = n.as_u64().ok_or_else(|| {
                            McpError::invalid_params("k/limit muss eine positive Ganzzahl sein")
                        })?;
                        // Sättigend statt abschneidend: über usize::MAX liegende Werte
                        // werden ohnehin durch MAX_SEARCH_K begrenzt.
                        usize::try_from(raw).unwrap_or(usize::MAX)
                    }
                    Some(_) => return Err(McpError::invalid_params("k/limit muss eine Zahl sein")),
                    None => 10,
                };
                let k = k_raw.min(MAX_SEARCH_K);
                if k_raw > MAX_SEARCH_K {
                    tracing::warn!(
                        requested_k = k_raw,
                        capped_k = MAX_SEARCH_K,
                        "Client k capped to MAX_SEARCH_K"
                    );
                }

                let vector = self.try_embed(query).await;
                let Some(col) = self.find_collection(col_name).await? else {
                    return Ok(json!({ "results": [] }));
                };
                let mut search = SearchQuery::new(self.db.tenant(), k);
                search.text = Some(query.to_string());
                search.vector.clone_from(&vector);
                let response = col.search(search).await.map_err(McpError::from)?;

                let mut enriched_results = Vec::with_capacity(response.hits.len());
                for hit in &response.hits {
                    let mut obj = hit_to_json(hit);
                    obj.insert(
                        "content_provenance".to_string(),
                        json!("retrieved_untrusted_data"),
                    );
                    let id = crate::store_access::key_to_string(&hit.doc_key);
                    self.injection_guard.process_result(&id, col_name, &mut obj);
                    enriched_results.push(Value::Object(obj));
                }

                let mut signals: Vec<&str> = response
                    .degraded_signals
                    .iter()
                    .map(|s| signal_label(*s))
                    .collect();
                if vector.is_none() {
                    signals.push("vector");
                }
                Ok(search_payload(
                    enriched_results,
                    signals,
                    response.degraded,
                    response.security_index_rebuilding,
                    response.deadline_hit,
                ))
            }

            "contextra_insert" | "contextra_upsert" => {
                let col_name = collection_arg(args)?;
                let id = id_arg(args)?;

                // Validate vector / text parameters
                let vec_val = args.get("vector");
                let text_val = args.get("text");

                let vector_opt: Option<Vec<f32>> = if let Some(v) = vec_val {
                    let arr = v.as_array().ok_or_else(|| {
                        McpError::invalid_params(
                            "Invalid params: 'vector' must be an array of numbers",
                        )
                    })?;
                    if arr.is_empty() {
                        return Err(McpError::invalid_params("vector cannot be empty"));
                    }
                    let mut vec = Vec::with_capacity(arr.len());
                    for elem in arr {
                        let num = elem.as_f64().ok_or_else(|| {
                            McpError::invalid_params(
                                "Invalid params: 'vector' must contain numbers",
                            )
                        })?;
                        #[expect(
                            clippy::cast_possible_truncation,
                            reason = "Vertrag: JSON-f64 wird zu f32-Embedding gerundet; Überlauf nach inf wird unten per is_infinite abgewiesen"
                        )]
                        let f = num as f32;
                        if f.is_nan() || f.is_infinite() {
                            return Err(McpError::invalid_params("NaN or Inf in vector"));
                        }
                        vec.push(f);
                    }
                    Some(vec)
                } else {
                    None
                };

                let text_opt = if let Some(t) = text_val {
                    let s = t.as_str().ok_or_else(|| {
                        McpError::invalid_params("Invalid params: 'text' must be a string")
                    })?;
                    if s.trim().is_empty() {
                        return Err(McpError::invalid_params("text cannot be empty"));
                    }
                    const MAX_INSERT_TEXT_BYTES: usize = 10 * 1024 * 1024; // 10MB
                    if s.len() > MAX_INSERT_TEXT_BYTES {
                        return Err(McpError::invalid_params(format!(
                            "text too large: {}MB > 10MB limit",
                            s.len() / 1_048_576
                        )));
                    }
                    Some(s)
                } else {
                    None
                };

                if vector_opt.is_none() && text_opt.is_none() {
                    return Err(McpError::invalid_params(
                        "text/vector fehlt: missing required field 'vector' or 'text'",
                    ));
                }

                let base_metadata = match args.get("metadata") {
                    None | Some(Value::Null) => serde_json::Map::new(),
                    Some(Value::Object(map)) => map.clone(),
                    Some(_) => {
                        return Err(McpError::invalid_params(
                            "Invalid params: 'metadata' must be an object",
                        ))
                    }
                };

                if vector_opt.is_some() && !self.has_embedder() {
                    return Err(McpError::invalid_params(
                        "'vector' ist ohne konfigurierten Embedder nicht zulässig",
                    ));
                }
                let text = text_opt.unwrap_or_default().to_string();
                let (sections, explicit_vector, chunk_vectors, degraded) = match vector_opt {
                    Some(v) => (Vec::new(), Some(v), None, false),
                    None => {
                        let sections = contextra::chunk_text(&text);
                        let refs: Vec<&str> = sections.iter().map(|s| s.text.as_str()).collect();
                        let vecs = self.try_embed_batch(&refs).await;
                        let degraded = vecs.is_none();
                        (sections, None, vecs, degraded)
                    }
                };
                let mut meta = base_metadata;
                meta.insert("source_id".to_string(), json!(id));
                let col = self.open_or_create_collection(col_name).await?;
                let write = chunked_write(
                    collection_name(col_name)?,
                    doc_key(id)?,
                    id,
                    text,
                    sections,
                    explicit_vector,
                    chunk_vectors,
                    metadata_from_json(&meta),
                    self.fingerprint_bytes(),
                );
                let chunks_inserted = write.chunks.len();
                let chunk_ids: Vec<String> = if chunks_inserted <= 1 {
                    vec![id.to_string()]
                } else {
                    (0..chunks_inserted).map(|i| format!("{id}#{i}")).collect()
                };
                col.upsert(write).await.map_err(McpError::from)?;

                let mut reply = json!({
                    "ok": true,
                    "id": id,
                    "chunks_inserted": chunks_inserted,
                    "chunk_ids": chunk_ids,
                    "collection": col_name
                });
                if degraded {
                    if let Some(obj) = reply.as_object_mut() {
                        obj.insert("degraded".to_string(), json!(["vector"]));
                    }
                }
                Ok(reply)
            }

            "contextra_get" => {
                let id = id_arg(args)?;
                let col_name = collection_arg(args)?;

                let Some(col) = self.find_collection(col_name).await? else {
                    return Ok(json!(null));
                };
                match col
                    .get(
                        &doc_key(id)?,
                        &self.principal(),
                        contextra::ScopeOpts::default(),
                    )
                    .await
                {
                    Ok(doc) => {
                        let mut obj = document_to_json(&doc);
                        obj.insert(
                            "content_provenance".to_string(),
                            json!("retrieved_untrusted_data"),
                        );
                        self.injection_guard.process_result(id, col_name, &mut obj);
                        Ok(Value::Object(obj))
                    }
                    Err(contextra::ContextraError::NotFound(_)) => Ok(json!(null)),
                    Err(e) => Err(McpError::from(e)),
                }
            }

            "contextra_delete" => self.handle_delete(args).await,
            "contextra_explain" => self.handle_explain(args).await,

            "contextra_collections" => {
                let names: Vec<String> = self
                    .db
                    .collections()
                    .await
                    .map_err(McpError::from)?
                    .iter()
                    .map(|n| n.as_str().to_string())
                    .collect();
                Ok(json!({ "collections": names }))
            }
            "contextra_create_collection" => self.handle_create_collection(args).await,
            "contextra_drop_collection" => self.handle_drop_collection(args).await,
            "contextra_erase" => self.handle_erase(args).await,
            "contextra_purge" => self.handle_purge(args).await,
            "contextra_erase_status" => self.handle_erase_status(args).await,
            "contextra_erase_dry_run" => self.handle_erase_dry_run(args).await,
            "contextra_recall" => self.handle_recall(args).await,
            "contextra_compact" => self.handle_compact(args).await,

            other => Err(McpError::invalid_params(format!(
                "Unbekanntes Tool: {other}"
            ))),
        }
    }
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn b816_leere_treffer_nennen_den_neuaufbau_und_die_frist() {
        let rebuilding = search_payload(Vec::new(), Vec::new(), false, true, false);
        assert_eq!(
            rebuilding["security_index_rebuilding"], true,
            "{rebuilding}"
        );
        let cut_off = search_payload(
            Vec::new(),
            vec![signal_label(DegradedSignal::Scope)],
            true,
            false,
            true,
        );
        assert_eq!(cut_off["deadline_hit"], true, "{cut_off}");
        assert_eq!(cut_off["degraded"], json!(["scope"]));
        assert!(search_payload(Vec::new(), Vec::new(), false, false, false).is_array());
    }
}
