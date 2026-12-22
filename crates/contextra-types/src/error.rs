#![allow(deprecated)]
//! Fehlertypen für `Contextra`.
//!
//! # Architektur-Rolle: Ring 0 (Kanonische Fehlerdefinition)
//!
//! Dieses Modul stellt das zentrale `ContextraError`-Enum bereit.
//! In Übereinstimmung mit dem Zero-Panic-Prinzip werden Fehler strukturiert modelliert
//! und über den `?`-Operator im System propagiert.
//!
//! # Invarianten
//! - Einzige Fehler-Enum: Im gesamten Workspace dient `ContextraError` als systemweiter Fehlertyp.
//! - Abwärtskompatibilität: Durch `#[non_exhaustive]` können neue Varianten ergänzt werden,
//!   ohne Downstream-Gleichheitsprüfungen (`match`) zu brechen.
//! - Keine Panics: Alle Hilfs- und Konvertierungsmethoden sind panic-frei.

// FILE-CONTEXT
// STAND: 2026-08-30T21:51:46Z (SESSION: a43b7682)
// ZWECK: Kanonische unified ContextraError Enum für den gesamten Workspace.
// INVARIANTEN: Zero-Panic via ? propagation; #[non_exhaustive] für binäre Abwärtskompatibilität. KEINE neue Error-Enum in anderen Crates anlegen.
// HOTSPOTS: 20-180
// NICHT-OFFENSICHTLICH: Neue Fehler-Varianten NUR unten anhängen; Downstream-Crates brauchen Wildcard-Match arm.
// SIEHE AUCH: rules/tag_taxonomy.md, DECISIONS.md

// INVARIANT: Einzige Error-Enum für den gesamten Workspace.
// Neue Varianten nur ANHÄNGEN (niemals umsortieren) → binäre Kompatibilität.
// DOWNSTREAM: contextra-store, contextra-index, contextra-engine konvertieren via `?` und `From`.

use crate::DocId;
use thiserror::Error;

/// Errors that can occur during HNSW graph deletion and repair operations.
#[derive(Error, Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
// ANCHOR[contextra-types:ERR-001]
pub enum HnswDeletionError {
    /// Target node with doc_id not found in graph.
    #[error("Node for doc_id {0:?} not found in HNSW index")]
    NodeNotFound(DocId),

    /// Graph repair resulted in a disconnected graph component.
    #[error("Graph repair resulted in disconnected component for node {0:?}")]
    DisconnectedComponent(DocId),

    /// Verification failed with remaining ghost pointers.
    #[error("Verification failed: {remaining_pointers} remaining ghost pointers found")]
    VerificationFailed {
        /// Number of ghost pointers remaining in the graph.
        remaining_pointers: usize,
    },
}

/// Step identifier in an agent workflow execution.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[repr(transparent)]
// ANCHOR[contextra-types:ERR-002]
pub struct StepId(pub u64);

impl StepId {
    /// Creates a new `StepId` wrapping a `u64`.
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// Returns the inner raw `u64` value.
    pub const fn inner(self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for StepId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "StepId({})", self.0)
    }
}

impl From<u64> for StepId {
    fn from(id: u64) -> Self {
        Self(id)
    }
}

/// Grund, aus dem eine Beobachtung abgewiesen wird (`B-101`, `D-204`: `CTX_ERR_P0_OVERFLOW`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ObserveRejectReason {
    /// Die P0-Reserve der Queue ist erschöpft.
    P0Overflow,
    /// Die Lane ist voll.
    LaneFull,
    /// Das Budget ist aufgebraucht.
    BudgetExhausted,
    /// Der Empfänger ist geschlossen.
    Closed,
}

/// Ursache eines vergifteten Persistenz-Handles (`R-4`, `INV-FSYNC-1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum PoisonCauseKind {
    /// `fsync` von Datei oder Verzeichnis ist fehlgeschlagen. Irreversibel.
    FsyncFailed,
    /// Ein Schreib- oder Flush-Aufruf ist fehlgeschlagen. Irreversibel.
    WriteFailed,
    /// Eine Dateikürzung ist fehlgeschlagen. Irreversibel.
    TruncateFailed,
    /// Die HMAC-Kette ist divergiert. Irreversibel.
    ///
    /// Veraltet seit dem Wegfall der WAL-HMAC-Kette (`D-92`, `SB-16`): wird nicht mehr
    /// erzeugt. Die Variante bleibt, damit persistierte Poison-Codes dekodierbar bleiben
    /// und die Variantenfolge stabil ist (R-6).
    #[deprecated(note = "D-92: WAL-HMAC-Kette entfernt; wird nicht mehr erzeugt")]
    HmacChainDiverged,
    /// Unvollständiger Frame am Dateiende. Durch Recovery behebbar.
    TornWrite,
    /// Ein dauerhafter Commit ließ sich nicht auf MemTable, Zeitindex oder abgeleitete
    /// Sichten anwenden (ST-21). Irreversibel; die Recovery spielt das WAL neu ein.
    ApplyInvariantViolated,
}

/// Grund, aus dem der Store nur noch liest (`StorageHealth`, Zustandsmatrix in
/// `docs/SPEC-IMPL-DR1.md` §3.3, gesetzt ab `DR1-16`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DegradedCause {
    /// Datenträger voll (`ENOSPC`): Schreiben abgewiesen, `erase` läuft weiter (`INV-ENOSPC-1`).
    NoSpace,
    /// Kontingent erschöpft (`EDQUOT`): wie [`Self::NoSpace`].
    QuotaExceeded,
    /// Dateisystem nur lesbar (`EROFS`): auch `erase` abgewiesen.
    ReadOnlyFilesystem,
}

/// Details of [`ContextraError::WalCorruption`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalCorruptionDetail {
    /// Betroffene WAL-Segment-ID (`0`, falls nicht segmentbezogen).
    pub segment: u32,
    /// Byte offset in WAL file where corruption occurred.
    pub offset: u64,
    /// Detail text describing corruption cause.
    pub reason: Box<str>,
}

/// Details of [`ContextraError::SegmentCorrupt`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentCorruptDetail {
    /// Segment file name or path.
    pub file: Box<str>,
    /// Block index where corruption was detected (`0` for header/footer).
    pub block: u32,
    /// Short corruption reason.
    pub reason: Box<str>,
}

/// Details of [`ContextraError::ChecksumMismatch`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecksumMismatchDetail {
    /// File path of corrupted storage block.
    pub path: String,
    /// Block identifier.
    pub block_id: u64,
}

/// Details of [`ContextraError::Timeout`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeoutDetail {
    /// Identifier of the timed out operation.
    pub operation: String,
    /// Configured timeout limit in milliseconds.
    pub timeout_ms: u64,
}

/// Details of [`ContextraError::CapabilityUnsupported`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityUnsupportedDetail {
    /// Unique capability identifier.
    pub capability: String,
    /// Detail text describing why capability is unsupported.
    pub reason: String,
}

