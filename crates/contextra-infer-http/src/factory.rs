//! Provider-Fabrik `ProviderConfig → EmbeddingProvider` (`D-138`, `D-48`).
//!
//! Einziger Ort, an dem aus Konfiguration ein Embedding-Provider entsteht.
//! Die Fabrik verbindet nie stillschweigend mit entfernten Hosts (`D-125`):
//! ohne `allow_remote_endpoint` sind nur Loopback-Adressen erlaubt.

use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

use contextra_ports::EmbeddingProvider;

use crate::client::{
    redact_endpoint, Dialect, EgressAuditSink, EndpointPolicy, OllamaClient, OllamaConfig,
    DEFAULT_BASE_URL, DEFAULT_EMBED_MODEL,
};
use crate::embedding::OllamaEmbedder;
use crate::error::OllamaError;

/// Basis-URL eines OpenAI-kompatiblen Servers ohne Angabe (llama.cpp, LM Studio …).
pub const DEFAULT_OPENAI_BASE_URL: &str = "http://127.0.0.1:8080/v1";

/// Art des Providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderKind {
    /// Ollama (`/api/embed`).
    Ollama,
    /// OpenAI-kompatibel (`/v1/embeddings`).
    OpenAi,
    /// Kein Provider: nur Volltextsuche (degradiert).
    None,
}

impl FromStr for ProviderKind {
    type Err = FactoryError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "ollama" => Ok(Self::Ollama),
            "openai" => Ok(Self::OpenAi),
            "none" | "" => Ok(Self::None),
            other => Err(FactoryError::UnknownProvider(other.to_string())),
        }
    }
}

/// Konfiguration der Fabrik. `Debug` zeigt die Basis-URL nur als Schema, Host und Port.
#[derive(Clone, PartialEq, Eq)]
pub struct ProviderConfig {
    /// Art des Providers.
    pub kind: ProviderKind,
    /// Basis-URL; `None` = Standard des Dialekts.
    pub base_url: Option<String>,
    /// Modellname; `None` = Standardmodell.
    pub model: Option<String>,
    /// Entfernte (Nicht-Loopback-)Endpunkte zulassen (`D-125`).
    pub allow_remote_endpoint: bool,
    /// Zeitlimit je HTTP-Anfrage.
    pub request_timeout: Duration,
    /// Versuche bei vorübergehenden Fehlern (Backoff mit Jitter im Client; der Client
    /// deckelt auf [`crate::client::MAX_RETRIES`]).
    pub max_retries: u32,
}

impl std::fmt::Debug for ProviderConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProviderConfig")
            .field("kind", &self.kind)
            .field("base_url", &self.base_url.as_deref().map(redact_endpoint))
            .field("model", &self.model)
            .field("allow_remote_endpoint", &self.allow_remote_endpoint)
            .field("request_timeout", &self.request_timeout)
            .field("max_retries", &self.max_retries)
            .finish()
    }
}

impl ProviderConfig {
    /// Standardwerte nach `D-48`: 10 s je Anfrage, zwei Wiederholungen.
    #[must_use]
    pub fn new(kind: ProviderKind) -> Self {
        Self {
            kind,
            base_url: None,
            model: None,
            allow_remote_endpoint: false,
            request_timeout: Duration::from_secs(10),
            max_retries: 2,
        }
    }

    /// Liest die Umgebung (Vertrag `tests/e2e/README.md`).
    ///
    /// Reihenfolge: `CONTEXTRA_EMBEDDER` vor `CONTEXTRA_EMBEDDING_PROVIDER`; dazu
    /// `CONTEXTRA_EMBEDDING_BASE_URL`, `CONTEXTRA_EMBEDDING_MODEL`,
    /// `CONTEXTRA_ALLOW_REMOTE_ENDPOINT` (`1`/`true`). Der Aufrufer übergibt die
    /// Umgebung als Abbild; die Fabrik liest selbst keine Variablen.
    ///
    /// # Errors
    /// [`FactoryError::UnknownProvider`] bei unbekanntem Namen.
    pub fn from_env(env: &BTreeMap<String, String>) -> Result<Self, FactoryError> {
        let var = |name: &str| {
            env.get(name)
                .map(|v| v.trim())
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        };
        let kind = match var("CONTEXTRA_EMBEDDER").or_else(|| var("CONTEXTRA_EMBEDDING_PROVIDER")) {
            Some(name) => name.parse()?,
            None => ProviderKind::None,
        };
        Ok(Self {
            base_url: var("CONTEXTRA_EMBEDDING_BASE_URL"),
            model: var("CONTEXTRA_EMBEDDING_MODEL"),
            allow_remote_endpoint: matches!(
                var("CONTEXTRA_ALLOW_REMOTE_ENDPOINT").as_deref(),
                Some("1" | "true" | "yes")
            ),
            ..Self::new(kind)
        })
    }
}

