//! Eine Zeile je [`ContextraError`]-Variante: Beispiel, Fehlerklasse (`D-110`) und DTO-`kind`.
//!
//! Die Tabelle liegt im Crate und nicht unter `tests/`: `#[non_exhaustive]` erzwingt außerhalb des
//! Crates einen Platzhalterarm, und mit ihm fiele eine fehlende Variante nicht auf. Hier entsteht
//! aus denselben Zeilen ein `match` ohne Platzhalter. Eine Variante ohne Zeile übersetzt deshalb
//! nicht, und jede Zeile durchläuft alle Tests dieses Moduls.
#![allow(deprecated)] // Auch veraltete Varianten brauchen Klasse und `kind`.

use std::collections::BTreeSet;

use crate::error::{
    ContextraError, ErrorClass, FsClass, HnswDeletionError, ModelMismatchDetail, PoisonCauseKind,
    SegmentCorruptDetail, TimeoutDetail, WalTailAmbiguousDetail,
};
use crate::error_dto::ContextraErrorDto;
use crate::DocId;

struct Zeile {
    /// Name der Variante, unter dem die Zeile eingetragen ist.
    variante: &'static str,
    fehler: ContextraError,
    klasse: ErrorClass,
    /// Stabiler Bezeichner in [`ContextraErrorDto::kind`].
    kind: &'static str,
}

macro_rules! fehler_tabelle {
    ($($variante:ident => $beispiel:expr, $klasse:ident, $kind:literal;)+) => {
        /// Bewusst ohne Platzhalterarm, siehe Moduldokumentation.
        fn variante(fehler: &ContextraError) -> &'static str {
            match fehler {
                $(ContextraError::$variante { .. } => stringify!($variante),)+
            }
        }

        fn zeilen() -> Vec<Zeile> {
            vec![$(Zeile {
                variante: stringify!($variante),
                fehler: $beispiel,
                klasse: ErrorClass::$klasse,
                kind: $kind,
            }),+]
        }
    };
}

