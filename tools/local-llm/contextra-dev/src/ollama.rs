//! Lokaler Loopback-HTTP/1.1-Adapter für Ollama (`127.0.0.1:11435` Vulkan / `:11434` Fallback).
//!
//! Implementiert die offiziellen Contextra-Ports:
//! - [`contextra_ports::EmbeddingProvider`]
//! - [`contextra_ports::LlmTextGenerator`]
//! - [`QueryRewriter`]
//!
//! Invariante: Es werden ausschließlich Loopback-Adressen (`127.0.0.1`, `localhost`) verbunden
//! (struktureller Cloud-Egress-Ausschluss). Kein `unwrap`, `expect`, `panic` oder `unsafe`.

use anyhow::{anyhow, bail, Context, Result};
use contextra_ports::{
    BoxFuture, Clock, EmbeddingError, EmbeddingProvider, LlmTextGenerator, ScoredEntry, SystemClock,
};
use contextra_types::ContextraError;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

/// Standard-Endpunkt des Vulkan-beschleunigten User-Services.
pub const DEFAULT_VULKAN_ENDPOINT: &str = "http://127.0.0.1:11435";
/// Fallback-Endpunkt des System-Services.
pub const FALLBACK_SYSTEM_ENDPOINT: &str = "http://127.0.0.1:11434";

/// Telemetriedaten eines lokalen Generierungs- oder Chat-Aufrufs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationMetrics {
    pub model: String,
    pub response: String,
    pub prompt_tokens: u64,
    pub prompt_eval_ms: f64,
    pub prompt_tok_per_sec: f64,
    pub eval_tokens: u64,
    pub eval_ms: f64,
    pub eval_tok_per_sec: f64,
    pub wall_ms: f64,
}

/// Modell-Eintrag aus `/api/tags`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledModel {
    pub name: String,
    pub size_bytes: u64,
    pub parameter_size: Option<String>,
    pub quantization_level: Option<String>,
}

/// Laufzeit-Eintrag aus `/api/ps`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunningModel {
    pub name: String,
    pub size_bytes: u64,
    pub size_vram_bytes: u64,
}

/// Schlanker, Loopback-gepannter Ollama-Client.
#[derive(Debug, Clone)]
pub struct LocalOllamaClient {
    host_header: String,
    port: u16,
    base_url: String,
    timeout: Duration,
}

impl LocalOllamaClient {
    /// Parst und validiert eine lokale Ollama-URL (strikt `127.0.0.1` oder `localhost`).
    pub fn new(base_url: &str) -> Result<Self> {
        let trimmed = base_url.trim().trim_end_matches('/');
        let without_scheme = trimmed
            .strip_prefix("http://")
            .ok_or_else(|| anyhow!("Nur lokales http:// wird unterstützt, erhalten: {trimmed}"))?;
        let host_port = without_scheme.split('/').next().unwrap_or(without_scheme);
        let (host, port_str) = match host_port.split_once(':') {
            Some((h, p)) => (h, p),
            None => (host_port, "11435"),
        };
        if host != "127.0.0.1" && !host.eq_ignore_ascii_case("localhost") {
            bail!("Cloud-Egress blockiert: Ollama-Host '{host}' ist nicht Loopback (127.0.0.1/localhost)");
        }
        let port: u16 = port_str
            .parse()
            .with_context(|| format!("Ungültiger Port in Ollama-URL: {port_str}"))?;

        Ok(Self {
            host_header: format!("127.0.0.1:{port}"),
            port,
            base_url: format!("http://127.0.0.1:{port}"),
            timeout: Duration::from_secs(180),
        })
    }

