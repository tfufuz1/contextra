//! Synchroner Kernel-Port `CommitApplier` und Pipeline-Vertragstypen (`SPEC §6.5`, `§6.9`, `D-86`, `D-89`, `D-90`).
//!
//! Wahrt die Ring-Grenze: `contextra-store` (Ring 1) kennt keine Ring-3-Engine-Typen, sondern
//! übergibt ausschließlich [`DurableBatch`] an [`CommitApplier::apply_batch`] (total auf
//! vom Aktor vorab geprüften Frames).

use bytes::Bytes;
use contextra_types::{
    CatalogColId, ChunkSlot, CollectionName, CommitSeq, ContextraError, DocKey, Result, TenantId,
};

/// Einzelne Operation innerhalb eines `MFW5`-Batch-Frames (`SPEC §6.3`, `I-15`).
#[derive(Debug, Clone, PartialEq)]
pub enum WalOp {
    /// Kanonisch kodierter Chunk-Datensatz `t:{tenant}:c:{col}:r:{slot_be32}`.
    PutRecord {
        /// Mandanten-ID.
        tenant: TenantId,
        /// Dichte Collection-ID.
        col: CatalogColId,
        /// Vom WAL-Writer-Aktor in WAL-Reihenfolge vergebener Chunk-Slot.
        slot: ChunkSlot,
        /// Kanonisch binär kodierte Datensatz-Bytes (`D-88`).
        record_bytes: Bytes,
    },
    /// Vektor-Nutzlast eines Chunks (in `V3` über `CommitApplier` an Engine/Vektor-Tail).
    PutVector {
        /// Mandanten-ID.
        tenant: TenantId,
        /// Dichte Collection-ID.
        col: CatalogColId,
        /// Zugehöriger Chunk-Slot.
        slot: ChunkSlot,
        /// Vektor-Dimension (`> 0`).
        dim: u32,
        /// Flache `f32`-Komponenten.
        values: Vec<f32>,
    },
    /// Setzt `ret_seq[slot] = CommitSeq` in der Sichtbarkeitstabelle (`SPEC §5.2`, `§6.9`).
    Retire {
        /// Mandanten-ID.
        tenant: TenantId,
        /// Dichte Collection-ID.
        col: CatalogColId,
        /// Zu retirender Slot.
        slot: ChunkSlot,
    },
    /// Dokument-Manifest `t:{tenant}:c:{col}:dm:{doc_key}` mit FCW-`expected_version` (`I-16`, `D-83`).
    PutManifest {
        /// Mandanten-ID.
        tenant: TenantId,
        /// Dichte Collection-ID.
        col: CatalogColId,
        /// Erwartete Vorversion für First-Committer-Wins (`None` = Neuanlage).
        expected_version: Option<u64>,
        /// Dokument-Schlüssel.
        doc_key: DocKey,
        /// Kanonisch binär kodiertes `DocumentManifest`.
        manifest_bytes: Bytes,
    },
    /// Generischer KV-Put (z. B. Katalog, Fingerprint, interne Metadaten).
    KvPut {
        /// Vollständiger physischer Schlüssel.
        key: Bytes,
        /// Wert.
        value: Bytes,
    },
    /// Generischer KV-Delete (z. B. Löschen des Dokument-Manifests beim `delete`).
    KvDelete {
        /// Vollständiger physischer Schlüssel.
        key: Bytes,
    },
}

/// Slot-lose vorbereitete Operation aus Schritt 1 (außerhalb des Aktors, `I-2`).
#[derive(Debug, Clone, PartialEq)]
pub enum StagedOp {
    /// Einfügen eines neuen Chunks samt optionalem Vektor; `ChunkSlot` vergibt erst Schritt 2.
    PutChunk {
        /// Mandant.
        tenant: TenantId,
        /// Collection.
        col: CatalogColId,
        /// Kanonisch kodierter Chunk-Datensatz.
        record_bytes: Bytes,
        /// Optionaler Vektor `(dim, f32-Werte)`.
        vector: Option<(u32, Vec<f32>)>,
    },
    /// Retire eines bestehenden Slots.
    Retire {
        /// Mandant.
        tenant: TenantId,
        /// Collection.
        col: CatalogColId,
        /// Bestehender Slot.
        slot: ChunkSlot,
    },
    /// Manifest-Aktualisierung mit optionalem Platzhalter-Offset für neu vergebene Slots.
    PutManifest {
        /// Mandant.
        tenant: TenantId,
        /// Collection.
        col: CatalogColId,
        /// Erwartete Vorversion (`expected_version`, `D-83`).
        expected_version: Option<u64>,
        /// Dokument-Schlüssel.
        doc_key: DocKey,
        /// Kanonisches Manifest.
        manifest_bytes: Bytes,
    },
    /// Generischer KV-Put.
    KvPut {
        /// Schlüssel.
        key: Bytes,
        /// Wert.
        value: Bytes,
    },
    /// Generischer KV-Delete.
    KvDelete {
        /// Schlüssel.
        key: Bytes,
    },
}

