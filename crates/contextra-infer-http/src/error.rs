//! Lokaler Fehlertyp und Traits für `contextra-infer-http` (B4- und B3-Konformität).

use thiserror::Error;

/// Fehlerzustände von `contextra-infer-http`.
#[derive(Debug, Error, Clone, PartialEq)]
#[non_exhaustive]
pub enum OllamaError {
    /// Ungültige Eingabedaten oder Konfiguration.
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// Das angeforderte Modell existiert nicht auf dem Server.
    #[error("model not found: {0}")]
    ModelNotFound(String),

    /// Netzwerk- oder Verbindungsfehler.
    #[error("network error: {0}")]
    Network(String),

    /// Zeitüberschreitung bei der Anfrage.
    #[error("timeout: {0}")]
    Timeout(String),

    /// HTTP-Serverfehler (z.B. 5xx).
    #[error("server error: {0}")]
    Server(String),

    /// Deserialisierungs- oder Parsingfehler.
    #[error("deserialization error: {0}")]
    Deserialization(String),

    /// Verstoß gegen die Egress-Richtlinie.
    #[error("egress policy violation: {0}")]
    EgressViolation(String),

    /// Circuit-Breaker ist geöffnet; Anfragen werden fail-closed abgewiesen.
    #[error("circuit breaker open: requests throttled")]
    CircuitBreakerOpen,

    /// Interner oder nicht näher spezifizierter Fehler.
    #[error("internal error: {0}")]
    Internal(String),
}

/// Standard-Result-Typ für `contextra-infer-http`.
pub type Result<T> = core::result::Result<T, OllamaError>;

#[cfg(feature = "ports-compat")]
impl From<OllamaError> for contextra_types::ContextraError {
    fn from(err: OllamaError) -> Self {
        match err {
            OllamaError::InvalidInput(msg) => {
                contextra_types::ContextraError::InvalidInput(msg.into())
            }
            OllamaError::ModelNotFound(msg) => {
                contextra_types::ContextraError::NotFound(msg.into())
            }
            OllamaError::Network(msg) => contextra_types::ContextraError::Io(std::io::Error::new(
                std::io::ErrorKind::ConnectionRefused,
                msg,
            )),
            OllamaError::Timeout(msg) => contextra_types::ContextraError::Io(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                msg,
            )),
            OllamaError::Server(msg) => contextra_types::ContextraError::Storage(msg.into()),
            OllamaError::Deserialization(msg) => {
                contextra_types::ContextraError::Internal(msg.into())
            }
            OllamaError::EgressViolation(msg) => {
                contextra_types::ContextraError::PolicyViolation(msg.into())
            }
            OllamaError::CircuitBreakerOpen => {
                contextra_types::ContextraError::Internal("circuit breaker open".to_string().into())
            }
            OllamaError::Internal(msg) => contextra_types::ContextraError::Internal(msg.into()),
        }
    }
}

#[cfg(feature = "ports-compat")]
impl From<contextra_types::ContextraError> for OllamaError {
    fn from(err: contextra_types::ContextraError) -> Self {
        match err {
            contextra_types::ContextraError::InvalidInput(msg) => {
                OllamaError::InvalidInput(msg.into())
            }
            contextra_types::ContextraError::NotFound(msg) => {
                OllamaError::ModelNotFound(msg.into())
            }
            contextra_types::ContextraError::PolicyViolation(msg) => {
                OllamaError::EgressViolation(msg.into())
            }
            contextra_types::ContextraError::Io(io_err) => {
                if io_err.kind() == std::io::ErrorKind::TimedOut {
                    OllamaError::Timeout(io_err.to_string())
                } else {
                    OllamaError::Network(io_err.to_string())
                }
            }
            contextra_types::ContextraError::Storage(msg) => OllamaError::Server(msg.into()),
            contextra_types::ContextraError::Internal(msg) => OllamaError::Internal(msg.into()),
            other => OllamaError::Internal(other.to_string()),
        }
    }
}

#[cfg(feature = "ports-compat")]
impl From<OllamaError> for contextra_ports::EmbeddingError {
    /// Vorübergehende Ausfälle (Netz, Timeout, 5xx, offener Breaker) und fehlende Modelle
    /// sind `Unavailable`: Die Engine darf später nachholen (B-09). Alles andere ist ein
    /// endgültiger Fehler dieser Anfrage.
    fn from(err: OllamaError) -> Self {
        match err {
            OllamaError::ModelNotFound(msg)
            | OllamaError::InvalidInput(msg)
            | OllamaError::Network(msg)
            | OllamaError::Timeout(msg)
            | OllamaError::Server(msg) => contextra_ports::EmbeddingError::Unavailable(msg),
            OllamaError::CircuitBreakerOpen => {
                contextra_ports::EmbeddingError::Unavailable(err.to_string())
            }
            other => contextra_ports::EmbeddingError::ComputationFailed(other.to_string()),
        }
    }
}
