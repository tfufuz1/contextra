//! # Generationswechsel einer Collection (WPS-10, SPEC §5.4)
//!
//! [`LsmStorage::compact_collection`] verdichtet den `ChunkSlot`-Raum einer Collection in zwei
//! Phasen, ohne das Store-Format zu ändern:
//!
//! - **Phase A:** Die von Manifesten referenzierten Datensätze werden am Snapshot `P` gelesen
//!   und dicht nummeriert unter Schlüsseln der Generation `g + 1` in eine SST geschrieben
//!   (mit `fsync`). Danach nimmt das `MANIFEST` sie auf.
//! - **Phase B:** Ein einziger `CompactCutover`-Frame schreibt die umgeschlüsselten Manifeste
//!   und den Generationsschlüssel. Der Aktor lässt ihn nur zu, wenn sich die Collection seit
//!   dem Stand von Phase A nicht geändert hat und kein Erasure-Auftrag sie berührt.
//!
//! **Absturzverhalten:** Vor dem Frame ist die Stage-SST eine Waise (Generation über der des
//! Katalogs); das Öffnen trägt sie aus und löscht sie. Ist der Frame dauerhaft, stellt das
//! Replay `g + 1` aus Frame und Stage-SST her.
//!
//! **Sperren:** Der ganze Ablauf hält `flush_mutex` (Rang 100). Das serialisiert ihn mit dem
//! Flush und mit dem WAL-Schnitt des Löschkerns: Ein Purge meldet erst fertig, wenn die Stage
//! entschieden ist. Die SST-Compaction nimmt die Stage-SST bis dahin nicht als Eingabe.

use super::super::engine::LsmStorage;
use crate::erasure::purge_lsm::{commit_swap, StoreDeps};
use crate::lsm::catalog_state::CatalogState;
use crate::manifest::ManifestEdit;
use crate::record::{
    decode_manifest_key, decode_record_key, decode_vector_key, manifest_prefix, record_key,
    record_prefix, vector_key, DocumentManifest, SealedDocumentManifest, SEALED_MANIFEST_VERSION,
};
use crate::sstable::{SstableBuilder, SstableReader};
use bytes::Bytes;
use contextra_ports::gate::{RangeGate, ReadGate};
use contextra_ports::{CommitOutcome, CommitRequest, StorageEngine};
use contextra_types::{
    CatalogColId, ChunkSlot, CommitSeq, ContextraError, DocKey, GenerationId, Result, TenantId,
    TOMBSTONE_BIT,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

/// Seq aller Einträge einer Stage-SST. Die Recovery überspringt WAL-Frames bis zur höchsten
/// SST-Seq (ST-01); eine Stage mit `P` ließe nicht geflushte Commits bis `P` aus. `0` ist
/// sicher: `g + 1`-Schlüssel sind erst über die Manifeste des Cutover-Frames erreichbar und
/// existieren vorher nicht (geprüft in Phase A).
const STAGE_SEQ: u64 = 0;

/// Pfade gestageter SSTs, über deren Cutover noch nicht entschieden ist.
pub(crate) type StagedSsts = parking_lot::Mutex<BTreeSet<PathBuf>>;

/// Ergebnis von [`LsmStorage::compact_collection`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompactCollectionReport {
    /// Neue aktive Generation.
    pub new_gen: GenerationId,
    /// Übernommene Datensätze; zugleich erster freier Slot der neuen Generation.
    pub records: u32,
    /// Umgeschriebene Dokument-Manifeste.
    pub manifests: usize,
    /// Seq des `CompactCutover`-Frames.
    pub cutover_seq: CommitSeq,
}

/// Ergebnis von Phase A ohne Plattenwirkung außer der noch offenen SST.
struct StagePlan {
    new_gen: GenerationId,
    records: u32,
    manifests: Vec<(DocKey, Option<u64>, Bytes)>,
    sst: Option<(PathBuf, SstableBuilder)>,
    expected_mutation: CommitSeq,
}