fehler_tabelle! {
    Internal => ContextraError::Internal("x".into()), Internal, "Internal";
    InvalidInput => ContextraError::InvalidInput("x".into()), Input, "InvalidInput";
    NotFound => ContextraError::NotFound("x".into()), NotFound, "NotFound";
    PolicyViolation => ContextraError::PolicyViolation("x".into()), Input, "PolicyViolation";
    Storage => ContextraError::Storage("x".into()), Internal, "Storage";
    Io => ContextraError::Io(std::io::Error::other("x")), Internal, "Io";
    WalCorruption => ContextraError::wal_corruption(1, "x"), Integrity, "WalCorruption";
    ChecksumMismatch => ContextraError::checksum_mismatch("f", 1), Integrity, "ChecksumMismatch";
    Transaction => ContextraError::Transaction("x".into()), Internal, "Transaction";
    TransactionTimeout => ContextraError::TransactionTimeout { tx_id: 1, elapsed_ms: 1 },
        Deadline, "TransactionTimeout";
    Conflict => ContextraError::Conflict("x".into()), Conflict, "Conflict";
    InvalidSequenceNumber => ContextraError::InvalidSequenceNumber(1),
        Internal, "InvalidSequenceNumber";
    Index => ContextraError::Index("x".into()), Internal, "Index";
    EmbeddingDimensionMismatch => ContextraError::EmbeddingDimensionMismatch { expected: 2, got: 3 },
        Input, "EmbeddingDimensionMismatch";
    HnswConnectivityDegraded => ContextraError::HnswConnectivityDegraded { deleted_ratio: 0.5 },
        Degraded, "HnswConnectivityDegraded";
    Text => ContextraError::Text("x".into()), Internal, "Text";
    MemoryBudgetExceeded => ContextraError::MemoryBudgetExceeded { used_mb: 2, limit_mb: 1 },
        Internal, "MemoryBudgetExceeded";
    Sandbox => ContextraError::Sandbox("x".into()), Internal, "Sandbox";
    MemoryLimitExceeded => ContextraError::MemoryLimitExceeded("x".into()),
        Internal, "MemoryLimitExceeded";
    SandboxTimeout => ContextraError::SandboxTimeout("x".into()), Deadline, "SandboxTimeout";
    Timeout => ContextraError::Timeout(Box::new(TimeoutDetail {
        operation: "o".into(),
        timeout_ms: 1,
    })), Deadline, "Timeout";
    Serialization => ContextraError::Serialization("x".into()), Internal, "Serialization";
    Json => ContextraError::Json(<serde_json::Error as serde::de::Error>::custom("x")),
        Internal, "Json";
    Crypto => ContextraError::Crypto("x".into()), Internal, "Crypto";
    CheckpointNotFound => ContextraError::CheckpointNotFound, NotFound, "CheckpointNotFound";
    Cluster => ContextraError::Cluster("x".into()), Internal, "Cluster";
    ParseError => ContextraError::ParseError("x".into()), Input, "ParseError";
    CapabilityUnsupported => ContextraError::capability_unsupported("c", "r"),
        Input, "CapabilityUnsupported";
    SnapshotUnsupportedForSignal => ContextraError::SnapshotUnsupportedForSignal("s".into()),
        Input, "SnapshotUnsupportedForSignal";
    StaleRead => ContextraError::StaleRead("x".into()), Conflict, "StaleRead";
    LimitExceeded => ContextraError::limit_exceeded(1, "c"), Input, "LimitExceeded";
    ModelLoad => ContextraError::model_load("p", "r"), Internal, "ModelLoad";
    OrphanedVectorReference => ContextraError::orphaned_vector_reference("d", "i"),
        Integrity, "OrphanedVectorReference";
    // Gruppencommit: Der Commit kann trotz abgelaufener Wartezeit dauerhaft werden; wer das
    // als abgebrochen liest, hebt z. B. eine Löschsperre zu Unrecht auf.
    CommitTimeout => ContextraError::CommitTimeout { tx_id: 1 }, OutcomeUnknown, "CommitTimeout";
    KvDeleteModeConfig => ContextraError::KvDeleteModeConfig("x"), Input, "KvDeleteModeConfig";
    KvQuantization => ContextraError::KvQuantization("x".into()), Internal, "KvQuantization";
    DurabilityConfig => ContextraError::DurabilityConfig("x".into()), Input, "DurabilityConfig";
    Plugin => ContextraError::Plugin("x".into()), Internal, "Plugin";
    GraphRepairFailed => ContextraError::from(HnswDeletionError::NodeNotFound(DocId::new(1))),
        Internal, "GraphRepairFailed";
    WalTruncationDetected => ContextraError::wal_truncation_detected([0; 32], [1; 32]),
        Integrity, "WalTruncationDetected";
    CrossDeviceLink => ContextraError::cross_device_link("a", "b"), Internal, "CrossDeviceLink";
    Erased => ContextraError::Erased, NotFound, "ERASED";
    Poisoned => ContextraError::Poisoned { cause: PoisonCauseKind::FsyncFailed },
        Integrity, "Poisoned";
    DurabilityOutcomeUnknown => ContextraError::DurabilityOutcomeUnknown { reason: "x".into() },
        OutcomeUnknown, "DurabilityOutcomeUnknown";
    AlreadyLocked => ContextraError::AlreadyLocked { path: "p".into() }, Conflict, "AlreadyLocked";
    DirSyncUnavailable => ContextraError::DirSyncUnavailable { path: "p".into() },
        Internal, "DirSyncUnavailable";
    ModelMismatch => ContextraError::ModelMismatch(Box::new(ModelMismatchDetail {
        collection: "c".into(),
        stored: "a".into(),
        offered: "b".into(),
    })), Input, "ModelMismatch";
    Overloaded => ContextraError::Overloaded { retry_after_ms: 5 }, Overloaded, "Overloaded";
    ReadOnlyDegraded => ContextraError::ReadOnlyDegraded, Degraded, "ReadOnlyDegraded";
    UnsupportedFilesystem => ContextraError::UnsupportedFilesystem { class: FsClass::Network },
        Input, "UnsupportedFilesystem";
    UnsupportedStoreVersion => ContextraError::UnsupportedStoreVersion { found: "5".into() },
        Integrity, "UnsupportedStoreVersion";
    WalTailAmbiguous => ContextraError::WalTailAmbiguous(Box::new(WalTailAmbiguousDetail {
        segment: 0,
        offset: 0,
        reason: "x".into(),
    })), Integrity, "WalTailAmbiguous";
    WalApplyFailed => ContextraError::WalApplyFailed { seq: 1 }, Integrity, "WalApplyFailed";
    SnapshotExpired => ContextraError::SnapshotExpired { seq: 1 }, Expired, "SnapshotExpired";
    SegmentCorrupt => ContextraError::SegmentCorrupt(Box::new(SegmentCorruptDetail {
        file: "f".into(),
        block: 0,
        reason: "x".into(),
    })), Integrity, "SegmentCorrupt";
    ReplayBudgetExceeded => ContextraError::ReplayBudgetExceeded { needed: 2, limit: 1 },
        Internal, "ReplayBudgetExceeded";
    Closed => ContextraError::Closed, Input, "Closed";
    EmbeddingUnavailable => ContextraError::EmbeddingUnavailable("x".into()),
        Degraded, "EmbeddingUnavailable";
    EmbeddingFailed => ContextraError::EmbeddingFailed("x".into()), Internal, "EmbeddingFailed";
    Panic => ContextraError::Panic("x".into()), Internal, "Panic";
    // Lesen bleibt möglich, Schreiben und Löschen nicht: eingeschränkter Betrieb, kein Defekt.
    ReadOnlyFilesystem => ContextraError::ReadOnlyFilesystem, Degraded, "ReadOnlyFilesystem";
    // Der Store bleibt vergiftet; der Aufrufer darf dem Handle nicht trauen, wie bei `Poisoned`.
    ColdReloadRequiresDirectIo => ContextraError::ColdReloadRequiresDirectIo,
        Integrity, "ColdReloadRequiresDirectIo";
}