    /// Wählt automatisch den Vulkan-Service (`:11435`), falls erreichbar, sonst `:11434`.
    pub async fn auto_detect(explicit_url: Option<&str>) -> Result<Self> {
        if let Some(url) = explicit_url {
            if !url.trim().is_empty() {
                return Self::new(url);
            }
        }
        if let Some(env_host) = read_ollama_env_url() {
            return Self::new(&env_host);
        }
        let primary = Self::new(DEFAULT_VULKAN_ENDPOINT)?;
        if primary.ping().await {
            return Ok(primary);
        }
        let fallback = Self::new(FALLBACK_SYSTEM_ENDPOINT)?;
        if fallback.ping().await {
            return Ok(fallback);
        }
        Ok(primary)
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub async fn ping(&self) -> bool {
        tokio::time::timeout(
            Duration::from_secs(2),
            TcpStream::connect(("127.0.0.1", self.port)),
        )
        .await
        .map(|r| r.is_ok())
        .unwrap_or(false)
    }

    async fn request_json(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value> {
        let payload = match body {
            Some(v) => serde_json::to_vec(v).context("JSON-Serialisierung fehlgeschlagen")?,
            None => Vec::new(),
        };

        let fut = async {
            let mut stream = TcpStream::connect(("127.0.0.1", self.port))
                .await
                .with_context(|| {
                    format!(
                        "Verbindung zu lokalem Ollama unter {} fehlgeschlagen",
                        self.base_url
                    )
                })?;

            let req_head = if body.is_some() {
                format!(
                    "{method} {path} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    self.host_header,
                    payload.len()
                )
            } else {
                format!(
                    "{method} {path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
                    self.host_header
                )
            };

            stream.write_all(req_head.as_bytes()).await?;
            if !payload.is_empty() {
                stream.write_all(&payload).await?;
            }
            stream.flush().await?;

            let mut reader = BufReader::new(stream);
            let mut status_line = String::new();
            reader.read_line(&mut status_line).await?;
            let status_code: u16 = status_line
                .split_whitespace()
                .nth(1)
                .and_then(|s| s.parse().ok())
                .ok_or_else(|| anyhow!("Ungültige HTTP-Statuszeile: {}", status_line.trim()))?;

            let mut content_length: Option<usize> = None;
            let mut is_chunked = false;
            loop {
                let mut line = String::new();
                let n = reader.read_line(&mut line).await?;
                if n == 0 || line == "\r\n" || line == "\n" {
                    break;
                }
                if let Some((k, v)) = line.split_once(':') {
                    let key = k.trim().to_ascii_lowercase();
                    let val = v.trim().to_ascii_lowercase();
                    if key == "content-length" {
                        content_length = val.parse::<usize>().ok();
                    } else if key == "transfer-encoding" && val.contains("chunked") {
                        is_chunked = true;
                    }
                }
            }

            let resp_bytes = if is_chunked {
                read_chunked_body(&mut reader).await?
            } else if let Some(len) = content_length {
                let mut buf = vec![0u8; len];
                reader.read_exact(&mut buf).await?;
                buf
            } else {
                let mut buf = Vec::new();
                reader.read_to_end(&mut buf).await?;
                buf
            };

            if !(200..300).contains(&status_code) {
                let text = String::from_utf8_lossy(&resp_bytes);
                bail!("Ollama HTTP {status_code} auf {path}: {text}");
            }

            let parsed: Value = serde_json::from_slice(&resp_bytes)
                .context("Antwort von Ollama ist kein gültiges JSON")?;
            Ok(parsed)
        };

        tokio::time::timeout(self.timeout, fut)
            .await
            .map_err(|_| anyhow!("Zeitüberschreitung nach {:?} bei {path}", self.timeout))?
    }

    /// Listet installierte Modelle über `/api/tags`.
    pub async fn list_models(&self) -> Result<Vec<InstalledModel>> {
        let val = self.request_json("GET", "/api/tags", None).await?;
        let mut out = Vec::new();
        if let Some(arr) = val.get("models").and_then(Value::as_array) {
            for item in arr {
                let name = item
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let size_bytes = item.get("size").and_then(Value::as_u64).unwrap_or(0);
                let details = item.get("details");
                let parameter_size = details
                    .and_then(|d| d.get("parameter_size"))
                    .and_then(Value::as_str)
                    .map(ToString::to_string);
                let quantization_level = details
                    .and_then(|d| d.get("quantization_level"))
                    .and_then(Value::as_str)
                    .map(ToString::to_string);
                out.push(InstalledModel {
                    name,
                    size_bytes,
                    parameter_size,
                    quantization_level,
                });
            }
        }
        Ok(out)
    }

    /// Listet aktuell im Speicher/VRAM geladene Modelle über `/api/ps`.
    pub async fn list_running(&self) -> Result<Vec<RunningModel>> {
        let val = self.request_json("GET", "/api/ps", None).await?;
        let mut out = Vec::new();
        if let Some(arr) = val.get("models").and_then(Value::as_array) {
            for item in arr {
                out.push(RunningModel {
                    name: item
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    size_bytes: item.get("size").and_then(Value::as_u64).unwrap_or(0),
                    size_vram_bytes: item.get("size_vram").and_then(Value::as_u64).unwrap_or(0),
                });
            }
        }
        Ok(out)
    }

    /// Entlädt ein Modell sofort aus VRAM/RAM (`keep_alive: 0`), um GPU-Abwärme und Speicher sofort freizugeben.
    pub async fn unload_model(&self, model: &str) {
        let body = json!({
            "model": model,
            "prompt": "",
            "keep_alive": 0
        });
        let _ = self
            .request_json("POST", "/api/generate", Some(&body))
            .await;
    }

    /// Erzeugt Batch-Embeddings über `/api/embed`.
    pub async fn embed_texts(&self, model: &str, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        let body = json!({
            "model": model,
            "input": texts,
        });
        let val = self.request_json("POST", "/api/embed", Some(&body)).await?;
        let arr = val
            .get("embeddings")
            .and_then(Value::as_array)
            .ok_or_else(|| anyhow!("Feld 'embeddings' fehlt in Ollama-Antwort"))?;
        let mut out = Vec::with_capacity(arr.len());
        for vec_val in arr {
            let nums = vec_val
                .as_array()
                .ok_or_else(|| anyhow!("Ungültiger Vektor in 'embeddings'"))?;
            let mut vec = Vec::with_capacity(nums.len());
            for f in nums {
                let v = f
                    .as_f64()
                    .ok_or_else(|| anyhow!("Nicht-numerischer Embedding-Wert"))?
                    as f32;
                vec.push(v);
            }
            out.push(vec);
        }
        Ok(out)
    }

    /// Führt einen Chat-Aufruf über `/api/chat` aus (standardmäßig `think: false` für schnelle Antworten).
    pub async fn chat_with_metrics(
        &self,
        model: &str,
        system: Option<&str>,
        user_prompt: &str,
        max_tokens: u32,
        temperature: f32,
        enable_thinking: bool,
    ) -> Result<GenerationMetrics> {
        let mut messages = Vec::new();
        if let Some(sys) = system {
            if !sys.trim().is_empty() {
                messages.push(json!({ "role": "system", "content": sys }));
            }
        }
        messages.push(json!({ "role": "user", "content": user_prompt }));

        let mut payload = json!({
            "model": model,
            "messages": messages,
            "stream": false,
            "think": enable_thinking,
            "options": {
                "num_predict": max_tokens,
                "temperature": temperature,
                "num_thread": 4
            }
        });

        let clock = SystemClock::new();
        let t0_ns = clock.monotonic_nanos();
        let resp = match self.request_json("POST", "/api/chat", Some(&payload)).await {
            Ok(v) => v,
            Err(_) => {
                if let Some(obj) = payload.as_object_mut() {
                    obj.remove("think");
                }
                self.request_json("POST", "/api/chat", Some(&payload))
                    .await?
            }
        };
        let wall_ms = clock.monotonic_nanos().saturating_sub(t0_ns) as f64 / 1_000_000.0;

        let content = resp
            .get("message")
            .and_then(|m| m.get("content"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_string();

        let prompt_tokens = resp
            .get("prompt_eval_count")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let prompt_ns = resp
            .get("prompt_eval_duration")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let eval_tokens = resp.get("eval_count").and_then(Value::as_u64).unwrap_or(0);
        let eval_ns = resp
            .get("eval_duration")
            .and_then(Value::as_u64)
            .unwrap_or(0);

        let prompt_eval_ms = prompt_ns as f64 / 1_000_000.0;
        let eval_ms = eval_ns as f64 / 1_000_000.0;
        let prompt_tok_per_sec = if prompt_ns > 0 {
            (prompt_tokens as f64) / (prompt_ns as f64 / 1_000_000_000.0)
        } else {
            0.0
        };
        let eval_tok_per_sec = if eval_ns > 0 {
            (eval_tokens as f64) / (eval_ns as f64 / 1_000_000_000.0)
        } else {
            0.0
        };

        Ok(GenerationMetrics {
            model: model.to_string(),
            response: content,
            prompt_tokens,
            prompt_eval_ms,
            prompt_tok_per_sec,
            eval_tokens,
            eval_ms,
            eval_tok_per_sec,
            wall_ms,
        })
    }
}

async fn read_chunked_body<R: AsyncBufReadExt + Unpin>(reader: &mut R) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    loop {
        let mut size_line = String::new();
        let n = reader.read_line(&mut size_line).await?;
        if n == 0 {
            break;
        }
        let clean = size_line.trim().split(';').next().unwrap_or("").trim();
        if clean.is_empty() {
            continue;
        }
        let chunk_len = usize::from_str_radix(clean, 16)
            .with_context(|| format!("Ungültige Chunk-Länge: {clean}"))?;
        if chunk_len == 0 {
            let mut trailer = String::new();
            let _ = reader.read_line(&mut trailer).await?;
            break;
        }
        let mut chunk = vec![0u8; chunk_len];
        reader.read_exact(&mut chunk).await?;
        out.extend_from_slice(&chunk);
        let mut crlf = [0u8; 2];
        reader.read_exact(&mut crlf).await?;
    }
    Ok(out)
}

/// Bekannte Standarddimensionen gängiger lokaler Ollama-Embedding-Modelle.
pub fn known_embedding_dim(model: &str) -> usize {
    let base = model
        .split(':')
        .next()
        .unwrap_or(model)
        .to_ascii_lowercase();
    match base.as_str() {
        "nomic-embed-text" | "embeddinggemma" => 768,
        "qwen3-embedding" => 1024,
        "mxbai-embed-large" | "bge-m3" | "snowflake-arctic-embed" => 1024,
        "all-minilm" => 384,
        _ => 768,
    }
}

/// Implementierung von [`contextra_ports::EmbeddingProvider`] über lokales Ollama.
#[derive(Debug, Clone)]
pub struct LocalOllamaEmbedder {
    client: LocalOllamaClient,
    model: String,
    dimension: usize,
}

impl LocalOllamaEmbedder {
    pub fn new(client: LocalOllamaClient, model: impl Into<String>, dimension: usize) -> Self {
        Self {
            client,
            model: model.into(),
            dimension,
        }
    }

    pub fn model(&self) -> &str {
        &self.model
    }
}

impl EmbeddingProvider for LocalOllamaEmbedder {
    fn provider_name(&self) -> &str {
        "ollama-local-vulkan"
    }

    fn embedding_dim(&self) -> usize {
        self.dimension
    }

    fn embed<'a>(
        &'a self,
        text: &'a str,
    ) -> BoxFuture<'a, std::result::Result<Vec<f32>, EmbeddingError>> {
        Box::pin(async move {
            let batch = self
                .client
                .embed_texts(&self.model, &[text])
                .await
                .map_err(|e| EmbeddingError::ComputationFailed(e.to_string()))?;
            let first = batch.into_iter().next().ok_or_else(|| {
                EmbeddingError::ComputationFailed("Leere Embedding-Antwort".into())
            })?;
            if first.len() != self.dimension {
                return Err(EmbeddingError::ComputationFailed(format!(
                    "Dimensionskonflikt für '{}': erwartet {}, erhalten {}",
                    self.model,
                    self.dimension,
                    first.len()
                )));
            }
            Ok(first)
        })
    }

    fn embed_batch<'a>(
        &'a self,
        texts: &'a [&'a str],
    ) -> BoxFuture<'a, std::result::Result<Vec<Vec<f32>>, EmbeddingError>> {
        Box::pin(async move {
            let vecs = self
                .client
                .embed_texts(&self.model, texts)
                .await
                .map_err(|e| EmbeddingError::ComputationFailed(e.to_string()))?;
            for v in &vecs {
                if v.len() != self.dimension {
                    return Err(EmbeddingError::ComputationFailed(format!(
                        "Dimensionskonflikt im Batch für '{}': erwartet {}, erhalten {}",
                        self.model,
                        self.dimension,
                        v.len()
                    )));
                }
            }
            Ok(vecs)
        })
    }
}