impl LsmStorage {
    /// Verdichtet die Datensätze einer Collection in die nächste Generation (WPS-10).
    ///
    /// Nur Datensätze, die ein Manifest referenziert, wandern mit; retirete und nicht
    /// referenzierte Chunks entfallen. Die alte Generation bleibt physisch liegen (SB-24).
    ///
    /// # Errors
    /// `Conflict`, wenn sich die Collection während Phase A ändert; `Overloaded` (wiederholbar),
    /// solange ein Erasure-Auftrag sie berührt; `NotFound` ohne Collection; `Serialization` bei einem
    /// unlesbaren Manifest; `Internal`, wenn ein Manifest auf einen fehlenden Datensatz zeigt.
    pub async fn compact_collection(
        &self,
        tenant: TenantId,
        col: CatalogColId,
    ) -> Result<CompactCollectionReport> {
        self.ensure_open()?;
        crate::lsm::lock_order::operation(async move {
            let deps = self.flush_ctx.deps.clone();
            let flush_lock = deps.flush_mutex.lock_owned().await;
            let plan = self.stage_collection(&deps, tenant, col).await?;
            let job = CutoverJob {
                deps: deps.clone(),
                pending: Arc::clone(self.erasure.pending_ref()),
                staged: Arc::clone(&deps.staged_ssts),
                tenant,
                col,
            };
            // Ab `finish()` ändern Platte, Manifest und Reader-Liste gemeinsam; der Rest läuft
            // auch dann zu Ende, wenn der Aufrufer verworfen wird (WP-T2).
            deps.spawner
                .run_to_completion(async move {
                    let res = job.run(plan).await;
                    drop(flush_lock);
                    res
                })
                .await
                .map_err(|e| ContextraError::Internal(format!("cutover task failed: {e}").into()))?
        })
        .await
    }

