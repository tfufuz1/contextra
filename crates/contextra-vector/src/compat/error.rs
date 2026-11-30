#![allow(deprecated)]
//! Abbildung zwischen `VectorError` und `contextra_types::ContextraError`.

use crate::error::VectorError;

impl From<VectorError> for contextra_types::ContextraError {
    fn from(err: VectorError) -> Self {
        match err {
            VectorError::Format(error) => {
                contextra_types::ContextraError::invalid_input(format!("format: {error}"))
            }
            VectorError::Corrupt {
                section,
                offset,
                kind,
            } => contextra_types::ContextraError::Index(format!(
                "corrupt: {section} @{offset}: {kind}"
            )),
            VectorError::DurabilityPoisoned => contextra_types::ContextraError::Index(
                "vector durability poisoned; reload the index before saving".to_string(),
            ),
            VectorError::Poisoned => {
                contextra_types::ContextraError::Index("vector index needs repair".to_string())
            }
            VectorError::InvalidInput(msg) => contextra_types::ContextraError::invalid_input(msg),
            VectorError::Index(msg) => contextra_types::ContextraError::Index(msg),
            VectorError::DimensionMismatch { expected, actual } => {
                contextra_types::ContextraError::invalid_input(format!(
                    "dimension mismatch: expected {expected}, got {actual}"
                ))
            }
            VectorError::ConnectivityDegraded { deleted_ratio } => {
                contextra_types::ContextraError::HnswConnectivityDegraded { deleted_ratio }
            }
            VectorError::GraphRepairFailed(msg) => {
                let _ = msg;
                contextra_types::ContextraError::GraphRepairFailed(
                    contextra_types::HnswDeletionError::VerificationFailed {
                        remaining_pointers: 1,
                    },
                )
            }
            VectorError::NodeNotFound(doc) => match contextra_types::DocId::try_from(doc) {
                Ok(doc) => contextra_types::ContextraError::GraphRepairFailed(
                    contextra_types::HnswDeletionError::NodeNotFound(doc),
                ),
                Err(error) => contextra_types::ContextraError::invalid_input(error.to_string()),
            },
            VectorError::Conflict(msg) => contextra_types::ContextraError::Conflict(msg),
            VectorError::Concurrency(msg) => contextra_types::ContextraError::Index(msg),
            VectorError::Io(msg) => contextra_types::ContextraError::Io(std::io::Error::other(msg)),
            VectorError::NotFound(msg) => contextra_types::ContextraError::NotFound(msg),
            VectorError::Limit(msg) => contextra_types::ContextraError::invalid_input(msg),
            VectorError::Unsupported(msg) => {
                contextra_types::ContextraError::capability_unsupported("vector", msg)
            }
            VectorError::DirSyncUnavailable(msg) => {
                contextra_types::ContextraError::capability_unsupported("dir_sync", msg)
            }
        }
    }
}

impl From<contextra_types::ContextraError> for VectorError {
    fn from(err: contextra_types::ContextraError) -> Self {
        match err {
            contextra_types::ContextraError::InvalidInput(msg) => VectorError::InvalidInput(msg),
            contextra_types::ContextraError::Index(msg) => VectorError::Index(msg),
            contextra_types::ContextraError::HnswConnectivityDegraded { deleted_ratio } => {
                VectorError::ConnectivityDegraded { deleted_ratio }
            }
            contextra_types::ContextraError::GraphRepairFailed(e) => {
                VectorError::GraphRepairFailed(e.to_string())
            }
            contextra_types::ContextraError::NotFound(msg) => VectorError::NotFound(msg),
            contextra_types::ContextraError::Io(e) => VectorError::Io(e.to_string()),
            contextra_types::ContextraError::CapabilityUnsupported { capability, reason } => {
                VectorError::Unsupported(format!("{capability}: {reason}"))
            }
            other => VectorError::Index(other.to_string()),
        }
    }
}