/// Details of [`ContextraError::LimitExceeded`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimitExceededDetail {
    /// Configured or default result limit.
    pub limit: usize,
    /// Context description of the scan or operation.
    pub context: String,
}

/// Details of [`ContextraError::ModelLoad`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelLoadDetail {
    /// Path to model file.
    pub path: String,
    /// Detailed reason for failure.
    pub reason: String,
}

/// Details of [`ContextraError::OrphanedVectorReference`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrphanedVectorReferenceDetail {
    /// Identifier of document referenced by index.
    pub doc_id: String,
    /// Identifier of vector in index.
    pub index_id: String,
}

/// Details of [`ContextraError::WalTruncationDetected`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalTruncationDetectedDetail {
    /// Expected WAL tail HMAC from manifest high water mark.
    pub expected_hmac: [u8; 32],
    /// Actual computed WAL tail HMAC after replay.
    pub actual_hmac: [u8; 32],
}

/// Details of [`ContextraError::CrossDeviceLink`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrossDeviceLinkDetail {
    /// Path of source file.
    pub source_path: String,
    /// Path of target file.
    pub target_path: String,
}

/// Details of [`ContextraError::ModelMismatch`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelMismatchDetail {
    /// Affected collection.
    pub collection: String,
    /// Fingerprint bound to the collection.
    pub stored: String,
    /// Fingerprint of the configured embedder.
    pub offered: String,
}

/// Dateisystem-Klassifikation für das Datenverzeichnis (`SPEC §9.3`, `D-57`, `R-6`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum FsClass {
    /// Lokales POSIX-/NTFS-Dateisystem ohne CoW-Besonderheit (`ext4`, `xfs`, `ntfs`).
    Local,
    /// Lokales Copy-on-Write-Dateisystem mit Hinweis (`btrfs`, `zfs`, `apfs`, `refs`).
    CowWithHint,
    /// Netzwerkdateisystem (SMB, NFS) — abgelehnt (`UnsupportedFilesystem`).
    Network,
    /// FUSE-Dateisystem — abgelehnt (`UnsupportedFilesystem`).
    Fuse,
    /// Cloud-Sync-Ordner (`OneDrive`, `Dropbox`, `iCloud Drive`, `Google Drive`) — abgelehnt.
    CloudSync,
    /// FAT32/exFAT ohne POSIX-/Durability-Garantien — abgelehnt.
    FatExfat,
    /// Nicht klassifizierbares Dateisystem.
    Unknown,
    /// Arbeitsspeicher-Dateisystem (`tmpfs`, `ramfs`): `fsync` ist wirkungslos, der Store wäre
    /// nicht dauerhaft. Abgelehnt, außer die Konfiguration erlaubt flüchtige Ablage ausdrücklich.
    Tmpfs,
    /// `overlayfs`: Dauerhaftigkeit hängt vom unteren/oberen Dateisystem ab, wird zugelassen.
    OverlayFs,
    /// `virtiofs`: FUSE-Protokoll zum Host, `fsync`-Semantik hängt vom Host ab — abgelehnt.
    VirtioFs,
}

impl FsClass {
    /// Liefert `true`, wenn diese Klasse gemäß SPEC §9.3 beim Öffnen abzulehnen ist.
    #[inline]
    pub const fn is_rejected(self) -> bool {
        matches!(
            self,
            Self::Network | Self::Fuse | Self::CloudSync | Self::FatExfat | Self::VirtioFs
        )
    }

    /// Liefert `true` für CoW-Dateisysteme mit explizitem Lösch-Hinweis (§9.3).
    #[inline]
    pub const fn is_cow_hint(self) -> bool {
        matches!(self, Self::CowWithHint)
    }
}

/// Details eines mehrdeutigen WAL-Endes bei `WalTailPolicy::Fail` (`D-81`, `D-96`, `R-6`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalTailAmbiguousDetail {
    /// Betroffene WAL-Segment-ID.
    pub segment: u32,
    /// Byte-Offset des letzten mehrdeutigen Frames.
    pub offset: u64,
    /// Ursache bzw. Quarantäne-/Prüfsummenhinweis.
    pub reason: Box<str>,
}

/// Convenience alias for `Result<T, ContextraError>`.
// ANCHOR[contextra-types:ERR-004]
pub type Result<T> = std::result::Result<T, ContextraError>;

/// Unified error type for all `Contextra` operations across the entire workspace.
///
/// # Non-Exhaustive Variant Guarantee
/// This enum is marked `#[non_exhaustive]` to allow appending new error variants
/// in future minor releases without breaking downstream `match` statements across crate boundaries
/// (such as `contextra-mcp`).
///
/// Downstream callers matching on `ContextraError` must include a wildcard arm (`_ => ...`).
/// New variants are appended strictly to the bottom of the enum to preserve binary and FFI compatibility.
#[derive(Error, Debug)]
#[non_exhaustive]
// ANCHOR[contextra-types:ERR-005]
pub enum ContextraError {
    // ═══ Core & Logic ═══
    /// Internal engine logic error.
    #[error("Internal error: {0}")]
    Internal(Box<str>),

    /// Invalid user or API argument input.
    #[error("Invalid input: {0}")]
    InvalidInput(Box<str>),

    /// Resource, key, or document not found.
    #[error("Not found: {0}")]
    NotFound(Box<str>),

    /// Security or execution policy violation.
    #[error("Policy violation: {0}")]
    PolicyViolation(Box<str>),

    // ═══ Storage Engine ═══
    /// Storage layer failure.
    #[error("Storage error: {0}")]
    Storage(Box<str>),

    /// Standard I/O error wrapper.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Data integrity corruption detected in Write-Ahead Log.
    #[error("WAL corruption detected in segment {} at offset {}: {}", .0.segment, .0.offset, .0.reason)]
    WalCorruption(Box<WalCorruptionDetail>),

    /// Block checksum validation failure.
    #[error("Checksum mismatch: file={}, block={}", .0.path, .0.block_id)]
    ChecksumMismatch(Box<ChecksumMismatchDetail>),

    // ═══ Transactions & Consistency ═══
    /// Transaction lifecycle or execution failure.
    #[error("Transaction error: {0}")]
    Transaction(Box<str>),

    /// Transaction execution timeout exceeded.
    #[error("Transaction {tx_id} timed out after {elapsed_ms}ms")]
    TransactionTimeout {
        /// Identifier of timed out transaction.
        tx_id: u64,
        /// Elapsed time in milliseconds before timeout.
        elapsed_ms: u64,
    },

    /// Data conflict during commit or mutation.
    #[error("Conflict: {0}")]
    Conflict(Box<str>),

    /// Out-of-order or invalid sequence number.
    #[error("Invalid sequence number: {0}")]
    InvalidSequenceNumber(u64),

