//! D-110: Jede `ContextraError`-Variante hat genau eine `ErrorClass`.
//! Die Vollständigkeit erzwingt `src/fehler_tabelle.rs`: Von hier aus verlangt `#[non_exhaustive]`
//! einen Platzhalterarm, eine neue Variante fiele also nicht auf.
//! Die Klasse steuert CLI-Exit-Code und MCP-Antwort; eine falsche Zuordnung
//! meldet dem Agenten den falschen nächsten Schritt.

use contextra_types::{
    ContextraError, DocId, ErrorClass, FsClass, HnswDeletionError, ModelMismatchDetail,
    PoisonCauseKind, SegmentCorruptDetail, TimeoutDetail, WalTailAmbiguousDetail,
};

fn s(t: &str) -> Box<str> {
    t.into()
}

#[allow(deprecated)]
fn alle_varianten() -> Vec<(ContextraError, ErrorClass)> {
    use ErrorClass as C;
    vec![
        (ContextraError::Internal(s("x")), C::Internal),
        (ContextraError::EmbeddingUnavailable(s("x")), C::Degraded),
        (ContextraError::EmbeddingFailed(s("x")), C::Internal),
        (ContextraError::InvalidInput(s("x")), C::Input),
        (ContextraError::NotFound(s("x")), C::NotFound),
        (ContextraError::PolicyViolation(s("x")), C::Input),
        (ContextraError::Storage(s("x")), C::Internal),
        (ContextraError::Io(std::io::Error::other("x")), C::Internal),
        (ContextraError::wal_corruption(1, "x"), C::Integrity),
        (ContextraError::checksum_mismatch("f", 1), C::Integrity),
        (ContextraError::Transaction(s("x")), C::Internal),
        (
            ContextraError::TransactionTimeout {
                tx_id: 1,
                elapsed_ms: 1,
            },
            C::Deadline,
        ),
        (ContextraError::Conflict(s("x")), C::Conflict),
        (ContextraError::InvalidSequenceNumber(1), C::Internal),
        (ContextraError::Index(s("x")), C::Internal),
        (
            ContextraError::EmbeddingDimensionMismatch {
                expected: 2,
                got: 3,
            },
            C::Input,
        ),
        (
            ContextraError::HnswConnectivityDegraded { deleted_ratio: 0.5 },
            C::Degraded,
        ),
        (ContextraError::Text(s("x")), C::Internal),
        (
            ContextraError::MemoryBudgetExceeded {
                used_mb: 2,
                limit_mb: 1,
            },
            C::Internal,
        ),
        (ContextraError::Sandbox(s("x")), C::Internal),
        (ContextraError::MemoryLimitExceeded(s("x")), C::Internal),
        (ContextraError::SandboxTimeout(s("x")), C::Deadline),
        (
            ContextraError::Timeout(Box::new(TimeoutDetail {
                operation: "o".into(),
                timeout_ms: 1,
            })),
            C::Deadline,
        ),
        (ContextraError::Serialization(s("x")), C::Internal),
        (
            ContextraError::Json(<serde_json::Error as serde::de::Error>::custom("x")),
            C::Internal,
        ),
        (ContextraError::Crypto(s("x")), C::Internal),
        (ContextraError::CheckpointNotFound, C::NotFound),
        (ContextraError::Cluster(s("x")), C::Internal),
        (ContextraError::ParseError(s("x")), C::Input),
        (ContextraError::capability_unsupported("c", "r"), C::Input),
        (
            ContextraError::SnapshotUnsupportedForSignal(s("s")),
            C::Input,
        ),
        (ContextraError::StaleRead(s("x")), C::Conflict),
        (ContextraError::limit_exceeded(1, "c"), C::Input),
        (ContextraError::model_load("p", "r"), C::Internal),
        (
            ContextraError::orphaned_vector_reference("d", "i"),
            C::Integrity,
        ),
        // Gruppencommit: Der Commit kann trotz abgelaufener Wartezeit dauerhaft werden; wer das
        // als abgebrochen liest, hebt z. B. eine Löschsperre zu Unrecht auf.
        (
            ContextraError::CommitTimeout { tx_id: 1 },
            C::OutcomeUnknown,
        ),
        (ContextraError::KvDeleteModeConfig("x"), C::Input),
        (ContextraError::KvQuantization(s("x")), C::Internal),
        (ContextraError::DurabilityConfig(s("x")), C::Input),
        (ContextraError::Plugin(s("x")), C::Internal),
        (
            ContextraError::GraphRepairFailed(Box::new(HnswDeletionError::NodeNotFound(
                DocId::new(1),
            ))),
            C::Internal,
        ),
        (
            ContextraError::wal_truncation_detected([0; 32], [1; 32]),
            C::Integrity,
        ),
        (ContextraError::cross_device_link("a", "b"), C::Internal),
        (ContextraError::Erased, C::NotFound),
        (
            ContextraError::Poisoned {
                cause: PoisonCauseKind::FsyncFailed,
            },
            C::Integrity,
        ),
        (
            ContextraError::DurabilityOutcomeUnknown { reason: s("x") },
            C::OutcomeUnknown,
        ),
        (ContextraError::AlreadyLocked { path: s("p") }, C::Conflict),
        (
            ContextraError::DirSyncUnavailable { path: s("p") },
            C::Internal,
        ),
        (
            ContextraError::ModelMismatch(Box::new(ModelMismatchDetail {
                collection: "c".into(),
                stored: "a".into(),
                offered: "b".into(),
            })),
            C::Input,
        ),
        (
            ContextraError::Overloaded { retry_after_ms: 5 },
            C::Overloaded,
        ),
        (ContextraError::ReadOnlyDegraded, C::Degraded),
        (
            ContextraError::UnsupportedFilesystem {
                class: FsClass::Network,
            },
            C::Input,
        ),
        (
            ContextraError::UnsupportedStoreVersion { found: s("5") },
            C::Integrity,
        ),
        (
            ContextraError::WalTailAmbiguous(Box::new(WalTailAmbiguousDetail {
                segment: 0,
                offset: 0,
                reason: s("x"),
            })),
            C::Integrity,
        ),
        (ContextraError::WalApplyFailed { seq: 1 }, C::Integrity),
        (ContextraError::SnapshotExpired { seq: 1 }, C::Expired),
        (
            ContextraError::SegmentCorrupt(Box::new(SegmentCorruptDetail {
                file: s("f"),
                block: 0,
                reason: s("x"),
            })),
            C::Integrity,
        ),
        (
            ContextraError::ReplayBudgetExceeded {
                needed: 2,
                limit: 1,
            },
            C::Internal,
        ),
        (ContextraError::Closed, C::Input),
        (ContextraError::Panic(s("x")), C::Internal),
        (ContextraError::ReadOnlyFilesystem, C::Degraded),
        (ContextraError::ColdReloadRequiresDirectIo, C::Integrity),
    ]
}

#[test]
fn error_class_covers_all_variants() {
    for (fehler, soll) in alle_varianten() {
        assert_eq!(fehler.class(), soll, "falsche Klasse für {fehler:?}");
    }
}

#[test]
fn only_overloaded_is_retryable() {
    for (fehler, soll) in alle_varianten() {
        assert_eq!(
            fehler.class().retryable(),
            soll == ErrorClass::Overloaded,
            "{fehler:?}"
        );
    }
}

#[test]
fn frist_fehler_melden_den_ffi_status_deadline() {
    let status = contextra_types::FfiStatusCode::from(
        ContextraError::Timeout(Box::new(TimeoutDetail {
            operation: "o".into(),
            timeout_ms: 1,
        }))
        .class(),
    );
    assert_eq!(status, contextra_types::FfiStatusCode::CTX_DEADLINE);
}
