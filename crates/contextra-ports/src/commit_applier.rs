//! Synchroner Kernel-Port `CommitApplier` und Pipeline-Vertragstypen (`SPEC §6.5`, `§6.9`, `D-86`, `D-89`, `D-90`).
//!
//! Wahrt die Ring-Grenze: `contextra-store` (Ring 1) kennt keine Ring-3-Engine-Typen, sondern
//! übergibt ausschließlich [`DurableBatch`] an [`CommitApplier::apply_batch`] (total auf
//! vom Aktor vorab geprüften Frames).

use std::sync::atomic::{AtomicU64, Ordering};

use bytes::Bytes;
use contextra_types::{
    CatalogColId, ChunkSlot, CollectionName, CommitSeq, ContextraError, DocKey, GenerationId,
    Result, TenantId,
};

/// Einzelne Operation innerhalb eines `MFW5`-Batch-Frames (`SPEC §6.3`, `I-15`).
#[derive(Clone, PartialEq)]
pub enum WalOp {
    /// Kanonisch kodierter Chunk-Datensatz `t:{tenant}:c:{col}:r:{slot_be32}`.
    PutRecord {
        /// Mandanten-ID.
        tenant: TenantId,
        /// Dichte Collection-ID.
        col: CatalogColId,
        /// Generation der Collection, in der der Slot vergeben wurde (ST-10).
        gen: GenerationId,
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
    /// Versiegelte Vektor-Nutzlast eines Chunks (`D-229`, `L-7`): `0x81 | Umschlag`.
    PutSealedVector {
        /// Mandanten-ID.
        tenant: TenantId,
        /// Dichte Collection-ID.
        col: CatalogColId,
        /// Zugehöriger Chunk-Slot.
        slot: ChunkSlot,
        /// Vektor-Dimension (`> 0`).
        dim: u32,
        /// Versiegelte Vektor-Bytes (`0x81 | Umschlag`).
        sealed_bytes: Bytes,
    },
    /// Setzt `ret_seq[slot] = CommitSeq` in der Sichtbarkeitstabelle (`SPEC §5.2`, `§6.9`).
    Retire {
        /// Mandanten-ID.
        tenant: TenantId,
        /// Dichte Collection-ID.
        col: CatalogColId,
        /// Aktuelle Generation der Collection (ST-10).
        gen: GenerationId,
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
    /// Atomares Entfernen einer Collection aus Katalog und RAM-Sichten (`AP6`).
    ///
    /// Behält `next_col_ids` strikt unverändert (kein ABA bei Neuanlage gleichen Namens).
    DropCollection {
        /// Mandanten-ID.
        tenant: TenantId,
        /// Dichte Collection-ID der zu löschenden Collection.
        col: CatalogColId,
    },
}

/// Slot-lose vorbereitete Operation aus Schritt 1 (außerhalb des Aktors, `I-2`).
#[derive(Clone, PartialEq)]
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
    /// Einfügen eines versiegelten Chunks samt optionalem versiegeltem Vektor (`D-229`).
    /// Zählt für `ChunkSlotRef::New(idx)` und `CommitReceipt.slots` 1:1 mit [`Self::PutChunk`].
    PutSealedChunk {
        /// Mandant.
        tenant: TenantId,
        /// Collection.
        col: CatalogColId,
        /// Versiegelter Chunk-Datensatz (`0x81 | Umschlag`).
        record_bytes: Bytes,
        /// Optionaler versiegelter Vektor `(dim, 0x81 | Umschlag)`.
        vector: Option<(u32, Bytes)>,
    },
    /// Retire eines bestehenden Slots.
    Retire {
        /// Mandant.
        tenant: TenantId,
        /// Collection.
        col: CatalogColId,
        /// Generation, aus der der Slot stammt (`SPEC-HO A4`).
        gen: GenerationId,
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
    /// FCW-geprüftes Löschen eines Dokument-Manifests (`SPEC §5.2`, `D-83`, `D-97`).
    /// Emittiert auf dem Wire ein `WalOp::KvDelete`, prüft im Aktor aber `expected_version`
    /// und bewahrt die letzte Version zur ABA-Vermeidung.
    DeleteManifest {
        /// Mandant.
        tenant: TenantId,
        /// Collection.
        col: CatalogColId,
        /// Erwartete Vorversion des zu löschenden Manifests.
        expected_version: u64,
        /// Dokument-Schlüssel.
        doc_key: DocKey,
    },
}

// `Debug` landet in Protokollen und Panikmeldungen: Datensätze, Manifeste, Schlüssel, Werte,
// Vektoren und Terme erscheinen dort nur als Länge.
impl std::fmt::Debug for WalOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PutRecord {
                tenant,
                col,
                gen,
                slot,
                record_bytes,
            } => f
                .debug_struct("PutRecord")
                .field("tenant", tenant)
                .field("col", col)
                .field("gen", gen)
                .field("slot", slot)
                .field("record_len", &record_bytes.len())
                .finish(),
            Self::PutVector {
                tenant,
                col,
                slot,
                dim,
                values: _,
            } => f
                .debug_struct("PutVector")
                .field("tenant", tenant)
                .field("col", col)
                .field("slot", slot)
                .field("dim", dim)
                .finish_non_exhaustive(),
            Self::PutSealedVector {
                tenant,
                col,
                slot,
                dim,
                sealed_bytes,
            } => f
                .debug_struct("PutSealedVector")
                .field("tenant", tenant)
                .field("col", col)
                .field("slot", slot)
                .field("dim", dim)
                .field("sealed_len", &sealed_bytes.len())
                .finish(),
            Self::Retire {
                tenant,
                col,
                gen,
                slot,
            } => f
                .debug_struct("Retire")
                .field("tenant", tenant)
                .field("col", col)
                .field("gen", gen)
                .field("slot", slot)
                .finish(),
            Self::PutManifest {
                tenant,
                col,
                expected_version,
                doc_key,
                manifest_bytes,
            } => f
                .debug_struct("PutManifest")
                .field("tenant", tenant)
                .field("col", col)
                .field("expected_version", expected_version)
                .field("doc_key", doc_key)
                .field("manifest_len", &manifest_bytes.len())
                .finish(),
            Self::KvPut { key, value } => f
                .debug_struct("KvPut")
                .field("key_len", &key.len())
                .field("value_len", &value.len())
                .finish(),
            Self::KvDelete { key } => f
                .debug_struct("KvDelete")
                .field("key_len", &key.len())
                .finish(),
            Self::DropCollection { tenant, col } => f
                .debug_struct("DropCollection")
                .field("tenant", tenant)
                .field("col", col)
                .finish(),
        }
    }
}