    // ═══ Index & Search ═══
    /// General index operation failure.
    #[error("Index error: {0}")]
    Index(Box<str>),

    /// Vector or embedding dimension mismatch.
    #[error("Embedding dimension mismatch: expected {expected}, got {got}")]
    EmbeddingDimensionMismatch {
        /// Expected vector dimension.
        expected: usize,
        /// Actual vector dimension.
        got: usize,
    },

    /// HNSW graph degradation warning threshold reached.
    #[deprecated(
        since = "0.1.0",
        note = "Indexspezifische Fehler gehören in das Crate contextra-vector"
    )]
    #[error("HNSW graph connectivity degraded: {deleted_ratio:.1}% deleted nodes")]
    HnswConnectivityDegraded {
        /// Ratio of deleted tombstone nodes in graph.
        deleted_ratio: f64,
    },

    /// Text search engine operation failure.
    #[error("Text engine error: {0}")]
    Text(Box<str>),

    // ═══ Resources & Sandbox ═══
    /// Configured memory allocation budget exceeded.
    #[error("Memory budget exceeded: {used_mb}MB / {limit_mb}MB")]
    MemoryBudgetExceeded {
        /// Currently used memory in MB.
        used_mb: u64,
        /// Configured memory limit in MB.
        limit_mb: u64,
    },

    /// Code or query sandbox execution error.
    #[error("Sandbox error: {0}")]
    Sandbox(Box<str>),

    /// Sandbox memory limit breach.
    #[error("Memory limit exceeded in sandbox: {0}")]
    MemoryLimitExceeded(Box<str>),

    /// Sandbox execution timeout breach.
    #[error("Timeout exceeded in sandbox: {0}")]
    SandboxTimeout(Box<str>),

    /// General operation execution timeout breach.
    #[error("Operation timed out: {} (limit: {}ms)", .0.operation, .0.timeout_ms)]
    Timeout(Box<TimeoutDetail>),

    // ═══ Infrastructure ═══
    /// Data serialization or deserialization error.
    #[error("Serialization error: {0}")]
    Serialization(Box<str>),

    /// JSON processing error wrapper. Die Anzeige enthält nur Fehlerklasse und Position, nie
    /// Eingabewerte (`invalid type: string "…"` würde Nutzdaten in Logs und DTOs tragen, S9).
    #[error("JSON error: {}", json_error_summary(.0))]
    Json(#[from] serde_json::Error),

    /// Cryptographic operation error.
    #[error("Crypto error: {0}")]
    Crypto(Box<str>),

    /// Requested checkpoint missing or deleted.
    #[error("Checkpoint not found")]
    CheckpointNotFound,

    /// Distributed cluster operation error.
    #[error("Cluster error: {0}")]
    Cluster(Box<str>),

    /// Data parsing error.
    #[error("Parse error: {0}")]
    ParseError(Box<str>),

    /// Capability requested is not supported by this engine or implementation.
    #[error("Capability unsupported: {} - {}", .0.capability, .0.reason)]
    CapabilityUnsupported(Box<CapabilityUnsupportedDetail>),

    /// Snapshot isolation is unsupported for the requested search signal or graph strategy.
    #[error("Snapshot unsupported for signal/strategy: {0}")]
    SnapshotUnsupportedForSignal(Box<str>),

    /// Optimistic concurrency control stale read or version conflict.
    #[error("Stale read / OCC conflict: {0}")]
    StaleRead(Box<str>),

    /// Scan or query result limit exceeded.
    #[error("Limit exceeded: {} (limit: {})", .0.context, .0.limit)]
    LimitExceeded(Box<LimitExceededDetail>),

    /// GGUF-/Modell-Ladefehler (Candle-Backend). Nutzung: korrupte, unvollständige
    /// oder dimensions-inkompatible Modell-Dateien beim Laden über contextra-candle.
    #[error("Model load error for {}: {}", .0.path, .0.reason)]
    ModelLoad(Box<ModelLoadDetail>),

    /// Strukturelle Inkonsistenz zwischen Vektor-Index und Dokumentenspeicher:
    /// eine Vektor-ID im Index verweist auf ein DocId, das im Store nicht (mehr)
    /// existiert (Split-Brain-Zustand). Unterscheidet sich bewusst von `NotFound`,
    /// das für normale, erwartbare Lookup-Misses (z.B. TTL-Expiry) reserviert bleibt.
    #[error("Orphaned vector reference: index_id={} -> doc_id={}", .0.index_id, .0.doc_id)]
    OrphanedVectorReference(Box<OrphanedVectorReferenceDetail>),

    /// Group commit execution timeout exceeded for a follower transaction.
    #[error("Group commit timed out for transaction {tx_id}")]
    CommitTimeout {
        /// Identifier of timed out transaction.
        tx_id: u64,
    },

    /// KV-seitige `KvDeleteMode`-Konfiguration inkonsistent mit aktiven Invarianten.
    #[error("KV delete mode configuration error: {0}")]
    KvDeleteModeConfig(&'static str),

    /// KV-Quantisierungsfehler.
    #[error("KV quantization error: {0}")]
    KvQuantization(Box<str>),

    /// Durability mode configuration error.
    #[error("Durability configuration error: {0}")]
    DurabilityConfig(Box<str>),

    /// Plugin lifecycle or execution error.
    #[error("Plugin error: {0}")]
    Plugin(Box<str>),

    /// HNSW graph repair failure.
    #[deprecated(
        since = "0.1.0",
        note = "Indexspezifische Fehler gehören in das Crate contextra-vector"
    )]
    #[error("graph repair failed: {0}")]
    GraphRepairFailed(#[source] Box<HnswDeletionError>),

    /// Subsequent external or malicious truncation of an otherwise consistent WAL chain detected.
    #[error("WAL truncation attack detected: expected tail HMAC {:?}, actual tail HMAC {:?}", .0.expected_hmac, .0.actual_hmac)]
    WalTruncationDetected(Box<WalTruncationDetectedDetail>),

    /// Hardlink across distinct filesystems or volumes.
    #[error("Cross-device link failed: cannot hard link '{}' to '{}' across distinct filesystems/mounts", .0.source_path, .0.target_path)]
    CrossDeviceLink(Box<CrossDeviceLinkDetail>),

    /// Zugriff auf Daten, die einem Erase-Auftrag unterliegen. Absichtlich ohne Details.
    #[error("Operation rejected: target is subject to erasure")]
    Erased,

    /// The persistence handle is poisoned and rejects further writes (`R-4`).
    ///
    /// Nothing was written by the rejected operation.
    #[error("WAL handle poisoned ({cause:?}); requires explicit recovery or reload before further writes (E-FSYNC-1, INV-FSYNC-1)")]
    Poisoned {
        /// Why the handle was poisoned.
        cause: PoisonCauseKind,
    },

    /// A write or sync failed after data may already have reached the medium.
    ///
    /// The operation may or may not be visible after reopening; callers must not
    /// assume either outcome.
    #[error("Durability outcome unknown: {reason}")]
    DurabilityOutcomeUnknown {
        /// Operating system or call site context.
        reason: Box<str>,
    },

    /// Another holder owns the exclusive lock on the data directory.
    #[error("Datenverzeichnis bereits in Benutzung: {path}")]
    AlreadyLocked {
        /// Locked path.
        path: Box<str>,
    },

    /// The platform cannot synchronise directory entries.
    #[error("Directory sync is unavailable on this platform: {path}")]
    DirSyncUnavailable {
        /// Directory that could not be synchronised.
        path: Box<str>,
    },

    /// Embedding fingerprint differs from the one bound to the collection (`D-48`).
    #[error("Model mismatch in collection '{}': stored {}, offered {}", .0.collection, .0.stored, .0.offered)]
    ModelMismatch(Box<ModelMismatchDetail>),

    /// Write/query/inference admission budget temporarily saturated (`D-55`, `R-6`).
    #[error("System overloaded; retry after {retry_after_ms} ms")]
    Overloaded {
        /// Suggested retry backoff in milliseconds.
        retry_after_ms: u32,
    },

    /// Store degraded to read-only due to ENOSPC on flush/compaction (`R-10`, `R-6`).
    #[error("Store is in read-only degraded mode (ENOSPC); reads and erase remain available")]
    ReadOnlyDegraded,

    /// Data directory resides on an unsupported filesystem (`D-57`, `SPEC §9.3`, `R-6`).
    #[error("Unsupported filesystem class for data directory: {class:?}")]
    UnsupportedFilesystem {
        /// Classified filesystem category.
        class: FsClass,
    },

    /// On-disk store format does not match the supported format version (`D-92`, `R-6`).
    #[error(
        "Unsupported store format version '{found}'; re-ingest from source documents required"
    )]
    UnsupportedStoreVersion {
        /// Detected format description or marker.
        found: Box<str>,
    },

    /// Last WAL frame has sync/length framing but failed integrity check (`D-56`, `D-81`, `R-6`).
    #[error("Ambiguous WAL tail in segment {} at offset {}: {}", .0.segment, .0.offset, .0.reason)]
    WalTailAmbiguous(Box<WalTailAmbiguousDetail>),

    /// Validated WAL frame failed deterministic apply_batch (`D-90`, `R-6`).
    #[error("WAL apply_batch invariant violation at CommitSeq({seq})")]
    WalApplyFailed {
        /// Commit sequence whose application failed.
        seq: u64,
    },

    /// Pin/Transaction/CollectionView exceeded `max_pin_age` (`D-103`, `R-6`).
    #[error("Snapshot at CommitSeq({seq}) expired")]
    SnapshotExpired {
        /// Commit sequence of the expired snapshot.
        seq: u64,
    },

    /// Corrupted `CSG2` segment file or block (`WPS-02`, `R-6`).
    #[error("Corrupt segment '{}' at block {}: {}", .0.file, .0.block, .0.reason)]
    SegmentCorrupt(Box<SegmentCorruptDetail>),

    /// WAL replay exceeded configured memory budget even after incremental flush (`WPS-08`, `E-4`, `R-6`).
    #[error("WAL replay memory budget exceeded: needed {needed} bytes, limit {limit} bytes")]
    ReplayBudgetExceeded {
        /// Required bytes for remaining replay data.
        needed: u64,
        /// Configured memory budget limit.
        limit: u64,
    },

    /// Operation on a handle whose instance was closed (`PS-F06`).
    #[error("Instance is closed; open it again")]
    Closed,
    /// Embedding provider temporarily unavailable; retrying later may succeed (`B-102`, `B-23`).
    #[error("Embedding provider unavailable: {0}")]
    EmbeddingUnavailable(Box<str>),
    /// Embedding provider failed permanently for this input (`B-102`, `B-23`).
    #[error("Embedding failed: {0}")]
    EmbeddingFailed(Box<str>),
    /// A panic was caught at a call boundary (`B-101`, `D-204`: `CTX_ERR_PANIC`; `DR2-20`).
    ///
    /// Carries only the boundary or a category. The panic message itself may contain user data
    /// and must not be copied in here: this text ends up in logs and DTOs.
    #[error("Panic caught at call boundary: {0}")]
    Panic(Box<str>),
    /// The filesystem turned read-only (`EROFS`, e.g. `ext4 errors=remount-ro`; `DR1-16`).
    ///
    /// Unlike [`Self::ReadOnlyDegraded`], erase is blocked as well: nothing can be removed or
    /// rewritten. The handle is not poisoned; only close and remount help.
    #[error(
        "Filesystem is read-only (EROFS); writes and erase stay blocked until close and remount"
    )]
    ReadOnlyFilesystem,
    /// `reload_cold()` refused because direct I/O is not verified (`INV-RECOVER-3`; `DR1-16`).
    ///
    /// A buffered read could return page-cache bytes that never reached the medium, so the store
    /// stays poisoned.
    #[error("Cold reload requires verified direct I/O; the store stays poisoned (INV-RECOVER-3)")]
    ColdReloadRequiresDirectIo,
}

