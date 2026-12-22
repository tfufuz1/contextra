#![allow(deprecated)]
//! Serialisierbare DTO-Repräsentation von `ContextraError` für IPC- und FFI-Schnittstellen (ADR-028).
//!
//! # Zweck & Architektur-Rolle: Ring 0
//!
//! Bei der Übertragung von Fehlern über FFI-Grenzen (z. B. zu Python-Bindings oder
//! Tauri/Web-Frontends via IPC) gehen bei einfachen String-Repräsentationen die Typinformationen
//! und strukturierte Felder verloren.
//!
//! Dieses Modul stellt mit `ContextraErrorDto` ein Data-Transfer-Object bereit, das:
//! - Den Fehlertyp (`kind`) als stabilen String erhält,
//! - Die menschenlesbare Fehlermeldung (`message`) transportiert,
//! - Spezifische Strukturdaten (`details`, z. B. Byte-Offsets oder Block-IDs) als JSON-Objekt abbildet.

// FILE-CONTEXT
// STAND: 2026-08-30T21:51:46Z (SESSION: a43b7682)
// ZWECK: Serialisierbares Error-DTO für IPC/FFI-Schichten ohne Typverlust (ADR-028).
// INVARIANTEN: Behält error kind, message und strukturierte JSON details verlustfrei über FFI.
// HOTSPOTS: 20-80
// NICHT-OFFENSICHTLICH: DTO erlaubt die Rekonstruktion strukturierter Fehler in FFI/Bindings und Python.
// SIEHE AUCH: rules/tag_taxonomy.md, DECISIONS.md (ADR-028)

use crate::error::ContextraError;
use serde::{Deserialize, Serialize};

/// Serializable data transfer object representing a [`ContextraError`].
///
/// Used across IPC and API boundaries (e.g. Tauri frontend IPC) to preserve structured
/// error kinds and optional JSON detail fields without losing error typing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// ANCHOR[contextra-types:DTO-001]
pub struct ContextraErrorDto {
    /// Stable string identifier for the error variant (e.g. `"NotFound"`, `"PolicyViolation"`).
    pub kind: String,
    /// Human-readable error message.
    pub message: String,
    /// Structured detail payload for complex error variants (e.g. offset/reason for WAL corruption).
    pub details: Option<serde_json::Value>,
}

impl ContextraErrorDto {
    /// Creates a new `ContextraErrorDto` with custom kind and message.
    // ANCHOR[contextra-types:DTO-NEW]
    pub fn new(kind: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            message: message.into(),
            details: None,
        }
    }

    /// Creates a new `ContextraErrorDto` with custom kind, message, and details payload.
    // ANCHOR[contextra-types:DTO-WITH-DETAILS]
    pub fn with_details(
        kind: impl Into<String>,
        message: impl Into<String>,
        details: serde_json::Value,
    ) -> Self {
        Self {
            kind: kind.into(),
            message: message.into(),
            details: Some(details),
        }
    }
}

impl std::fmt::Display for ContextraErrorDto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}]: {}", self.kind, self.message)
    }
}

impl std::error::Error for ContextraErrorDto {}

impl From<ContextraError> for ContextraErrorDto {
    fn from(err: ContextraError) -> Self {
        Self::from(&err)
    }
}

impl From<String> for ContextraErrorDto {
    fn from(msg: String) -> Self {
        Self {
            kind: "InvalidInput".to_string(),
            message: msg,
            details: None,
        }
    }
}

impl From<&str> for ContextraErrorDto {
    fn from(msg: &str) -> Self {
        Self {
            kind: "InvalidInput".to_string(),
            message: msg.to_string(),
            details: None,
        }
    }
}