/// Fehler der Fabrik, klassifiziert nach Wiederholbarkeit.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FactoryError {
    /// Unbekannter Providername.
    #[error("Unbekannter Embedding-Provider '{0}' (erlaubt: ollama, openai, none)")]
    UnknownProvider(String),
    /// Endpunkt ist nicht erlaubt (entfernt ohne Freigabe, ungültige URL).
    #[error("Embedding-Endpunkt nicht erlaubt: {0}")]
    EgressDenied(String),
    /// Provider nicht erreichbar oder überlastet; ein späterer Versuch kann gelingen.
    #[error("Embedding-Provider nicht erreichbar: {0}")]
    Unreachable(String),
    /// Provider antwortet, aber unbrauchbar (Modell fehlt, Nullvektor, Format).
    #[error("Embedding-Provider liefert unbrauchbare Antwort: {0}")]
    InvalidProbe(String),
}

impl FactoryError {
    /// `true`, wenn ein späterer Versuch gelingen kann (Netz, Zeitlimit, 5xx).
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        matches!(self, Self::Unreachable(_))
    }
}

impl From<OllamaError> for FactoryError {
    fn from(err: OllamaError) -> Self {
        match err {
            OllamaError::EgressViolation(m) => Self::EgressDenied(m),
            OllamaError::Network(m) | OllamaError::Timeout(m) | OllamaError::Server(m) => {
                Self::Unreachable(m)
            }
            OllamaError::CircuitBreakerOpen => Self::Unreachable("Circuit-Breaker offen".into()),
            OllamaError::InvalidInput(m)
            | OllamaError::ModelNotFound(m)
            | OllamaError::Deserialization(m)
            | OllamaError::Internal(m) => Self::InvalidProbe(m),
        }
    }
}

/// Fingerabdruck des Providers (`D-138`): BLAKE3 über Dialekt, Modell, Dimension, Normalisierung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderFingerprint {
    /// `ollama` oder `openai`.
    pub provider: &'static str,
    /// Modellname.
    pub model: String,
    /// Vektordimension aus dem Probe-Aufruf.
    pub dim: usize,
    /// Ob Vektoren normalisiert werden.
    pub normalize: bool,
    /// BLAKE3-Digest über die vier Felder.
    pub digest: [u8; 32],
}

impl ProviderFingerprint {
    fn new(provider: &'static str, model: String, dim: usize, normalize: bool) -> Self {
        let mut hasher = blake3::Hasher::new();
        // Längenpräfixe verhindern Mehrdeutigkeit zwischen Feldgrenzen.
        for field in [provider.as_bytes(), model.as_bytes()] {
            hasher.update(&(field.len() as u64).to_le_bytes());
            hasher.update(field);
        }
        hasher.update(&(dim as u64).to_le_bytes());
        hasher.update(&[u8::from(normalize)]);
        Self {
            provider,
            model,
            dim,
            normalize,
            digest: *hasher.finalize().as_bytes(),
        }
    }
}

/// Fertig gebauter, per Probe geprüfter Provider.
#[derive(Clone)]
pub struct BuiltProvider {
    /// Der Provider hinter dem Port.
    pub embedder: Arc<dyn EmbeddingProvider>,
    /// Fingerabdruck für die Prüfung gegen gespeicherte Collections.
    pub fingerprint: ProviderFingerprint,
}

impl std::fmt::Debug for BuiltProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BuiltProvider")
            .field("fingerprint", &self.fingerprint)
            .finish_non_exhaustive()
    }
}

/// Protokolliert entfernte Zugriffe über `tracing` (nur Host-URL, nie Inhalte; `D-125`).
#[derive(Debug)]
struct TracingAuditSink;