impl std::fmt::Debug for StagedOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PutChunk {
                tenant,
                col,
                record_bytes,
                vector,
            } => f
                .debug_struct("PutChunk")
                .field("tenant", tenant)
                .field("col", col)
                .field("record_len", &record_bytes.len())
                .field("vector_dim", &vector.as_ref().map(|(dim, _)| dim))
                .finish(),
            Self::PutSealedChunk {
                tenant,
                col,
                record_bytes,
                vector,
            } => f
                .debug_struct("PutSealedChunk")
                .field("tenant", tenant)
                .field("col", col)
                .field("record_len", &record_bytes.len())
                .field(
                    "vector",
                    &vector.as_ref().map(|(dim, bytes)| (*dim, bytes.len())),
                )
                .finish(),
            Self::Retire {
                tenant,
                col,
                gen,
                slot,
            } => f
                .debug_struct("Retire")
                .field("tenant", tenant)
                .field("col", col)
                .field("gen", gen)
                .field("slot", slot)
                .finish(),
            Self::PutManifest {
                tenant,
                col,
                expected_version,
                doc_key,
                manifest_bytes,
            } => f
                .debug_struct("PutManifest")
                .field("tenant", tenant)
                .field("col", col)
                .field("expected_version", expected_version)
                .field("doc_key", doc_key)
                .field("manifest_len", &manifest_bytes.len())
                .finish(),
            Self::KvPut { key, value } => f
                .debug_struct("KvPut")
                .field("key_len", &key.len())
                .field("value_len", &value.len())
                .finish(),
            Self::KvDelete { key } => f
                .debug_struct("KvDelete")
                .field("key_len", &key.len())
                .finish(),
            Self::DeleteManifest {
                tenant,
                col,
                expected_version,
                doc_key,
            } => f
                .debug_struct("DeleteManifest")
                .field("tenant", tenant)
                .field("col", col)
                .field("expected_version", expected_version)
                .field("doc_key", doc_key)
                .finish(),
        }
    }
}