// ANCHOR[contextra-types:DTO-002]
// Ablauf der Konvertierung von &ContextraError in ContextraErrorDto:
// 1. Jede Variante von ContextraError wird exakt gematcht.
// 2. Einfache Fehlervarianten belegen kind und message.
// 3. Strukturierte Fehlervarianten extrahieren Attribute in ein JSON-Objekt unter details.
impl From<&ContextraError> for ContextraErrorDto {
    fn from(err: &ContextraError) -> Self {
        // NOTE: Strictly no catch-all `_ => ...` wildcard arm in this match expression.
        // Every single variant of ContextraError must be explicitly listed below.
        // If a new variant is added to ContextraError, Rust compilation will fail here
        // until From<&ContextraError> is deliberately updated.
        match err {
            ContextraError::Internal(msg) => Self {
                kind: "Internal".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::InvalidInput(msg) => Self {
                kind: "InvalidInput".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::NotFound(msg) => Self {
                kind: "NotFound".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::PolicyViolation(msg) => Self {
                kind: "PolicyViolation".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::Storage(msg) => Self {
                kind: "Storage".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::Io(io_err) => Self {
                kind: "Io".to_string(),
                message: io_err.to_string(),
                details: None,
            },
            ContextraError::WalCorruption(detail) => Self {
                kind: "WalCorruption".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "segment": detail.segment,
                    "offset": detail.offset,
                    "reason": detail.reason,
                })),
            },
            ContextraError::ChecksumMismatch(detail) => Self {
                kind: "ChecksumMismatch".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "path": detail.path,
                    "block_id": detail.block_id,
                })),
            },
            ContextraError::Transaction(msg) => Self {
                kind: "Transaction".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::TransactionTimeout { tx_id, elapsed_ms } => Self {
                kind: "TransactionTimeout".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "tx_id": tx_id,
                    "elapsed_ms": elapsed_ms,
                })),
            },
            ContextraError::Conflict(msg) => Self {
                kind: "Conflict".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::InvalidSequenceNumber(seq_no) => Self {
                kind: "InvalidSequenceNumber".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "seq_no": seq_no,
                })),
            },
            ContextraError::Index(msg) => Self {
                kind: "Index".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::EmbeddingDimensionMismatch { expected, got } => Self {
                kind: "EmbeddingDimensionMismatch".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "expected": expected,
                    "got": got,
                })),
            },
            ContextraError::HnswConnectivityDegraded { deleted_ratio } => Self {
                kind: "HnswConnectivityDegraded".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "deleted_ratio": deleted_ratio,
                })),
            },
            ContextraError::Text(msg) => Self {
                kind: "Text".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::MemoryBudgetExceeded { used_mb, limit_mb } => Self {
                kind: "MemoryBudgetExceeded".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "used_mb": used_mb,
                    "limit_mb": limit_mb,
                })),
            },
            ContextraError::Sandbox(msg) => Self {
                kind: "Sandbox".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::MemoryLimitExceeded(msg) => Self {
                kind: "MemoryLimitExceeded".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::SandboxTimeout(msg) => Self {
                kind: "SandboxTimeout".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::Timeout(detail) => Self {
                kind: "Timeout".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "operation": detail.operation,
                    "timeout_ms": detail.timeout_ms,
                })),
            },
            ContextraError::Serialization(msg) => Self {
                kind: "Serialization".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::Json(json_err) => Self {
                kind: "Json".to_string(),
                message: crate::error::json_error_summary(json_err),
                details: None,
            },
            ContextraError::Crypto(msg) => Self {
                kind: "Crypto".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::CheckpointNotFound => Self {
                kind: "CheckpointNotFound".to_string(),
                message: "Checkpoint not found".to_string(),
                details: None,
            },
            ContextraError::Cluster(msg) => Self {
                kind: "Cluster".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::ParseError(msg) => Self {
                kind: "ParseError".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::CapabilityUnsupported(detail) => Self {
                kind: "CapabilityUnsupported".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "capability": detail.capability,
                    "reason": detail.reason,
                })),
            },
            ContextraError::StaleRead(msg) => Self {
                kind: "StaleRead".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::LimitExceeded(detail) => Self {
                kind: "LimitExceeded".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "limit": detail.limit,
                    "context": detail.context,
                })),
            },
            ContextraError::ModelLoad(detail) => Self {
                kind: "ModelLoad".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "path": detail.path,
                    "reason": detail.reason,
                })),
            },
            ContextraError::OrphanedVectorReference(detail) => Self {
                kind: "OrphanedVectorReference".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "doc_id": detail.doc_id,
                    "index_id": detail.index_id,
                })),
            },
            ContextraError::SnapshotUnsupportedForSignal(msg) => Self {
                kind: "SnapshotUnsupportedForSignal".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::CommitTimeout { tx_id } => Self {
                kind: "CommitTimeout".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "tx_id": tx_id,
                })),
            },
            ContextraError::KvDeleteModeConfig(msg) => Self {
                kind: "KvDeleteModeConfig".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::KvQuantization(msg) => Self {
                kind: "KvQuantization".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::DurabilityConfig(msg) => Self {
                kind: "DurabilityConfig".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::Plugin(msg) => Self {
                kind: "Plugin".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::GraphRepairFailed(err) => Self {
                kind: "GraphRepairFailed".to_string(),
                message: err.to_string(),
                details: None,
            },
            ContextraError::WalTruncationDetected(detail) => Self {
                kind: "WalTruncationDetected".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "expected_hmac": detail.expected_hmac,
                    "actual_hmac": detail.actual_hmac,
                })),
            },
            ContextraError::CrossDeviceLink(detail) => Self {
                kind: "CrossDeviceLink".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "source_path": detail.source_path,
                    "target_path": detail.target_path,
                })),
            },
            ContextraError::Erased => Self {
                kind: "ERASED".to_string(),
                message: err.to_string(),
                details: None,
            },
            ContextraError::Poisoned { cause } => Self {
                kind: "Poisoned".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "cause": cause,
                })),
            },
            ContextraError::DurabilityOutcomeUnknown { reason } => Self {
                kind: "DurabilityOutcomeUnknown".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "reason": reason,
                })),
            },
            ContextraError::AlreadyLocked { path } => Self {
                kind: "AlreadyLocked".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "path": path,
                })),
            },
            ContextraError::ModelMismatch(detail) => Self {
                kind: "ModelMismatch".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "collection": detail.collection,
                    "stored": detail.stored,
                    "offered": detail.offered,
                })),
            },
            ContextraError::DirSyncUnavailable { path } => Self {
                kind: "DirSyncUnavailable".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "path": path,
                })),
            },
            ContextraError::Overloaded { retry_after_ms } => Self {
                kind: "Overloaded".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "retry_after_ms": retry_after_ms,
                })),
            },
            ContextraError::ReadOnlyDegraded => Self {
                kind: "ReadOnlyDegraded".to_string(),
                message: err.to_string(),
                details: None,
            },
            ContextraError::UnsupportedFilesystem { class } => Self {
                kind: "UnsupportedFilesystem".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "class": class,
                })),
            },
            ContextraError::Closed => Self {
                kind: "Closed".to_string(),
                message: err.to_string(),
                details: None,
            },
            ContextraError::EmbeddingUnavailable(msg) => Self {
                kind: "EmbeddingUnavailable".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::EmbeddingFailed(msg) => Self {
                kind: "EmbeddingFailed".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::UnsupportedStoreVersion { found } => Self {
                kind: "UnsupportedStoreVersion".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "found": found,
                })),
            },
            ContextraError::WalTailAmbiguous(detail) => Self {
                kind: "WalTailAmbiguous".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "segment": detail.segment,
                    "offset": detail.offset,
                    "reason": detail.reason,
                })),
            },
            ContextraError::WalApplyFailed { seq } => Self {
                kind: "WalApplyFailed".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "seq": seq,
                })),
            },
            ContextraError::SnapshotExpired { seq } => Self {
                kind: "SnapshotExpired".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "seq": seq,
                })),
            },
            ContextraError::SegmentCorrupt(detail) => Self {
                kind: "SegmentCorrupt".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "file": detail.file,
                    "block": detail.block,
                    "reason": detail.reason,
                })),
            },
            ContextraError::ReplayBudgetExceeded { needed, limit } => Self {
                kind: "ReplayBudgetExceeded".to_string(),
                message: err.to_string(),
                details: Some(serde_json::json!({
                    "needed": needed,
                    "limit": limit,
                })),
            },
            ContextraError::Panic(msg) => Self {
                kind: "Panic".to_string(),
                message: msg.to_string(),
                details: None,
            },
            ContextraError::ReadOnlyFilesystem => Self {
                kind: "ReadOnlyFilesystem".to_string(),
                message: err.to_string(),
                details: None,
            },
            ContextraError::ColdReloadRequiresDirectIo => Self {
                kind: "ColdReloadRequiresDirectIo".to_string(),
                message: err.to_string(),
                details: None,
            },
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn test_dto_exhaustive_match_coverage() {
        let variants = vec![
            (
                ContextraError::Poisoned {
                    cause: crate::error::PoisonCauseKind::FsyncFailed,
                },
                "Poisoned",
            ),
            (
                ContextraError::DurabilityOutcomeUnknown {
                    reason: "test".into(),
                },
                "DurabilityOutcomeUnknown",
            ),
            (
                ContextraError::AlreadyLocked { path: "d".into() },
                "AlreadyLocked",
            ),
            (
                ContextraError::DirSyncUnavailable { path: "d".into() },
                "DirSyncUnavailable",
            ),
            (ContextraError::Internal("test".into()), "Internal"),
            (ContextraError::InvalidInput("test".into()), "InvalidInput"),
            (ContextraError::NotFound("test".into()), "NotFound"),
            (
                ContextraError::PolicyViolation("test".into()),
                "PolicyViolation",
            ),
            (ContextraError::Storage("test".into()), "Storage"),
            (
                ContextraError::Io(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    "file not found",
                )),
                "Io",
            ),
            (
                ContextraError::wal_corruption(100, "bad header"),
                "WalCorruption",
            ),
            (
                ContextraError::checksum_mismatch("/tmp/a", 42),
                "ChecksumMismatch",
            ),
            (ContextraError::Transaction("test".into()), "Transaction"),
            (
                ContextraError::TransactionTimeout {
                    tx_id: 1,
                    elapsed_ms: 500,
                },
                "TransactionTimeout",
            ),
            (ContextraError::Conflict("test".into()), "Conflict"),
            (
                ContextraError::InvalidSequenceNumber(10),
                "InvalidSequenceNumber",
            ),
            (ContextraError::Index("test".into()), "Index"),
            (
                ContextraError::EmbeddingDimensionMismatch {
                    expected: 1536,
                    got: 768,
                },
                "EmbeddingDimensionMismatch",
            ),
            (
                ContextraError::HnswConnectivityDegraded { deleted_ratio: 0.2 },
                "HnswConnectivityDegraded",
            ),
            (ContextraError::Text("test".into()), "Text"),
            (
                ContextraError::MemoryBudgetExceeded {
                    used_mb: 200,
                    limit_mb: 100,
                },
                "MemoryBudgetExceeded",
            ),
            (ContextraError::Sandbox("test".into()), "Sandbox"),
            (
                ContextraError::MemoryLimitExceeded("test".into()),
                "MemoryLimitExceeded",
            ),
            (
                ContextraError::SandboxTimeout("test".into()),
                "SandboxTimeout",
            ),
            (
                ContextraError::Timeout(Box::new(crate::error::TimeoutDetail {
                    operation: "tool:test".into(),
                    timeout_ms: 50,
                })),
                "Timeout",
            ),
            (
                ContextraError::Serialization("test".into()),
                "Serialization",
            ),
            (
                ContextraError::Json(
                    serde_json::from_str::<serde_json::Value>("{bad}").unwrap_err(),
                ),
                "Json",
            ),
            (ContextraError::Crypto("test".into()), "Crypto"),
            (ContextraError::CheckpointNotFound, "CheckpointNotFound"),
            (ContextraError::Cluster("test".into()), "Cluster"),
            (ContextraError::ParseError("test".into()), "ParseError"),
            (
                ContextraError::capability_unsupported("cap", "reason"),
                "CapabilityUnsupported",
            ),
            (ContextraError::StaleRead("test".into()), "StaleRead"),
            (
                ContextraError::model_load("path.gguf", "corrupt"),
                "ModelLoad",
            ),
            (
                ContextraError::orphaned_vector_reference("doc1", "idx1"),
                "OrphanedVectorReference",
            ),
            (
                ContextraError::KvQuantization("quant error".into()),
                "KvQuantization",
            ),
            (
                ContextraError::DurabilityConfig("durability error".into()),
                "DurabilityConfig",
            ),
            (ContextraError::Plugin("plugin error".into()), "Plugin"),
            (
                ContextraError::from(crate::error::HnswDeletionError::NodeNotFound(
                    crate::DocId::new(1),
                )),
                "GraphRepairFailed",
            ),
            (
                ContextraError::wal_truncation_detected([0x11; 32], [0x22; 32]),
                "WalTruncationDetected",
            ),
            (
                ContextraError::cross_device_link("/a", "/b"),
                "CrossDeviceLink",
            ),
            (ContextraError::Erased, "ERASED"),
            (
                ContextraError::SnapshotExpired { seq: 7 },
                "SnapshotExpired",
            ),
        ];

        for (err, expected_kind) in variants {
            let dto = ContextraErrorDto::from(&err);
            assert_eq!(dto.kind, expected_kind);
            assert!(!dto.message.is_empty());
        }
    }

    #[test]
    fn test_dto_details_serialization() {
        let err = ContextraError::wal_corruption(4096, "corrupted block header");
        let dto = ContextraErrorDto::from(&err);
        assert_eq!(dto.kind, "WalCorruption");
        let details = dto.details.as_ref().expect("details should exist"); // unwrap allowed
        assert_eq!(details["offset"], 4096);
        assert_eq!(details["reason"], "corrupted block header");

        let json_str = serde_json::to_string(&dto).expect("serde serialize"); // unwrap allowed
        let deser_dto: ContextraErrorDto =
            serde_json::from_str(&json_str).expect("serde deserialize"); // unwrap allowed
        assert_eq!(dto, deser_dto);
    }

    #[test]
    fn test_dto_constructors_and_display() {
        let dto1 = ContextraErrorDto::new("CustomKind", "custom message");
        assert_eq!(dto1.kind, "CustomKind");
        assert_eq!(dto1.message, "custom message");
        assert!(dto1.details.is_none());
        assert_eq!(dto1.to_string(), "[CustomKind]: custom message");

        let details = serde_json::json!({"key": "value"});
        let dto2 = ContextraErrorDto::with_details("CustomKindWithDetails", "msg", details.clone());
        assert_eq!(dto2.kind, "CustomKindWithDetails");
        assert_eq!(dto2.details.as_ref(), Some(&details));

        let dto_str: ContextraErrorDto = "str err".into();
        assert_eq!(dto_str.kind, "InvalidInput");
        assert_eq!(dto_str.message, "str err");

        let dto_string: ContextraErrorDto = String::from("string err").into();
        assert_eq!(dto_string.kind, "InvalidInput");
        assert_eq!(dto_string.message, "string err");

        let owned_err = ContextraError::NotFound("item missing".into());
        let dto_owned: ContextraErrorDto = ContextraErrorDto::from(owned_err);
        assert_eq!(dto_owned.kind, "NotFound");
        assert_eq!(dto_owned.message, "item missing");

        // Test std::error::Error trait implementation
        let err_trait: &dyn std::error::Error = &dto1;
        assert_eq!(err_trait.to_string(), "[CustomKind]: custom message");
    }
}