const _: () = assert!(std::mem::size_of::<ContextraError>() <= 24);

/// Grobe Fehlerklasse (`D-110`). Steuert CLI-Exit-Code, MCP-Antwort und den
/// „nächsten Schritt“ für Agenten.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorClass {
    /// Eingabe oder Konfiguration ist falsch; Aufrufer muss sie ändern.
    Input,
    /// Ziel existiert nicht (oder ist gelöscht).
    NotFound,
    /// Gleichzeitiger Zugriff oder Versionskonflikt.
    Conflict,
    /// Vorübergehend ausgelastet; Wiederholen ist sinnvoll.
    Overloaded,
    /// Eingeschränkter Betrieb (z. B. nur lesend).
    Degraded,
    /// Snapshot oder Pin ist abgelaufen.
    Expired,
    /// Daten oder Handle sind beschädigt bzw. nicht vertrauenswürdig.
    Integrity,
    /// Ausgang eines Schreibvorgangs ist unbekannt.
    OutcomeUnknown,
    /// Interner Fehler ohne spezifischere Klasse.
    Internal,
    /// Eine Frist ist abgelaufen (`SPEC §4 R-6`, CLI-Exit `9` nach `§9.3`).
    Deadline,
}

impl ErrorClass {
    /// Nur `Overloaded` ist ohne Änderung des Aufrufs wiederholbar.
    #[must_use]
    pub const fn retryable(self) -> bool {
        matches!(self, Self::Overloaded)
    }
}

#[allow(deprecated)]
impl From<HnswDeletionError> for ContextraError {
    fn from(err: HnswDeletionError) -> Self {
        Self::GraphRepairFailed(Box::new(err))
    }
}