/// Implementierung von [`contextra_ports::LlmTextGenerator`] & [`QueryRewriter`].
#[derive(Debug, Clone)]
pub struct LocalOllamaGenerator {
    client: LocalOllamaClient,
    model: String,
    max_tokens: u32,
    temperature: f32,
}

impl LocalOllamaGenerator {
    pub fn new(client: LocalOllamaClient, model: impl Into<String>) -> Self {
        Self {
            client,
            model: model.into(),
            max_tokens: 512,
            temperature: 0.1,
        }
    }

    pub fn with_max_tokens(mut self, max_tokens: u32) -> Self {
        self.max_tokens = max_tokens;
        self
    }
}

#[allow(clippy::disallowed_methods)]
fn read_ollama_env_url() -> Option<String> {
    // P28-Randadapter: Einzige autorisierte Auslesestelle für CLI-Umgebungsvariable.
    std::env::var("CONTEXTRA_OLLAMA_URL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

impl LlmTextGenerator for LocalOllamaGenerator {
    fn generate<'a>(&'a self, prompt: &'a str) -> BoxFuture<'a, contextra_types::Result<String>> {
        Box::pin(async move {
            let res = self
                .client
                .chat_with_metrics(
                    &self.model,
                    None,
                    prompt,
                    self.max_tokens,
                    self.temperature,
                    false,
                )
                .await
                .map_err(|e| ContextraError::Internal(e.to_string().into()))?;
            Ok(res.response)
        })
    }
}

/// Erzeugt Teilanfragen für das mehrstufige Retrieval. Lokal, weil die LLM-Ports
/// aus `contextra-ports` entfernt wurden und nur dieses Werkzeug den Trait nutzt.
pub trait QueryRewriter: Send + Sync {
    /// Liefert alternative Suchanfragen zur Ursprungsfrage und den bisherigen Treffern.
    fn rewrite<'a>(
        &'a self,
        original_query: &'a str,
        current_results: &'a [ScoredEntry],
    ) -> BoxFuture<'a, contextra_types::Result<Vec<String>>>;
}

impl QueryRewriter for LocalOllamaGenerator {
    fn rewrite<'a>(
        &'a self,
        original_query: &'a str,
        current_results: &'a [ScoredEntry],
    ) -> BoxFuture<'a, contextra_types::Result<Vec<String>>> {
        Box::pin(async move {
            let ctx_preview = current_results
                .iter()
                .take(3)
                .map(|e| e.id.as_str())
                .collect::<Vec<_>>()
                .join("\n---\n");
            let prompt = format!(
                "Erzeuge genau 2 präzise technische Suchanfragen (eine pro Zeile, ohne Nummerierung, ohne Aufzählungszeichen) für die hybride Code- und Spezifikationssuche in Contextra.\nUrsprungsfrage: {original_query}\nBisherige Treffer:\n{ctx_preview}"
            );
            let res = self
                .client
                .chat_with_metrics(&self.model, None, &prompt, 96, 0.0, false)
                .await
                .map_err(|e| ContextraError::Internal(e.to_string().into()))?;
            let mut queries: Vec<String> = res
                .response
                .lines()
                .map(|l| {
                    l.trim()
                        .trim_start_matches(['-', '*', '1', '2', '3', '.', ')', ' '])
                        .trim()
                        .to_string()
                })
                .filter(|l| l.len() >= 3)
                .take(3)
                .collect();
            if queries.is_empty() {
                queries.push(original_query.to_string());
            }
            Ok(queries)
        })
    }
}