/// Schützt vor einer Zeile, deren Beispiel eine andere Variante baut als die eingetragene.
#[test]
fn jede_zeile_prueft_ihre_eigene_variante() {
    for z in zeilen() {
        assert_eq!(variante(&z.fehler), z.variante);
    }
}

#[test]
fn error_class_covers_all_variants() {
    for z in zeilen() {
        assert_eq!(z.fehler.class(), z.klasse, "falsche Klasse: {:?}", z.fehler);
    }
}

#[test]
fn only_overloaded_is_retryable() {
    for z in zeilen() {
        assert_eq!(
            z.fehler.class().retryable(),
            z.klasse == ErrorClass::Overloaded,
            "{:?}",
            z.fehler
        );
    }
}

#[test]
fn dto_kind_covers_all_variants() {
    let mut vergeben = BTreeSet::new();
    for z in zeilen() {
        let dto = ContextraErrorDto::from(&z.fehler);
        assert_eq!(dto.kind, z.kind);
        assert!(!dto.message.is_empty(), "{} ohne Meldung", z.kind);
        assert!(
            vergeben.insert(z.kind),
            "`kind` {} doppelt vergeben",
            z.kind
        );
    }
}

#[test]
fn display_und_debug_covers_all_variants() {
    for z in zeilen() {
        assert!(!z.fehler.to_string().is_empty(), "{}", z.variante);
        assert!(!format!("{:?}", z.fehler).is_empty(), "{}", z.variante);
    }
}
