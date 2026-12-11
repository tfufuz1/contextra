//! # Modul: provider
//!
//! **Zweck:** Embedding-Provider der Instanz (`D-138`, `D-141`).
//!
//! Die Fassade ist der einzige Kompositionsweg für `cli` und `mcp` (I-FAS-1): Sie ruft
//! die Provider-Fabrik aus `contextra-infer-http` auf und reicht das Ergebnis als
//! [`ProviderStatus`] heraus. Nutzer sehen weder `reqwest` noch Client-Typen.

use std::sync::Arc;

use contextra_ports::EmbeddingProvider;

#[cfg(feature = "http-embeddings")]
pub use contextra_infer_http::factory::{FactoryError, ProviderConfig, ProviderKind};

/// Zustand des Embedding-Providers nach dem Öffnen.
#[derive(Clone)]
pub enum ProviderStatus {
    /// Kein Provider konfiguriert: nur Volltextsuche (`degraded: ["vector"]`).
    Disabled,
    /// Provider per Probe-Aufruf geprüft.
    Ready {
        /// Der Provider hinter dem Port.
        embedder: Arc<dyn EmbeddingProvider>,
        /// Fingerprint nach `D-138` (BLAKE3 über Anbieter, Modell, Dimension,
        /// Normalisierung); wird beim Anlegen einer Collection gebunden.
        fingerprint: Vec<u8>,
        /// Vektordimension aus dem Probe-Aufruf.
        dim: usize,
    },
    /// Provider konfiguriert, beim Öffnen aber vorübergehend nicht erreichbar.
    ///
    /// Die Instanz arbeitet degradiert wie bei [`ProviderStatus::Disabled`]; der
    /// Aufrufer entscheidet, ob er das meldet oder später neu öffnet.
    Unreachable(String),
}

impl ProviderStatus {
    /// Provider und Fingerprint, falls bereit.
    pub fn ready(&self) -> Option<(&Arc<dyn EmbeddingProvider>, &[u8])> {
        match self {
            Self::Ready {
                embedder,
                fingerprint,
                ..
            } => Some((embedder, fingerprint)),
            Self::Disabled | Self::Unreachable(_) => None,
        }
    }
}

impl std::fmt::Debug for ProviderStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Disabled => f.write_str("Disabled"),
            Self::Ready { dim, .. } => f
                .debug_struct("Ready")
                .field("dim", dim)
                .finish_non_exhaustive(),
            Self::Unreachable(why) => f.debug_tuple("Unreachable").field(why).finish(),
        }
    }
}

/// Baut den Provider über die Fabrik.
///
/// Vorübergehende Fehler (`is_retryable`) ergeben [`ProviderStatus::Unreachable`];
/// Konfigurationsfehler (unbekannter Provider, Egress verboten, unbrauchbare Probe)
/// brechen das Öffnen mit Klasse `Input` ab (PLAN §7).
#[cfg(feature = "http-embeddings")]
pub(crate) async fn connect(
    config: Option<&ProviderConfig>,
) -> Result<ProviderStatus, contextra_types::ContextraError> {
    let Some(config) = config else {
        return Ok(ProviderStatus::Disabled);
    };
    match contextra_infer_http::factory::build(config).await {
        Ok(None) => Ok(ProviderStatus::Disabled),
        Ok(Some(built)) => Ok(ProviderStatus::Ready {
            embedder: built.embedder,
            fingerprint: built.fingerprint.digest.to_vec(),
            dim: built.fingerprint.dim,
        }),
        Err(e) if e.is_retryable() => Ok(ProviderStatus::Unreachable(e.to_string())),
        Err(e) => Err(contextra_types::ContextraError::InvalidInput(
            e.to_string().into(),
        )),
    }
}
