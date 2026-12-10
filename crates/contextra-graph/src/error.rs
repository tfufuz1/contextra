//! Error taxonomy and Result types for `contextra-graph` (Klasse A, B4).

use thiserror::Error;

/// Crate-level Result type.
pub type Result<T, E = GraphError> = std::result::Result<T, E>;

/// Canonical error taxonomy for `contextra-graph`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum GraphError {
    /// Invalid input parameter or argument.
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    /// Requested node, edge, or hyperedge not found.
    #[error("Not found: {0}")]
    NotFound(String),

    /// Graph mutation conflict or policy violation.
    #[error("Policy violation: {0}")]
    PolicyViolation(String),

    /// Serialization or deserialization failure.
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// Storage or persistence I/O failure.
    #[error("Storage error: {0}")]
    Storage(String),

    /// Resource budget exhausted (e.g. node traversal limit or memory).
    #[error("Budget exhausted: {0}")]
    BudgetExhausted(String),

    /// Internal unexpected error.
    #[error("Internal graph error: {0}")]
    Internal(String),
}
