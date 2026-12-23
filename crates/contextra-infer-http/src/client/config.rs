#[cfg(feature = "client")]
use super::policy::EndpointPolicy;
#[cfg(not(feature = "client"))]
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EndpointPolicy {
    pub allow_remote: bool,
}
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Standard Ollama base URL
pub const DEFAULT_BASE_URL: &str = "http://localhost:11434";
/// Standard embedding model for SME usage (multilingual support for German)
pub const DEFAULT_EMBED_MODEL: &str = "nomic-embed-text";
/// Default maximum retry attempts for transient errors
pub const MAX_RETRIES: u32 = 3;
/// Maximum allowed batch size for batch operations to prevent request timeouts and memory exhaustion.
pub const MAX_BATCH_SIZE: usize = 512;
/// Maximum allowed text length in bytes (10 MB) to prevent OOM or DoS
pub const MAX_TEXT_BYTES: usize = 10_000_000;
/// Default maximum response size limit in bytes (10 MB)
pub const DEFAULT_MAX_RESPONSE_BYTES: usize = 10_000_000;

/// Wire-Dialekt des Embedding-Endpunkts (`D-48`).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Dialect {
    /// Ollama: `/api/embed`, `/api/embeddings`, `/api/tags`.
    #[default]
    Ollama,
    /// OpenAI-kompatibel: `/v1/embeddings`, `/v1/models`.
    OpenAi,
}

/// Configuration options for the Ollama HTTP client.
///
/// `Debug` zeigt die Basis-URL nur als Schema, Host und Port.
#[derive(Clone, Serialize, Deserialize)]
pub struct OllamaConfig {
    /// Base URL for the Ollama instance (default: `http://localhost:11434`)
    pub base_url: String,
    /// Model name for embedding generation (default: `nomic-embed-text`)
    pub model: String,
    /// Timeout for individual HTTP requests (default: 30 seconds)
    pub request_timeout: Duration,
    /// Timeout for establishing TCP connection (default: 5 seconds)
    pub connect_timeout: Duration,
    /// Timeout for reading HTTP responses (default: 30 seconds)
    pub read_timeout: Duration,
    /// Maximum allowed HTTP response body size in bytes (default: 10 MB)
    pub max_response_bytes: usize,
    /// Gesamtversuche bei vorübergehenden Fehlern (Standard und Obergrenze: [`MAX_RETRIES`])
    pub max_retries: u32,
    /// Endpoint policy enforcing loopback and remote allowlists
    pub policy: EndpointPolicy,
    /// Consecutive failure count threshold to trip circuit breaker (default: 5)
    pub failure_threshold: u32,
    /// Time period circuit breaker remains OPEN before resetting (default: 30 seconds)
    pub circuit_reset_timeout: Duration,
    /// Wire-Dialekt der Embedding-Aufrufe (default: Ollama)
    #[serde(default)]
    pub dialect: Dialect,
}

impl std::fmt::Debug for OllamaConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        #[cfg(feature = "client")]
        let base_url = super::policy::redact_endpoint(&self.base_url);
        // Ohne HTTP-Stack fehlt der URL-Parser.
        #[cfg(not(feature = "client"))]
        let base_url = "<redacted>";
        f.debug_struct("OllamaConfig")
            .field("base_url", &base_url)
            .field("model", &self.model)
            .field("request_timeout", &self.request_timeout)
            .field("connect_timeout", &self.connect_timeout)
            .field("read_timeout", &self.read_timeout)
            .field("max_response_bytes", &self.max_response_bytes)
            .field("max_retries", &self.max_retries)
            .field("policy", &self.policy)
            .field("failure_threshold", &self.failure_threshold)
            .field("circuit_reset_timeout", &self.circuit_reset_timeout)
            .field("dialect", &self.dialect)
            .finish()
    }
}

impl Default for OllamaConfig {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_BASE_URL.to_string(),
            model: DEFAULT_EMBED_MODEL.to_string(),
            request_timeout: Duration::from_secs(30),
            connect_timeout: Duration::from_secs(5),
            read_timeout: Duration::from_secs(30),
            max_response_bytes: DEFAULT_MAX_RESPONSE_BYTES,
            max_retries: MAX_RETRIES,
            policy: EndpointPolicy::default(),
            failure_threshold: 5,
            circuit_reset_timeout: Duration::from_secs(30),
            dialect: Dialect::default(),
        }
    }
}
