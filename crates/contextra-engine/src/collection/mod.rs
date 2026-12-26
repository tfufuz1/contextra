//! # Modul: collection
//!
//! **Zweck:** `CollectionHandle` — typsicherer Zugriff auf eine einzelne Collection
//! über den neuen Schreibpfad (`commit/`), den `EngineApplier` (`apply/`), den
//! Lesepfad (`search/`) und den Kontext-Packer (`packer/`).

mod doc_locks;
mod purge;
#[cfg(all(test, feature = "test-utils"))]
mod purge_tests;
mod relations;
mod resume;
#[cfg(test)]
mod search_slots_tests;
pub use purge::{open_for_scan, ErasureMarks, RetiredBacklog, MAX_ERASE_BATCH_DOCS};

pub(crate) use doc_locks::DocLocks;

use contextra_store::record::ManifestSource;
use contextra_store::txn::SnapshotGuard;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::ControlFlow;
use std::sync::Arc;
use std::time::Duration;

use contextra_crypto::InstallKey;
use contextra_ports::{CommitOutcome, CommitRequest, DeadlineTimer, StagedOp};
use contextra_store::record::{
    manifest_key, record_key, vector_key, ChunkRecord, DocumentManifest,
};
use contextra_store::{BatchReader, LsmStorage};
use contextra_types::{
    AwaitLevel, CatalogColId, ChunkSlot, CollectionName, CommitSeq, ContextraError, DegradedSignal,
    DocKey, ErrorClass, FilterExpr, FusionMode, GenerationId, ModelMismatchDetail, Result,
    SearchBudget, TenantId, TxId, MAX_SEARCH_K,
};

use crate::apply::view_slot::ConsistentSnapshot;
use crate::apply::views::CollectionView;
use crate::apply::EngineApplier;
use crate::commit::prepare::{
    prepare_delete, prepare_manifest_without, prepare_sealed_manifest_without,
    prepare_sealed_write_with_chunk_offset, prepare_write, PendingSealed, WriteTarget,
    PARTIALLY_ERASED,
};
use crate::commit::{map_commit_outcome, DocumentWrite, ExpectedVersion, WriteOutcome};
use crate::compute_pool::WorkClass;
use crate::engine::read_binding;
use crate::erasure::driver::ErasureDriver;
use crate::erasure::{EraseOutcome, EraseStage, EraseTarget, ErasureConfig, ErasureGate};
use crate::packer::{pack_recall, PackCandidate, RecallContext, RecallOptions};
use crate::relations::RelationScope;
use crate::search::deadline::{wait_within, Deadline, DeadlineGuard};
use crate::search::scope::{Admission, Constraints};
use crate::search::{
    fuse, hydrate_once, run_signals_parallel, DegradePolicy, FusedHit, HydratedHit, Principal,
    QueryScope, ScopeOpts, WeightedSignal, DEFAULT_TEXT_WEIGHT, DEFAULT_VECTOR_WEIGHT,
};

/// Höchstzahl der Versuche bei `ExpectedVersion::Any` (32 gleichzeitige Schreiber brauchen
/// höchstens 32 Runden).
const MAX_ANY_ATTEMPTS: u32 = 64;

/// Scope, fusionierte Treffer, ausgefallene Signale und ob die Frist ein Signal kürzte.
type ScoredHits = (QueryScope, Vec<FusedHit>, BTreeSet<DegradedSignal>, bool);

/// Plätze einer laufenden Suche; der Rechenauftrag hält sie bis zu seinem Ende.
struct SearchSlots {
    _hybrid: Option<tokio::sync::OwnedSemaphorePermit>,
    _search: tokio::sync::OwnedSemaphorePermit,
}

/// Parameter für eine Hybrid-Suche über `CollectionHandle::search`.
#[derive(Debug, Clone)]
pub struct SearchQuery {
    pub vector: Option<Vec<f32>>,
    pub text: Option<String>,
    pub k: usize,
    pub principal: Principal,
    pub scope_opts: ScopeOpts,
    pub degrade_policy: DegradePolicy,
    pub vector_weight: f64,
    pub text_weight: f64,
    pub fusion: FusionMode,
    pub filter: Option<FilterExpr>,
    /// Nur Chunks, die eine Relation dieser Entität belegen (`D-202`).
    pub relation: Option<RelationScope>,
}

impl SearchQuery {
    /// Erzeugt eine Standard-Suchanfrage für einen Mandanten.
    pub fn new(tenant: TenantId, k: usize) -> Self {
        Self {
            vector: None,
            text: None,
            k,
            principal: Principal::for_tenant(tenant),
            scope_opts: ScopeOpts::default(),
            degrade_policy: DegradePolicy::BestEffortDegrade,
            vector_weight: DEFAULT_VECTOR_WEIGHT,
            text_weight: DEFAULT_TEXT_WEIGHT,
            fusion: FusionMode::WeightedRrf,
            filter: None,
            relation: None,
        }
    }
}

/// Ergebnis einer Hybrid-Suche.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct SearchResponse {
    pub seq: CommitSeq,
    pub hits: Vec<HydratedHit>,
    pub degraded: bool,
    /// `true`, wenn die `MandatorySync`-Schichten noch aufgebaut werden und die
    /// Suche fail-closed mit `hits = []` geantwortet hat (`Z-9`, `F-01`, `D-184`).
    pub security_index_rebuilding: bool,
    /// Die Frist brach die Suche ab (`D-186`). Leere `hits` heißen dann „unbekannt“, nicht
    /// „nichts vorhanden“; `seq` ist `CommitSeq::ZERO`, wenn sie vor dem Lesestand ablief.
    pub deadline_hit: bool,
    /// Wegen der Frist weniger als `k` Treffer.
    pub underfilled: bool,
    /// Phasen ohne vollständiges Ergebnis (`INV-SEARCH-2`). Leer genau dann, wenn `degraded`
    /// `false` ist.
    pub degraded_signals: BTreeSet<DegradedSignal>,
}

impl SearchResponse {
    /// Antwort ohne Treffer, weil die Frist in `phase` ablief.
    fn cut_off(seq: CommitSeq, phase: DegradedSignal) -> Self {
        Self {
            seq,
            hits: Vec::new(),
            degraded: true,
            security_index_rebuilding: false,
            deadline_hit: true,
            underfilled: true,
            degraded_signals: BTreeSet::from([phase]),
        }
    }
}

/// Geladenes Dokument über `CollectionHandle::get`.
#[derive(Debug, Clone)]
pub struct LoadedDocument {
    pub doc_key: DocKey,
    pub version: u64,
    pub chunks: Vec<ChunkRecord>,
    pub manifest: DocumentManifest,
}

/// Erklärung zu einem Dokument im aktuellen `QueryScope` (`explain`).
#[derive(Debug, Clone)]
pub struct ExplainResponse {
    pub seq: CommitSeq,
    pub doc_key: DocKey,
    pub version: u64,
    /// Generation, in der `visible_slots` gelten (für `EraseTarget::Slots`).
    pub gen: GenerationId,
    pub visible_slots: Vec<ChunkSlot>,
    pub total_slots: usize,
}

/// Ergebnis eines Bulk-Upserts (`AP-11`, `SPEC-HO A5`).
#[must_use]
#[derive(Debug, Default)]
pub struct BulkOutcome {
    pub committed: usize,
    pub unchanged: usize,
    pub failed: Vec<(DocKey, ContextraError)>,
}

/// Handle für alle Fachoperationen auf einer Collection.
/// Maximale Anzahl an Dokumenten pro `upsert_batch`-Aufruf (`D-208 §3.4`, `B-751`).
pub const MAX_BATCH_DOCS: usize = 64;

/// Maximale Größe eines einzelnen `ChunkRecord` im Batch (`SPEC Anhang A`, eine Definition in `contextra-types`, R-14).
pub(crate) const MAX_RECORD_BYTES: usize = contextra_types::MAX_RECORD_BYTES_BASE;

/// Maximale Gruppen-Item-Anzahl für das WAL-Batch-Budget (`[P]`, `SPEC Anhang A`: `GROUP_MAX_ITEMS`, fehlt noch in `types`/`B-103`).
pub(crate) const GROUP_MAX_ITEMS: usize = 16;

/// Obergrenze der gesamten Record-Nutzlast eines `SubmitBatch`-Commits (`4 MiB × 16 = 64 MiB`).
pub(crate) const MAX_BATCH_WAL_BYTES: usize = MAX_RECORD_BYTES * GROUP_MAX_ITEMS;

#[derive(Clone)]
pub struct CollectionHandle {
    pub(crate) tenant: TenantId,
    pub(crate) col: CatalogColId,
    pub(crate) name: CollectionName,
    pub(crate) expected_dim: u32,
    pub(crate) storage: Arc<LsmStorage>,
    pub(crate) applier: Arc<EngineApplier>,
    pub(crate) erasure_gate: Arc<ErasureGate>,
    pub(crate) erasure_config: ErasureConfig,
    pub(crate) install_key: Arc<InstallKey>,
    /// Schreibsperre je Dokument (`B-706`); von der `Engine` geteilt.
    pub(crate) doc_locks: Arc<DocLocks>,
    /// Zustand der Löschkette; von der `Engine` geteilt.
    pub(crate) erasure: Arc<ErasureDriver>,
    /// Begrenzt gleichzeitige Suchen (`B-704`); von der `Engine` geteilt.
    pub(crate) search_slots: Arc<tokio::sync::Semaphore>,
    /// Begrenzt zusätzlich Hybridsuchen (`D-186` Nr. 9): Ab zwei Plätzen bleibt immer einer für
    /// Suchen mit nur einem Signal. Reihenfolge: erst dieser Platz, dann `search_slots`.
    pub(crate) hybrid_slots: Arc<tokio::sync::Semaphore>,
    /// Zähler gelesener Datensätze beim Löschen (`B-703`), nur für Tests.
    #[cfg(test)]
    pub(crate) records_read: Arc<std::sync::atomic::AtomicU64>,
    /// Aufträge an den Löschkern (nur für Tests).
    #[cfg(test)]
    pub(crate) purge_jobs: Arc<std::sync::atomic::AtomicU64>,
    /// Stand des Textindex-Nachzugs; ein Generationswechsel wartet darauf.
    pub(crate) text_rebuild: Arc<crate::engine::TextRebuild>,
}