impl std::fmt::Debug for FrozenCollectionView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FrozenCollectionView")
            .field("tenant", &self.tenant)
            .field("col", &self.col)
            .field("gen", &self.gen)
            .field("next_slot", &self.next_slot)
            .field("vectors", &self.vectors.len())
            .field("terms", &self.text_postings.len())
            .field("docs", &self.doc_lengths.len())
            .field("vis_entries", &self.vis_entries.len())
            .finish_non_exhaustive()
    }
}

/// Typisierte Anfrage an den WAL-Writer-Aktor (`SPEC §6.9`, `D-89`, `D-97`).
#[derive(Clone)]
pub enum CommitRequest {
    /// Gewöhnlicher Batch-Commit (slot-lose Operationsfolge aus Schritt 1).
    SubmitBatch {
        /// Operationen des Commits.
        ops: Vec<StagedOp>,
    },
    /// Atomare Collection-Anlage im Aktor-Katalog (`D-97` Nr. 1) samt optionaler
    /// Fingerprint-Bindung in demselben Frame (`B-55`, `D-208` §3.1).
    ///
    /// `expected_dim` und `fingerprint_bytes` sind entweder beide `Some` (Dimension > 0)
    /// oder beide `None` (Collection ohne Vektorsicht); alles andere ist `InvalidInput`.
    CreateCollection {
        /// Mandant.
        tenant: TenantId,
        /// Validierter Collection-Name.
        name: CollectionName,
        /// Erwartete Dimension der Bindung.
        expected_dim: Option<u32>,
        /// Serialisierter Fingerprint der Bindung.
        fingerprint_bytes: Option<Vec<u8>>,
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
    /// Phase B eines zweiphasigen `compact()` (`SPEC §5.4`, `D-86`): Atomarer Generationswechsel.
    CompactCutover {
        /// Mandant.
        tenant: TenantId,
        /// Ziel-Collection.
        col: CatalogColId,
        /// Neue Generation (`g + 1`).
        new_gen: GenerationId,
        /// Nächster freier Slot in `new_gen` nach Übernahme des Deltas.
        new_next_slot: u32,
        /// Umgeschlüsselte lebende Dokument-Manifeste `(doc_key, expected_version, manifest_bytes)`.
        rewritten_manifests: Vec<(DocKey, Option<u64>, Bytes)>,
        /// Letzte Mutation der Collection, auf der Phase A aufbaut (WPS-10). Hat sich die
        /// Collection seitdem geändert, weist der Aktor den Cutover ab.
        expected_mutation: CommitSeq,
    },
    /// Atomares Entfernen einer Collection samt persistenter Löschabsicht im selben WAL-Batch (`AP6`).
    ///
    /// Emittiert `WalOp::DropCollection { tenant, col }`, den Tombstone auf dem Katalogschlüssel
    /// sowie `WalOp::KvPut { key: intent_key, value: intent_value }` für Crash-Recovery.
    DropCollection {
        /// Mandant.
        tenant: TenantId,
        /// Validierter Collection-Name.
        name: CollectionName,
        /// Persistenter Absichtsschlüssel (`erase-col-intent:{tenant}:{col}`) für Crash-Recovery.
        intent_key: Bytes,
        /// Serialisierter Absichtswert (Optionen und Name).
        intent_value: Bytes,
    },
}

// Wie bei `WalOp`: Manifeste, Absichtswerte und Fingerabdrücke nur als Länge. Collection-Namen
// wählt der Betreiber frei, sie können Personen benennen und bleiben deshalb ganz weg (`B-155`).
impl std::fmt::Debug for CommitRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SubmitBatch { ops } => f.debug_struct("SubmitBatch").field("ops", ops).finish(),
            Self::CreateCollection {
                tenant,
                name: _,
                expected_dim,
                fingerprint_bytes,
            } => f
                .debug_struct("CreateCollection")
                .field("tenant", tenant)
                .field("expected_dim", expected_dim)
                .field("fingerprint_len", &fingerprint_bytes.as_ref().map(Vec::len))
                .finish_non_exhaustive(),
            Self::BindFingerprint {
                tenant,
                col,
                dim,
                fingerprint_bytes,
            } => f
                .debug_struct("BindFingerprint")
                .field("tenant", tenant)
                .field("col", col)
                .field("dim", dim)
                .field("fingerprint_len", &fingerprint_bytes.len())
                .finish(),
            Self::CompactCutover {
                tenant,
                col,
                new_gen,
                new_next_slot,
                rewritten_manifests,
                expected_mutation,
            } => f
                .debug_struct("CompactCutover")
                .field("tenant", tenant)
                .field("col", col)
                .field("new_gen", new_gen)
                .field("new_next_slot", new_next_slot)
                .field("rewritten_manifests", &rewritten_manifests.len())
                .field("expected_mutation", expected_mutation)
                .finish(),
            Self::DropCollection {
                tenant,
                name: _,
                intent_key,
                intent_value,
            } => f
                .debug_struct("DropCollection")
                .field("tenant", tenant)
                .field("intent_key_len", &intent_key.len())
                .field("intent_value_len", &intent_value.len())
                .finish_non_exhaustive(),
        }
    }
}