/// Fasst einen `serde_json`-Fehler ohne Eingabewerte zusammen: Klasse, Zeile und Spalte.
pub(crate) fn json_error_summary(err: &serde_json::Error) -> String {
    use serde_json::error::Category;
    let klasse = match err.classify() {
        Category::Io => "io",
        Category::Syntax => "syntax",
        Category::Data => "data",
        Category::Eof => "unexpected end of input",
    };
    format!(
        "{klasse} error at line {} column {}",
        err.line(),
        err.column()
    )
}

impl ContextraError {
    /// Ordnet den Fehler einer [`ErrorClass`] zu (`D-110`).
    ///
    /// Bewusst ohne Wildcard-Arm: eine neue Variante muss hier eingeordnet
    /// werden, sonst bricht der Build.
    #[must_use]
    #[allow(deprecated)]
    pub fn class(&self) -> ErrorClass {
        match self {
            Self::InvalidInput(_)
            | Self::PolicyViolation(_)
            | Self::EmbeddingDimensionMismatch { .. }
            | Self::ParseError(_)
            | Self::CapabilityUnsupported(_)
            | Self::SnapshotUnsupportedForSignal(_)
            | Self::LimitExceeded(_)
            | Self::KvDeleteModeConfig(_)
            | Self::DurabilityConfig(_)
            | Self::ModelMismatch(_)
            | Self::UnsupportedFilesystem { .. }
            | Self::Closed => ErrorClass::Input,
            Self::NotFound(_) | Self::CheckpointNotFound | Self::Erased => ErrorClass::NotFound,
            Self::Conflict(_) | Self::StaleRead(_) | Self::AlreadyLocked { .. } => {
                ErrorClass::Conflict
            }
            Self::Overloaded { .. } => ErrorClass::Overloaded,
            Self::ReadOnlyDegraded
            | Self::HnswConnectivityDegraded { .. }
            | Self::EmbeddingUnavailable(_)
            // Lesen bleibt möglich; kein Defekt und nicht durch Wiederholen heilbar.
            | Self::ReadOnlyFilesystem => ErrorClass::Degraded,
            Self::SnapshotExpired { .. } => ErrorClass::Expired,
            Self::Poisoned { .. }
            | Self::WalCorruption(_)
            | Self::ChecksumMismatch(_)
            | Self::WalApplyFailed { .. }
            | Self::UnsupportedStoreVersion { .. }
            | Self::WalTailAmbiguous(_)
            | Self::WalTruncationDetected(_)
            | Self::OrphanedVectorReference(_)
            | Self::SegmentCorrupt(_)
            // Der Store bleibt vergiftet, also dieselbe Klasse wie `Poisoned`.
            | Self::ColdReloadRequiresDirectIo => ErrorClass::Integrity,
            // `CommitTimeout`: Die Wartezeit eines Teilnehmers am Gruppencommit ist abgelaufen,
            // der Commit kann trotzdem dauerhaft werden. Deshalb nicht `Deadline`.
            Self::DurabilityOutcomeUnknown { .. } | Self::CommitTimeout { .. } => {
                ErrorClass::OutcomeUnknown
            }
            Self::Internal(_)
            | Self::Storage(_)
            | Self::Io(_)
            | Self::Transaction(_)
            | Self::InvalidSequenceNumber(_)
            | Self::Index(_)
            | Self::Text(_)
            | Self::MemoryBudgetExceeded { .. }
            | Self::ReplayBudgetExceeded { .. }
            | Self::Sandbox(_)
            | Self::MemoryLimitExceeded(_)
            | Self::Serialization(_)
            | Self::Json(_)
            | Self::Crypto(_)
            | Self::Cluster(_)
            | Self::ModelLoad(_)
            | Self::KvQuantization(_)
            | Self::Plugin(_)
            | Self::GraphRepairFailed(_)
            | Self::CrossDeviceLink(_)
            | Self::DirSyncUnavailable { .. }
            | Self::EmbeddingFailed(_)
            | Self::Panic(_) => ErrorClass::Internal,
            Self::TransactionTimeout { .. } | Self::SandboxTimeout(_) | Self::Timeout(_) => {
                ErrorClass::Deadline
            }
        }
    }

    /// Creates a `LimitExceeded` error.
    // ANCHOR[contextra-types:ERR-FN-LIMIT_EXCEEDED]
    pub fn limit_exceeded(limit: usize, context: impl Into<String>) -> Self {
        Self::LimitExceeded(Box::new(LimitExceededDetail {
            limit,
            context: context.into(),
        }))
    }

    /// Creates a `ModelLoad` error.
    // ANCHOR[contextra-types:ERR-FN-MODEL_LOAD]
    pub fn model_load(path: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::ModelLoad(Box::new(ModelLoadDetail {
            path: path.into(),
            reason: reason.into(),
        }))
    }

    /// Creates an `OrphanedVectorReference` error.
    // ANCHOR[contextra-types:ERR-FN-ORPHANED_VECTOR_REFERENCE]
    pub fn orphaned_vector_reference(
        doc_id: impl Into<String>,
        index_id: impl Into<String>,
    ) -> Self {
        Self::OrphanedVectorReference(Box::new(OrphanedVectorReferenceDetail {
            doc_id: doc_id.into(),
            index_id: index_id.into(),
        }))
    }

    /// Creates a `CapabilityUnsupported` error.
    // ANCHOR[contextra-types:ERR-FN-CAPABILITY_UNSUPPORTED]
    pub fn capability_unsupported(
        capability: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self::CapabilityUnsupported(Box::new(CapabilityUnsupportedDetail {
            capability: capability.into(),
            reason: reason.into(),
        }))
    }
    /// Creates an `InvalidInput` error from any displayable value.
    // ANCHOR[contextra-types:ERR-FN-INVALID_INPUT]
    pub fn invalid_input(msg: impl Into<String>) -> Self {
        Self::InvalidInput(msg.into().into_boxed_str())
    }

    /// Creates a `WalCorruption` error.
    // ANCHOR[contextra-types:ERR-FN-WAL_CORRUPTION]
    pub fn wal_corruption(offset: u64, reason: impl Into<String>) -> Self {
        Self::WalCorruption(Box::new(WalCorruptionDetail {
            segment: 0,
            offset,
            reason: reason.into().into_boxed_str(),
        }))
    }

    /// Creates a segment-qualified `WalCorruption` error (`R-10`).
    pub fn wal_corruption_at(segment: u32, offset: u64, reason: impl Into<String>) -> Self {
        Self::WalCorruption(Box::new(WalCorruptionDetail {
            segment,
            offset,
            reason: reason.into().into_boxed_str(),
        }))
    }

    /// Creates a `ChecksumMismatch` error.
    // ANCHOR[contextra-types:ERR-FN-CHECKSUM_MISMATCH]
    pub fn checksum_mismatch(path: impl Into<String>, block_id: u64) -> Self {
        Self::ChecksumMismatch(Box::new(ChecksumMismatchDetail {
            path: path.into(),
            block_id,
        }))
    }