/// `FailFast` gilt für jeden Fristablauf, nicht nur für gekürzte Signale (`B-738`).
fn within_policy(policy: DegradePolicy, response: SearchResponse) -> Result<SearchResponse> {
    if policy == DegradePolicy::FailFast && response.deadline_hit {
        return Err(ContextraError::Internal(
            "search degraded under FailFast policy".into(),
        ));
    }
    Ok(response)
}

impl CollectionHandle {
    /// Liefert den Mandanten dieser Collection.
    pub fn tenant(&self) -> TenantId {
        self.tenant
    }

    /// Liefert die `CatalogColId` dieser Collection.
    pub fn col_id(&self) -> CatalogColId {
        self.col
    }

    /// Liefert den Namen dieser Collection.
    pub fn name(&self) -> &CollectionName {
        &self.name
    }

    /// `true`, wenn der Store ab Genesis strikt mit Dokument-DEKs versiegelt ist
    /// (`INCOMPAT_SEALED_SINCE_GENESIS`, `D-229`).
    #[must_use]
    pub fn is_sealed_since_genesis(&self) -> bool {
        self.storage.is_sealed_since_genesis()
    }

    /// Leitet bei `INCOMPAT_SEALED_SINCE_GENESIS` den geschlüsselten Dokumentschlüssel
    /// (`HMAC-SHA256`, 64 Hex-Zeichen) für `uri` ab (`D-229`, `#A3`); sonst `None`.
    pub fn derive_uri_doc_key(&self, uri: &str) -> Result<Option<DocKey>> {
        if !self.is_sealed_since_genesis() {
            return Ok(None);
        }
        let mac = self.install_key.uri_doc_key(uri)?;
        let mut hex = String::with_capacity(mac.len() * 2);
        for byte in mac {
            use std::fmt::Write;
            if write!(&mut hex, "{byte:02x}").is_err() {
                return Err(ContextraError::Internal(
                    "Hex-Kodierung für URI-DocKey fehlgeschlagen".into(),
                ));
            }
        }
        Ok(Some(DocKey::try_new(hex.into_bytes())?))
    }

    /// `Closed`, sobald die Instanz geschlossen wurde (`PS-F06`).
    fn ensure_open(&self) -> Result<()> {
        if self.storage.is_closed() {
            return Err(ContextraError::Closed);
        }
        Ok(())
    }

    /// Wiederholt `op` bei `Conflict`, solange der Aufrufer `ExpectedVersion::Any` verlangt:
    /// `Any` heißt Last-Writer-Wins (`PS-F05`), der Konflikt entsteht nur durch die
    /// Versionsprüfung gegen das zuvor gelesene Manifest.
    async fn retry_any<T, F>(
        &self,
        expected: ExpectedVersion,
        mut op: impl FnMut() -> F,
    ) -> Result<T>
    where
        F: std::future::Future<Output = Result<T>>,
    {
        let mut backoff = Duration::from_millis(1);
        let mut attempt = 1;
        loop {
            self.ensure_open()?;
            match op().await {
                Err(ContextraError::Conflict(_))
                    if expected == ExpectedVersion::Any && attempt < MAX_ANY_ATTEMPTS =>
                {
                    attempt += 1;
                    tokio::time::sleep(backoff).await;
                    backoff = backoff.saturating_mul(2).min(Duration::from_millis(20));
                }
                other => return other,
            }
        }
    }

    /// Fügt ein neues Dokument ein (`ExpectedVersion::Absent`, genau ein `submit_commit`).
    pub async fn insert(&self, mut write: DocumentWrite) -> Result<WriteOutcome> {
        write.expected_version = ExpectedVersion::Absent;
        self.upsert(write).await
    }

    /// Fügt ein Dokument ein oder aktualisiert es über `UpsertPlan` (`D-88`, genau ein `submit_commit`).
    pub async fn upsert(&self, write: DocumentWrite) -> Result<WriteOutcome> {
        // Geteilter Guard über die ganze Wiederholungsschleife (`B-706`).
        let _doc = self
            .doc_locks
            .write(self.tenant, self.col, &write.doc_key)
            .await;
        self.retry_any(write.expected_version, || self.upsert_once(&write))
            .await
    }

    /// Fügt bis zu [`MAX_BATCH_DOCS`] (64) Dokumente atomar in einem einzigen
    /// `CommitRequest::SubmitBatch` und einem `fdatasync` ein oder aktualisiert sie (`B-751`, `D-208 §3.4`).
    ///
    /// Semantik:
    /// - **Alles-oder-nichts:** Scheitert die Validierung, Versionsprüfung oder der Commit
    ///   für ein Dokument, wird keines der Dokumente geschrieben.
    /// - **Reihenfolge:** Ergebnisse entsprechen exakt der Eingabereihenfolge.
    /// - **Duplikat-`doc_key`:** Doppelte `doc_key` innerhalb desselben Batches werden
    ///   deterministisch mit `ContextraError::InvalidInput` abgelehnt, da ein einzelner
    ///   atomarer Batch eine 1:1-Zuordnung zu `WriteOutcome` und eindeutige FCW-Versionen
    ///   je Dokument voraussetzt.
    pub async fn upsert_batch(&self, writes: Vec<DocumentWrite>) -> Result<Vec<WriteOutcome>> {
        self.ensure_open()?;
        if writes.is_empty() {
            return Ok(Vec::new());
        }
        if writes.len() > MAX_BATCH_DOCS {
            return Err(ContextraError::InvalidInput(
                format!(
                    "upsert_batch: {} Dokumente überschreiten MAX_BATCH_DOCS ({MAX_BATCH_DOCS})",
                    writes.len()
                )
                .into(),
            ));
        }
        let mut seen_keys = std::collections::BTreeSet::new();
        for w in &writes {
            if !seen_keys.insert(&w.doc_key) {
                return Err(ContextraError::InvalidInput(
                    format!(
                        "upsert_batch: doppelter doc_key {:?} im selben Batch nicht zulässig",
                        w.doc_key
                    )
                    .into(),
                ));
            }
            crate::commit::prepare::validate_write(w, &self.name, self.expected_dim)?;
        }
        if writes
            .iter()
            .any(|w| w.chunks.iter().any(|c| c.vector.is_some()))
        {
            let bound = read_binding(&self.storage, self.tenant, self.col).await?;
            for w in &writes {
                if w.chunks.iter().any(|c| c.vector.is_some()) {
                    if let Some((_, fp)) = bound
                        .as_ref()
                        .filter(|(_, fp)| *fp != w.embedding_fingerprint)
                    {
                        return Err(ContextraError::ModelMismatch(Box::new(
                            ModelMismatchDetail {
                                collection: self.name.as_str().to_string(),
                                stored: format!("len={}", fp.len()),
                                offered: format!("len={}", w.embedding_fingerprint.len()),
                            },
                        )));
                    }
                }
            }
        }

        // Geteilte Guards in streng aufsteigender Streifenordnung ohne Duplikate (`B-712`).
        let _docs = self
            .doc_locks
            .write_many(self.tenant, self.col, writes.iter().map(|w| &w.doc_key))
            .await;

        let all_any = writes
            .iter()
            .all(|w| w.expected_version == ExpectedVersion::Any);
        let batch_expected = if all_any {
            ExpectedVersion::Any
        } else {
            ExpectedVersion::Absent
        };
        self.retry_any(batch_expected, || self.upsert_batch_once(&writes))
            .await
    }

    /// Übergibt einen vorbereiteten Commit mit hinterlegten versiegelten Klartexten (`D-229`).
    ///
    /// Hinterlegt alle Klartexte **vor** `submit_commit`, verwirft sie bei sicherer Ablehnung
    /// (`CommitOutcome::Rejected`) und behält sie bei `DurabilityOutcomeUnknown`.
    pub(super) async fn submit_with_sealed(
        &self,
        request: CommitRequest,
        pending: &PendingSealed,
    ) -> CommitOutcome {
        pending.register(&self.applier);
        let outcome = self.storage.submit_commit(request).await;
        if matches!(outcome, CommitOutcome::Rejected(_)) {
            pending.forget(&self.applier);
        }
        outcome
    }

