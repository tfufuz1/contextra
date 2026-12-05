use crate::io::MAX_SEARCH_QUERY_BYTES;
use crate::protocol::McpError;
use crate::server::McpServer;
use crate::validation::validate_collection_name;
use contextra_types::{DocId, MAX_SEARCH_K};
use serde_json::{json, Value};

impl McpServer {
    pub(crate) async fn call_tool(&self, name: &str, args: &Value) -> Result<Value, McpError> {
        self.sandbox
            .validate_tool_call(name, args)
            .map_err(McpError::from)?;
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

                let col_name = if let Some(col_val) = args.get("collection") {
                    let s = col_val.as_str().ok_or_else(|| {
                        McpError::invalid_params("Invalid params: 'collection' must be a string")
                    })?;
                    if s.trim().is_empty() {
                        "default"
                    } else {
                        validate_collection_name(s)?;
                        s
                    }
                } else {
                    "default"
                };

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

                let col = self.db.collection(col_name).await.map_err(McpError::from)?;
                let vector = self.try_embed(query).await;
                let mut builder = col.query().text(query);
                if let Some(v) = &vector {
                    builder = builder.vector(v);
                }
                let results = builder.k(k).execute().await.map_err(McpError::from)?;

                let mut enriched_results = Vec::with_capacity(results.len());
                for res in results {
                    let mut val = serde_json::to_value(&res).map_err(|e| {
                        McpError::internal_error(format!("Result serialization error: {e}"))
                    })?;
                    if let Some(obj) = val.as_object_mut() {
                        obj.insert(
                            "content_provenance".to_string(),
                            json!("retrieved_untrusted_data"),
                        );
                        self.injection_guard.process_result(&res.id, col_name, obj);
                    }
                    enriched_results.push(val);
                }

                Ok(match vector {
                    Some(_) => json!(enriched_results),
                    None => json!({ "results": enriched_results, "degraded": ["vector"] }),
                })
            }

            "contextra_insert" | "contextra_upsert" => {
                // Validate collection parameter if present
                let col_name = if let Some(col_val) = args.get("collection") {
                    let s = col_val.as_str().ok_or_else(|| {
                        McpError::invalid_params("Invalid params: 'collection' must be a string")
                    })?;
                    if s.trim().is_empty() {
                        "default"
                    } else {
                        validate_collection_name(s)?;
                        s
                    }
                } else {
                    "default"
                };

                // Validate id parameter
                let id = match args.get("id") {
                    Some(v) => {
                        let s = v.as_str().ok_or_else(|| {
                            McpError::invalid_params("Invalid params: 'id' must be a string")
                        })?;
                        if s.trim().is_empty() {
                            return Err(McpError::invalid_params("id cannot be empty"));
                        }
                        if s.len() > 256 {
                            return Err(McpError::invalid_params(
                                "id length exceeds limit: max 256 chars",
                            ));
                        }
                        s
                    }
                    None => {
                        return Err(McpError::invalid_params(
                            "id fehlt: missing required field 'id'",
                        ));
                    }
                };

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

                let base_metadata = args
                    .get("metadata")
                    .and_then(|v| v.as_object())
                    .cloned()
                    .unwrap_or_default();

                let col = self.db.collection(col_name).await.map_err(McpError::from)?;

                if let Some(vector) = vector_opt {
                    if !self.has_embedder() {
                        return Err(McpError::invalid_params(
                            "'vector' ist ohne konfigurierten Embedder nicht zulässig",
                        ));
                    }
                    let mut meta = json!({
                        "source_id": id,
                    });
                    if let Some(obj) = meta.as_object_mut() {
                        if let Some(text) = text_opt {
                            obj.insert("text".to_string(), json!(text));
                        }
                        for (k, v) in &base_metadata {
                            obj.entry(k.clone()).or_insert_with(|| v.clone());
                        }
                    }
                    if let Some(fingerprint) = &self.fingerprint {
                        col.bind_fingerprint(fingerprint)
                            .await
                            .map_err(McpError::from)?;
                    }
                    let chunk = contextra::ChunkWrite {
                        id: id.to_string(),
                        embedding: Some(vector),
                        metadata: meta.as_object().cloned().unwrap_or_default(),
                    };
                    col.replace_document(id, std::slice::from_ref(&chunk))
                        .await
                        .map_err(McpError::from)?;

                    return Ok(json!({
                        "ok": true,
                        "id": id,
                        "chunks_inserted": 1,
                        "chunk_ids": [id],
                        "collection": col_name
                    }));
                }

                // AUTO-CHUNKING: Text in semantische Einheiten aufteilen mit MarkdownChunker (~512 Tokens)
                let text = match text_opt {
                    Some(t) => t,
                    None => {
                        return Err(McpError::invalid_params(
                            "text/vector fehlt: missing required field 'text'",
                        ));
                    }
                };
                let chunker = contextra::chunker::MarkdownChunker::new(
                    contextra::chunker::ChunkerConfig::default(),
                );
                let doc_id = DocId::from_key(id).map_err(|e| {
                    McpError::invalid_params(format!("Invalid document ID '{}': {}", id, e))
                })?;
                let chunks = chunker.chunk(doc_id, text);

                if chunks.is_empty() {
                    return Ok(json!({
                        "ok": false,
                        "error": "Text konnte nicht in Chunks aufgeteilt werden (leer?)"
                    }));
                }

                let total = chunks.len();
                let mut inserted_chunk_ids = Vec::new();
                let mut writes = Vec::with_capacity(total);
                let mut pending_chunks = 0usize;

                for (i, chunk) in chunks.iter().enumerate() {
                    let chunk_id = if total == 1 {
                        id.to_string()
                    } else {
                        format!("{id}:chunk:{i}")
                    };

                    let mut chunk_meta = json!({
                        "text": &chunk.content,
                        "source_id": id,
                        "chunk_index": i,
                        "chunk_total": total
                    });

                    if let Some(obj) = chunk_meta.as_object_mut() {
                        if let Some(meta) = &chunk.metadata {
                            if let Some(m_obj) = meta.as_object() {
                                for (k, v) in m_obj {
                                    obj.insert(k.clone(), v.clone());
                                }
                            }
                        }
                        for (k, v) in &base_metadata {
                            obj.entry(k.clone()).or_insert_with(|| v.clone());
                        }
                    }

                    let embedding = self.try_embed(&chunk.content).await;
                    if embedding.is_none() {
                        pending_chunks += 1;
                    }
                    inserted_chunk_ids.push(chunk_id.clone());
                    writes.push(contextra::ChunkWrite {
                        id: chunk_id,
                        embedding,
                        metadata: chunk_meta.as_object().cloned().unwrap_or_default(),
                    });
                }

                // Erst alles einbetten, dann das Dokument in einer Transaktion ersetzen.
                if pending_chunks < writes.len() {
                    if let Some(fingerprint) = &self.fingerprint {
                        col.bind_fingerprint(fingerprint)
                            .await
                            .map_err(McpError::from)?;
                    }
                }
                col.replace_document(id, &writes)
                    .await
                    .map_err(McpError::from)?;

                let mut reply = json!({
                    "ok": true,
                    "id": id,
                    "chunks_inserted": inserted_chunk_ids.len(),
                    "chunk_ids": inserted_chunk_ids,
                    "collection": col_name
                });
                if pending_chunks > 0 {
                    if let Some(obj) = reply.as_object_mut() {
                        obj.insert("degraded".to_string(), json!(["vector"]));
                        obj.insert("pending_chunks".to_string(), json!(pending_chunks));
                    }
                }
                Ok(reply)
            }