/// Quittung eines erfolgreichen Commits (ST-03).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitReceipt {
    /// Vergebene Commit-Sequenz.
    pub seq: CommitSeq,
    /// Im Aktor vergebene Slots, je [`StagedOp::PutChunk`] oder [`StagedOp::PutSealedChunk`]
    /// in Batch-Reihenfolge.
    pub slots: Vec<ChunkSlot>,
}

/// Dreiwertiges Ergebnis eines Commits an der Schreibpuffer-Grenze (`D-89`).
#[derive(Debug)]
pub enum CommitOutcome {
    /// Frame ist durable geschrieben **und** im Applier publiziert (`visible_seq >= seq`).
    Committed(CommitReceipt),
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
        self.into_receipt().map(|receipt| receipt.seq)
    }

    /// Wie [`Self::into_result`], behält aber die vergebenen Slots der Quittung.
    ///
    /// # Fehler
    /// Der Ablehnungsgrund oder [`ContextraError::DurabilityOutcomeUnknown`]; beide bleiben
    /// unterscheidbar.
    pub fn into_receipt(self) -> Result<CommitReceipt> {
        match self {
            Self::Committed(receipt) => Ok(receipt),
            Self::Rejected(err) => Err(err),
            Self::DurabilityOutcomeUnknown { reason } => {
                Err(ContextraError::DurabilityOutcomeUnknown { reason })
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

/// Geliehene Sicht auf einen persistierten, vom Aktor validierten Batch (`B-152`, `D-209`).
///
/// Ergänzt [`DurableBatch`] um die allokationsfreie Übergabe per Slice, ohne bestehende
/// [`CommitApplier::apply_batch`]-Implementierungen zu brechen (`D-194`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DurableView<'a> {
    /// Strikte Commit-Sequenz (`I-WAL-1`).
    pub commit_seq: CommitSeq,
    /// Monoton geklemmter Unix-Millisekunden-Zeitstempel des Frames (`D-87`).
    pub commit_unix_ms: u64,
    /// Geliehene Operationen mit vergebenen `ChunkSlot`s.
    pub ops: &'a [WalOp],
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

/// Eingefrorene Sicht einer einzelnen Collection-Generation für den V4-Flush (`SPEC §6.9`, `D-69`).
#[derive(Clone, PartialEq)]
pub struct FrozenCollectionView {
    /// Mandant.
    pub tenant: TenantId,
    /// Collection-ID.
    pub col: CatalogColId,
    /// Aktive Generation.
    pub gen: GenerationId,
    /// Nächster Slot in dieser Generation.
    pub next_slot: u32,
    /// Slot-geordnete Vektoren `(slot, dim, values)`.
    pub vectors: Vec<(ChunkSlot, u32, Vec<f32>)>,
    /// Text-Postings je Term `(term, vec![(slot, tf)])`.
    pub text_postings: Vec<(String, Vec<(ChunkSlot, u32)>)>,
    /// Dokument-/Chunk-Längen `(slot, token_len)`.
    pub doc_lengths: Vec<(ChunkSlot, u32)>,
    /// Sichtbarkeitseinträge `(slot, ins_seq, ret_seq)`.
    pub vis_entries: Vec<(ChunkSlot, CommitSeq, Option<CommitSeq>)>,
    /// Optionaler HNSW-Snapshot `(covered_slots, snapshot_bytes)`.
    pub hnsw_snapshot: Option<(u32, Bytes)>,
    /// Optionaler 64-Bit-Fingerabdruck des Text-Analyzers (`None` = unbekannt/Altstand).
    pub text_analyzer_fp: Option<u64>,
}

/// Eingefrorener Sichten-Stand eines verschmolzenen Flushs bei `seq` (`SPEC §6.5`, `V4`).
#[derive(Debug, Clone, PartialEq)]
pub struct FrozenViews {
    /// Eingefrorene Commit-Sequenz.
    pub seq: CommitSeq,
    /// Eingefrorene Collection-Sichten für V4-Segmentpersistenz.
    pub collections: Vec<FrozenCollectionView>,
}

/// Synchroner Kernel-Port zur Ring-sauberen Entkopplung Store ↔ Engine (`SPEC §6.5`, `D-86`, `D-90`).
///
/// # Vertrag
///
/// 1. **Reihenfolge.** Der Store ruft `apply_batch` nur aus dem einen Applier-Task auf, und zwar
///    in aufsteigender `commit_seq` ohne Lücken (`I-WAL-1`). Eine Implementierung darf sich auf
///    diese Reihenfolge verlassen und muss sie nicht selbst herstellen.
/// 2. **Total auf validierten Frames.** Der Aktor hat den Batch vor dem Anhängen geprüft
///    (`D-90`). `apply_batch` gibt deshalb nur bei einem Invariantenbruch `Err` zurück, nie bei
///    einer fachlich ungültigen Eingabe. Ein `Err` vergiftet den Store live bzw. bricht den
///    Replay mit `WalApplyFailed` ab; es gibt keinen Wiederholungsversuch.
/// 3. **Idempotenz beim Replay.** Dasselbe Frame (gleiche `commit_seq`) darf erneut kommen, etwa
///    nach einem Neustart. Die zweite Anwendung ändert den Zustand nicht und liefert `Ok`
///    (`I-PORT-2`).
/// 4. **Ohne I/O.** Beide Methoden sind synchron und führen keine Platten- oder Netzoperation aus.
///
/// `freeze_at(seq)` liefert die Sichten nach Anwendung aller Batches bis einschließlich `seq`.
/// Der V4-Flush ruft es über die `FlushBarrier` auf (`WAL-Rotate(S) → FreezeAt(S)`), damit
/// Segmente einen festen Stand schreiben. Ist `seq` noch nicht angewendet, gibt es `Err`.
/// Die gelieferten Werte sind eine Kopie; spätere `apply_batch`-Aufrufe ändern sie nicht.
///
/// # Beispiel
///
/// Referenzimplementierung, die nur die angewendeten Sequenzen merkt. Sie zeigt die Idempotenz
/// und die Bedingung von `freeze_at`:
///
/// ```
/// use std::collections::BTreeSet;
/// use std::sync::{Mutex, PoisonError};
///
/// use contextra_ports::{ApplyInvariantViolation, CommitApplier, DurableBatch, FrozenViews};
/// use contextra_types::{CommitSeq, ContextraError};
///
/// #[derive(Default)]
/// struct Merker(Mutex<BTreeSet<u64>>);
///
/// impl CommitApplier for Merker {
///     fn apply_batch(&self, batch: &DurableBatch) -> Result<(), ApplyInvariantViolation> {
///         // `insert` ist idempotent: dasselbe Frame zweimal ist kein Fehler.
///         self.0
///             .lock()
///             .unwrap_or_else(PoisonError::into_inner)
///             .insert(batch.commit_seq.as_u64());
///         Ok(())
///     }
///
///     fn freeze_at(&self, seq: CommitSeq) -> contextra_types::Result<FrozenViews> {
///         let angewendet = self
///             .0
///             .lock()
///             .unwrap_or_else(PoisonError::into_inner)
///             .contains(&seq.as_u64());
///         if !angewendet {
///             return Err(ContextraError::Internal("seq noch nicht angewendet".into()));
///         }
///         Ok(FrozenViews { seq, collections: Vec::new() })
///     }
///
///     fn restore(&self, views: &FrozenViews) -> contextra_types::Result<()> {
///         // Ohne eigene Sichten genügt es, die Sequenz als angewendet zu merken.
///         self.0
///             .lock()
///             .unwrap_or_else(PoisonError::into_inner)
///             .insert(views.seq.as_u64());
///         Ok(())
///     }
/// }
///
/// let merker = Merker::default();
/// let frame = DurableBatch {
///     commit_seq: CommitSeq::from_wire(1),
///     commit_unix_ms: 0,
///     ops: Vec::new(),
///     applied_bytes: 0,
/// };
/// assert!(merker.apply_batch(&frame).is_ok());
/// // Replay desselben Frames: weiterhin Ok, Zustand unverändert.
/// assert!(merker.apply_batch(&frame).is_ok());
/// assert!(merker.freeze_at(CommitSeq::from_wire(1)).is_ok());
/// // Sequenz 2 wurde nie angewendet, also Err.
/// assert!(merker.freeze_at(CommitSeq::from_wire(2)).is_err());
/// ```
pub trait CommitApplier: Send + Sync {
    /// Wendet einen vorvalidierten Batch deterministisch und synchron auf RAM-Sichten an (`D-90`).
    /// Vertrag: siehe Trait-Dokumentation (Reihenfolge, Totalität, Idempotenz).
    fn apply_batch(&self, batch: &DurableBatch)
        -> std::result::Result<(), ApplyInvariantViolation>;

    /// Wendet eine geliehene [`DurableView`] deterministisch und synchron an (`B-152`).
    ///
    /// Die Default-Implementierung baut daraus einen [`DurableBatch`] und ruft
    /// [`Self::apply_batch`] auf, damit alle bestehenden Implementoren kompilieren (`D-194`).
    fn apply_view(
        &self,
        view: &DurableView<'_>,
    ) -> std::result::Result<(), ApplyInvariantViolation> {
        let batch = DurableBatch {
            commit_seq: view.commit_seq,
            commit_unix_ms: view.commit_unix_ms,
            ops: view.ops.to_vec(),
            applied_bytes: view.applied_bytes,
        };
        self.apply_batch(&batch)
    }

    /// Wendet einen nach `CommitSeq` geordneten Replay-Stapel (bis `REPLAY_BATCH_FRAMES`)
    /// deterministisch an (`B-547`). Die Reihenfolge bleibt strikt sequenziell; Implementierungen
    /// können Vorberechnung (z. B. Tokenisierung/SQ8) je Stapel bündeln.
    fn apply_batches_replay(
        &self,
        batches: &[DurableBatch],
    ) -> std::result::Result<(), ApplyInvariantViolation> {
        for batch in batches {
            self.apply_batch(batch)?;
        }
        Ok(())
    }

    /// Friert Sichten für einen verschmolzenen Flush bei `seq` ein (`V4`, `D-80`).
    /// `Err`, solange `seq` noch nicht angewendet ist.
    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews>;

    /// Friert nur die Änderungen in `(since, seq]` ein (Delta-Flush, `V4`, WPS-04).
    ///
    /// Das Ergebnis enthält je Collection mindestens:
    /// - Vektoren, Postings und `doc_lengths` aller Slots mit Einfüge-Sequenz in `(since, seq]`,
    /// - `vis_entries` aller Slots, deren Einfüge- **oder** Retire-Sequenz in `(since, seq]` liegt
    ///   (vollständiger Eintrag mit dem Stand bei `seq`),
    /// - `next_slot` beim Stand `seq`.
    ///
    /// Der Store legt die Deltas als Segmentkette ab und setzt sie beim Öffnen slotweise
    /// zusammen; ein späterer Eintrag für denselben Slot ersetzt einen früheren. Eine Obermenge
    /// des Deltas ist daher immer korrekt, nur teurer. Der Standard liefert deshalb den
    /// Vollstand über [`Self::freeze_at`]; Implementierungen mit großem Bestand sollen ihn
    /// überschreiben, damit Flush-I/O proportional zum Delta bleibt (SB-03).
    fn freeze_delta(&self, _since: CommitSeq, seq: CommitSeq) -> Result<FrozenViews> {
        // Standard: Der Vollstand ist eine gültige Obermenge des Deltas.
        self.freeze_at(seq)
    }

    /// Setzt die Sichten beim Öffnen auf den persistierten Segmentstand `views.seq` (`V4`, WPS-03).
    ///
    /// Der Store ruft `restore` höchstens einmal je Open auf, vor dem ersten `apply_batch`,
    /// mit dem Stand des letzten `FusedFlush`. Danach kommen nur Frames mit
    /// `commit_seq > views.seq`. Eine Implementierung muss sich danach so verhalten, als
    /// hätte sie alle Frames bis `views.seq` selbst angewendet (`applied_seq = views.seq`).
    /// `Err` bricht das Öffnen ab. Ohne I/O. Bewusst ohne Default (Entscheidung E-5):
    /// Ein Applier, der Segmente ignoriert, muss das ausdrücklich tun.
    fn restore(&self, views: &FrozenViews) -> Result<()>;
}

/// Standard-No-op-Applier für reine Store-Instanzen ohne angebundene Ring-3-Engine.
///
/// Er hält keine Sichten, merkt sich aber den höchsten angewendeten Stand, damit
/// [`CommitApplier::freeze_at`] den Vertrag des Traits einhält (`Err` für noch nicht
/// angewendete Sequenzen). Der Ausdruck `NoopCommitApplier` liefert jeweils eine neue,
/// leere Instanz.
#[derive(Debug, Default)]
pub struct NoopCommitApplier {
    applied_seq: AtomicU64,
}

/// Frische Instanz unter dem Typnamen: hält die Schreibweise `Arc::new(NoopCommitApplier)`
/// aus der Zeit der Unit-Struct gültig. Jede Verwendung einer `const` erzeugt eine eigene
/// Kopie, es gibt also keinen geteilten Zustand.
#[allow(non_upper_case_globals, clippy::declare_interior_mutable_const)]
pub const NoopCommitApplier: NoopCommitApplier = NoopCommitApplier {
    applied_seq: AtomicU64::new(0),
};

impl CommitApplier for NoopCommitApplier {
    fn apply_batch(
        &self,
        batch: &DurableBatch,
    ) -> std::result::Result<(), ApplyInvariantViolation> {
        // `fetch_max`: Replay eines älteren Frames setzt den Stand nicht zurück.
        self.applied_seq
            .fetch_max(batch.commit_seq.as_u64(), Ordering::AcqRel);
        Ok(())
    }

    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews> {
        let angewendet = self.applied_seq.load(Ordering::Acquire);
        if seq.as_u64() > angewendet {
            return Err(ContextraError::Internal(
                format!(
                    "freeze_at({}) vor Anwendung; angewendet bis {angewendet}",
                    seq.as_u64()
                )
                .into(),
            ));
        }
        Ok(FrozenViews {
            seq,
            collections: Vec::new(),
        })
    }

    fn restore(&self, views: &FrozenViews) -> Result<()> {
        // Ausdrücklich ohne Sichten: nur der Stand wird übernommen.
        self.applied_seq
            .fetch_max(views.seq.as_u64(), Ordering::AcqRel);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staged_retire_carries_generation() {
        let op = StagedOp::Retire {
            tenant: TenantId::SYSTEM,
            col: CatalogColId(1),
            gen: GenerationId(7),
            slot: ChunkSlot(3),
        };
        assert!(matches!(
            op,
            StagedOp::Retire {
                gen: GenerationId(7),
                ..
            }
        ));
    }
}
