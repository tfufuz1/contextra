//! Schreibpfad der Engine über `LsmStorage::submit_commit` (`SPEC §6.9`, `D-88`, `D-89`).
//!
//! Alle Dokumentoperationen (`insert`, `upsert`, `delete`) laufen ausschließlich über
//! dieses Modul und erzeugen je Dokument genau einen atomaren Store-Commit.

pub mod prepare;

use contextra_ports::{CommitOutcome, CommitRequest};
use contextra_store::record::{ManifestSource, MetadataScalar, RecordFlags, UpsertPlan};
use contextra_types::{CollectionName, CommitSeq, DocKey, Result};
use std::collections::{BTreeMap, BTreeSet};

/// Maximal zulässige Anzahl an ACL-Labels je Dokument (`SPEC §5.1`, `D-54`).
pub const MAX_ACL_LABELS: usize = 32;

/// Einzelner vorbereiteter Chunk eines Dokuments (ohne Slot-Vergabe).
#[derive(Debug, Clone, PartialEq)]
pub struct IngestChunk {
    pub chunk_index: u32,
    pub section_id: String,
    pub text: String,
    pub vector: Option<Vec<f32>>,
    pub metadata: BTreeMap<String, MetadataScalar>,
    pub flags: RecordFlags,
}

/// Erwartete Dokumentversion für optimistische Nebenläufigkeitskontrolle (FCW, `ST-36`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedVersion {
    /// Liest die aktuelle Version unter Pin und setzt sie als FCW-Bedingung; kein stilles Retry.
    Any,
    /// Dokument darf noch nicht existieren (`insert`).
    Absent,
    /// Dokument muss genau diese Version tragen.
    Exactly(u64),
}

/// Eingabe für einen atomaren Dokument-Schreibvorgang (`insert` / `upsert`).
#[derive(Debug, Clone)]
pub struct DocumentWrite {
    pub collection: CollectionName,
    pub doc_key: DocKey,
    pub chunks: Vec<IngestChunk>,
    pub source: ManifestSource,
    pub acl_labels: BTreeSet<Box<str>>,
    pub expected_version: ExpectedVersion,
    pub embedding_fingerprint: Vec<u8>,
    pub ingested_at_ms: u64,
}

/// Ergebnis eines Dokument-Schreibvorgangs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteOutcome {
    /// Atomar im WAL festgeschrieben und über den Applier sichtbar.
    Committed { seq: CommitSeq, version: u64 },
    /// Inhalt, Fingerprint, Quelle und ACL unverändert (`UpsertPlan::NoOp`).
    Unchanged { version: u64 },
}

/// Vorbereiteter Commit aus Schritt 1 (lock-frei, ohne Slot-Vergabe).
#[derive(Debug)]
pub(crate) struct PreparedCommit {
    pub(crate) request: CommitRequest,
    #[allow(dead_code)]
    pub(crate) plan: UpsertPlan,
    pub(crate) next_version: u64,
}

/// Bildet ein [`CommitOutcome`] des Store-Aktors auf ein Engine-[`WriteOutcome`] ab (`D-89`).
///
/// `DurabilityOutcomeUnknown` bleibt als eigene Fehlerklasse erhalten (`EN-5`): Der
/// Aufrufer muss den Zustand unter einem neuen Pin prüfen, statt blind zu wiederholen.
pub(crate) fn map_commit_outcome(
    outcome: CommitOutcome,
    next_version: u64,
) -> Result<WriteOutcome> {
    let seq = outcome.into_result()?;
    Ok(WriteOutcome::Committed {
        seq,
        version: next_version,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use contextra_types::ContextraError;

    #[test]
    fn commit_outcome_unknown_keeps_class() {
        let res = map_commit_outcome(
            CommitOutcome::DurabilityOutcomeUnknown {
                reason: "fsync".into(),
            },
            2,
        );
        assert!(
            matches!(res, Err(ContextraError::DurabilityOutcomeUnknown { .. })),
            "{res:?}"
        );
    }
}