/// Typisierte Anfrage an den WAL-Writer-Aktor (`SPEC §6.9`, `D-89`, `D-97`).
#[derive(Debug, Clone)]
pub enum CommitRequest {
    /// Gewöhnlicher Batch-Commit (slot-lose Operationsfolge aus Schritt 1).
    SubmitBatch {
        /// Operationen des Commits.
        ops: Vec<StagedOp>,
    },
    /// Atomare Collection-Anlage im Aktor-Katalog (`D-97` Nr. 1).
    CreateCollection {
        /// Mandant.
        tenant: TenantId,
        /// Validierter Collection-Name.
        name: CollectionName,
    },
    /// Atomare erstmalige Fingerprint-Bindung im Aktor (`D-97` Nr. 1).
    BindFingerprint {
        /// Mandant.
        tenant: TenantId,
        /// Ziel-Collection.
        col: CatalogColId,
        /// Erwartete Dimension.
        dim: u32,
        /// Serialisierter Fingerprint.
        fingerprint_bytes: Bytes,
    },
}

/// Dreiwertiges Ergebnis eines Commits an der Schreibpuffer-Grenze (`D-89`).
#[derive(Debug)]
pub enum CommitOutcome {
    /// Frame ist durable geschrieben **und** im Applier publiziert (`visible_seq >= seq`).
    Committed(CommitSeq),
    /// Vor Eintritt in den Schreibpuffer abgewiesen — beweisbar nichts geschrieben.
    Rejected(ContextraError),
    /// Nach Eintritt in den Schreibpuffer fehlgeschlagen oder Kanal abgerissen; Neustart-Replay klärt Zustand.
    DurabilityOutcomeUnknown {
        /// Ursache.
        reason: Box<str>,
    },
}

impl CommitOutcome {
    /// Wandelt ein [`CommitOutcome`] für Alt-Schnittstellen in `Result<CommitSeq>` um.
    pub fn into_result(self) -> Result<CommitSeq> {
        match self {
            Self::Committed(seq) => Ok(seq),
            Self::Rejected(err) => Err(err),
            Self::DurabilityOutcomeUnknown { reason } => {
                Err(ContextraError::DurabilityOutcomeUnknown {
                    cause: contextra_types::PoisonCauseKind::FsyncFailed,
                    detail: reason.into_string(),
                })
            }
        }
    }
}

/// Persistierter, vom Aktor validierter Batch für den Applier-Task (`SPEC §6.9`).
#[derive(Debug, Clone, PartialEq)]
pub struct DurableBatch {
    /// Strikte Commit-Sequenz (`I-WAL-1`).
    pub commit_seq: CommitSeq,
    /// Monoton geklemmter Unix-Millisekunden-Zeitstempel des Frames (`D-87`).
    pub commit_unix_ms: u64,
    /// Konkrete Operationen mit vergebenen `ChunkSlot`s.
    pub ops: Vec<WalOp>,
    /// Reservierte Apply-Speicherkosten im `BudgetLedger` (`D-90`).
    pub applied_bytes: u64,
}

/// Fehler einer Invariantenverletzung im eigentlich totalen [`CommitApplier::apply_batch`] (`D-90`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyInvariantViolation {
    /// Betroffene Commit-Sequenz.
    pub seq: CommitSeq,
    /// Nullbasierter Index der fehlgeschlagenen Operation im Batch.
    pub op_index: usize,
    /// Diagnosegrund.
    pub reason: Box<str>,
}

/// Eingefrorener Sichten-Stand eines verschmolzenen Flushs bei `seq` (`SPEC §6.5`, `V4`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrozenViews {
    /// Eingefrorene Commit-Sequenz.
    pub seq: CommitSeq,
}

/// Synchroner Kernel-Port zur Ring-sauberen Entkopplung Store ↔ Engine (`SPEC §6.5`, `D-86`, `D-90`).
///
/// Aufrufe laufen ausschließlich im einzelnen Applier-Task bzw. Replay ohne I/O.
pub trait CommitApplier: Send + Sync {
    /// Wendet einen vorvalidierten Batch deterministisch und synchron auf RAM-Sichten an (`D-90`).
    fn apply_batch(
        &self,
        batch: &DurableBatch,
    ) -> std::result::Result<(), ApplyInvariantViolation>;

    /// Friert Sichten für einen verschmolzenen Flush bei `seq` ein (`V4`).
    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews>;
}

/// Standard-No-op-Applier für reine Store-Instanzen ohne angebundene Ring-3-Engine.
#[derive(Debug, Default)]
pub struct NoopCommitApplier;

impl CommitApplier for NoopCommitApplier {
    fn apply_batch(
        &self,
        _batch: &DurableBatch,
    ) -> std::result::Result<(), ApplyInvariantViolation> {
        Ok(())
    }

    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews> {
        Ok(FrozenViews { seq })
    }
}