    /// Creates a `CrossDeviceLink` error.
    // ANCHOR[contextra-types:ERR-FN-CROSS_DEVICE_LINK]
    pub fn cross_device_link(
        source_path: impl Into<String>,
        target_path: impl Into<String>,
    ) -> Self {
        Self::CrossDeviceLink(Box::new(CrossDeviceLinkDetail {
            source_path: source_path.into(),
            target_path: target_path.into(),
        }))
    }

    /// Creates a `WalTruncationDetected` error.
    // ANCHOR[contextra-types:ERR-FN-WAL_TRUNCATION_DETECTED]
    pub fn wal_truncation_detected(expected_hmac: [u8; 32], actual_hmac: [u8; 32]) -> Self {
        Self::WalTruncationDetected(Box::new(WalTruncationDetectedDetail {
            expected_hmac,
            actual_hmac,
        }))
    }

    /// Returns `true` if this error represents an optimistic concurrency control (OCC) conflict or stale read.
    // ANCHOR[contextra-types:ERR-FN-IS_OCC_CONFLICT]
    pub fn is_occ_conflict(&self) -> bool {
        matches!(self, Self::StaleRead(_) | Self::Conflict(_))
    }
}

impl From<std::array::TryFromSliceError> for ContextraError {
    fn from(e: std::array::TryFromSliceError) -> Self {
        Self::ParseError(e.to_string().into_boxed_str())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn contextra_error_display_no_panic() {
        let variants = [
            ContextraError::Internal("test".into()),
            ContextraError::InvalidInput("test".into()),
            ContextraError::NotFound("test".into()),
            ContextraError::Storage("test".into()),
            ContextraError::PolicyViolation("test".into()),
            ContextraError::wal_corruption(10, "test"),
            ContextraError::checksum_mismatch("file", 1),
            ContextraError::Transaction("test".into()),
            ContextraError::TransactionTimeout {
                tx_id: 1,
                elapsed_ms: 100,
            },
            ContextraError::Conflict("test".into()),
            ContextraError::InvalidSequenceNumber(1),
            ContextraError::Index("test".into()),
            ContextraError::EmbeddingDimensionMismatch {
                expected: 1536,
                got: 768,
            },
            ContextraError::HnswConnectivityDegraded { deleted_ratio: 0.1 },
            ContextraError::Text("test".into()),
            ContextraError::MemoryBudgetExceeded {
                used_mb: 10,
                limit_mb: 5,
            },
            ContextraError::Sandbox("test".into()),
            ContextraError::MemoryLimitExceeded("test".into()),
            ContextraError::SandboxTimeout("test".into()),
            ContextraError::Serialization("test".into()),
            ContextraError::Crypto("test".into()),
            ContextraError::CheckpointNotFound,
            ContextraError::Cluster("test".into()),
            ContextraError::ParseError("test".into()),
            ContextraError::model_load("model.gguf", "corrupt header"),
            ContextraError::orphaned_vector_reference("doc_123", "idx_456"),
            ContextraError::KvQuantization("test".into()),
            ContextraError::DurabilityConfig("test".into()),
            ContextraError::cross_device_link("/a/file.sst", "/b/file.sst"),
        ];
        for v in &variants {
            let _ = format!("{v}");
            let _ = format!("{v:?}");
        }
    }

    #[test]
    fn test_invalid_input_helper() {
        let err = ContextraError::invalid_input("bad param");
        match err {
            ContextraError::InvalidInput(msg) => assert_eq!(&*msg, "bad param"),
            _ => panic!("Expected InvalidInput, got {:?}", err),
        }
    }

    #[test]
    fn test_capability_unsupported_helper() {
        let err = ContextraError::capability_unsupported("snapshot_read_at", "ADR-024");
        assert_eq!(
            err.to_string(),
            "Capability unsupported: snapshot_read_at - ADR-024"
        );
        match err {
            ContextraError::CapabilityUnsupported(detail) => {
                assert_eq!(detail.capability, "snapshot_read_at");
                assert_eq!(detail.reason, "ADR-024");
            }
            _ => panic!("Expected CapabilityUnsupported, got {:?}", err),
        }
    }

    #[test]
    fn test_from_try_from_slice_error() {
        let slice: &[u8] = &[1, 2, 3];
        let try_from_res: std::result::Result<[u8; 4], _> = slice.try_into();
        assert!(try_from_res.is_err());

        let parse_err: ContextraError = try_from_res.unwrap_err().into();
        match parse_err {
            ContextraError::ParseError(msg) => {
                assert!(msg.contains("could not convert slice to array") || msg.contains("slice"));
            }
            _ => panic!("Expected ParseError, got {:?}", parse_err),
        }
    }

    #[test]
    fn test_error_display_all_variants() {
        // Core & Logic
        assert_eq!(
            ContextraError::Internal("test".into()).to_string(),
            "Internal error: test"
        );
        assert_eq!(
            ContextraError::InvalidInput("test".into()).to_string(),
            "Invalid input: test"
        );
        assert_eq!(
            ContextraError::NotFound("doc_1".into()).to_string(),
            "Not found: doc_1"
        );
        assert_eq!(
            ContextraError::PolicyViolation("test".into()).to_string(),
            "Policy violation: test"
        );

        // Storage Engine
        assert_eq!(
            ContextraError::Storage("test".into()).to_string(),
            "Storage error: test"
        );
        assert_eq!(
            ContextraError::wal_corruption(1024, "invalid header").to_string(),
            "WAL corruption detected in segment 0 at offset 1024: invalid header"
        );
        assert_eq!(
            ContextraError::checksum_mismatch("f", 1).to_string(),
            "Checksum mismatch: file=f, block=1"
        );

        // Transactions & Consistency
        assert_eq!(
            ContextraError::Transaction("test".into()).to_string(),
            "Transaction error: test"
        );
        assert_eq!(
            ContextraError::TransactionTimeout {
                tx_id: 1,
                elapsed_ms: 50
            }
            .to_string(),
            "Transaction 1 timed out after 50ms"
        );
        assert_eq!(
            ContextraError::Conflict("test".into()).to_string(),
            "Conflict: test"
        );
        assert_eq!(
            ContextraError::InvalidSequenceNumber(42).to_string(),
            "Invalid sequence number: 42"
        );

        // Index & Search
        assert_eq!(
            ContextraError::Index("test".into()).to_string(),
            "Index error: test"
        );
        assert_eq!(
            ContextraError::EmbeddingDimensionMismatch {
                expected: 1536,
                got: 768
            }
            .to_string(),
            "Embedding dimension mismatch: expected 1536, got 768"
        );
        assert_eq!(
            ContextraError::HnswConnectivityDegraded {
                deleted_ratio: 25.0
            }
            .to_string(),
            "HNSW graph connectivity degraded: 25.0% deleted nodes"
        );
        assert_eq!(
            ContextraError::Text("test".into()).to_string(),
            "Text engine error: test"
        );

        // Resources & Sandbox
        assert_eq!(
            ContextraError::MemoryBudgetExceeded {
                used_mb: 100,
                limit_mb: 50
            }
            .to_string(),
            "Memory budget exceeded: 100MB / 50MB"
        );
        assert_eq!(
            ContextraError::Sandbox("test".into()).to_string(),
            "Sandbox error: test"
        );
        assert_eq!(
            ContextraError::MemoryLimitExceeded("test".into()).to_string(),
            "Memory limit exceeded in sandbox: test"
        );
        assert_eq!(
            ContextraError::SandboxTimeout("test".into()).to_string(),
            "Timeout exceeded in sandbox: test"
        );

        // Infrastructure
        assert_eq!(
            ContextraError::Serialization("test".into()).to_string(),
            "Serialization error: test"
        );
        assert_eq!(
            ContextraError::Crypto("test".into()).to_string(),
            "Crypto error: test"
        );
        assert_eq!(
            ContextraError::CheckpointNotFound.to_string(),
            "Checkpoint not found"
        );
        assert_eq!(
            ContextraError::Cluster("test".into()).to_string(),
            "Cluster error: test"
        );
        assert_eq!(
            ContextraError::ParseError("test".into()).to_string(),
            "Parse error: test"
        );
    }

    #[test]
    fn test_from_conversions() {
        use std::error::Error;

        // Io
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let m_err: ContextraError = io_err.into();
        assert!(matches!(m_err, ContextraError::Io(_)));
        assert!(m_err.source().is_some());

        // Json
        let json_str = "{ invalid }";
        let json_err: serde_json::Error =
            serde_json::from_str::<serde_json::Value>(json_str).unwrap_err();
        let m_err2: ContextraError = json_err.into();
        assert!(matches!(m_err2, ContextraError::Json(_)));
        assert!(m_err2.source().is_some());

        // Other variants should return None for source()
        let m_err3 = ContextraError::Internal("test".into());
        assert!(m_err3.source().is_none());
    }

    #[test]
    fn test_result_alias() {
        fn fail() -> Result<()> {
            Err(ContextraError::Internal("failed".into()))
        }
        let res = fail();
        assert!(res.is_err());
    }

    /// Mutation-robustness test: verifies that `From<std::io::Error>` preserves the
    /// original I/O error message in the Display output.
    ///
    /// # Anti-Mirroring
    /// Expected string `"I/O error: "` is a hand-written prefix, independent of the format
    /// impl string `"I/O error: {0}"`. If the format string changed (e.g. prefix dropped),
    /// this test would catch it.
    ///
    /// # Mutation robustness
    /// Removing the `#[from]` attribute would break this test (Io variant would stop matching).
    /// Changing the prefix from "I/O error" to anything else would break the `starts_with` assert.
    #[test]
    fn test_io_error_message_preserved() {
        let sentinel = "unique_sentinel_message_for_mutation_test_42";
        let io_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, sentinel);
        let mf_err: ContextraError = io_err.into();

        // Must be the Io variant — not Internal or Storage
        assert!(
            matches!(mf_err, ContextraError::Io(_)),
            "Expected ContextraError::Io, got: {:?}",
            mf_err
        );

        // The original message must survive in the Display output (no message loss)
        let display = mf_err.to_string();
        assert!(
            display.contains(sentinel),
            "io::Error message must be preserved. Display was: {:?}",
            display
        );
        // The ContextraError prefix must also be present (structural check)
        assert!(
            display.starts_with("I/O error:"),
            "Expected 'I/O error:' prefix, got: {:?}",
            display
        );
    }