    async fn upsert_batch_once(&self, writes: &[DocumentWrite]) -> Result<Vec<WriteOutcome>> {
        enum BatchEntry {
            Unchanged(u64),
            Committed { doc_key: DocKey, next_version: u64 },
        }

        let seal = self.storage.seals_documents();
        if seal {
            let doc_keys: Vec<DocKey> = writes.iter().map(|w| w.doc_key.clone()).collect();
            self.storage
                .ensure_document_keys(self.tenant, self.col, &doc_keys)
                .await?;
        }

        let snapshot = self.acquire_consistent_snapshot()?;
        let pin_seq = snapshot.pin.commit_seq().as_u64();
        let gen = snapshot.view.gen;

        let mut inputs = Vec::with_capacity(writes.len());
        for write in writes {
            let existing_manifest = self
                .read_existing_manifest_at_seq(&write.doc_key, pin_seq)
                .await?
                .map(|m| self.without_retired(m));
            let vectors_changed = self
                .vectors_changed(existing_manifest.as_ref(), write)
                .await?;
            inputs.push((write, existing_manifest, vectors_changed));
        }
        drop(snapshot);

        let (batch_ops, entries, pending_sealed) = if seal {
            let tenant = self.tenant;
            let col = self.col;
            let name = self.name.clone();
            let dim = self.expected_dim;
            let owned_inputs: Vec<(DocumentWrite, Option<DocumentManifest>, bool)> = inputs
                .into_iter()
                .map(|(w, existing, vc)| (w.clone(), existing, vc))
                .collect();
            self.storage
                .with_document_crypto(move |crypto| {
                    let mut batch_ops = Vec::new();
                    let mut entries = Vec::with_capacity(owned_inputs.len());
                    let mut pending_sealed = PendingSealed::default();
                    let mut chunk_offset = 0u32;
                    let mut total_record_bytes = 0usize;

                    for (write, existing_manifest, vectors_changed) in owned_inputs {
                        let existing_version = existing_manifest.as_ref().map(|m| m.version);
                        let prepared = prepare_sealed_write_with_chunk_offset(
                            crypto,
                            WriteTarget {
                                tenant,
                                col,
                                gen,
                                name: &name,
                                dim,
                            },
                            &write,
                            existing_manifest.as_ref(),
                            vectors_changed,
                            chunk_offset,
                            MAX_RECORD_BYTES,
                        )?;
                        match prepared {
                            None => {
                                entries.push(BatchEntry::Unchanged(existing_version.unwrap_or(0)));
                            }
                            Some((prep, pending)) => {
                                let CommitRequest::SubmitBatch { ops } = prep.request else {
                                    return Err(ContextraError::Internal(
                                        "prepare_sealed_write lieferte unerwarteten CommitRequest"
                                            .into(),
                                    ));
                                };
                                for op in &ops {
                                    if let StagedOp::PutSealedChunk { record_bytes, .. } = op {
                                        total_record_bytes =
                                            total_record_bytes.saturating_add(record_bytes.len());
                                        if total_record_bytes > MAX_BATCH_WAL_BYTES {
                                            return Err(ContextraError::InvalidInput(
                                                format!(
                                                    "Batch-Größe ({total_record_bytes} B) überschreitet MAX_BATCH_WAL_BYTES ({MAX_BATCH_WAL_BYTES} B)"
                                                )
                                                .into(),
                                            ));
                                        }
                                        chunk_offset = chunk_offset.checked_add(1).ok_or_else(
                                            || {
                                                ContextraError::InvalidInput(
                                                    "Batch-Chunk-Anzahl überschreitet u32".into(),
                                                )
                                            },
                                        )?;
                                    }
                                }
                                batch_ops.extend(ops);
                                pending_sealed.extend(pending);
                                entries.push(BatchEntry::Committed {
                                    doc_key: write.doc_key,
                                    next_version: prep.next_version,
                                });
                            }
                        }
                    }
                    Ok((batch_ops, entries, pending_sealed))
                })
                .await?
        } else {
            let mut batch_ops = Vec::new();
            let mut entries = Vec::with_capacity(inputs.len());
            let mut chunk_offset = 0u32;
            let mut total_record_bytes = 0usize;

            for (write, existing_manifest, vectors_changed) in inputs {
                let existing_version = existing_manifest.as_ref().map(|m| m.version);
                let prepared = crate::commit::prepare::prepare_write_with_chunk_offset(
                    WriteTarget {
                        tenant: self.tenant,
                        col: self.col,
                        gen,
                        name: &self.name,
                        dim: self.expected_dim,
                    },
                    write,
                    existing_manifest.as_ref(),
                    vectors_changed,
                    chunk_offset,
                )?;

                match prepared {
                    None => {
                        entries.push(BatchEntry::Unchanged(existing_version.unwrap_or(0)));
                    }
                    Some(prep) => {
                        let CommitRequest::SubmitBatch { ops } = prep.request else {
                            return Err(ContextraError::Internal(
                                "prepare_write lieferte unerwarteten CommitRequest".into(),
                            ));
                        };
                        for op in &ops {
                            if let StagedOp::PutChunk { record_bytes, .. } = op {
                                if record_bytes.len() > MAX_RECORD_BYTES {
                                    return Err(ContextraError::InvalidInput(
                                        format!(
                                            "Chunk-Record ({} B) überschreitet MAX_RECORD_BYTES ({MAX_RECORD_BYTES} B)",
                                            record_bytes.len()
                                        )
                                        .into(),
                                    ));
                                }
                                total_record_bytes =
                                    total_record_bytes.saturating_add(record_bytes.len());
                                if total_record_bytes > MAX_BATCH_WAL_BYTES {
                                    return Err(ContextraError::InvalidInput(
                                        format!(
                                            "Batch-Größe ({total_record_bytes} B) überschreitet MAX_BATCH_WAL_BYTES ({MAX_BATCH_WAL_BYTES} B)"
                                        )
                                        .into(),
                                    ));
                                }
                                chunk_offset = chunk_offset.checked_add(1).ok_or_else(|| {
                                    ContextraError::InvalidInput(
                                        "Batch-Chunk-Anzahl überschreitet u32".into(),
                                    )
                                })?;
                            }
                        }
                        batch_ops.extend(ops);
                        entries.push(BatchEntry::Committed {
                            doc_key: write.doc_key.clone(),
                            next_version: prep.next_version,
                        });
                    }
                }
            }
            (batch_ops, entries, PendingSealed::default())
        };

        if batch_ops.is_empty() {
            return Ok(entries
                .into_iter()
                .map(|e| match e {
                    BatchEntry::Unchanged(version) => WriteOutcome::Unchanged { version },
                    BatchEntry::Committed { next_version, .. } => WriteOutcome::Unchanged {
                        version: next_version,
                    },
                })
                .collect());
        }

        let outcome = self
            .submit_with_sealed(
                CommitRequest::SubmitBatch { ops: batch_ops },
                &pending_sealed,
            )
            .await;
        let committed_seq = match map_commit_outcome(outcome, 0)? {
            WriteOutcome::Committed { seq, .. } => seq,
            WriteOutcome::Unchanged { .. } => {
                return Err(ContextraError::Internal(
                    "map_commit_outcome lieferte Unchanged für SubmitBatch".into(),
                ));
            }
        };
        self.wait_visible(committed_seq).await?;

        let mut results = Vec::with_capacity(entries.len());
        for entry in entries {
            match entry {
                BatchEntry::Unchanged(version) => {
                    results.push(WriteOutcome::Unchanged { version });
                }
                BatchEntry::Committed {
                    doc_key,
                    next_version,
                } => {
                    let m_key = manifest_key(self.tenant, self.col, &doc_key);
                    let version = if let Some(raw) = self
                        .storage
                        .get_at_seq_tracked(TxId::new(0), &m_key, committed_seq.as_u64())
                        .await?
                    {
                        crate::sealed::manifest_version(&raw)?
                    } else {
                        next_version
                    };
                    results.push(WriteOutcome::Committed {
                        seq: committed_seq,
                        version,
                    });
                }
            }
        }
        Ok(results)
    }

    async fn upsert_once(&self, write: &DocumentWrite) -> Result<WriteOutcome> {
        if write.chunks.iter().any(|c| c.vector.is_some()) {
            let bound = read_binding(&self.storage, self.tenant, self.col).await?;
            if let Some((_, fp)) = bound.filter(|(_, fp)| *fp != write.embedding_fingerprint) {
                return Err(ContextraError::ModelMismatch(Box::new(
                    ModelMismatchDetail {
                        collection: self.name.as_str().to_string(),
                        stored: format!("len={}", fp.len()),
                        offered: format!("len={}", write.embedding_fingerprint.len()),
                    },
                )));
            }
        }
        let seal = self.storage.seals_documents();
        if seal {
            self.storage
                .ensure_document_keys(self.tenant, self.col, std::slice::from_ref(&write.doc_key))
                .await?;
        }
        let existing_manifest = self
            .read_existing_manifest_under_pin(&write.doc_key)
            .await?
            .map(|m| self.without_retired(m));
        let existing_version = existing_manifest.as_ref().map(|m| m.version);
        let vectors_changed = self
            .vectors_changed(existing_manifest.as_ref(), write)
            .await?;

        let gen = self.current_gen();
        let (prepared, pending) = if seal {
            let tenant = self.tenant;
            let col = self.col;
            let name = self.name.clone();
            let dim = self.expected_dim;
            let write_owned = write.clone();
            let Some((prep, pending)) = self
                .storage
                .with_document_crypto(move |crypto| {
                    prepare_sealed_write_with_chunk_offset(
                        crypto,
                        WriteTarget {
                            tenant,
                            col,
                            gen,
                            name: &name,
                            dim,
                        },
                        &write_owned,
                        existing_manifest.as_ref(),
                        vectors_changed,
                        0,
                        MAX_RECORD_BYTES,
                    )
                })
                .await?
            else {
                return Ok(WriteOutcome::Unchanged {
                    version: existing_version.unwrap_or(0),
                });
            };
            (prep, pending)
        } else {
            let Some(prep) = prepare_write(
                WriteTarget {
                    tenant: self.tenant,
                    col: self.col,
                    gen,
                    name: &self.name,
                    dim: self.expected_dim,
                },
                write,
                existing_manifest.as_ref(),
                vectors_changed,
            )?
            else {
                return Ok(WriteOutcome::Unchanged {
                    version: existing_version.unwrap_or(0),
                });
            };
            (prep, PendingSealed::default())
        };

        let outcome = self.submit_with_sealed(prepared.request, &pending).await;
        let mut write_outcome = map_commit_outcome(outcome, prepared.next_version)?;

        if let WriteOutcome::Committed { seq, version } = &mut write_outcome {
            self.wait_visible(*seq).await?;
            // Die Version vergibt der Store; nach `delete` oder Compaction weicht sie von
            // `next_version` ab.
            let m_key = manifest_key(self.tenant, self.col, &write.doc_key);
            if let Some(raw) = self
                .storage
                .get_at_seq_tracked(TxId::new(0), &m_key, seq.as_u64())
                .await?
            {
                *version = crate::sealed::manifest_version(&raw)?;
            }
        }

        Ok(write_outcome)
    }