    /// Phase A: Stand holen, Datensätze am Snapshot lesen und in die offene SST schreiben.
    async fn stage_collection(
        &self,
        deps: &StoreDeps,
        tenant: TenantId,
        col: CatalogColId,
    ) -> Result<StagePlan> {
        // Nach der Antwort gilt `visible >= last_mutation`; der Snapshot sieht also jede
        // Mutation, auf die sich der Cutover beruft.
        let info = deps.pipeline.stage_info(tenant, col).await?;
        let new_gen = info
            .generation
            .as_u64()
            .checked_add(1)
            .map(GenerationId)
            .ok_or_else(|| ContextraError::limit_exceeded(usize::MAX, "generation"))?;
        let guard = deps.pipeline.pin_current();
        let snapshot_seq = guard.seq_no();
        ensure_not_erasing(self.erasure.gate_ref(), tenant, col)?;

        let strict_sealed = self.is_sealed_since_genesis();
        enum StageManifest {
            Plain(DocumentManifest),
            Sealed(SealedDocumentManifest),
        }
        impl StageManifest {
            fn decode(bytes: &[u8], strict_sealed: bool) -> Result<Self> {
                if bytes.first() == Some(&SEALED_MANIFEST_VERSION) {
                    Ok(Self::Sealed(SealedDocumentManifest::decode(bytes)?))
                } else if strict_sealed {
                    Err(contextra_crypto::CryptoError::IntegrityViolation.into())
                } else {
                    Ok(Self::Plain(DocumentManifest::decode(bytes)?))
                }
            }
            fn gen(&self) -> GenerationId {
                match self {
                    Self::Plain(m) => m.gen,
                    Self::Sealed(m) => m.gen,
                }
            }
            fn chunk_slots(&self) -> &[ChunkSlot] {
                match self {
                    Self::Plain(m) => &m.chunk_slots,
                    Self::Sealed(m) => &m.chunk_slots,
                }
            }
            fn rewrite(
                self,
                new_gen: GenerationId,
                new_version: u64,
                moves: &BTreeMap<(GenerationId, ChunkSlot), ChunkSlot>,
            ) -> Result<Vec<u8>> {
                match self {
                    Self::Plain(mut manifest) => {
                        let old_gen = manifest.gen;
                        manifest.chunk_slots = manifest
                            .chunk_slots
                            .iter()
                            .map(|s| moves.get(&(old_gen, *s)).copied().unwrap_or(*s))
                            .collect();
                        manifest.gen = new_gen;
                        manifest.version = new_version;
                        manifest.encode()
                    }
                    Self::Sealed(mut manifest) => {
                        let old_gen = manifest.gen;
                        manifest.chunk_slots = manifest
                            .chunk_slots
                            .iter()
                            .map(|s| moves.get(&(old_gen, *s)).copied().unwrap_or(*s))
                            .collect();
                        manifest.gen = new_gen;
                        manifest.version = new_version;
                        // `sealed_source` bleibt bytegleich erhalten (`D-229`).
                        manifest.encode()
                    }
                }
            }
        }

        let expected: BTreeMap<DocKey, u64> = info.docs.into_iter().collect();
        let mut docs = Vec::with_capacity(expected.len());
        for (key, value) in self
            .scan_prefix_at(&manifest_prefix(tenant, col), snapshot_seq)
            .await?
        {
            let Some((_, _, doc_key)) = decode_manifest_key(&key) else {
                continue;
            };
            let version = expected
                .get(&doc_key)
                .copied()
                .ok_or_else(|| stale(tenant, col))?;
            docs.push((
                doc_key,
                version,
                StageManifest::decode(&value, strict_sealed)?,
            ));
        }
        if docs.len() != expected.len() {
            return Err(stale(tenant, col));
        }
        // Reste einer abgewiesenen Stage (bis zum nächsten Öffnen) trügen dieselbe Seq.
        if !self
            .scan_prefix_at(&record_prefix(tenant, col, new_gen), snapshot_seq)
            .await?
            .is_empty()
        {
            return Err(ContextraError::Conflict(
                format!(
                    "t:{}:c:{} holds records of generation {new_gen}; reopen the store",
                    tenant.as_u64(),
                    col.as_u32()
                )
                .into(),
            ));
        }

        // Dicht und in alter Reihenfolge nummerieren; geteilte Slots wandern einmal.
        let mut moves: BTreeMap<(GenerationId, ChunkSlot), ChunkSlot> = docs
            .iter()
            .flat_map(|(_, _, m)| {
                let gen = m.gen();
                m.chunk_slots()
                    .iter()
                    .map(move |s| ((gen, *s), ChunkSlot(0)))
            })
            .collect();
        let records = u32::try_from(moves.len())
            .map_err(|_| ContextraError::limit_exceeded(u32::MAX as usize, "ChunkSlot"))?;
        for (new_slot, target) in (0u32..).zip(moves.values_mut()) {
            *target = ChunkSlot(new_slot);
        }

        let sst = if moves.is_empty() {
            None
        } else {
            let path = deps.manifest.allocate_sst().await?;
            let mut builder = SstableBuilder::create_with_vfs(
                &path,
                deps.key_manager.clone(),
                Arc::clone(deps.io.vfs()),
            )
            .await?
            .with_max_seq_override(STAGE_SEQ);
            for (&(gen, old), &new) in &moves {
                let value = self
                    .get_at_seq(&record_key(tenant, col, gen, old), snapshot_seq)
                    .await?
                    .ok_or_else(|| {
                        ContextraError::Internal(
                            format!(
                                "manifest of t:{}:c:{} references missing record g:{gen} slot {}",
                                tenant.as_u64(),
                                col.as_u32(),
                                old.0
                            )
                            .into(),
                        )
                    })?;
                if strict_sealed && value.first() != Some(&crate::record::SEALED_VALUE_VERSION) {
                    return Err(contextra_crypto::CryptoError::IntegrityViolation.into());
                }
                builder
                    .add(
                        &record_key(tenant, col, new_gen, new),
                        &value,
                        STAGE_SEQ,
                        STAGE_SEQ,
                    )
                    .await?;
            }
            // Eigener Durchgang: Alle `:v:`-Schlüssel sortieren hinter allen `:r:`-Schlüsseln.
            for (&(gen, old), &new) in &moves {
                let key = vector_key(tenant, col, gen, old);
                // Ein Datensatz ohne Vektor ist zulässig.
                if let Some(value) = self.get_at_seq(&key, snapshot_seq).await? {
                    if strict_sealed && value.first() != Some(&crate::record::SEALED_VALUE_VERSION)
                    {
                        return Err(contextra_crypto::CryptoError::IntegrityViolation.into());
                    }
                    let key = vector_key(tenant, col, new_gen, new);
                    builder.add(&key, &value, STAGE_SEQ, STAGE_SEQ).await?;
                }
            }
            Some((path, builder))
        };

        let manifests = docs
            .into_iter()
            .map(|(doc_key, version, manifest)| {
                // Das Umschreiben zählt als Änderung: Wer Slot-Nummern der alten Generation
                // gelesen hat, verliert die FCW-Bedingung (`EX-05`, `EX-25`).
                let encoded = manifest.rewrite(new_gen, version.saturating_add(1), &moves)?;
                Ok((doc_key, Some(version), Bytes::from(encoded)))
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(StagePlan {
            new_gen,
            records,
            manifests,
            sst,
            expected_mutation: info.last_mutation,
        })
    }
}

/// Frühester sinnvoller neuer Versuch, solange ein Löschauftrag die Collection berührt.
const ERASING_RETRY_AFTER_MS: u32 = 250;

/// Stellt zurück, solange ein Erasure-Auftrag die Collection berührt: Eine Stage könnte sonst
/// Kopien zu löschender Datensätze unter neuen Schlüsseln enthalten.
fn ensure_not_erasing(
    gate: &crate::erasure::gate::StoreGate,
    tenant: TenantId,
    col: CatalogColId,
) -> Result<()> {
    if gate.is_fail_closed() {
        // Kein laufender Auftrag, sondern ein unlesbares Journal: Wiederholen hilft nicht.
        return Err(ContextraError::Storage("erasure journal unreadable".into()));
    }
    match gate.check_prefix(&crate::lsm::actor::col_prefix(tenant, col)) {
        RangeGate::EntirelyOpen => Ok(()),
        _ => Err(ContextraError::Overloaded {
            retry_after_ms: ERASING_RETRY_AFTER_MS,
        }),
    }
}

/// `true` für eine Stage-SST ohne dauerhaften Cutover: Alle Schlüssel sind Datensätze oder
/// Vektoren einer Collection-Generation über der aktiven. Solche Schlüssel entstehen nur in Phase A, nie
/// über das WAL.
pub(crate) fn is_orphan_stage(sst: &SstableReader, catalog: &CatalogState) -> bool {
    let slot_key = |key: &[u8]| decode_record_key(key).or_else(|| decode_vector_key(key));
    let (Some((t, c, g, _)), Some(last)) = (slot_key(sst.first_key()), slot_key(sst.last_key()))
    else {
        return false;
    };
    // Erster und letzter Schlüssel mit gleichem Präfix: Alle dazwischen teilen es.
    (last.0, last.1, last.2) == (t, c, g)
        && catalog
            .col(t, c)
            .is_some_and(|meta| g.as_u64() > meta.generation.as_u64())
}

fn stale(tenant: TenantId, col: CatalogColId) -> ContextraError {
    ContextraError::Conflict(
        format!(
            "collection t:{}:c:{} changed during compaction",
            tenant.as_u64(),
            col.as_u32()
        )
        .into(),
    )
}

/// Phase B mit Abschluss der Stage; läuft abbruchsicher im Store-Spawner.
struct CutoverJob {
    deps: StoreDeps,
    pending: Arc<crate::erasure::pending::PendingDelete>,
    staged: Arc<StagedSsts>,
    tenant: TenantId,
    col: CatalogColId,
}

impl CutoverJob {
    async fn run(self, plan: StagePlan) -> Result<CompactCollectionReport> {
        let reader = match plan.sst {
            Some((path, builder)) => Some(self.register(path, builder).await?),
            None => None,
        };
        let manifests = plan.manifests.len();
        let outcome = self
            .deps
            .pipeline
            .submit(CommitRequest::CompactCutover {
                tenant: self.tenant,
                col: self.col,
                new_gen: plan.new_gen,
                new_next_slot: plan.records,
                rewritten_manifests: plan.manifests,
                expected_mutation: plan.expected_mutation,
            })
            .await;
        match outcome {
            CommitOutcome::Committed(receipt) => {
                if let Some(reader) = &reader {
                    self.staged.lock().remove(reader.file_path());
                }
                Ok(CompactCollectionReport {
                    new_gen: plan.new_gen,
                    records: plan.records,
                    manifests,
                    cutover_seq: receipt.seq,
                })
            }
            CommitOutcome::Rejected(err) => {
                if let Some(reader) = reader {
                    let path = reader.file_path().to_path_buf();
                    // `false`: Die Erase-Compaction hat die Stage schon umgeschrieben; der
                    // Rest ist eine Waise, die das nächste Öffnen austrägt.
                    commit_swap(self.deps.clone(), Arc::clone(&self.pending), reader, None)
                        .await
                        .map_err(|e| ContextraError::Storage(e.to_string().into()))?;
                    self.staged.lock().remove(&path);
                }
                // Der Aktor meldet einen seit Phase A begonnenen Löschauftrag als `Erased`.
                Err(match err {
                    ContextraError::Erased => ContextraError::Overloaded {
                        retry_after_ms: ERASING_RETRY_AFTER_MS,
                    },
                    other => other,
                })
            }
            // Store ist vergiftet; das Replay beim nächsten Öffnen entscheidet über die Stage.
            CommitOutcome::DurabilityOutcomeUnknown { reason } => {
                Err(ContextraError::DurabilityOutcomeUnknown { reason })
            }
        }
    }

    /// Schließt die Stage-SST ab und meldet sie an (Manifest `Add`, dann Reader-Liste).
    async fn register(&self, path: PathBuf, builder: SstableBuilder) -> Result<Arc<SstableReader>> {
        let deps = &self.deps;
        let (_metadata, witness) = builder.finish_durable().inspect_err(|err| {
            if crate::io_seam::is_replaced_sync_open(err) {
                deps.io.write_stats().record_replaced_sync_open();
            }
        })?;
        let reader = Arc::new(
            SstableReader::open_with_vfs(
                &path,
                Arc::clone(&deps.block_cache),
                deps.key_manager.clone(),
                Arc::clone(deps.io.vfs()),
            )
            .await?,
        );
        // Vor dem Einhängen vermerken: Keine Compaction-Runde darf sie als Eingabe sehen.
        self.staged.lock().insert(path.clone());
        let _catalog = deps.catalog_mutex.lock().await;
        let edit = ManifestEdit::default().add_sst(witness, 0);
        if let Err(e) = deps.manifest.publish(edit).await {
            // Nicht angemeldet: Die Datei entfernt spätestens das nächste Öffnen.
            self.staged.lock().remove(&path);
            return Err(e);
        }
        let mut ssts = deps.sstables.write().await;
        ssts.push(Arc::clone(&reader));
        ssts.sort_by_key(|s| s.metadata().max_seq & !TOMBSTONE_BIT);
        Ok(reader)
    }
}
