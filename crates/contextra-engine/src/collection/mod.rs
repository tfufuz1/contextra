//! # Modul: collection
//!
//! **Zweck:** `CollectionHandle` — typsicherer Zugriff auf eine einzelne Collection
//! über den neuen Schreibpfad (`commit/`), den `EngineApplier` (`apply/`), den
//! Lesepfad (`search/`) und den Kontext-Packer (`packer/`).

use std::sync::Arc;

use contextra_crypto::InstallKey;
use contextra_ports::CommitRequest;
use contextra_store::record::{manifest_key, record_key, ChunkRecord, DocumentManifest};
use contextra_store::LsmStorage;
use contextra_types::{
    CatalogColId, ChunkSlot, CollectionName, CommitSeq, ContextraError, DocKey, GenerationId,
    Result, TenantId, TxId, MAX_SEARCH_K,
};

use crate::apply::EngineApplier;
use crate::commit::prepare::{prepare_delete, prepare_write};
use crate::commit::{map_commit_outcome, DocumentWrite, ExpectedVersion, WriteOutcome};
use crate::erasure::{EraseOutcome, EraseStage, EraseTarget, ErasureGate};
use crate::packer::{pack_recall, PackCandidate, RecallContext, RecallOptions};
use crate::search::{
    fuse_weighted, hydrate_once, run_signals_parallel, DegradePolicy, HydratedHit, Principal,
    QueryScope, ScopeOpts, WeightedSignal, DEFAULT_TEXT_WEIGHT, DEFAULT_VECTOR_WEIGHT,
};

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
        }
    }
}

/// Ergebnis einer Hybrid-Suche.
#[derive(Debug, Clone)]
pub struct SearchResponse {
    pub seq: CommitSeq,
    pub hits: Vec<HydratedHit>,
    pub degraded: bool,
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
    pub visible_slots: Vec<ChunkSlot>,
    pub total_slots: usize,
}

/// Ergebnis eines Bulk-Upserts (`AP-11`).
#[derive(Debug, Clone, Default)]
pub struct BulkOutcome {
    pub committed: usize,
    pub unchanged: usize,
    pub failed: Vec<(DocKey, String)>,
}

/// Handle für alle Fachoperationen auf einer Collection.
#[derive(Clone)]
pub struct CollectionHandle {
    pub(crate) tenant: TenantId,
    pub(crate) col: CatalogColId,
    pub(crate) name: CollectionName,
    pub(crate) expected_dim: u32,
    pub(crate) storage: Arc<LsmStorage>,
    pub(crate) applier: Arc<EngineApplier>,
    pub(crate) erasure_gate: Arc<ErasureGate>,
    pub(crate) install_key: Arc<InstallKey>,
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

    /// Fügt ein neues Dokument ein (`ExpectedVersion::Absent`, genau ein `submit_commit`).
    pub async fn insert(&self, mut write: DocumentWrite) -> Result<WriteOutcome> {
        write.expected_version = ExpectedVersion::Absent;
        self.upsert(write).await
    }

    /// Fügt ein Dokument ein oder aktualisiert es über `UpsertPlan` (`D-88`, genau ein `submit_commit`).
    pub async fn upsert(&self, write: DocumentWrite) -> Result<WriteOutcome> {
        let existing_manifest = self
            .read_existing_manifest_under_pin(&write.doc_key)
            .await?;
        let existing_version = existing_manifest.as_ref().map(|m| m.version);

        let prepared = prepare_write(
            self.tenant,
            self.col,
            self.expected_dim,
            &write,
            existing_manifest.as_ref(),
        )?;

        let Some(prepared) = prepared else {
            return Ok(WriteOutcome::Unchanged {
                version: existing_version.unwrap_or(0),
            });
        };

        let outcome = self.storage.submit_commit(prepared.request).await;
        let write_outcome = map_commit_outcome(outcome, prepared.next_version)?;

        if let WriteOutcome::Committed { seq, .. } = write_outcome {
            self.wait_visible(seq).await?;
        }

        Ok(write_outcome)
    }