    /// Mutation-robustness test: verifies `From<serde_json::Error>` carries the parse error info.
    ///
    /// # Anti-Mirroring
    /// `"JSON error:"` is a hand-written known-stable string; not derived from the format macro.
    #[test]
    fn json_fehler_enthaelt_keine_eingabewerte() {
        let err = serde_json::from_str::<u64>("\"geheimer-wert\"").unwrap_err();
        assert!(
            err.to_string().contains("geheimer-wert"),
            "Annahme zu serde_json"
        );
        let mf: ContextraError = err.into();
        assert!(!mf.to_string().contains("geheimer-wert"), "{mf}");
    }

    #[test]
    fn test_json_error_message_preserved() {
        let sentinel_json = "{\"key\": }"; // Valid JSON prefix, invalid tail
        let json_err = serde_json::from_str::<serde_json::Value>(sentinel_json).unwrap_err();
        let original_msg = json_err.to_string();
        let mf_err: ContextraError = json_err.into();

        assert!(matches!(mf_err, ContextraError::Json(_)));

        let display = mf_err.to_string();
        // Message from the JSON parser must survive in the output
        assert!(
            display.contains("syntax error at line 1"),
            "Json error class and position must be preserved. Display: {:?}, original: {:?}",
            display,
            original_msg
        );
        assert!(
            display.starts_with("JSON error:"),
            "Expected 'JSON error:' prefix, got: {:?}",
            display
        );
    }

    /// Mutation-robustness test: WalCorruption fields must not be transposed.
    ///
    /// # Invariant
    /// Swapping `offset` and `reason` in the struct definition would break this test.
    /// Using the same value for both fields (lazy test) would not — this test uses distinct
    /// types to make field-swapping impossible, and distinct values to catch display-level bugs.
    #[test]
    fn test_wal_corruption_fields_not_transposed() {
        let err = ContextraError::wal_corruption(98765, "corrupted hmac chain");
        let display = err.to_string();

        // The numeric offset must appear in the display — not be silently replaced by the reason
        assert!(
            display.contains("98765"),
            "WalCorruption offset must appear in display: {:?}",
            display
        );
        // The reason text must also appear
        assert!(
            display.contains("corrupted hmac chain"),
            "WalCorruption reason must appear in display: {:?}",
            display
        );
        // The offset must NOT accidentally appear where the reason should be
        // (catches field-transposition bug in format string)
        assert!(
            !display.starts_with("WAL corruption detected in segment 0 at offset corrupted"),
            "Offset and reason must not be transposed: {:?}",
            display
        );
    }

    /// Mutation-robustness test: ChecksumMismatch fields must not be transposed.
    #[test]
    fn test_checksum_mismatch_fields_not_transposed() {
        let err = ContextraError::checksum_mismatch("data_segment_003.sst", 887766);
        let display = err.to_string();

        // Check path and block_id are present
        assert!(
            display.contains("data_segment_003.sst"),
            "ChecksumMismatch path must appear in display: {:?}",
            display
        );
        assert!(
            display.contains("887766"),
            "ChecksumMismatch block_id must appear in display: {:?}",
            display
        );

        // Verify correct field positions (path shouldn't be formatted into block position)
        assert!(
            display.contains("file=data_segment_003.sst"),
            "Path formatted incorrectly: {:?}",
            display
        );
        assert!(
            display.contains("block=887766"),
            "Block ID formatted incorrectly: {:?}",
            display
        );
    }