impl EgressAuditSink for TracingAuditSink {
    fn audit_egress(&self, endpoint: &str, allowed: bool, reason: &str) {
        tracing::warn!(
            endpoint,
            allowed,
            reason,
            "Embedding-Egress zu entferntem Host"
        );
    }
}

fn host_of(url: &str) -> Result<String, FactoryError> {
    // Ohne die URL selbst: Sie kann Zugangsdaten enthalten.
    let denied = |why: String| FactoryError::EgressDenied(format!("ungültige URL: {why}"));
    let parsed = reqwest::Url::parse(url).map_err(|e| denied(e.to_string()))?;
    let host = parsed
        .host_str()
        .ok_or_else(|| denied("kein Host".into()))?
        .to_ascii_lowercase();
    Ok(match parsed.port_or_known_default() {
        Some(port) => format!("{host}:{port}"),
        None => host,
    })
}

/// Baut den Provider und bestimmt die Dimension per Probe-Aufruf.
///
/// `Ok(None)` für [`ProviderKind::None`]: Aufrufer arbeiten dann degradiert
/// (nur BM25, `degraded: ["vector"]`).
///
/// # Errors
/// Siehe [`FactoryError`]; `is_retryable` trennt vorübergehende von dauerhaften Fehlern.
pub async fn build(config: &ProviderConfig) -> Result<Option<BuiltProvider>, FactoryError> {
    let (dialect, provider, default_url) = match config.kind {
        ProviderKind::None => return Ok(None),
        ProviderKind::Ollama => (Dialect::Ollama, "ollama", DEFAULT_BASE_URL),
        ProviderKind::OpenAi => (Dialect::OpenAi, "openai", DEFAULT_OPENAI_BASE_URL),
    };
    let base_url = config
        .base_url
        .clone()
        .unwrap_or_else(|| default_url.to_string());
    let model = config
        .model
        .clone()
        .unwrap_or_else(|| DEFAULT_EMBED_MODEL.to_string());

    let mut policy = EndpointPolicy::loopback_only();
    if config.allow_remote_endpoint {
        let host = host_of(&base_url)?;
        policy.allow_remote = true;
        policy.allowed_remote_hosts.push(host);
    }
    let client_config = OllamaConfig {
        base_url,
        model: model.clone(),
        dialect,
        request_timeout: config.request_timeout,
        read_timeout: config.request_timeout,
        max_retries: config.max_retries,
        policy,
        ..OllamaConfig::default()
    };
    let mut client = OllamaClient::with_config(client_config);
    if config.allow_remote_endpoint {
        client = client.with_audit_sink(Arc::new(TracingAuditSink));
    }

    let probe = client.embed(&model, "contextra startup probe").await?;
    if probe.is_empty() || !probe.iter().all(|x| x.is_finite()) || probe.iter().all(|x| *x == 0.0) {
        return Err(FactoryError::InvalidProbe(
            "Probe-Vektor ist leer, null oder nicht endlich".into(),
        ));
    }
    let dim = probe.len();
    let embedder = OllamaEmbedder::from_client(client, model.clone()).with_expected_dimension(dim);
    Ok(Some(BuiltProvider {
        embedder: Arc::new(embedder),
        fingerprint: ProviderFingerprint::new(provider, model, dim, false),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_fields_are_length_prefixed() {
        let a = ProviderFingerprint::new("ollama", "ab".into(), 3, false);
        let b = ProviderFingerprint::new("ollama", "ab".into(), 4, false);
        let c = ProviderFingerprint::new("ollama", "ab".into(), 3, true);
        assert_ne!(a.digest, b.digest);
        assert_ne!(a.digest, c.digest);
        // Modellwechsel bei gleicher Dimension: Nur der Name verrät ihn.
        let d = ProviderFingerprint::new("ollama", "ac".into(), 3, false);
        assert_ne!(a.digest, d.digest);
        assert_eq!(a, ProviderFingerprint::new("ollama", "ab".into(), 3, false));
    }

    #[test]
    fn retryable_classification() {
        assert!(FactoryError::from(OllamaError::Timeout(String::new())).is_retryable());
        assert!(FactoryError::from(OllamaError::Server(String::new())).is_retryable());
        assert!(!FactoryError::from(OllamaError::ModelNotFound(String::new())).is_retryable());
        assert!(!FactoryError::from(OllamaError::EgressViolation(String::new())).is_retryable());
    }
}