            "contextra_get" => {
                let id = match args.get("id") {
                    Some(v) => {
                        let s = v.as_str().ok_or_else(|| {
                            McpError::invalid_params("Invalid params: 'id' must be a string")
                        })?;
                        if s.trim().is_empty() {
                            return Err(McpError::invalid_params("id cannot be empty"));
                        }
                        if s.len() > 256 {
                            return Err(McpError::invalid_params(
                                "id length exceeds limit: max 256 chars",
                            ));
                        }
                        s
                    }
                    None => {
                        return Err(McpError::invalid_params(
                            "id fehlt: missing required field 'id'",
                        ));
                    }
                };

                let col_name = if let Some(col_val) = args.get("collection") {
                    let s = col_val.as_str().ok_or_else(|| {
                        McpError::invalid_params("Invalid params: 'collection' must be a string")
                    })?;
                    if s.trim().is_empty() {
                        "default"
                    } else {
                        validate_collection_name(s)?;
                        s
                    }
                } else {
                    "default"
                };

                let col = self.db.collection(col_name).await.map_err(McpError::from)?;
                match col.get(id).await.map_err(McpError::from)? {
                    Some(doc) => {
                        let mut val = serde_json::to_value(&doc)
                            .map_err(|e| McpError::internal_error(e.to_string()))?;
                        if let Some(obj) = val.as_object_mut() {
                            obj.insert(
                                "content_provenance".to_string(),
                                json!("retrieved_untrusted_data"),
                            );
                            self.injection_guard.process_result(&doc.id, col_name, obj);
                        }
                        Ok(val)
                    }
                    None => Ok(json!(null)),
                }
            }

            "contextra_delete" => self.handle_delete(args).await,

            "contextra_collections" => {
                let names = self.db.list_collections().await.map_err(McpError::from)?;
                Ok(json!({ "collections": names }))
            }
            "contextra_create_collection" => self.handle_create_collection(args).await,
            "contextra_drop_collection" => self.handle_drop_collection(args).await,
            "contextra_erase" => self.handle_erase(args).await,
            "contextra_erase_status" => self.handle_erase_status(args).await,
            "contextra_erase_dry_run" => self.handle_erase_dry_run(args).await,

            other => Err(McpError::invalid_params(format!(
                "Unbekanntes Tool: {other}"
            ))),
        }
    }
}