    /// Mutation-robustness test: TransactionTimeout fields must not be transposed.
    #[test]
    fn test_transaction_timeout_fields_not_transposed() {
        let err = ContextraError::TransactionTimeout {
            tx_id: 112233,
            elapsed_ms: 998877,
        };
        let display = err.to_string();

        assert!(
            display.contains("112233"),
            "TransactionTimeout tx_id must appear in display: {:?}",
            display
        );
        assert!(
            display.contains("998877"),
            "TransactionTimeout elapsed_ms must appear in display: {:?}",
            display
        );

        // Position checks
        assert!(
            display.starts_with("Transaction 112233 timed out"),
            "Transaction ID formatted in wrong place: {:?}",
            display
        );
        assert!(
            display.contains("after 998877ms"),
            "Elapsed ms formatted in wrong place: {:?}",
            display
        );
    }

    /// Mutation-robustness test: MemoryBudgetExceeded fields must not be transposed.
    #[test]
    fn test_memory_budget_exceeded_fields_not_transposed() {
        let err = ContextraError::MemoryBudgetExceeded {
            used_mb: 4096,
            limit_mb: 8192,
        };
        let display = err.to_string();

        assert!(
            display.contains("4096"),
            "MemoryBudgetExceeded used_mb must appear in display: {:?}",
            display
        );
        assert!(
            display.contains("8192"),
            "MemoryBudgetExceeded limit_mb must appear in display: {:?}",
            display
        );

        // Position checks
        assert!(
            display.contains("4096MB / 8192MB"),
            "Used and limit MB fields are transposed or misformatted: {:?}",
            display
        );
    }

    /// Mutation-robustness test: asserts HnswConnectivityDegraded deleted_ratio is preserved as-is.
    ///
    /// Checks that the deleted_ratio is preserved without scaling (not divided/multiplied by 100)
    /// and that the formatting accurately reflects the ratio.
    #[test]
    fn test_hnsw_connectivity_degraded_preserves_ratio() {
        let sentinel_ratio = 37.42;
        let err = ContextraError::HnswConnectivityDegraded {
            deleted_ratio: sentinel_ratio,
        };

        if let ContextraError::HnswConnectivityDegraded { deleted_ratio } = err {
            assert!(
                (deleted_ratio - sentinel_ratio).abs() < f64::EPSILON,
                "deleted_ratio must be preserved as-is: expected {}, got {}",
                sentinel_ratio,
                deleted_ratio
            );
        } else {
            panic!("Expected ContextraError::HnswConnectivityDegraded");
        }

        let display = err.to_string();
        assert!(
            display.contains("37.4%"),
            "Display formatting must contain '37.4%': got {:?}",
            display
        );
    }

    #[test]
    fn test_error_constructor_helpers() {
        let err_cap = ContextraError::capability_unsupported("vector_search", "no_gpu");
        assert!(matches!(
            err_cap,
            ContextraError::CapabilityUnsupported(ref d)
                if d.capability == "vector_search" && d.reason == "no_gpu"
        ));

        let err_inv = ContextraError::invalid_input("key cannot be empty");
        assert!(
            matches!(err_inv, ContextraError::InvalidInput(ref msg) if &**msg == "key cannot be empty")
        );

        let err_wal = ContextraError::wal_corruption(1024, "bad crc");
        assert!(matches!(
            err_wal,
            ContextraError::WalCorruption(ref d) if d.offset == 1024 && &*d.reason == "bad crc"
        ));

        let err_chk = ContextraError::checksum_mismatch("/var/data.sst", 7);
        assert!(matches!(
            err_chk,
            ContextraError::ChecksumMismatch(ref d) if d.path == "/var/data.sst" && d.block_id == 7
        ));
    }

    #[test]
    fn test_dto_with_details_override() {
        use crate::error_dto::ContextraErrorDto;
        let dto = ContextraErrorDto::with_details(
            "CustomKind",
            "Custom message",
            serde_json::json!({"trace_id": "12345"}),
        );
        assert_eq!(dto.kind, "CustomKind");
        assert_eq!(dto.message, "Custom message");
        assert_eq!(
            dto.details.expect("details present").get("trace_id"),
            Some(&serde_json::json!("12345"))
        );
    }

    #[test]
    fn test_model_load_and_orphaned_vector_display() {
        let err_model = ContextraError::model_load("/models/llama3.gguf", "invalid tensor layout");
        assert_eq!(
            err_model.to_string(),
            "Model load error for /models/llama3.gguf: invalid tensor layout"
        );
        match err_model {
            ContextraError::ModelLoad(d) => {
                assert_eq!(d.path, "/models/llama3.gguf");
                assert_eq!(d.reason, "invalid tensor layout");
            }
            _ => panic!("Expected ModelLoad, got {:?}", err_model),
        }

        let err_orphan = ContextraError::orphaned_vector_reference("doc_99", "vec_1001");
        assert_eq!(
            err_orphan.to_string(),
            "Orphaned vector reference: index_id=vec_1001 -> doc_id=doc_99"
        );
        match err_orphan {
            ContextraError::OrphanedVectorReference(d) => {
                assert_eq!(d.doc_id, "doc_99");
                assert_eq!(d.index_id, "vec_1001");
            }
            _ => panic!("Expected OrphanedVectorReference, got {:?}", err_orphan),
        }
    }

    #[test]
    fn test_step_id() {
        let step = StepId::new(42);
        assert_eq!(step.inner(), 42);
        assert_eq!(format!("{step}"), "StepId(42)");
        assert_eq!(StepId::from(42), step);
    }

    #[test]
    fn test_cross_device_link_display_and_helper() {
        let err = ContextraError::cross_device_link("/mnt/a/1.sst", "/mnt/b/1.sst");
        assert_eq!(
            err.to_string(),
            "Cross-device link failed: cannot hard link '/mnt/a/1.sst' to '/mnt/b/1.sst' across distinct filesystems/mounts"
        );
        match err {
            ContextraError::CrossDeviceLink(d) => {
                assert_eq!(d.source_path, "/mnt/a/1.sst");
                assert_eq!(d.target_path, "/mnt/b/1.sst");
            }
            _ => panic!("Expected CrossDeviceLink variant"),
        }
    }

    #[test]
    fn test_is_occ_conflict() {
        let stale = ContextraError::StaleRead("OCC conflict".into());
        let conflict = ContextraError::Conflict("Key conflict".into());
        let not_found = ContextraError::NotFound("Key not found".into());

        assert!(stale.is_occ_conflict());
        assert!(conflict.is_occ_conflict());
        assert!(!not_found.is_occ_conflict());
    }
}