    /// Prüft, ob nachgereichte oder geänderte Vektoren vorliegen, die im `content_hash`
    /// nicht abgebildet sind (`EX-23`). Vergleicht mit dem Store (`B-717`, `D-229`).
    async fn vectors_changed(
        &self,
        existing: Option<&DocumentManifest>,
        write: &DocumentWrite,
    ) -> Result<bool> {
        let Some(m) = existing else {
            return Ok(false);
        };
        let offered = write.chunks.iter().any(|c| c.vector.is_some());
        if !offered || m.chunk_slots.len() != write.chunks.len() {
            return Ok(offered);
        }
        let keys: Vec<_> = m
            .chunk_slots
            .iter()
            .map(|&slot| vector_key(self.tenant, self.col, m.gen, slot))
            .collect();
        let refs: Vec<&[u8]> = keys.iter().map(|key| key.as_ref()).collect();
        let stored = self
            .storage
            .open_batch_reader(u64::MAX)
            .await
            .get_many(&refs)?;
        let mut item_indices = Vec::new();
        let mut items = Vec::new();
        for (idx, (chunk, raw)) in write.chunks.iter().zip(stored).enumerate() {
            if chunk.vector.is_none() {
                continue;
            }
            let Some(raw) = raw else {
                return Ok(true);
            };
            item_indices.push(idx);
            items.push((write.doc_key.clone(), raw));
        }
        if items.is_empty() {
            return Ok(false);
        }
        let decoded =
            crate::sealed::decode_vectors(&self.storage, self.tenant, self.col, items).await?;
        for (idx, vec_res) in item_indices.into_iter().zip(decoded) {
            let (_dim, values) = vec_res?;
            let offered = write.chunks.get(idx).and_then(|c| c.vector.as_deref());
            if offered != Some(values.as_slice()) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Löscht ein Dokument atomar: `Retire` je `chunk_slot` + `DeleteManifest{expected_version}`.
    pub async fn delete(
        &self,
        doc_key: &DocKey,
        expected_version: ExpectedVersion,
    ) -> Result<CommitSeq> {
        // Exklusiv wie `erase`: Beide lesen das Manifest und ziehen dessen Slots zurück.
        let _doc = self
            .doc_locks
            .purge_many(self.tenant, self.col, [doc_key])
            .await;
        self.retry_any(expected_version, || {
            self.delete_once(doc_key, expected_version)
        })
        .await
    }

    async fn delete_once(
        &self,
        doc_key: &DocKey,
        expected_version: ExpectedVersion,
    ) -> Result<CommitSeq> {
        let existing_manifest = self
            .read_existing_manifest_under_pin(doc_key)
            .await?
            .map(|m| self.without_retired(m));
        let Some(manifest) = existing_manifest else {
            return Err(ContextraError::NotFound(
                format!("document not found: {doc_key:?}").into(),
            ));
        };
        if let ExpectedVersion::Exactly(v) = expected_version {
            if manifest.version != v.get() {
                return Err(ContextraError::Conflict(format!("{doc_key:?}").into()));
            }
        }

        // Für die Marken eines späteren `Purged` (`B-742`); ein abgewiesener Commit schadet nicht.
        self.remember_uri(doc_key, &manifest.source.uri);

        let request = prepare_delete(
            self.tenant,
            self.col,
            manifest.gen,
            doc_key.clone(),
            &manifest,
        );
        let outcome = self.storage.submit_commit(request).await;
        let write_outcome = map_commit_outcome(outcome, manifest.version.saturating_add(1))?;
        let seq = match write_outcome {
            WriteOutcome::Committed { seq, .. } => seq,
            WriteOutcome::Unchanged { .. } => CommitSeq::ZERO,
        };
        self.wait_visible(seq).await?;
        Ok(seq)
    }

    /// Liest ein Dokument über einen `QueryScope`.
    ///
    /// Ein für den Principal unsichtbares Dokument liefert `NotFound` (kein Existenz-Leak, `W-121`).
    pub async fn get(
        &self,
        doc_key: &DocKey,
        principal: &Principal,
        opts: ScopeOpts,
    ) -> Result<LoadedDocument> {
        self.ensure_open()?;
        self.check_tenant(principal)?;
        // Konsistenter Snapshot aus Pin und Sicht (`B-714`, `INV-CUTOVER-1`): kein Lock über `.await`.
        let snapshot = self.acquire_consistent_snapshot()?;
        let seq = snapshot.pin.commit_seq();

        // Manifest am Snapshot des Pins lesen, nicht aus der Sicht: Die Sicht trägt evtl.
        // schon das Manifest eines späteren Commits, dessen neue Slots unter `seq`
        // noch unsichtbar sind; `get` meldete dann während eines `upsert` `NotFound`.
        let m_key = manifest_key(self.tenant, self.col, doc_key);
        let Some(raw_manifest) = self
            .storage
            .get_at_seq_tracked(TxId::new(0), &m_key, seq.as_u64())
            .await?
        else {
            return Err(ContextraError::NotFound(format!("{doc_key:?}").into()));
        };
        let manifest = crate::sealed::decode_manifest(
            &self.storage,
            self.tenant,
            self.col,
            doc_key,
            raw_manifest,
        )
        .await?;

        if !principal.allows(&manifest.acl_labels) {
            return Err(ContextraError::NotFound(format!("{doc_key:?}").into()));
        }
        let scope = self.build_points_scope(snapshot, principal, opts, &manifest.chunk_slots)?;

        let visible_slots: Vec<ChunkSlot> = manifest
            .chunk_slots
            .iter()
            .copied()
            .filter(|&s| scope.contains_slot(s))
            .collect();
        if visible_slots.is_empty() && !manifest.chunk_slots.is_empty() {
            return Err(ContextraError::NotFound(format!("{doc_key:?}").into()));
        }

        let mut slots = Vec::with_capacity(visible_slots.len());
        let mut values = Vec::with_capacity(visible_slots.len());
        for slot in visible_slots {
            let key = record_key(self.tenant, self.col, scope.view.gen, slot);
            if let Some(bytes) = self
                .storage
                .get_at_seq_tracked(TxId::new(0), &key, scope.seq.as_u64())
                .await?
            {
                slots.push(slot);
                values.push(bytes);
            }
        }
        let records =
            crate::sealed::decode_records(&self.storage, self.tenant, self.col, values).await?;
        let mut chunks = Vec::with_capacity(records.len());
        for (slot, record) in slots.into_iter().zip(records) {
            let gated = scope
                .gate
                .is_blocked(self.tenant, self.col, scope.view.gen, slot);
            chunks.extend(crate::sealed::unless_gated(record, gated)?);
        }
        if chunks.is_empty() && !manifest.chunk_slots.is_empty() {
            return Err(ContextraError::NotFound(
                "document gated during read".into(),
            ));
        }

        Ok(LoadedDocument {
            doc_key: doc_key.clone(),
            version: manifest.version,
            chunks,
            manifest,
        })
    }

    /// Gebundene Vektordimension; `0` heißt reine Text-Collection.
    pub fn dimension(&self) -> u32 {
        self.expected_dim
    }

    /// Alle für `principal` sichtbaren Dokumente mit ihrer Herkunft, nach Schlüssel sortiert.
    pub fn sources(&self, principal: &Principal) -> Result<Vec<(DocKey, ManifestSource)>> {
        self.ensure_open()?;
        // Nur für die Zulassung: Gefiltert wird gegen den neuesten Stand, denn die Manifeste
        // der Sicht können dem Pin voraus sein.
        let scope = self.build_scope(principal, ScopeOpts::default())?;
        let view = &scope.view;
        let state = view.state.read();
        Ok(state
            .manifests
            .iter()
            .filter(|(_, m)| principal.allows(&m.acl_labels))
            .filter(|(_, m)| m.chunk_slots.iter().any(|&s| !view.vis.is_retired(s)))
            .map(|(key, m)| (key.clone(), m.source.clone()))
            .collect())
    }

    /// Für `principal` sichtbare Dokumente mit mindestens einem lebenden Chunk ohne Vektor
    /// (`D-48`, `D-73`: Grundlage für das Nachholen), nach Schlüssel sortiert.
    pub fn documents_without_vector(&self, principal: &Principal) -> Result<Vec<DocKey>> {
        self.ensure_open()?;
        // Nur für die Zulassung: Gefiltert wird gegen den neuesten Stand, denn die Manifeste
        // der Sicht können dem Pin voraus sein.
        let scope = self.build_scope(principal, ScopeOpts::default())?;
        let view = &scope.view;
        let state = view.state.read();
        Ok(state
            .manifests
            .iter()
            .filter(|(_, m)| principal.allows(&m.acl_labels))
            .filter(|(_, m)| {
                m.chunk_slots
                    .iter()
                    .any(|&s| !view.vis.is_retired(s) && !state.has_vector.contains(s.as_u32()))
            })
            .map(|(key, _)| key.clone())
            .collect())
    }

    /// Erklärt die Sichtbarkeit eines Dokuments im aktuellen `QueryScope`.
    /// Unsichtbare Dokumente liefern `NotFound` (`W-121`).
    pub fn explain(
        &self,
        doc_key: &DocKey,
        principal: &Principal,
        opts: ScopeOpts,
    ) -> Result<ExplainResponse> {
        self.ensure_open()?;
        self.check_tenant(principal)?;
        let snapshot = self.acquire_consistent_snapshot()?;
        let manifest = {
            let state = snapshot.view.state.read();
            state.manifests.get(doc_key).cloned()
        };
        let Some(manifest) = manifest else {
            return Err(ContextraError::NotFound(format!("{doc_key:?}").into()));
        };
        if !principal.allows(&manifest.acl_labels) {
            return Err(ContextraError::NotFound(format!("{doc_key:?}").into()));
        }
        let scope = self.build_points_scope(snapshot, principal, opts, &manifest.chunk_slots)?;

        let visible_slots: Vec<ChunkSlot> = manifest
            .chunk_slots
            .iter()
            .copied()
            .filter(|&s| scope.contains_slot(s))
            .collect();
        if visible_slots.is_empty() && !manifest.chunk_slots.is_empty() {
            return Err(ContextraError::NotFound(format!("{doc_key:?}").into()));
        }

        Ok(ExplainResponse {
            seq: scope.seq(),
            doc_key: doc_key.clone(),
            version: manifest.version,
            gen: scope.view.gen,
            total_slots: manifest.chunk_slots.len(),
            visible_slots,
        })
    }

    /// Führt die Hybrid-Suche über genau einen `QueryScope` aus:
    /// Pin → Scope → `rayon::join(Vector, Text)` → `fuse` → 1× `hydrate_once`.
    pub async fn search(&self, query: SearchQuery) -> Result<SearchResponse> {
        self.search_inner(query, None).await
    }

    /// Wie [`Self::search`], aber mit Frist (`D-186`). Läuft sie ab, kommt das bis dahin
    /// Gefundene zurück und `deadline_hit` ist gesetzt. Rechte, Löschsperren und Filter gelten
    /// für jeden gelieferten Treffer.
    ///
    /// `budget` und `timer` laufen auf der monotonen Uhr des Stores. Die Frist greift beim
    /// Warten sofort und in den Rechenphasen kooperativ; ein einzelner hängender Lesezugriff
    /// hält sie auf. Wer eine harte Rückkehr braucht, verwirft das Future und setzt
    /// `budget.cancel`.
    ///
    /// # Errors
    /// Wie [`Self::search`]. Ein von der Frist gekürztes Signal gilt für `degrade_policy` als
    /// ausgefallen.
    pub async fn search_within(
        &self,
        query: SearchQuery,
        budget: &SearchBudget,
        timer: &dyn DeadlineTimer,
    ) -> Result<SearchResponse> {
        self.search_inner(query, Some(Deadline { budget, timer }))
            .await
    }

    async fn search_inner(
        &self,
        query: SearchQuery,
        deadline: Option<Deadline<'_>>,
    ) -> Result<SearchResponse> {
        self.ensure_open()?;
        self.validate_query(&query)?;
        // Fremder Mandant: `NotFound` sofort, auch bei belegter Grenze (`EN-2`).
        self.check_tenant(&query.principal)?;
        let k = query.k;
        let policy = query.degrade_policy;
        let pool = crate::compute_pool::default_pool()
            .ok_or_else(|| ContextraError::Internal("kein Rechenpool für die Suche".into()))?;

        // Warten ohne Pin (`B-704`): Die Plätze gehen in den Suchauftrag über. Bricht der
        // Aufrufer ab, bleiben sie belegt, bis der Task endet.
        let hybrid = query.vector.is_some() && query.text.is_some();
        let admission = async {
            let slots = self.acquire_search_slots(hybrid).await?;
            let worker = pool.acquire(WorkClass::L1).await?;
            Ok::<_, ContextraError>((slots, worker))
        };
        let Some(admitted) = wait_within(deadline, admission).await else {
            return within_policy(
                policy,
                SearchResponse::cut_off(CommitSeq::ZERO, DegradedSignal::AdmissionQueue),
            );
        };
        let (slots, worker) = admitted?;

        let this = self.clone();
        // Erst der Stand, dann der Leser auf genau diesem Stand (`B-748`): Sonst kennt der Scope
        // Slots, deren Vektor der Leser nicht sieht.
        let snapshot = self.acquire_consistent_snapshot()?;
        // Die Vektorsuche bewertet aus dem Store nach (`DR2-07`). Der Leser entsteht hier, weil
        // der Suchauftrag auf dem Rechenpool nicht warten darf.
        let stored = if query.vector.is_some() {
            let seq = snapshot.pin.seq_no();
            Some(self.storage.open_batch_reader(seq).await)
        } else {
            None
        };
        let guard = DeadlineGuard::new(self.storage.clock(), deadline);
        let job_guard = guard.clone();
        let computed = pool
            .dispatch(WorkClass::L1, worker, move || {
                let _slots = slots;
                this.compute_hits(&query, snapshot, stored.as_ref(), &job_guard)
            })
            .await??;
        let (scope, fused, mut degraded_signals, mut deadline_hit) = match computed {
            ControlFlow::Break(response) => return within_policy(policy, response),
            ControlFlow::Continue(found) => found,
        };

        let (hits, stopped) =
            hydrate_once(&self.storage, &scope, &fused, &|| guard.expired()).await?;
        if stopped {
            deadline_hit = true;
            degraded_signals.insert(DegradedSignal::Hydration);
        }
        within_policy(
            policy,
            SearchResponse {
                seq: scope.seq(),
                underfilled: deadline_hit && hits.len() < k,
                hits,
                degraded: !degraded_signals.is_empty(),
                security_index_rebuilding: false,
                deadline_hit,
                degraded_signals,
            },
        )
    }

    async fn acquire_search_slots(&self, hybrid: bool) -> Result<SearchSlots> {
        let hybrid = if hybrid {
            let slot = Arc::clone(&self.hybrid_slots).acquire_owned().await;
            Some(slot.map_err(|_| ContextraError::Closed)?)
        } else {
            None
        };
        let search = Arc::clone(&self.search_slots)
            .acquire_owned()
            .await
            .map_err(|_| ContextraError::Closed)?;
        Ok(SearchSlots {
            _hybrid: hybrid,
            _search: search,
        })
    }

    /// Rechenteil der Suche auf dem Pool: Scope, Signale, Fusion. `Break` trägt eine fertige
    /// Antwort ohne Treffer.
    fn compute_hits(
        &self,
        query: &SearchQuery,
        snapshot: ConsistentSnapshot<SnapshotGuard, CollectionView>,
        stored: Option<&BatchReader>,
        guard: &DeadlineGuard,
    ) -> Result<ControlFlow<SearchResponse, ScoredHits>> {
        // k ≤ MAX_SEARCH_K, daher kein Überlauf; saturating nur als zweite Linie.
        let candidate_k = query.k.saturating_mul(4).max(50);
        if guard.expired() {
            return Ok(ControlFlow::Break(SearchResponse::cut_off(
                CommitSeq::ZERO,
                DegradedSignal::AdmissionQueue,
            )));
        }
        // Fail-closed (`D-184`, `F-01`): Während des Aufbaus eine gekennzeichnete leere Antwort,
        // nie vorläufige oder ungefilterte Treffer.
        let admission = QueryScope::build(
            snapshot,
            &query.principal,
            Arc::clone(&self.erasure_gate),
            query.scope_opts,
        )?;
        let scope = match admission {
            Admission::Granted(scope) => scope,
            Admission::Rebuilding(seq) => {
                return Ok(ControlFlow::Break(SearchResponse {
                    deadline_hit: false,
                    underfilled: false,
                    security_index_rebuilding: true,
                    ..SearchResponse::cut_off(seq, DegradedSignal::Scope)
                }))
            }
        };
        let seq = scope.seq();
        let constraints = Constraints {
            metadata: query.filter.as_ref(),
            relation: query.relation.as_ref(),
        };
        let Some(scope) = scope.narrowed(constraints, &|| guard.expired()) else {
            return Ok(ControlFlow::Break(SearchResponse::cut_off(
                seq,
                DegradedSignal::Scope,
            )));
        };
        // Der Applier stößt nach Öffnen nichts an; die erste Suche holt den Aufbau nach.
        crate::apply::views::maybe_spawn_hnsw_build(&scope.view);
        let (vec_out, text_out) = run_signals_parallel(
            &scope,
            query.vector.as_deref(),
            query.text.as_deref(),
            candidate_k,
            query.k,
            stored,
            &|| guard.signals_expired(),
        )?;

        let mut degraded_signals = BTreeSet::new();
        if vec_out.degraded {
            degraded_signals.insert(DegradedSignal::Vector);
        }
        if text_out.degraded {
            degraded_signals.insert(DegradedSignal::Text);
        }
        match query.degrade_policy {
            DegradePolicy::BestEffortDegrade => {}
            DegradePolicy::FailFast if !degraded_signals.is_empty() => {
                return Err(ContextraError::Internal(
                    "search degraded under FailFast policy".into(),
                ));
            }
            DegradePolicy::RequirePrimarySignal if vec_out.degraded => {
                return Err(ContextraError::Internal(
                    "primary vector signal degraded under RequirePrimarySignal policy".into(),
                ));
            }
            _ => {}
        }

        let fused = fuse(
            query.fusion,
            &[
                WeightedSignal {
                    weight: query.vector_weight,
                    hits: &vec_out.hits,
                },
                WeightedSignal {
                    weight: query.text_weight,
                    hits: &text_out.hits,
                },
            ],
            query.k,
        )?;
        Ok(ControlFlow::Continue((
            scope,
            fused,
            degraded_signals,
            vec_out.stopped || text_out.stopped,
        )))
    }

    /// Kontext-Packer `recall`: ruft `candidate_k` Treffer über `search` ab und packt sie
    /// deterministisch mit `pack_recall` (`SPEC §8.6`, `D-123`).
    pub async fn recall(&self, query: SearchQuery, opts: RecallOptions) -> Result<RecallContext> {
        self.recall_inner(query, opts, None).await
    }

    /// Wie [`Self::recall`], aber mit Frist; sie verhält sich wie bei [`Self::search_within`].
    ///
    /// # Errors
    /// Wie [`Self::search_within`], dazu die Fehler des Packers.
    pub async fn recall_within(
        &self,
        query: SearchQuery,
        opts: RecallOptions,
        budget: &SearchBudget,
        timer: &dyn DeadlineTimer,
    ) -> Result<RecallContext> {
        self.recall_inner(query, opts, Some(Deadline { budget, timer }))
            .await
    }

    async fn recall_inner(
        &self,
        mut query: SearchQuery,
        opts: RecallOptions,
        deadline: Option<Deadline<'_>>,
    ) -> Result<RecallContext> {
        self.ensure_open()?;
        query.k = opts.candidate_k;
        let response = self.search_inner(query, deadline).await?;
        let candidates: Vec<PackCandidate> = response
            .hits
            .into_iter()
            .map(|h| PackCandidate {
                doc_key: h.doc_key,
                chunk_index: h.chunk_index,
                text: h.text,
                source: h.source,
                page: h.page,
                heading_path: vec![h.section_id],
                score: h.score,
                taint: h.taint,
            })
            .collect();
        let packed = pack_recall(&candidates, &opts, &self.install_key, response.degraded)?;
        Ok(RecallContext {
            deadline_hit: response.deadline_hit,
            underfilled: response.underfilled,
            degraded_signals: response.degraded_signals,
            ..packed
        })
    }

    /// Löscht ein Dokument oder einzelne Slots bis zur Stufe `level` (SPEC §5.5, `D-101`).
    ///
    /// 1. `Retire` (+ `DeleteManifest`) als **ein** Commit; dauerhaft vor jeder Meldung.
    ///    Damit ist der Inhalt auch nach einem Neustart unsichtbar (`EN-1`).
    /// 2. `Gated`: Die G1-Sperre deckt zusätzlich ältere, noch gepinnte Snapshots ab. Nach
    ///    einem Neustart gibt es keine älteren Snapshots, das Retire genügt.
    /// 3. `CryptoErased` (nur Dokumente in verschlüsselten `SEALED_SINCE_GENESIS`-Stores mit
    ///    `keys.hdr` v2): Retire + `accept_job_with_keys` + `publish_gate` + `destroy_keys`
    ///    (Widerruf der Dokument-DEKs inkl. `MANIFEST`-Epoche und `overwrite_previous`), ohne
    ///    `Purged` zu melden. Der Auftrag bleibt offen und wird durch `resume_erasures` oder
    ///    `purge` physisch vollendet.
    /// 4. `Purged` (nur Dokumente): Auftrag an den Löschkern des Stores bis `Completed`.
    ///
    /// `AwaitLevel::Accepted` meldet `retired`, weil dann nur Schritt 1 erledigt ist.
    ///
    /// # Fehler
    /// `NotFound` für ein unbekanntes Dokument, `InvalidInput` für nicht lebende Slots,
    /// `Conflict` für Slots einer abgelösten Generation, `CapabilityUnsupported` für `Slots` mit
    /// `CryptoErased`/`Purged` oder für `CryptoErased` ohne `SEALED_SINCE_GENESIS`/`keys.hdr` v2.
    /// `DurabilityOutcomeUnknown`, wenn die Löschung angenommen, aber noch nicht abgeschlossen
    /// ist: Sie läuft von selbst weiter, ein erneuter Aufruf wartet darauf. Sonst Commit- und
    /// Kernfehler.
    pub async fn erase(&self, target: EraseTarget, level: AwaitLevel) -> Result<EraseOutcome> {
        self.ensure_open()?;
        match target {
            EraseTarget::Document { doc_key } => self.erase_document(doc_key, level).await,
            EraseTarget::Slots { gen, slots } => self.erase_slots(gen, slots, level).await,
        }
    }

    async fn erase_document(&self, doc_key: DocKey, level: AwaitLevel) -> Result<EraseOutcome> {
        let (outcome, _) = self.erase_document_impl(doc_key, level, false).await?;
        Ok(outcome)
    }

    async fn erase_slots(
        &self,
        gen: GenerationId,
        slots: Vec<ChunkSlot>,
        level: AwaitLevel,
    ) -> Result<EraseOutcome> {
        if matches!(level, AwaitLevel::CryptoErased | AwaitLevel::Purged) {
            return Err(ContextraError::capability_unsupported(
                if level == AwaitLevel::CryptoErased {
                    "erase.slots.crypto_erased"
                } else {
                    "erase.slots.purged"
                },
                "Der Löschkern hat kein Slot-Ziel; Slots sind höchstens bis `gated` löschbar",
            ));
        }
        // Besitzer eines Slots ändern sich innerhalb einer Generation nie: erst ermitteln, dann
        // sperren. Die Manifeste liest `slot_ops` unter der Sperre.
        let owners = self.slot_owners(gen, &slots).await?;
        let _docs = self
            .doc_locks
            .purge_many(self.tenant, self.col, owners.iter())
            .await;
        let (mut ops, pending) = self.slot_ops(gen, &slots, owners).await?;
        // Manifeste zuerst, damit die FCW-Bedingung vor den Retires entscheidet (ST-36).
        ops.extend(slots.iter().map(|&slot| StagedOp::Retire {
            tenant: self.tenant,
            col: self.col,
            gen,
            slot,
        }));
        let affected_slots = slots.len();
        let blocked = BTreeMap::from([(gen, slots)]);
        self.commit_erase_retire_with_sealed(
            CommitRequest::SubmitBatch { ops },
            &blocked,
            0,
            level,
            &pending,
        )
        .await?;
        Ok(EraseOutcome {
            stage: if level == AwaitLevel::Accepted {
                EraseStage::Retired
            } else {
                EraseStage::Gated
            },
            affected_slots,
            exceptions: Vec::new(),
            exceptions_unknown: false,
            derived_kept: 0,
            crypto_erased: false,
        })
    }

    /// Dokumente, denen die `slots` der Generation `gen` gehören. Unbekannte Slots bleiben
    /// unberücksichtigt, ihr `Retire` weist der Store ab.
    ///
    /// Bezieht Pin und Generation atomar über [`Self::acquire_consistent_snapshot`] (`P09`,
    /// `INV-CUTOVER-1`), damit ein paralleler Compaction-Cutover keine alte `CommitSeq` mit
    /// einer neuen Slot-Nummerierung paart.
    async fn slot_owners(
        &self,
        gen: GenerationId,
        slots: &[ChunkSlot],
    ) -> Result<BTreeSet<DocKey>> {
        let snapshot = self.acquire_consistent_snapshot()?;
        ensure_generation(gen, snapshot.view.gen)?;
        let pin_seq = snapshot.pin.commit_seq().as_u64();
        let mut owners = BTreeSet::new();
        for &slot in slots {
            let key = record_key(self.tenant, self.col, gen, slot);
            if let Some(bytes) = self
                .storage
                .get_at_seq_tracked(TxId::new(0), &key, pin_seq)
                .await?
            {
                let record =
                    crate::sealed::decode_record(&self.storage, self.tenant, self.col, bytes).await;
                let gated = self
                    .erasure_gate
                    .is_blocked(self.tenant, self.col, gen, slot);
                owners.extend(crate::sealed::unless_gated(record, gated)?.map(|r| r.doc_key));
            }
        }
        Ok(owners)
    }

    /// Manifest-Ops der `owners` ohne `slots`. Ein Generationswechsel seit [`Self::slot_owners`]
    /// ergibt `Conflict`; einen nach diesem Lesen weist der Store am `Retire` ab.
    async fn slot_ops(
        &self,
        gen: GenerationId,
        slots: &[ChunkSlot],
        owners: BTreeSet<DocKey>,
    ) -> Result<(Vec<StagedOp>, PendingSealed)> {
        let snapshot = self.acquire_consistent_snapshot()?;
        ensure_generation(gen, snapshot.view.gen)?;
        let pin_seq = snapshot.pin.commit_seq().as_u64();
        let erased: BTreeSet<ChunkSlot> = slots.iter().copied().collect();
        let seal_all = self.storage.seals_documents();
        let mut to_seal = Vec::new();
        let mut plain = Vec::new();
        for doc_key in owners {
            let Some((manifest, was_sealed)) = self
                .read_existing_manifest_at_seq_with_flag(&doc_key, pin_seq)
                .await?
            else {
                continue;
            };
            let live = self.without_retired(manifest);
            if seal_all || was_sealed {
                to_seal.push((doc_key, live));
            } else {
                plain.push((doc_key, live));
            }
        }
        drop(snapshot);

        let mut ops = Vec::with_capacity(plain.len() + to_seal.len() + slots.len());
        let mut pending = PendingSealed::default();
        for (doc_key, live) in plain {
            ops.extend(prepare_manifest_without(
                self.tenant,
                self.col,
                doc_key,
                &live,
                &erased,
            )?);
        }
        if !to_seal.is_empty() {
            let doc_keys: Vec<DocKey> = to_seal.iter().map(|(dk, _)| dk.clone()).collect();
            self.storage
                .ensure_document_keys(self.tenant, self.col, &doc_keys)
                .await?;
            let tenant = self.tenant;
            let col = self.col;
            let (sealed_ops, sealed_pending) = self
                .storage
                .with_document_crypto(move |crypto| {
                    let mut out_ops = Vec::with_capacity(to_seal.len());
                    let mut out_pending = PendingSealed::default();
                    for (doc_key, live) in to_seal {
                        if let Some((op, p)) = prepare_sealed_manifest_without(
                            crypto, tenant, col, doc_key, &live, &erased,
                        )? {
                            out_ops.push(op);
                            out_pending.extend(p);
                        }
                    }
                    Ok((out_ops, out_pending))
                })
                .await?;
            ops.extend(sealed_ops);
            pending.extend(sealed_pending);
        }
        Ok((ops, pending))
    }

    /// Entfernt bereits retirte Slots aus einem Manifest. Stände vor `EX-01` führen sie
    /// noch; ein zweites `Retire` lehnte der Store ab.
    fn without_retired(&self, mut manifest: DocumentManifest) -> DocumentManifest {
        let Some(view) = self.applier.view(self.tenant, self.col) else {
            return manifest;
        };
        // Slotnummern gelten nur in ihrer Generation.
        if view.gen != manifest.gen {
            return manifest;
        }
        let before = manifest.chunk_slots.len();
        manifest.chunk_slots.retain(|&s| !view.vis.is_retired(s));
        if manifest.chunk_slots.len() != before {
            manifest.content_hash = PARTIALLY_ERASED;
        }
        manifest
    }

    /// Committet das Retire und wartet auf Sichtbarkeit. Ab `Gated` wird vorher die G1-Sperre
    /// gesetzt (für gepinnte ältere Snapshots); scheitert der Commit, wird sie wieder gelöst,
    /// damit eine abgewiesene Löschung nichts sperrt.
    async fn commit_erase_retire(
        &self,
        request: CommitRequest,
        slots: &BTreeMap<GenerationId, Vec<ChunkSlot>>,
        next_version: u64,
        level: AwaitLevel,
    ) -> Result<CommitSeq> {
        self.commit_erase_retire_with_sealed(
            request,
            slots,
            next_version,
            level,
            &PendingSealed::default(),
        )
        .await
    }

    async fn commit_erase_retire_with_sealed(
        &self,
        request: CommitRequest,
        slots: &BTreeMap<GenerationId, Vec<ChunkSlot>>,
        next_version: u64,
        level: AwaitLevel,
        pending: &PendingSealed,
    ) -> Result<CommitSeq> {
        let gate = level != AwaitLevel::Accepted;
        if gate {
            for (gen, slots) in slots {
                self.erasure_gate
                    .block_slots(self.tenant, self.col, *gen, slots);
            }
        }
        let outcome = self.submit_with_sealed(request, pending).await;
        let seq = match map_commit_outcome(outcome, next_version) {
            Ok(WriteOutcome::Committed { seq, .. }) => seq,
            Ok(WriteOutcome::Unchanged { .. }) => {
                return Err(ContextraError::Internal(
                    "Retire-Commit ohne Änderung gemeldet".into(),
                ))
            }
            Err(e) => {
                // Bei `DurabilityOutcomeUnknown` bleibt die Sperre: Der Retire kann
                // dauerhaft sein, Sperren ist die sichere Seite.
                if gate && !matches!(e.class(), ErrorClass::OutcomeUnknown) {
                    for (gen, slots) in slots {
                        self.erasure_gate
                            .unblock_slots(self.tenant, self.col, *gen, slots);
                    }
                }
                return Err(e);
            }
        };
        self.wait_visible(seq).await?;
        Ok(seq)
    }

    fn current_gen(&self) -> GenerationId {
        self.applier
            .view(self.tenant, self.col)
            .map_or(GenerationId(0), |v| v.gen)
    }

    /// Bulk-Upsert (`AP-11`): Folge von Einzel-Dokument-Commits (Atomarität bleibt
    /// je Dokument; Wiederaufnahme über `content_hash`-Idempotenz).
    pub async fn bulk_upsert(&self, writes: Vec<DocumentWrite>) -> BulkOutcome {
        let mut outcome = BulkOutcome::default();
        for w in writes {
            let key = w.doc_key.clone();
            match self.upsert(w).await {
                Ok(WriteOutcome::Committed { .. }) => outcome.committed += 1,
                Ok(WriteOutcome::Unchanged { .. }) => outcome.unchanged += 1,
                Err(e) => outcome.failed.push((key, e)),
            }
        }
        outcome
    }

    /// Atomares Umschalten des Embedding-Fingerprints (`AP-11`, `W-93`).
    pub async fn reembed_bind_fingerprint(
        &self,
        new_dim: u32,
        new_fingerprint_bytes: Vec<u8>,
    ) -> Result<CommitSeq> {
        self.ensure_open()?;
        let outcome = self
            .storage
            .submit_commit(CommitRequest::BindFingerprint {
                tenant: self.tenant,
                col: self.col,
                dim: new_dim,
                fingerprint_bytes: new_fingerprint_bytes.into(),
            })
            .await;
        let seq = outcome.into_result()?;
        self.wait_visible(seq).await?;
        Ok(seq)
    }

    /// Prüft `k`, Filtergrenzen und die Anfragedimension vor jeder Arbeit (`EN-4`, `EN-6`, `I-ENG-11`).
    fn validate_query(&self, query: &SearchQuery) -> Result<()> {
        if query.k == 0 || query.k > MAX_SEARCH_K {
            return Err(ContextraError::InvalidInput(
                format!("k={} außerhalb 1..={MAX_SEARCH_K}", query.k).into(),
            ));
        }
        if let Some(filter) = &query.filter {
            filter.validate_bounds()?;
        }
        // `expected_dim == 0`: Dimension noch nicht gebunden (späte Bindung), keine Prüfung.
        if let Some(v) = query.vector.as_ref().filter(|_| self.expected_dim > 0) {
            let dim_ok = u32::try_from(v.len()).is_ok_and(|d| d == self.expected_dim);
            if !dim_ok || v.is_empty() {
                return Err(ContextraError::InvalidInput(
                    format!(
                        "Anfragedimension {} passt nicht zur Collection ({})",
                        v.len(),
                        self.expected_dim
                    )
                    .into(),
                ));
            }
        }
        Ok(())
    }

    /// Baut einen `QueryScope` für diese Collection.
    pub(crate) fn build_scope(&self, principal: &Principal, opts: ScopeOpts) -> Result<QueryScope> {
        self.admit_scope(principal, opts)?.require()
    }

    fn admit_scope(&self, principal: &Principal, opts: ScopeOpts) -> Result<Admission> {
        // I-ENG-9: Der Handle besitzt den Mandanten; ein fremder Principal sieht nichts
        // und erfährt auch nicht, ob die Collection existiert (`EN-2`).
        self.check_tenant(principal)?;
        let snapshot = self.acquire_consistent_snapshot()?;
        QueryScope::build(snapshot, principal, Arc::clone(&self.erasure_gate), opts)
    }

    /// Erwirbt einen konsistenten Snapshot aus Pin und Sicht (`B-714`, `INV-CUTOVER-1`):
    /// Bei genau einem Cutover zwischen Pin und Sicht (`pin < current.cutover_seq()`)
    /// wird deterministisch `previous` gewählt (0 Retries). Erst bei ≥ 2 überlappenden
    /// Cutovern greift die Retry-Schleife bis `MAX_CUTOVER_RETRIES = 64` → `Err(Conflict)`.
    pub(crate) fn acquire_consistent_snapshot(
        &self,
    ) -> Result<
        crate::apply::view_slot::ConsistentSnapshot<
            contextra_store::txn::SnapshotGuard,
            crate::apply::views::CollectionView,
        >,
    > {
        let slot = self.scope_view_slot();
        let res = crate::apply::view_slot::acquire_consistent_snapshot_with(
            &slot,
            || {
                let pin = self.storage.pin_current();
                pin.check_valid()?;
                #[cfg(test)]
                pin_view_hook::fire();
                Ok(pin)
            },
            crate::apply::view_slot::MAX_CUTOVER_RETRIES,
        );
        match res {
            Ok((snap, _retries)) => {
                #[cfg(test)]
                snapshot_retry_hook::record(_retries);
                Ok(snap)
            }
            Err(e) => Err(e),
        }
    }

    /// Mandantenprüfung (`I-ENG-9`): kein Warten, keine Auskunft über die Collection.
    fn check_tenant(&self, principal: &Principal) -> Result<()> {
        if principal.tenant != self.tenant {
            return Err(ContextraError::NotFound("collection".into()));
        }
        Ok(())
    }

    /// Slot der Collection; fehlt sie noch, entsteht der Slot der Generation 0.
    pub(crate) fn scope_view_slot(
        &self,
    ) -> crate::apply::view_slot::SyncArc<
        crate::apply::view_slot::ViewSlotCell<crate::apply::views::CollectionView>,
    > {
        self.applier
            .view_slot(self.tenant, self.col)
            .unwrap_or_else(|| {
                self.applier
                    .get_or_create_view_slot(self.tenant, self.col, GenerationId(0))
            })
    }

    /// Scope nur über die Slots eines Dokuments (`get`, `explain`).
    pub(crate) fn build_points_scope(
        &self,
        snapshot: crate::apply::view_slot::ConsistentSnapshot<
            contextra_store::txn::SnapshotGuard,
            crate::apply::views::CollectionView,
        >,
        principal: &Principal,
        opts: ScopeOpts,
        slots: &[ChunkSlot],
    ) -> Result<QueryScope> {
        QueryScope::build_points(
            snapshot,
            principal,
            Arc::clone(&self.erasure_gate),
            opts,
            slots,
        )?
        .require()
    }

    /// `true`, wenn der Hintergrundaufbau des Vektorindex weder läuft noch fällig ist.
    ///
    /// Messwerkzeuge warten damit, bis Suchlatenzen den Endzustand zeigen (`P8.4`). Die erste
    /// Suche nach neuen Schreibzugriffen stößt einen fälligen Aufbau an.
    #[must_use]
    pub fn vector_index_idle(&self) -> bool {
        self.applier
            .view(self.tenant, self.col)
            .is_none_or(|v| v.state.read().vectors.is_idle())
    }

    /// Anteil der retirten Slots in der aktuellen Generation (`D-95`).
    #[must_use]
    pub fn retired_ratio(&self) -> f64 {
        self.applier
            .view(self.tenant, self.col)
            .map_or(0.0, |v| v.retired_ratio())
    }

    /// `true`, wenn der Schwellwert `ErasureConfig::compact_retired_ratio` erreicht ist (`D-95`).
    #[must_use]
    pub fn compaction_due(&self) -> bool {
        self.retired_ratio() >= self.erasure_config.compact_retired_ratio
    }

    /// Verdichtet die Collection, sobald `compaction_due()` erreicht ist (`D-95`).
    /// Liefert `Ok(true)`, wenn verdichtet wurde, `Ok(false)`, wenn kein Bedarf bestand oder ein
    /// paralleler Schreibzugriff Vorrang hatte (`Conflict`).
    pub async fn compact_if_due(&self) -> Result<bool> {
        self.ensure_open()?;
        if !self.compaction_due() {
            return Ok(false);
        }
        self.run_compaction().await
    }

    /// Verdichtet die Collection unabhängig von der Schwelle `compact_retired_ratio` (`B-37a`).
    ///
    /// Liefert `Ok(true)` nach abgeschlossener Verdichtung oder `Ok(false)`, wenn ein paralleler
    /// Schreibzugriff oder ein offener Löschauftrag Vorrang hatte. Letzterer stellt die
    /// Verdichtung nur zurück; sie läuft danach von selbst.
    ///
    /// Verdichten entfernt keine gelöschten Bytes: Die abgelöste Generation bleibt für ältere
    /// Snapshots liegen, bis [`Self::purge_retired`] oder `erase(…, Purged)` sie entfernt.
    ///
    /// # Errors
    /// `Overloaded`, solange zu viele abgelöste Generationen gepinnt sind; sonst Store-Fehler.
    pub async fn compact_now(&self) -> Result<bool> {
        self.ensure_open()?;
        self.run_compaction().await
    }

    async fn run_compaction(&self) -> Result<bool> {
        // Der Cutover übernimmt die Textsicht; sie muss dafür vollständig sein.
        self.text_rebuild.wait().await;
        let admitted = self.scope_view_slot().admit_cutover().await?;
        // Eigener Task: Verwirft der Aufrufer die Future, läuft der Cutover im Store weiter,
        // und die Sperre muss bis zu seinem Ende halten.
        let (storage, tenant, col) = (Arc::clone(&self.storage), self.tenant, self.col);
        let cutover = tokio::spawn(async move {
            let _admitted = admitted;
            storage.compact_collection(tenant, col).await
        })
        .await
        .map_err(|e| ContextraError::Internal(format!("Cutover-Task: {e}").into()))?;
        match cutover {
            Ok(_) => Ok(true),
            Err(ContextraError::Conflict(_)) => Ok(false),
            // Ein offener Löschauftrag hat Vorrang. Der Wiederaufnahme-Worker holt die
            // Verdichtung nach, sobald er abgeschlossen ist.
            Err(ContextraError::Overloaded { .. }) => {
                self.erasure.deferred.lock().insert((self.tenant, self.col));
                self.erasure.wake.notify_one();
                Ok(false)
            }
            Err(e) => Err(e),
        }
    }

    async fn read_existing_manifest_at_seq_with_flag(
        &self,
        doc_key: &DocKey,
        seq: u64,
    ) -> Result<Option<(DocumentManifest, bool)>> {
        let m_key = manifest_key(self.tenant, self.col, doc_key);
        let Some(raw_manifest) = self
            .storage
            .get_at_seq_tracked(TxId::new(0), &m_key, seq)
            .await?
        else {
            return Ok(None);
        };
        let was_sealed = crate::sealed::is_sealed_manifest(&raw_manifest);
        let manifest = crate::sealed::decode_manifest(
            &self.storage,
            self.tenant,
            self.col,
            doc_key,
            raw_manifest,
        )
        .await?;
        Ok(Some((manifest, was_sealed)))
    }

    async fn read_existing_manifest_at_seq(
        &self,
        doc_key: &DocKey,
        seq: u64,
    ) -> Result<Option<DocumentManifest>> {
        Ok(self
            .read_existing_manifest_at_seq_with_flag(doc_key, seq)
            .await?
            .map(|(manifest, _)| manifest))
    }

    async fn read_existing_manifest_under_pin(
        &self,
        doc_key: &DocKey,
    ) -> Result<Option<DocumentManifest>> {
        let pin = self.storage.pin_current();
        self.read_existing_manifest_at_seq(doc_key, pin.seq_no())
            .await
    }

    pub(crate) async fn wait_visible(&self, target: CommitSeq) -> Result<()> {
        let mut rx = self.storage.watch_visible_seq();
        loop {
            if *rx.borrow() >= target {
                return Ok(());
            }
            rx.changed().await.map_err(|_| {
                ContextraError::Internal("storage visible_seq channel closed".into())
            })?;
        }
    }
}

/// `Conflict`, wenn Slots aus einer anderen als der aktuellen Generation stammen.
fn ensure_generation(wanted: GenerationId, current: GenerationId) -> Result<()> {
    if wanted == current {
        return Ok(());
    }
    Err(ContextraError::Conflict(
        format!(
            "Slots stammen aus Generation {}, aktuell ist {}",
            wanted.0, current.0
        )
        .into(),
    ))
}

/// Hex-Darstellung des Dokumentschlüssels für das Journal-Ziel: verlustfrei auch für
/// Schlüssel, die kein UTF-8 sind.
fn hex_key(doc_key: &DocKey) -> String {
    let mut out = String::with_capacity(doc_key.as_bytes().len() * 2);
    for b in doc_key.as_bytes() {
        for nibble in [b >> 4, b & 0x0f] {
            // `nibble < 16`, daher liefert `from_digit` immer ein Zeichen.
            out.push(char::from_digit(u32::from(nibble), 16).unwrap_or('0'));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::collections::BTreeMap;

    use contextra_store::record::{ManifestSource, RecordFlags};
    use contextra_store::LsmConfig;

    use super::*;
    use crate::apply::views::VectorState;
    use crate::{DocumentWrite, Engine, EngineConfig, ExpectedVersion, IngestChunk, SearchQuery};

    /// Die Suche (Rechenpool) stößt einen fälligen HNSW-Aufbau an;
    /// früher lief der Aufruf unter `rayon::join` ohne Handle und kehrte still zurück.
    #[tokio::test(flavor = "multi_thread")]
    async fn suche_stoesst_hnsw_aufbau_an() {
        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::open(EngineConfig::new(LsmConfig {
            path: dir.path().to_path_buf(),
            ..LsmConfig::default()
        }))
        .await
        .unwrap();
        let name = CollectionName::try_new("default".to_string()).unwrap();
        let col = engine
            .create_collection(TenantId::SYSTEM, name.clone(), 4, b"fp-v1")
            .await
            .unwrap();
        col.insert(DocumentWrite {
            collection: name,
            doc_key: DocKey::try_new(b"d".to_vec()).unwrap(),
            chunks: vec![IngestChunk {
                chunk_index: 0,
                section_id: "s".to_string(),
                text: "hallo".to_string(),
                vector: Some(vec![1.0, 0.0, 0.0, 0.0]),
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            }],
            source: ManifestSource {
                uri: "mem://d".to_string(),
                mime: "text/plain".to_string(),
                pages: 1,
            },
            acl_labels: Default::default(),
            expected_version: ExpectedVersion::Any,
            embedding_fingerprint: b"fp-v1".to_vec(),
            ingested_at_ms: 1_700_000_000_000,
        })
        .await
        .unwrap();

        let view = col.applier.view(col.tenant, col.col).unwrap();
        {
            let mut st = view.state.write();
            let mut vs = VectorState::with_thresholds(64, 16);
            for i in 0..128u32 {
                let x = i as f32;
                vs.put(ChunkSlot(i), &[1.0, x, 0.5, 0.25]).unwrap();
            }
            vs.publish();
            st.vectors = vs;
        }
        view.observe_slot(ChunkSlot(127));
        assert!(!col.vector_index_idle());

        // Jede Suche stößt neu an: Belegt ein Nachbartest den `L2`-Permit des prozessweiten
        // Pools, verfällt ein einzelner Anstoß folgenlos.
        // 1200 Versuche à 50 ms = 60 s (keine Wanduhr im Testcode, `Clock`-Regel).
        let mut versuche = 0;
        while !col.vector_index_idle() {
            versuche += 1;
            assert!(versuche <= 1200, "HNSW-Aufbau nicht angestoßen");
            let mut q = SearchQuery::new(TenantId::SYSTEM, 5);
            q.vector = Some(vec![1.0, 0.0, 0.0, 0.0]);
            col.search(q).await.unwrap();
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    #[tokio::test]
    async fn bulk_failure_keeps_error_class() {
        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::open(EngineConfig::new(LsmConfig {
            path: dir.path().to_path_buf(),
            ..LsmConfig::default()
        }))
        .await
        .unwrap();
        let name = CollectionName::try_new("default").unwrap();
        let col = engine
            .create_collection(TenantId::SYSTEM, name.clone(), 2, b"fp-v1")
            .await
            .unwrap();
        // Ungültige Vektordimension -> ContextraError::InvalidInput bleibt erhalten.
        let bad = DocumentWrite {
            collection: name,
            doc_key: DocKey::try_new(b"bad".to_vec()).unwrap(),
            chunks: vec![IngestChunk {
                chunk_index: 0,
                section_id: "s".to_string(),
                text: "text".to_string(),
                vector: Some(vec![1.0, 2.0, 3.0]),
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            }],
            source: ManifestSource {
                uri: "mem://bad".to_string(),
                mime: "text/plain".to_string(),
                pages: 1,
            },
            acl_labels: BTreeSet::new(),
            expected_version: ExpectedVersion::Any,
            embedding_fingerprint: b"fp-v1".to_vec(),
            ingested_at_ms: 0,
        };
        let outcome = col.bulk_upsert(vec![bad]).await;
        assert_eq!(outcome.failed.len(), 1);
        assert_eq!(
            outcome.failed[0].1.class(),
            contextra_types::ErrorClass::Input
        );
    }

    #[tokio::test]
    async fn compaction_triggers_at_retired_ratio() {
        let dir = tempfile::tempdir().unwrap();
        let mut cfg = EngineConfig::new(LsmConfig {
            path: dir.path().to_path_buf(),
            ..LsmConfig::default()
        });
        cfg.erasure.compact_retired_ratio = 0.5;
        let engine = Engine::open(cfg).await.unwrap();
        let name = CollectionName::try_new("default").unwrap();
        let col = engine
            .create_collection(TenantId::SYSTEM, name.clone(), 0, &[])
            .await
            .unwrap();

        for i in 0..4 {
            col.insert(DocumentWrite {
                collection: name.clone(),
                doc_key: DocKey::try_new(format!("d{i}").into_bytes()).unwrap(),
                chunks: vec![IngestChunk {
                    chunk_index: 0,
                    section_id: "s".to_string(),
                    text: format!("inhalt {i}"),
                    vector: None,
                    metadata: BTreeMap::new(),
                    flags: RecordFlags::new(false, 0),
                }],
                source: ManifestSource {
                    uri: format!("mem://d{i}"),
                    mime: "text/plain".to_string(),
                    pages: 1,
                },
                acl_labels: BTreeSet::new(),
                expected_version: ExpectedVersion::Absent,
                embedding_fingerprint: Vec::new(),
                ingested_at_ms: 0,
            })
            .await
            .unwrap();
        }
        assert!(!col.compaction_due());
        assert!(!col.compact_if_due().await.unwrap());

        for i in 0..2 {
            let k = DocKey::try_new(format!("d{i}").into_bytes()).unwrap();
            col.delete(&k, ExpectedVersion::Any).await.unwrap();
        }
        assert!(col.retired_ratio() >= 0.5);
        assert!(col.compaction_due());
        assert!(col.compact_if_due().await.unwrap());
        assert!(!col.compaction_due());
    }

    #[tokio::test]
    async fn compact_now_verdichtet_trotz_unterschrittener_schwelle() {
        let dir = tempfile::tempdir().unwrap();
        let mut cfg = EngineConfig::new(LsmConfig {
            path: dir.path().to_path_buf(),
            ..LsmConfig::default()
        });
        cfg.erasure.compact_retired_ratio = 0.9;
        let engine = Engine::open(cfg).await.unwrap();
        let name = CollectionName::try_new("default").unwrap();
        let col = engine
            .create_collection(TenantId::SYSTEM, name.clone(), 0, &[])
            .await
            .unwrap();
        for i in 0..4 {
            col.insert(DocumentWrite {
                collection: name.clone(),
                doc_key: DocKey::try_new(format!("d{i}").into_bytes()).unwrap(),
                chunks: vec![IngestChunk {
                    chunk_index: 0,
                    section_id: "s".to_string(),
                    text: format!("inhalt {i}"),
                    vector: None,
                    metadata: BTreeMap::new(),
                    flags: RecordFlags::new(false, 0),
                }],
                source: ManifestSource {
                    uri: format!("mem://d{i}"),
                    mime: "text/plain".to_string(),
                    pages: 1,
                },
                acl_labels: BTreeSet::new(),
                expected_version: ExpectedVersion::Absent,
                embedding_fingerprint: Vec::new(),
                ingested_at_ms: 0,
            })
            .await
            .unwrap();
        }
        assert!(!col.compaction_due());
        assert!(!col.compact_if_due().await.unwrap());
        assert!(col.compact_now().await.unwrap());
    }
}

/// Haltepunkt zwischen Pin und Sicht für deterministische Nebenläufigkeitstests (B-712).
#[cfg(test)]
pub(crate) mod pin_view_hook {
    use std::cell::RefCell;

    type Hook = Box<dyn FnOnce()>;

    thread_local! {
        static HOOK: RefCell<Option<Hook>> = const { RefCell::new(None) };
    }

    pub(crate) fn set(f: impl FnOnce() + 'static) {
        HOOK.with(|h| *h.borrow_mut() = Some(Box::new(f)));
    }

    pub(crate) fn fire() {
        let f = HOOK.with(|h| h.borrow_mut().take());
        if let Some(f) = f {
            f();
        }
    }
}

/// Zählt die Retries beim letzten `acquire_consistent_snapshot` auf diesem Thread (`B-714`).
#[cfg(test)]
pub(crate) mod snapshot_retry_hook {
    use std::cell::Cell;

    thread_local! {
        static LAST_RETRIES: Cell<usize> = const { Cell::new(0) };
    }

    pub(crate) fn record(retries: usize) {
        LAST_RETRIES.with(|c| c.set(retries));
    }

    pub(crate) fn last() -> usize {
        LAST_RETRIES.with(Cell::get)
    }
}