    /// Löscht ein Dokument atomar: `Retire` je `chunk_slot` + `DeleteManifest{expected_version}`.
    pub async fn delete(
        &self,
        doc_key: &DocKey,
        expected_version: ExpectedVersion,
    ) -> Result<CommitSeq> {
        let existing_manifest = self.read_existing_manifest_under_pin(doc_key).await?;
        let Some(manifest) = existing_manifest else {
            return Err(ContextraError::NotFound(
                format!("document not found: {doc_key:?}").into(),
            ));
        };
        if let ExpectedVersion::Exactly(v) = expected_version {
            if manifest.version != v {
                return Err(ContextraError::Conflict(format!("{doc_key:?}").into()));
            }
        }

        let request = prepare_delete(self.tenant, self.col, doc_key.clone(), &manifest);
        let outcome = self.storage.submit_commit(request).await;
        let write_outcome = map_commit_outcome(outcome, manifest.version.saturating_add(1))?;
        let seq = match write_outcome {
            WriteOutcome::Committed { seq, .. } => seq,
            WriteOutcome::Unchanged { .. } => CommitSeq::from_wire(0),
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
        let scope = self.build_scope(principal, None, opts)?;
        scope.check_not_expired()?;

        // Manifest am Snapshot des Scopes lesen, nicht aus der Sicht: Die Sicht trägt evtl.
        // schon das Manifest eines späteren Commits, dessen neue Slots unter `scope.seq`
        // noch unsichtbar sind; `get` meldete dann während eines `upsert` `NotFound`.
        let m_key = manifest_key(self.tenant, self.col, doc_key);
        let Some(raw_manifest) = self
            .storage
            .get_at_seq_tracked(TxId::new(0), &m_key, scope.seq.as_u64())
            .await?
        else {
            return Err(ContextraError::NotFound(format!("{doc_key:?}").into()));
        };
        let manifest = DocumentManifest::decode(&raw_manifest)?;

        if !principal.allows(&manifest.acl_labels) {
            return Err(ContextraError::NotFound(format!("{doc_key:?}").into()));
        }

        let visible_slots: Vec<ChunkSlot> = manifest
            .chunk_slots
            .iter()
            .copied()
            .filter(|&s| scope.contains_slot(s))
            .collect();
        if visible_slots.is_empty() && !manifest.chunk_slots.is_empty() {
            return Err(ContextraError::NotFound(format!("{doc_key:?}").into()));
        }

        let mut chunks = Vec::with_capacity(visible_slots.len());
        for slot in visible_slots {
            let key = record_key(self.tenant, self.col, scope.view.gen, slot);
            if let Some(bytes) = self
                .storage
                .get_at_seq_tracked(TxId::new(0), &key, scope.seq.as_u64())
                .await?
            {
                chunks.push(ChunkRecord::decode(&bytes)?);
            }
        }

        Ok(LoadedDocument {
            doc_key: doc_key.clone(),
            version: manifest.version,
            chunks,
            manifest,
        })
    }

    /// Erklärt die Sichtbarkeit eines Dokuments im aktuellen `QueryScope`.
    /// Unsichtbare Dokumente liefern `NotFound` (`W-121`).
    pub fn explain(
        &self,
        doc_key: &DocKey,
        principal: &Principal,
        opts: ScopeOpts,
    ) -> Result<ExplainResponse> {
        let scope = self.build_scope(principal, None, opts)?;
        scope.check_not_expired()?;

        let manifest = {
            let state = scope.view.state.read();
            state.manifests.get(doc_key).cloned()
        };
        let Some(manifest) = manifest else {
            return Err(ContextraError::NotFound(format!("{doc_key:?}").into()));
        };
        if !principal.allows(&manifest.acl_labels) {
            return Err(ContextraError::NotFound(format!("{doc_key:?}").into()));
        }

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
            total_slots: manifest.chunk_slots.len(),
            visible_slots,
        })
    }

    /// Führt die Hybrid-Suche über genau einen `QueryScope` aus:
    /// Pin → Scope → `rayon::join(Vector, Text)` → `fuse_weighted` → 1× `hydrate_once`.
    pub async fn search(&self, query: SearchQuery) -> Result<SearchResponse> {
        self.validate_query(&query)?;
        let scope = self.build_scope(&query.principal, None, query.scope_opts)?;
        // k ≤ MAX_SEARCH_K, daher kein Überlauf; saturating nur als zweite Linie.
        let candidate_k = query.k.saturating_mul(4).max(50);

        let (scope, fused, degraded) = tokio::task::spawn_blocking(move || -> Result<_> {
            scope.check_not_expired()?;
            let (vec_out, text_out) = run_signals_parallel(
                &scope,
                query.vector.as_deref(),
                query.text.as_deref(),
                candidate_k,
            );

            let degraded = vec_out.degraded || text_out.degraded;
            match query.degrade_policy {
                DegradePolicy::BestEffortDegrade => {}
                DegradePolicy::FailFast if degraded => {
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

            let fused = fuse_weighted(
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
            );

            Ok((scope, fused, degraded))
        })
        .await
        .map_err(|e| {
            ContextraError::Internal(format!("search worker join failed: {e}").into())
        })??;

        let seq = scope.seq();
        let hits = hydrate_once(&self.storage, &scope, &fused).await?;
        Ok(SearchResponse {
            seq,
            hits,
            degraded,
        })
    }

    /// Kontext-Packer `recall`: ruft `candidate_k` Treffer über `search` ab und packt sie
    /// deterministisch mit `pack_recall` (`SPEC §8.6`, `D-123`).
    pub async fn recall(
        &self,
        mut query: SearchQuery,
        opts: RecallOptions,
    ) -> Result<RecallContext> {
        query.k = opts.candidate_k;
        let response = self.search(query).await?;
        let candidates: Vec<PackCandidate> = response
            .hits
            .into_iter()
            .map(|h| PackCandidate {
                doc_key: h.doc_key,
                chunk_index: h.chunk_index,
                text: h.text,
                source: String::new(),
                page: None,
                heading_path: vec![h.section_id],
                score: h.score,
                taint: h.taint,
            })
            .collect();
        pack_recall(&candidates, &opts, &self.install_key, response.degraded)
    }

    /// Engine-seitige Löschkette (`AP-13`):
    /// 1. G1-Gate sofort sperren (unsichtbar auch für ältere Snapshots).
    /// 2. Bei `EraseTarget::Document` über `delete` im Store retiren.
    pub async fn erase(&self, target: EraseTarget) -> Result<EraseOutcome> {
        match target {
            EraseTarget::Document { doc_key } => {
                let existing_manifest = self.read_existing_manifest_under_pin(&doc_key).await?;
                let Some(manifest) = existing_manifest else {
                    return Err(ContextraError::NotFound(format!("{doc_key:?}").into()));
                };
                let slots = manifest.chunk_slots.clone();
                // G1-Gate sofort sperren.
                self.erasure_gate.block_slots(self.tenant, self.col, &slots);

                // Retire + DeleteManifest committen.
                let request = prepare_delete(self.tenant, self.col, doc_key, &manifest);
                let outcome = self.storage.submit_commit(request).await;
                let write_outcome =
                    map_commit_outcome(outcome, manifest.version.saturating_add(1))?;
                if let WriteOutcome::Committed { seq, .. } = write_outcome {
                    self.wait_visible(seq).await?;
                }

                Ok(EraseOutcome {
                    stage: EraseStage::Retired,
                    affected_slots: slots.len(),
                })
            }
            // EN-1: Ohne Anbindung an den Löschkern des Stores wäre die Sperre nur im RAM
            // und nach einem Neustart verloren. Lieber ablehnen als `Gated` zusagen.
            EraseTarget::Slots { .. } => Err(ContextraError::capability_unsupported(
                "erase.slots",
                "Slot-Löschung ist erst mit dem Löschkern des Stores dauerhaft (EN-1)",
            )),
        }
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
                Err(e) => outcome.failed.push((key, e.to_string())),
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

    /// Prüft `k` und die Anfragedimension vor jeder Arbeit (`EN-4`, `EN-6`, `I-ENG-11`).
    fn validate_query(&self, query: &SearchQuery) -> Result<()> {
        if query.k == 0 || query.k > MAX_SEARCH_K {
            return Err(ContextraError::InvalidInput(
                format!("k={} außerhalb 1..={MAX_SEARCH_K}", query.k).into(),
            ));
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
    pub(crate) fn build_scope(
        &self,
        principal: &Principal,
        filter_allowed: Option<&roaring::RoaringBitmap>,
        opts: ScopeOpts,
    ) -> Result<QueryScope> {
        // I-ENG-9: Der Handle besitzt den Mandanten; ein fremder Principal sieht nichts
        // und erfährt auch nicht, ob die Collection existiert (`EN-2`).
        if principal.tenant != self.tenant {
            return Err(ContextraError::NotFound("collection".into()));
        }
        let pin = self.storage.pin_current();
        let view = self.applier.view(self.tenant, self.col).unwrap_or_else(|| {
            self.applier
                .get_or_create_view(self.tenant, self.col, GenerationId(0))
        });
        QueryScope::build(
            pin,
            view,
            filter_allowed,
            principal,
            &self.erasure_gate,
            opts,
        )
    }

    async fn read_existing_manifest_under_pin(
        &self,
        doc_key: &DocKey,
    ) -> Result<Option<DocumentManifest>> {
        let pin = self.storage.pin_current();
        let seq = pin.seq_no();
        let m_key = manifest_key(self.tenant, self.col, doc_key);
        let Some(raw_manifest) = self
            .storage
            .get_at_seq_tracked(TxId::new(0), &m_key, seq)
            .await?
        else {
            return Ok(None);
        };
        let manifest = DocumentManifest::decode(&raw_manifest)?;
        Ok(Some(manifest))
    }

    async fn wait_visible(&self, target: CommitSeq) -> Result<()> {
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
