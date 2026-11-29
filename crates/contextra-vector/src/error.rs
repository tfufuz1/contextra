//! Fehlermodell von `contextra-vector`.
//!
//! `VectorError` ist der einzige Fehlertyp des Kerns. Die Abbildung auf
//! `contextra_types::ContextraError` liegt ausschließlich in `crate::compat`
//! (Feature `ports-compat`), damit der Kern ohne Workspace-Crates baut (INV-VEC-AUTARK-1).

use crate::types::DocId;
use thiserror::Error;

/// Fehlerzustände von `contextra-vector`.
#[derive(Debug, Error, PartialEq, Clone)]
#[non_exhaustive]
pub enum VectorError {
    /// Ungültige Eingabe oder Konfiguration.
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// Inkonsistenz oder Fehlerzustand der Indexstruktur.
    #[error("index error: {0}")]
    Index(String),

    /// Dimensionsabweichung bei Einfügen oder Suche.
    #[error("dimension mismatch: expected {expected}, got {actual}")]
    DimensionMismatch {
        /// Erwartete Vektordimension.
        expected: usize,
        /// Tatsächlich übergebene Dimension.
        actual: usize,
    },

    /// Degradierte HNSW-Konnektivität erkannt.
    #[error("HNSW connectivity degraded: deleted ratio {deleted_ratio:.4}")]
    ConnectivityDegraded {
        /// Anteil gelöschter Knoten am Gesamtbestand.
        deleted_ratio: f64,
    },

    /// Graph-Reparatur bei Knotenlöschung fehlgeschlagen.
    #[error("graph repair failed: {0}")]
    GraphRepairFailed(String),

    /// Knoten zu einem Dokument existiert nicht.
    #[error("node not found for doc {0:?}")]
    NodeNotFound(DocId),

    /// Konflikt mit dem Zustand des Index (z. B. laufender Rebuild).
    #[error("conflict: {0}")]
    Conflict(String),

    /// Fehler bei Sperr- oder Nebenläufigkeitsoperationen.
    #[error("concurrency error: {0}")]
    Concurrency(String),

    /// E/A- oder Speicherfehler.
    #[error("io error: {0}")]
    Io(String),

    /// Angefragte Entität existiert nicht.
    #[error("not found: {0}")]
    NotFound(String),

    /// Ein konfiguriertes Ressourcenlimit wurde überschritten.
    #[error("limit exceeded: {0}")]
    Limit(String),

    /// Vom Indexmodul nicht unterstützte Fähigkeit.
    #[error("unsupported capability: {0}")]
    Unsupported(String),
}

/// Standard-Ergebnistyp von `contextra-vector`.
pub type Result<T> = std::result::Result<T, VectorError>;

impl From<std::io::Error> for VectorError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err.to_string())
    }
}
