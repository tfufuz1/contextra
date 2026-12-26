//! `EngineApplier`: Engine-Implementierung von [`CommitApplier`] (`SPEC §6.5`, §5.2).
//!
//! Einziger Schreiber auf die abgeleiteten Engine-Sichten (`VisTable`, Vektor-/Text-Tail,
//! ACL-/Taint-Bitmaps, Manifest-Spiegel). Garantiert Replay-Idempotenz (`I-PORT-2`),
//! strenge Sequenzordnung und vollständige Panic-Freiheit.

#[cfg(test)]
mod cutover_tests;
pub(crate) mod metadata;
pub(crate) mod view_slot;
pub(crate) mod views;
pub(crate) mod vis_table;

use bytes::Bytes;
use contextra_ports::{ApplyInvariantViolation, CommitApplier, DurableBatch, FrozenViews, WalOp};
use contextra_store::record::{
    ChunkRecord, DocumentManifest, ManifestSource, SealedDocumentManifest,
};
use contextra_types::{
    CatalogColId, CommitSeq, ContextraError, DocKey, GenerationId, Result, TenantId,
};
use metadata::MetadataIndex;
use parking_lot::{Mutex, RwLock};
use roaring::RoaringBitmap;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use view_slot::{SyncArc, ViewSlotCell};
use views::{CollectionView, TextView};

type ViewSlotMap = BTreeMap<(TenantId, CatalogColId), SyncArc<ViewSlotCell<CollectionView>>>;

/// Engine-Applier, der alle dauerhaften WAL-Batches in die RAM-Sichten übernimmt.
pub struct EngineApplier {
    /// Katalog der Collection-Slots (Lock-Rang 1 vor `ViewSlotCell::inner`, `SPEC §4 R-5`).
    views: RwLock<ViewSlotMap>,
    /// Zuletzt angewendete Sequenz; Blattsperre, nie über einen anderen Aufruf gehalten.
    applied_seq: Mutex<CommitSeq>,
    /// Klartext noch nicht angewendeter versiegelter Datensätze, Schlüssel ist der versiegelte
    /// Wert: Der Applier entschlüsselt nicht selbst (ohne I/O, `D-229`). Blattsperre.
    sealed: Mutex<BTreeMap<Bytes, ChunkRecord>>,
    /// Klartext noch nicht angewendeter versiegelter Vektoren (`D-229`). Blattsperre.
    sealed_vectors: Mutex<BTreeMap<Bytes, Vec<f32>>>,
    /// Klartext-Quelle (`ManifestSource`) noch nicht angewendeter versiegelter Manifeste (`D-229`),
    /// geschlüsselt nach `SealedDocumentManifest::sealed_source`. Blattsperre.
    sealed_manifests: Mutex<BTreeMap<Bytes, ManifestSource>>,
    /// Strict-Mode (`INCOMPAT_SEALED_SINCE_GENESIS`, `AP3-8`): lehnt im Live-Pfad unversiegelte
    /// `PutRecord`/`PutVector`/`PutManifest` fail-closed ab.
    sealed_since_genesis: AtomicBool,
}

impl EngineApplier {
    /// Schaltet den Strict-Mode für `INCOMPAT_SEALED_SINCE_GENESIS` ein oder aus (`AP3-8`).
    pub(crate) fn set_sealed_since_genesis(&self, enabled: bool) {
        self.sealed_since_genesis.store(enabled, Ordering::Release);
    }
    /// Hinterlegt den Klartext eines versiegelten Datensatzes, **bevor** sein Commit eingereicht
    /// wird. Ohne ihn ist das Anwenden eine Invariantenverletzung.
    pub(crate) fn expect_sealed(&self, sealed: Bytes, record: ChunkRecord) {
        self.sealed.lock().insert(sealed, record);
    }

    /// Verwirft den Klartext eines sicher nicht festgeschriebenen Commits. Nach unbekanntem
    /// Ausgang nicht aufrufen: Der Commit kann noch angewendet werden.
    pub(crate) fn forget_sealed(&self, sealed: &[u8]) {
        self.sealed.lock().remove(sealed);
    }

    /// Hinterlegt die Klartext-Komponenten eines versiegelten Vektors vor `submit_commit` (`D-229`).
    pub(crate) fn expect_sealed_vector(&self, sealed: Bytes, values: Vec<f32>) {
        self.sealed_vectors.lock().insert(sealed, values);
    }

    /// Verwirft den Klartext eines versiegelten Vektors nach sicherer Ablehnung (`Rejected`).
    pub(crate) fn forget_sealed_vector(&self, sealed: &[u8]) {
        self.sealed_vectors.lock().remove(sealed);
    }

    /// Hinterlegt die Klartext-Quelle eines versiegelten Manifests vor `submit_commit` (`D-229`).
    pub(crate) fn expect_sealed_manifest(&self, sealed_source: Bytes, source: ManifestSource) {
        self.sealed_manifests.lock().insert(sealed_source, source);
    }

    /// Verwirft die Klartext-Quelle eines versiegelten Manifests nach sicherer Ablehnung (`Rejected`).
    pub(crate) fn forget_sealed_manifest(&self, sealed_source: &[u8]) {
        self.sealed_manifests.lock().remove(sealed_source);
    }

    /// Solange Inhalte ausstehen, darf kein Segment aus den Sichten entstehen: Es fehlten darin
    /// Texte, die beim nächsten Öffnen niemand nachbaut.
    fn ensure_content_complete(views: &[Arc<CollectionView>]) -> Result<()> {
        if views.iter().any(|view| view.state.read().content_pending) {
            return Err(ContextraError::Internal(
                "freeze: versiegelte Inhalte noch nicht nachgebaut".into(),
            ));
        }
        Ok(())
    }

    /// `Err`, solange `seq` noch nicht angewendet ist (Vertrag von `freeze_at`/`freeze_delta`).
    fn ensure_applied(&self, seq: CommitSeq) -> Result<()> {
        let applied = self.applied_seq().as_u64();
        if applied < seq.as_u64() {
            return Err(ContextraError::Internal(
                format!(
                    "freeze({}): Applier erst bei applied_seq={applied}",
                    seq.as_u64()
                )
                .into(),
            ));
        }
        Ok(())
    }

    pub fn new() -> Self {
        Self {
            views: RwLock::new(BTreeMap::new()),
            applied_seq: Mutex::new(CommitSeq::ZERO),
            sealed: Mutex::new(BTreeMap::new()),
            sealed_vectors: Mutex::new(BTreeMap::new()),
            sealed_manifests: Mutex::new(BTreeMap::new()),
            sealed_since_genesis: AtomicBool::new(false),
        }
    }

    /// Höchste vollständig angewendete Commit-Sequenz.
    pub fn applied_seq(&self) -> CommitSeq {
        *self.applied_seq.lock()
    }

    /// Liefert den [`ViewSlotCell`] einer Collection (kurzer Read-Lock).
    pub(crate) fn view_slot(
        &self,
        tenant: TenantId,
        col: CatalogColId,
    ) -> Option<SyncArc<ViewSlotCell<CollectionView>>> {
        self.views.read().get(&(tenant, col)).map(SyncArc::clone)
    }

    /// Alle Collections mit Sicht.
    pub(crate) fn collection_ids(&self) -> Vec<(TenantId, CatalogColId)> {
        self.views.read().keys().copied().collect()
    }

    /// Liefert die aktuelle [`CollectionView`] einer Collection (kurzer Read-Lock).
    pub(crate) fn view(&self, tenant: TenantId, col: CatalogColId) -> Option<Arc<CollectionView>> {
        self.view_slot(tenant, col).map(|slot| slot.current())
    }

    /// Lädt Manifeste, ACL- und Taint-Bitmaps einer Collection aus dem KV-Bestand neu.
    ///
    /// `restore` stellt aus Segmenten nur Sichtbarkeit, Vektoren und Text her; Manifeste
    /// liegen im KV. Der KV-Stand nach dem Öffnen enthält auch das WAL nach `S` und ist
    /// deshalb maßgeblich: vorhandene Einträge werden ersetzt, nicht ergänzt.
    pub(crate) fn reload_manifests(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        manifests: Vec<(DocKey, DocumentManifest)>,
        tainted: RoaringBitmap,
        text: Option<TextView>,
        (metadata, relations): (MetadataIndex, crate::relations::index::RelationIndex),
    ) {
        let Some(view) = self.view(tenant, col) else {
            return;
        };
        let mut st = view.state.write();
        st.content_pending = false;
        st.manifests.clear();
        st.slot_doc.clear();
        st.acl_by_label.clear();
        st.no_acl.clear();
        st.tainted = tainted;
        if let Some(text_view) = text {
            if !st.text.is_restored_from_segments() {
                st.text = text_view;
            }
        }
        st.metadata = metadata;
        st.relations = relations;
        for (doc_key, manifest) in manifests {
            st.index_manifest(doc_key, manifest);
        }
        drop(st);
        view.set_security_index_ready(true);
    }

    /// Alle `(TenantId, CatalogColId)` mit einer Sicht.
    pub(crate) fn view_ids(&self) -> Vec<(TenantId, CatalogColId)> {
        self.views.read().keys().copied().collect()
    }

    /// Bricht laufende Hintergrund-HNSW-Aufbauten aller Sichten kooperativ ab (`E-05`).
    pub(crate) fn cancel_all_hnsw_builds(&self) {
        for slot in self.views.read().values() {
            slot.current().cancel_hnsw_build();
        }
    }

    pub(crate) fn get_or_create_view_slot(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
    ) -> SyncArc<ViewSlotCell<CollectionView>> {
        {
            let guard = self.views.read();
            if let Some(existing) = guard.get(&(tenant, col)) {
                if existing.current().gen == gen {
                    return SyncArc::clone(existing);
                }
            }
        }
        let mut guard = self.views.write();
        let slot = guard.entry((tenant, col)).or_insert_with(|| {
            SyncArc::new(ViewSlotCell::new(Arc::new(CollectionView::new(
                tenant, col, gen,
            ))))
        });
        if slot.current().gen != gen {
            slot.current().cancel_hnsw_build();
            slot.replace_current(Arc::new(CollectionView::new(tenant, col, gen)));
        }
        SyncArc::clone(slot)
    }

    pub(crate) fn get_or_create_view(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
    ) -> Arc<CollectionView> {
        self.get_or_create_view_slot(tenant, col, gen).current()
    }
}

impl EngineApplier {
    /// Überträgt die Sicht einer Collection in `g+1`, wenn der Batch Manifeste einer
    /// neueren Generation trägt (`CompactCutover`, `D-149`).
    ///
    /// Der Store schreibt `chunk_slots` jedes Manifests positionsgleich um. Das Paar aus
    /// altem und neuem Manifest ergibt deshalb die Abbildung `alter Slot -> neuer Slot`,
    /// ohne dass der WAL-Frame sie tragen muss. Sichtbar wird jeder übernommene Slot ab
    /// dem Cutover; ältere Leser halten die alte Sicht über ihren `Arc`.
    fn rekey_cutover_views(
        &self,
        batch: &DurableBatch,
        replay: bool,
    ) -> std::result::Result<BTreeMap<usize, (DocumentManifest, bool)>, ApplyInvariantViolation>
    {
        let seq = batch.commit_seq;
        let mut targets: BTreeMap<(TenantId, CatalogColId), CutoverTarget> = BTreeMap::new();
        let mut cutover_manifests: BTreeMap<usize, (DocumentManifest, bool)> = BTreeMap::new();
        for (op_index, op) in batch.ops.iter().enumerate() {
            let WalOp::PutManifest {
                tenant,
                col,
                doc_key,
                manifest_bytes,
                ..
            } = op
            else {
                continue;
            };
            let Some(old) = self.view(*tenant, *col) else {
                continue;
            };
            let (manifest, pending) = if crate::sealed::is_sealed_manifest(manifest_bytes) {
                let sm = SealedDocumentManifest::decode(manifest_bytes).map_err(|e| {
                    ApplyInvariantViolation {
                        seq,
                        op_index,
                        reason: format!("ungültiges SealedDocumentManifest im WAL: {e}").into(),
                    }
                })?;
                if sm.gen <= old.gen {
                    continue;
                }
                let prev_source = {
                    let old_st = old.state.read();
                    old_st
                        .manifests
                        .get(doc_key)
                        .map(|prev| (prev.source.clone(), old_st.content_pending))
                };
                let (source, pending) = match prev_source {
                    Some(found) => found,
                    None => match self
                        .sealed_manifests
                        .lock()
                        .remove(sm.sealed_source.as_slice())
                    {
                        Some(src) => (src, false),
                        None if replay => (
                            ManifestSource {
                                uri: String::new(),
                                mime: String::new(),
                                pages: sm.pages,
                            },
                            true,
                        ),
                        None => {
                            return Err(ApplyInvariantViolation {
                                seq,
                                op_index,
                                reason:
                                    "Cutover-Manifest (0x82) ohne bekannte Quelle in alter Sicht"
                                        .into(),
                            });
                        }
                    },
                };
                (
                    sealed_manifest_to_plain(sm, source, seq, op_index)?,
                    pending,
                )
            } else {
                if self.sealed_since_genesis.load(Ordering::Acquire) {
                    return Err(ApplyInvariantViolation {
                        seq,
                        op_index,
                        reason: "unversiegeltes Cutover-Manifest in SEALED_SINCE_GENESIS-Store"
                            .into(),
                    });
                }
                let manifest = DocumentManifest::decode(manifest_bytes).map_err(|e| {
                    ApplyInvariantViolation {
                        seq,
                        op_index,
                        reason: format!("ungültiges DocumentManifest im WAL: {e}").into(),
                    }
                })?;
                if manifest.gen <= old.gen {
                    continue;
                }
                (manifest, false)
            };
            let entry = targets
                .entry((*tenant, *col))
                .or_insert_with(|| (manifest.gen, Vec::new()));
            entry.1.push((doc_key.clone(), manifest.clone()));
            cutover_manifests.insert(op_index, (manifest, pending));
        }
        for ((tenant, col), (gen, manifests)) in targets {
            let Some(slot) = self.view_slot(tenant, col) else {
                continue;
            };
            let old = slot.current();
            let new = Arc::new(rekey_view(&old, gen, &manifests, seq)?);
            slot.publish_cutover(new);
            // Laufenden HNSW-Aufbau der abgelösten Generation kooperativ abbrechen,
            // damit er weder CPU bindet noch die Vorgänger-Sicht unnötig im RAM hält (`E-05`/`E-06`).
            old.cancel_hnsw_build();
        }
        Ok(cutover_manifests)
    }
}

fn sealed_manifest_to_plain(
    sm: SealedDocumentManifest,
    source: ManifestSource,
    seq: CommitSeq,
    op_index: usize,
) -> std::result::Result<DocumentManifest, ApplyInvariantViolation> {
    let chunk_count = u32::try_from(sm.chunk_slots.len()).map_err(|_| ApplyInvariantViolation {
        seq,
        op_index,
        reason: "SealedDocumentManifest chunk_slots überschreiten u32".into(),
    })?;
    Ok(DocumentManifest {
        content_hash: sm.content_hash,
        chunk_count,
        chunk_slots: sm.chunk_slots,
        gen: sm.gen,
        source: ManifestSource {
            pages: sm.pages,
            ..source
        },
        acl_labels: sm.acl_labels,
        embedding_fingerprint: sm.embedding_fingerprint,
        ingested_at_ms: sm.ingested_at_ms,
        version: sm.version,
    })
}

/// Ziel-Generation und umgeschlüsselte Manifeste einer Collection in einem Cutover-Batch.
type CutoverTarget = (GenerationId, Vec<(DocKey, DocumentManifest)>);

/// Baut die Sicht in `gen` aus `old` und den umgeschlüsselten Manifesten.
fn rekey_view(
    old: &CollectionView,
    gen: GenerationId,
    manifests: &[(DocKey, DocumentManifest)],
    seq: CommitSeq,
) -> std::result::Result<CollectionView, ApplyInvariantViolation> {
    let new = CollectionView::with_cutover_seq(old.tenant, old.col, gen, seq);
    let old_st = old.state.read();
    {
        let mut st = new.state.write();
        // Abbildung `alter Slot -> neuer Slot` aller Dokumente, die mitwandern.
        let moved: BTreeMap<u32, u32> = manifests
            .iter()
            .filter_map(|(doc_key, manifest)| {
                let prev = old_st.manifests.get(doc_key).filter(|p| p.gen == old.gen)?;
                Some(prev.chunk_slots.iter().zip(&manifest.chunk_slots))
            })
            .flatten()
            .map(|(from, to)| (from.as_u32(), to.as_u32()))
            .collect();
        let failed = |e: String| ApplyInvariantViolation {
            seq,
            op_index: 0,
            reason: format!("Vektorindex nicht umschlüsselbar: {e}").into(),
        };
        let len = moved
            .last_key_value()
            .map_or(0, |(&from, _)| u64::from(from).saturating_add(1));
        let len = usize::try_from(len).map_err(|e| failed(e.to_string()))?;
        let mut old_to_new = vec![u32::MAX; len];
        for (&from, &to) in &moved {
            let index = usize::try_from(from).map_err(|e| failed(e.to_string()))?;
            if let Some(entry) = old_to_new.get_mut(index) {
                *entry = to;
            }
        }
        let keep = moved.keys().copied().collect();
        st.vectors = old_st
            .vectors
            .compacted(&old_to_new, &keep)
            .map_err(failed)?;
        for (doc_key, manifest) in manifests {
            let Some(prev) = old_st.manifests.get(doc_key) else {
                continue;
            };
            if prev.gen != old.gen {
                continue;
            }
            for (&from, &to) in prev.chunk_slots.iter().zip(&manifest.chunk_slots) {
                new.observe_slot(to);
                new.total_slots.fetch_add(1, Ordering::AcqRel);
                if old_st.has_vector.contains(from.as_u32()) {
                    st.has_vector.insert(to.as_u32());
                }
                if old_st.tainted.contains(from.as_u32()) {
                    st.tainted.insert(to.as_u32());
                }
                st.slot_doc.insert(to, doc_key.clone());
                new.vis.record_insert(to, seq);
            }
        }
        st.text = old_st
            .text
            .remap(&moved)
            .map_err(|e| ApplyInvariantViolation {
                seq,
                op_index: 0,
                reason: format!("TextView::remap fehlgeschlagen: {e}").into(),
            })?;
        st.content_pending = old_st.content_pending;
        st.metadata = old_st.metadata.remap(&moved);
        st.relations = old_st.relations.remap(&moved);
    }
    new.set_security_index_ready(old.is_security_index_ready() && !old_st.content_pending);
    Ok(new)
}

/// Ein laufender Indexaufbau hält nur seine Sicht; ohne Applier braucht ihn niemand mehr.
impl Drop for EngineApplier {
    fn drop(&mut self) {
        self.cancel_all_hnsw_builds();
    }
}

impl Default for EngineApplier {
    fn default() -> Self {
        Self::new()
    }
}

impl EngineApplier {
    fn apply_batch_inner(
        &self,
        batch: &DurableBatch,
        mut prepared: Option<&mut BTreeMap<usize, PreparedPutRecord>>,
        replay: bool,
    ) -> std::result::Result<(), ApplyInvariantViolation> {
        let seq = batch.commit_seq;
        let seq_u64 = seq.as_u64();
        let cur = self.applied_seq().as_u64();

        // (1) Replay-Idempotenz (I-PORT-2)
        if seq_u64 <= cur {
            return Ok(());
        }
        // (2) Lückenprüfung
        if cur > 0 && seq_u64 > cur.saturating_add(1) {
            return Err(ApplyInvariantViolation {
                seq,
                op_index: 0,
                reason: format!(
                    "CommitSeq-Lücke im Applier: applied_seq={cur}, erhalten={seq_u64}"
                )
                .into(),
            });
        }

        // (3) Generationswechsel (`CompactCutover`, WPS-10) vor den Einzeloperationen
        let mut cutover_manifests = self.rekey_cutover_views(batch, replay)?;

        // (4) Operationen deterministisch und ohne I/O anwenden
        for (op_index, op) in batch.ops.iter().enumerate() {
            match op {
                WalOp::PutRecord {
                    tenant,
                    col,
                    gen,
                    slot,
                    record_bytes,
                } => {
                    // Erst dekodieren (oder vorberechnetes Ergebnis aus dem Replay-Stapel nutzen),
                    // dann die Sicht ändern: ein defekter Datensatz bricht den Batch ab, statt
                    // den Slot ohne Text und Taint sichtbar zu machen (EN-7, B-716).
                    let content = match prepared
                        .as_deref_mut()
                        .and_then(|map| map.remove(&op_index))
                    {
                        Some(PreparedPutRecord::Ready { rec, analysis }) => {
                            Some((rec, Some(analysis)))
                        }
                        Some(PreparedPutRecord::DecodeErr(msg)) => {
                            return Err(ApplyInvariantViolation {
                                seq,
                                op_index,
                                reason: format!("ungültiger ChunkRecord im WAL: {msg}").into(),
                            });
                        }
                        Some(PreparedPutRecord::AnalyzeErr(msg)) => {
                            return Err(ApplyInvariantViolation {
                                seq,
                                op_index,
                                reason: format!("Textindex: {msg}").into(),
                            });
                        }
                        None if crate::sealed::is_sealed(record_bytes) => {
                            let known = self.sealed.lock().remove(record_bytes.as_ref());
                            if known.is_none() && !replay {
                                return Err(ApplyInvariantViolation {
                                    seq,
                                    op_index,
                                    reason: "versiegelter Datensatz ohne hinterlegten Klartext"
                                        .into(),
                                });
                            }
                            known.map(|rec| (rec, None))
                        }
                        None => {
                            if self.sealed_since_genesis.load(Ordering::Acquire) {
                                return Err(ApplyInvariantViolation {
                                    seq,
                                    op_index,
                                    reason:
                                        "unversiegelter PutRecord in SEALED_SINCE_GENESIS-Store"
                                            .into(),
                                });
                            }
                            Some((
                                ChunkRecord::decode(record_bytes).map_err(|e| {
                                    ApplyInvariantViolation {
                                        seq,
                                        op_index,
                                        reason: format!("ungültiger ChunkRecord im WAL: {e}")
                                            .into(),
                                    }
                                })?,
                                None,
                            ))
                        }
                    };
                    let view = self.get_or_create_view(*tenant, *col, *gen);
                    view.observe_slot(*slot);
                    view.total_slots.fetch_add(1, Ordering::AcqRel);
                    if let Some((rec, pre_analysis)) = content {
                        let mut st = view.state.write();
                        if rec.flags.tainted {
                            st.tainted.insert(slot.as_u32());
                        }
                        st.metadata.insert(*slot, &rec.metadata);
                        st.relations
                            .insert(*slot, &rec)
                            .map_err(|e| ApplyInvariantViolation {
                                seq,
                                op_index,
                                reason: format!("Relationsindex: {e}").into(),
                            })?;
                        let text_res = match pre_analysis {
                            Some(analysis) => st.text.insert_analysis(*slot, &analysis),
                            None => st.text.insert(*slot, &rec.text),
                        };
                        text_res.map_err(|e| ApplyInvariantViolation {
                            seq,
                            op_index,
                            reason: format!("Textindex: {e}").into(),
                        })?;
                    } else {
                        // Ohne Inhalt fehlen Taint und Metadaten: bis zum Nachbau gesperrt.
                        view.state.write().content_pending = true;
                        view.set_security_index_ready(false);
                    }
                    // Sichtbarkeit erst nach Aktualisierung der Sekundärdaten publizieren (Release)
                    view.vis.record_insert(*slot, seq);
                }
                WalOp::PutVector {
                    tenant,
                    col,
                    slot,
                    dim,
                    values,
                } => {
                    if self.sealed_since_genesis.load(Ordering::Acquire) {
                        return Err(ApplyInvariantViolation {
                            seq,
                            op_index,
                            reason: "unversiegelter PutVector in SEALED_SINCE_GENESIS-Store".into(),
                        });
                    }
                    let Some(view) = self.view(*tenant, *col) else {
                        return Err(ApplyInvariantViolation {
                            seq,
                            op_index,
                            reason: format!(
                                "PutVector für unbekannte Collection t:{}:c:{}",
                                tenant.as_u64(),
                                col.as_u32()
                            )
                            .into(),
                        });
                    };
                    {
                        let mut st = view.state.write();
                        // Der Vektor wird erst nach erfolgreichem Einfügen als vorhanden markiert.
                        st.vectors.put(*slot, values).map_err(|reason| {
                            ApplyInvariantViolation {
                                seq,
                                op_index,
                                reason: format!("PutVector (dim {dim}) abgelehnt: {reason}").into(),
                            }
                        })?;
                        st.has_vector.insert(slot.as_u32());
                    }
                    views::maybe_spawn_hnsw_build(&view);
                }
                WalOp::PutSealedVector {
                    tenant,
                    col,
                    slot,
                    dim,
                    sealed_bytes,
                } => {
                    let known = self.sealed_vectors.lock().remove(sealed_bytes.as_ref());
                    let Some(values) = known else {
                        if replay {
                            // Beim Replay lädt `load_missing_vectors` alle versiegelten Vektoren
                            // gesammelt nach (`D-229`).
                            continue;
                        }
                        return Err(ApplyInvariantViolation {
                            seq,
                            op_index,
                            reason: "versiegelter Vektor ohne hinterlegten Klartext".into(),
                        });
                    };
                    let Some(view) = self.view(*tenant, *col) else {
                        return Err(ApplyInvariantViolation {
                            seq,
                            op_index,
                            reason: format!(
                                "PutSealedVector für unbekannte Collection t:{}:c:{}",
                                tenant.as_u64(),
                                col.as_u32()
                            )
                            .into(),
                        });
                    };
                    {
                        let mut st = view.state.write();
                        st.vectors.put(*slot, &values).map_err(|reason| {
                            ApplyInvariantViolation {
                                seq,
                                op_index,
                                reason: format!("PutSealedVector (dim {dim}) abgelehnt: {reason}")
                                    .into(),
                            }
                        })?;
                        st.has_vector.insert(slot.as_u32());
                    }
                    views::maybe_spawn_hnsw_build(&view);
                }
                WalOp::Retire {
                    tenant,
                    col,
                    gen,
                    slot,
                } => {
                    let view = self.get_or_create_view(*tenant, *col, *gen);
                    view.vis.record_retire(*slot, seq);
                    view.retired_slots.fetch_add(1, Ordering::AcqRel);
                    {
                        let oldest = view.oldest_reader();
                        let mut st = view.state.write();
                        st.relations.retire(*slot, seq);
                        st.metadata.retire(*slot, seq);
                        st.text.retire(*slot, seq);
                        st.text.purge(seq, oldest);
                    }
                    view.state.write().vectors.retire(*slot).map_err(|reason| {
                        ApplyInvariantViolation {
                            seq,
                            op_index,
                            reason: format!("Retire im Vektorindex abgelehnt: {reason}").into(),
                        }
                    })?;
                }
                WalOp::PutManifest {
                    tenant,
                    col,
                    doc_key,
                    manifest_bytes,
                    ..
                } => {
                    let (manifest, pending) = if let Some(resolved) =
                        cutover_manifests.remove(&op_index)
                    {
                        resolved
                    } else if crate::sealed::is_sealed_manifest(manifest_bytes) {
                        let sm = SealedDocumentManifest::decode(manifest_bytes).map_err(|e| {
                            ApplyInvariantViolation {
                                seq,
                                op_index,
                                reason: format!("ungültiges SealedDocumentManifest im WAL: {e}")
                                    .into(),
                            }
                        })?;
                        let known = self
                            .sealed_manifests
                            .lock()
                            .remove(sm.sealed_source.as_slice());
                        let (source, pending) = match known {
                            Some(src) => (src, false),
                            None if replay => (
                                ManifestSource {
                                    uri: String::new(),
                                    mime: String::new(),
                                    pages: sm.pages,
                                },
                                true,
                            ),
                            None => {
                                return Err(ApplyInvariantViolation {
                                    seq,
                                    op_index,
                                    reason: "versiegeltes Manifest ohne hinterlegte Quelle".into(),
                                });
                            }
                        };
                        (
                            sealed_manifest_to_plain(sm, source, seq, op_index)?,
                            pending,
                        )
                    } else {
                        if self.sealed_since_genesis.load(Ordering::Acquire) {
                            return Err(ApplyInvariantViolation {
                                seq,
                                op_index,
                                reason: "unversiegelter PutManifest in SEALED_SINCE_GENESIS-Store"
                                    .into(),
                            });
                        }
                        let m = DocumentManifest::decode(manifest_bytes).map_err(|e| {
                            ApplyInvariantViolation {
                                seq,
                                op_index,
                                reason: format!("ungültiges DocumentManifest im WAL: {e}").into(),
                            }
                        })?;
                        (m, false)
                    };
                    let view = self.get_or_create_view(*tenant, *col, manifest.gen);
                    {
                        let mut st = view.state.write();
                        if pending {
                            st.content_pending = true;
                        }
                        st.index_manifest(doc_key.clone(), manifest);
                    }
                    if pending {
                        view.set_security_index_ready(false);
                    }
                }
                WalOp::KvDelete { key } => {
                    // Manifest-Schlüssel: t:{tenant}:c:{col}:dm:{doc_key}
                    let parsed =
                        parse_manifest_key(key).map_err(|reason| ApplyInvariantViolation {
                            seq,
                            op_index,
                            reason,
                        })?;
                    if let Some((tenant, col, doc_key)) = parsed {
                        if let Some(view) = self.view(tenant, col) {
                            view.state.write().remove_manifest(&doc_key);
                        }
                    }
                }
                WalOp::KvPut { .. } => {}
                WalOp::DropCollection { tenant, col } => {
                    let removed = self.views.write().remove(&(*tenant, *col));
                    if let Some(slot) = removed {
                        slot.current().cancel_hnsw_build();
                    }
                }
            }
        }

        *self.applied_seq.lock() = seq;
        Ok(())
    }

    /// Berechnet Dekodierung und Textanalyse eines Replay-Stapels parallel vor (`B-716`) und
    /// spielt die Batches anschließend strikt sequenziell in `CommitSeq`-Reihenfolge ein.
    fn apply_batches_replay_with<F>(
        &self,
        batches: &[DurableBatch],
        par_prepare: F,
    ) -> std::result::Result<(), ApplyInvariantViolation>
    where
        F: Fn(&[(usize, usize, &[u8])]) -> Vec<(usize, usize, PreparedPutRecord)>,
    {
        if batches.is_empty() {
            return Ok(());
        }
        let cur = self.applied_seq().as_u64();
        let mut work: Vec<(usize, usize, &[u8])> = Vec::new();
        for (batch_idx, batch) in batches.iter().enumerate() {
            if batch.commit_seq.as_u64() <= cur {
                continue;
            }
            for (op_idx, op) in batch.ops.iter().enumerate() {
                if let WalOp::PutRecord { record_bytes, .. } = op {
                    // Versiegelte bereitet niemand vor; sie haben hier keinen Klartext.
                    if crate::sealed::is_sealed(record_bytes) {
                        continue;
                    }
                    work.push((batch_idx, op_idx, record_bytes.as_ref()));
                }
            }
        }

        let mut prepared_by_batch: BTreeMap<usize, BTreeMap<usize, PreparedPutRecord>> =
            BTreeMap::new();
        if work.len() > 1 {
            for (batch_idx, op_idx, result) in par_prepare(&work) {
                prepared_by_batch
                    .entry(batch_idx)
                    .or_default()
                    .insert(op_idx, result);
            }
        }

        for (batch_idx, batch) in batches.iter().enumerate() {
            self.apply_batch_inner(batch, prepared_by_batch.get_mut(&batch_idx), true)?;
        }
        Ok(())
    }
}

enum PreparedPutRecord {
    Ready {
        rec: ChunkRecord,
        analysis: contextra_text::Analysis,
    },
    DecodeErr(String),
    AnalyzeErr(String),
}

fn prepare_put_record(record_bytes: &[u8]) -> PreparedPutRecord {
    match ChunkRecord::decode(record_bytes) {
        Err(e) => PreparedPutRecord::DecodeErr(e.to_string()),
        Ok(rec) => match views::analyze_text(&rec.text) {
            Ok(analysis) => PreparedPutRecord::Ready { rec, analysis },
            Err(e) => PreparedPutRecord::AnalyzeErr(e.to_string()),
        },
    }
}

impl CommitApplier for EngineApplier {
    fn apply_batch(
        &self,
        batch: &DurableBatch,
    ) -> std::result::Result<(), ApplyInvariantViolation> {
        self.apply_batch_inner(batch, None, false)
    }

    fn apply_batches_replay(
        &self,
        batches: &[DurableBatch],
    ) -> std::result::Result<(), ApplyInvariantViolation> {
        self.apply_batches_replay_with(batches, |work| {
            crate::compute_pool::par_map(work, |&(batch_idx, op_idx, bytes)| {
                (batch_idx, op_idx, prepare_put_record(bytes))
            })
        })
    }

    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews> {
        self.ensure_applied(seq)?;
        let views: Vec<Arc<CollectionView>> =
            self.views.read().values().map(|s| s.current()).collect();
        Self::ensure_content_complete(&views)?;
        let collections = views.into_iter().map(|v| v.freeze(seq, None)).collect();
        Ok(FrozenViews { seq, collections })
    }

    fn freeze_delta(&self, since: CommitSeq, seq: CommitSeq) -> Result<FrozenViews> {
        self.ensure_applied(seq)?;
        let views: Vec<Arc<CollectionView>> =
            self.views.read().values().map(|s| s.current()).collect();
        Self::ensure_content_complete(&views)?;
        let collections = views
            .into_iter()
            .map(|v| v.freeze(seq, Some(since)))
            .collect();
        Ok(FrozenViews { seq, collections })
    }

    fn restore(&self, frozen: &FrozenViews) -> Result<()> {
        // Nur auf leerem Applier zulässig: sonst würden Segment- und Live-Stand gemischt.
        if self.applied_seq() != CommitSeq::ZERO {
            return Err(ContextraError::Internal(
                "restore auf bereits angewendetem Applier".into(),
            ));
        }
        for c in &frozen.collections {
            let view = self.get_or_create_view(c.tenant, c.col, c.gen);
            view.next_slot.fetch_max(c.next_slot, Ordering::AcqRel);
            for &(slot, ins, ret) in &c.vis_entries {
                view.observe_slot(slot);
                view.vis.record_insert(slot, ins);
                view.total_slots.fetch_add(1, Ordering::AcqRel);
                if let Some(r) = ret {
                    view.vis.record_retire(slot, r);
                    view.retired_slots.fetch_add(1, Ordering::AcqRel);
                }
            }
            let mut st = view.state.write();
            // P4: Stimmt der Analyzer-Fingerabdruck des Textsegments mit dem aktuellen Analyzer
            // überein, werden die dekodierten Postings direkt übernommen (kein Re-Analyze in
            // `load_records`). Bei Altstand oder Abweichung folgt kontrollierter Rebuild.
            if c.text_analyzer_fp == Some(views::current_analyzer_fp()) {
                st.text = views::TextView::from_segment_postings(&c.doc_lengths, &c.text_postings)
                    .map_err(|e| {
                        ContextraError::Internal(
                            format!("restore: Text-Segment-Postings ungültig: {e}").into(),
                        )
                    })?;
            }
        }
        *self.applied_seq.lock() = frozen.seq;
        Ok(())
    }
}

/// Parst `t:{tenant}:c:{col}:dm:{doc_key}` ohne Panic.
///
/// `Ok(None)`: Der Schlüssel ist kein Manifest-Schlüssel (andere KV-Daten).
/// `Err`: Er hat die Manifest-Form, ist aber nicht lesbar; das ist ein defekter
/// WAL-Inhalt und wird nicht still übergangen (`D-93`, EN-7).
fn parse_manifest_key(
    key: &[u8],
) -> std::result::Result<Option<(TenantId, CatalogColId, DocKey)>, Box<str>> {
    let Some(rest) = key.strip_prefix(b"t:") else {
        return Ok(None);
    };
    let Some(c_pos) = rest.windows(3).position(|w| w == b":c:") else {
        return Ok(None);
    };
    let (Some(tenant_raw), Some(after_c)) =
        (rest.get(..c_pos), rest.get(c_pos.saturating_add(3)..))
    else {
        return Ok(None);
    };
    let Some(dm_pos) = after_c.windows(4).position(|w| w == b":dm:") else {
        return Ok(None);
    };
    let (Some(col_raw), Some(dk_bytes)) = (
        after_c.get(..dm_pos),
        after_c.get(dm_pos.saturating_add(4)..),
    ) else {
        return Ok(None);
    };
    // Nicht-numerische Teile: anderer Schlüssel (z. B. Katalogname mit `:c:`), kein Fehler.
    let (Some(tenant_id), Some(col_id)) = (parse_ascii_u64(tenant_raw), parse_ascii_u64(col_raw))
    else {
        return Ok(None);
    };
    let bad =
        |what: &str| -> Box<str> { format!("Manifest-Schlüssel mit ungültigem {what}").into() };
    // Die 0 ist `TenantId::SYSTEM` und gültig; `try_new` lehnt sie nur für Benutzer ab.
    let tenant = if tenant_id == 0 {
        TenantId::SYSTEM
    } else {
        TenantId::try_new(tenant_id).map_err(|_| bad("Mandanten"))?
    };
    let col = u32::try_from(col_id).map_err(|_| bad("Collection-Id"))?;
    let doc_key = DocKey::try_new(dk_bytes.to_vec()).map_err(|_| bad("DocKey"))?;
    Ok(Some((tenant, CatalogColId(col), doc_key)))
}

/// Dezimalzahl aus ASCII-Ziffern; `None` bei leerer Eingabe, Fremdzeichen oder Überlauf.
fn parse_ascii_u64(raw: &[u8]) -> Option<u64> {
    if raw.is_empty() {
        return None;
    }
    raw.iter().try_fold(0u64, |acc, &b| {
        let digit = u64::from(b.checked_sub(b'0').filter(|d| *d <= 9)?);
        acc.checked_mul(10)?.checked_add(digit)
    })
}

/// Gültiger, kodierter `ChunkRecord` für Applier-Tests.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(crate) fn test_record_bytes() -> bytes::Bytes {
    let rec = ChunkRecord {
        doc_key: DocKey::try_new(b"d".to_vec()).unwrap(),
        chunk_index: 0,
        section_id: String::new(),
        flags: contextra_store::record::RecordFlags::new(false, 0),
        metadata: BTreeMap::new(),
        text: "x".to_owned(),
    };
    bytes::Bytes::from(rec.encode().unwrap())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod decode_tests {
    use super::*;

    #[test]
    fn corrupt_record_is_not_skipped() {
        let applier = EngineApplier::new();
        let batch = DurableBatch {
            commit_seq: CommitSeq::from_wire(1),
            commit_unix_ms: 1,
            ops: vec![WalOp::PutRecord {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                gen: GenerationId(0),
                slot: contextra_types::ChunkSlot(0),
                record_bytes: bytes::Bytes::from_static(b"x"),
            }],
            applied_bytes: 0,
        };
        let err = applier.apply_batch(&batch).unwrap_err();
        assert_eq!(err.op_index, 0);
        // Die Sicht bleibt unberührt.
        assert!(applier.view(TenantId::SYSTEM, CatalogColId(1)).is_none());
    }

    #[test]
    fn drop_collection_removes_view_immediately() {
        let applier = EngineApplier::new();
        let tenant = TenantId::SYSTEM;
        let col = CatalogColId(1);
        let put = DurableBatch {
            commit_seq: CommitSeq::from_wire(1),
            commit_unix_ms: 1,
            ops: vec![WalOp::PutRecord {
                tenant,
                col,
                gen: GenerationId(0),
                slot: contextra_types::ChunkSlot(0),
                record_bytes: test_record_bytes(),
            }],
            applied_bytes: 0,
        };
        applier.apply_batch(&put).unwrap();
        assert!(applier.view(tenant, col).is_some());

        let drop_batch = DurableBatch {
            commit_seq: CommitSeq::from_wire(2),
            commit_unix_ms: 2,
            ops: vec![WalOp::DropCollection { tenant, col }],
            applied_bytes: 0,
        };
        applier.apply_batch(&drop_batch).unwrap();
        assert!(applier.view(tenant, col).is_none());
        assert_eq!(applier.applied_seq(), CommitSeq::from_wire(2));
    }

    #[test]
    fn manifest_key_parsing_separates_foreign_from_corrupt() {
        let ok = parse_manifest_key(b"t:3:c:4:dm:doc").unwrap().unwrap();
        assert_eq!((ok.0.as_u64(), ok.1.as_u32()), (3, 4));
        // Fremde Schlüssel sind kein Fehler.
        assert!(parse_manifest_key(b"t:3:c:4:fp").unwrap().is_none());
        assert!(parse_manifest_key(b"t:3:cat:x:c:1:dm:y").unwrap().is_none());
        assert!(parse_manifest_key(b"t:99999999999999999999:c:1:dm:y")
            .unwrap()
            .is_none());
        // Manifest-Form mit verbotenem Inhalt ist ein Fehler.
        let sys = parse_manifest_key(b"t:0:c:1:dm:y").unwrap().unwrap();
        assert_eq!(sys.0, TenantId::SYSTEM);
        assert!(parse_manifest_key(b"t:1:c:4294967296:dm:y").is_err());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod freeze_delta_tests {
    use super::*;
    use contextra_types::ChunkSlot;

    fn batch(seq: u64, ops: Vec<WalOp>) -> DurableBatch {
        DurableBatch {
            commit_seq: CommitSeq::from_wire(seq),
            commit_unix_ms: seq,
            ops,
            applied_bytes: 0,
        }
    }

    fn put(slot: u32) -> Vec<WalOp> {
        vec![
            WalOp::PutRecord {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                gen: GenerationId(0),
                slot: ChunkSlot(slot),
                record_bytes: test_record_bytes(),
            },
            WalOp::PutVector {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                slot: ChunkSlot(slot),
                dim: 2,
                values: vec![slot as f32, 1.0],
            },
        ]
    }

    fn manifest_op(gen: u64, slots: &[u32]) -> WalOp {
        let m = DocumentManifest {
            content_hash: [1; 32],
            chunk_count: u32::try_from(slots.len()).unwrap(),
            chunk_slots: slots.iter().map(|&s| ChunkSlot(s)).collect(),
            gen: GenerationId(gen),
            source: contextra_store::record::ManifestSource {
                uri: "file:///d".to_owned(),
                mime: "text/plain".to_owned(),
                pages: 1,
            },
            acl_labels: Default::default(),
            embedding_fingerprint: Vec::new(),
            ingested_at_ms: 0,
            version: 1,
        };
        WalOp::PutManifest {
            tenant: TenantId::SYSTEM,
            col: CatalogColId(1),
            expected_version: None,
            doc_key: DocKey::try_new(b"d".to_vec()).unwrap(),
            manifest_bytes: Bytes::from(m.encode().unwrap()),
        }
    }

    /// WPS-10/SB-24: Ein `CompactCutover`-Frame (umgeschlüsselte Manifeste in `g+1`) überträgt
    /// Sichtbarkeit, Vektoren und Text der referenzierten Slots in die neue Sicht.
    #[test]
    fn cutover_frame_rekeys_view() {
        let a = EngineApplier::new();
        for s in 0..3 {
            a.apply_batch(&batch(u64::from(s) + 1, put(s))).unwrap();
        }
        a.apply_batch(&batch(4, vec![manifest_op(0, &[0, 2])]))
            .unwrap();
        a.apply_batch(&batch(5, vec![manifest_op(1, &[0, 1])]))
            .unwrap();

        let v = a.view(TenantId::SYSTEM, CatalogColId(1)).unwrap();
        assert_eq!(v.gen, GenerationId(1));
        assert_eq!(v.next_slot.load(Ordering::Acquire), 2);
        let seq = CommitSeq::from_wire(5);
        assert!(v.vis.visible(ChunkSlot(0), seq));
        assert!(v.vis.visible(ChunkSlot(1), seq));
        assert!(!v.vis.visible(ChunkSlot(2), seq));
        let st = v.state.read();
        assert!(st.has_vector.contains(0) && st.has_vector.contains(1));
        assert_eq!(st.vectors.len(), 2);
        assert!(st.no_acl.contains(1));
        assert_eq!(st.manifests.len(), 1);
    }

    /// WPS-04: `freeze_delta(s, seq)` liefert nur Nutzdaten neuer Slots und Sichtbarkeit
    /// neu eingefügter oder zurückgezogener Slots.
    #[test]
    fn freeze_delta_contains_only_changes_since() {
        let a = EngineApplier::new();
        a.apply_batch(&batch(1, put(0))).unwrap();
        a.apply_batch(&batch(2, put(1))).unwrap();
        a.apply_batch(&batch(
            3,
            vec![WalOp::Retire {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                gen: GenerationId(0),
                slot: ChunkSlot(0),
            }],
        ))
        .unwrap();

        let d = a
            .freeze_delta(CommitSeq::from_wire(2), CommitSeq::from_wire(3))
            .unwrap();
        let c = &d.collections[0];
        assert!(c.vectors.is_empty(), "kein neuer Slot in (2,3]");
        assert_eq!(
            c.vis_entries,
            vec![(
                ChunkSlot(0),
                CommitSeq::from_wire(1),
                Some(CommitSeq::from_wire(3))
            )]
        );
        assert_eq!(c.next_slot, 2);

        let d = a
            .freeze_delta(CommitSeq::from_wire(1), CommitSeq::from_wire(3))
            .unwrap();
        let c = &d.collections[0];
        assert_eq!(c.vis_entries.len(), 2);

        // `B-717`: Vektoren liegen nur im Store, `freeze` trägt keine in ein Segment.
        let full_at_2 = a.freeze_at(CommitSeq::from_wire(2)).unwrap();
        assert!(full_at_2.collections[0].vectors.is_empty());
        assert_eq!(full_at_2.collections[0].doc_lengths.len(), 2);

        let full = a.freeze_at(CommitSeq::from_wire(3)).unwrap();
        assert!(full.collections[0].vectors.is_empty());
        let slots: Vec<_> = full.collections[0]
            .doc_lengths
            .iter()
            .map(|d| d.0)
            .collect();
        assert_eq!(slots, vec![ChunkSlot(1)]);
        assert!(a
            .freeze_delta(CommitSeq::from_wire(3), CommitSeq::from_wire(4))
            .is_err());
    }

    proptest::proptest! {
        #[test]
        fn prop_freeze_at_and_delta_match_vis_table(
            ops in proptest::collection::vec(proptest::bool::ANY, 1..24)
        ) {
            use std::collections::BTreeSet;
            let a = EngineApplier::new();
            let mut next_slot = 0u32;
            let mut live_slots: Vec<u32> = Vec::new();
            let mut seq = 0u64;

            for do_insert in ops {
                seq += 1;
                if do_insert || live_slots.is_empty() {
                    let slot = next_slot;
                    next_slot += 1;
                    a.apply_batch(&batch(seq, put(slot))).unwrap();
                    live_slots.push(slot);
                } else {
                    let slot = live_slots.remove(0);
                    a.apply_batch(&batch(
                        seq,
                        vec![WalOp::Retire {
                            tenant: TenantId::SYSTEM,
                            col: CatalogColId(1),
                            gen: GenerationId(0),
                            slot: ChunkSlot(slot),
                        }],
                    ))
                    .unwrap();
                }
            }

            let view = a.view(TenantId::SYSTEM, CatalogColId(1)).unwrap();
            for s in 1..=seq {
                let cs = CommitSeq::from_wire(s);
                let frozen = a.freeze_at(cs).unwrap();
                let frozen_slots: BTreeSet<u32> = frozen.collections[0]
                    .doc_lengths
                    .iter()
                    .map(|(slot, _)| slot.as_u32())
                    .collect();
                let vis_slots: BTreeSet<u32> = (0..next_slot)
                    .filter(|&slot| view.vis.visible(ChunkSlot(slot), cs))
                    .collect();
                proptest::prop_assert_eq!(frozen_slots, vis_slots);
            }

            // Für `freeze_delta(a, b)`: neue Segmenteinträge sind genau die in `(a, b]` eingefügten,
            // bei `b` noch sichtbaren Slots — also `freeze_at(b) \ freeze_at(a)` bei reinen
            // Einfügungen bzw. alle in `freeze_at(b)` mit `ins > a`.
            for s_a in 1..seq {
                for s_b in (s_a + 1)..=seq {
                    let ca = CommitSeq::from_wire(s_a);
                    let cb = CommitSeq::from_wire(s_b);
                    let delta = a.freeze_delta(ca, cb).unwrap();
                    let delta_slots: BTreeSet<u32> = delta.collections[0]
                        .doc_lengths
                        .iter()
                        .map(|(slot, _)| slot.as_u32())
                        .collect();
                    let expected_slots: BTreeSet<u32> = (0..next_slot)
                        .filter(|&slot| {
                            let cs = ChunkSlot(slot);
                            view.vis.visible(cs, cb)
                                && view.vis.ins(cs).is_some_and(|ins| ins > ca)
                        })
                        .collect();
                    proptest::prop_assert_eq!(delta_slots, expected_slots);
                }
            }
        }
    }

    #[test]
    fn p4_restore_uses_segment_postings_on_fp_match_and_falls_back_on_mismatch() {
        let a = EngineApplier::new();
        a.apply_batch(&batch(1, put(0))).unwrap();
        let mut frozen = a.freeze_at(CommitSeq::from_wire(1)).unwrap();
        assert_eq!(
            frozen.collections[0].text_analyzer_fp,
            Some(views::current_analyzer_fp())
        );

        // 1. Passender Fingerabdruck: Textsicht wird direkt aus Segmenten wiederhergestellt.
        let restored = EngineApplier::new();
        restored.restore(&frozen).unwrap();
        let v_ok = restored.view(TenantId::SYSTEM, CatalogColId(1)).unwrap();
        assert!(v_ok.state.read().text.is_restored_from_segments());

        // 2. Abweichender oder fehlender Fingerabdruck: erzwingt Rebuild in `load_records`.
        frozen.collections[0].text_analyzer_fp = Some(0xDEAD_BEEF);
        let mismatch = EngineApplier::new();
        mismatch.restore(&frozen).unwrap();
        let v_bad = mismatch.view(TenantId::SYSTEM, CatalogColId(1)).unwrap();
        assert!(!v_bad.state.read().text.is_restored_from_segments());

        frozen.collections[0].text_analyzer_fp = None;
        let legacy = EngineApplier::new();
        legacy.restore(&frozen).unwrap();
        let v_leg = legacy.view(TenantId::SYSTEM, CatalogColId(1)).unwrap();
        assert!(!v_leg.state.read().text.is_restored_from_segments());
    }

    /// `B-716`: `apply_batches_replay` liefert für `threads ∈ {1, 2, 8}` bitgleiche
    /// Ergebnisse wie sequenzielles `apply_batch`.
    #[test]
    fn apply_batches_replay_bitgleich_threads_1_2_8() {
        use crate::compute_pool::{ComputePool, ComputePoolConfig};
        use contextra_store::record::{ChunkRecord, RecordFlags};

        let tenant = TenantId::SYSTEM;
        let col = CatalogColId(1);
        let gen = GenerationId(0);
        let mut batches = Vec::with_capacity(64);
        for i in 0u32..64 {
            let slot = ChunkSlot(i);
            let rec = ChunkRecord {
                doc_key: DocKey::try_new(format!("doc-{i}").into_bytes()).unwrap(),
                chunk_index: 0,
                section_id: String::new(),
                text: format!(
                    "Contextra Retrieval Gedächtnis Dokument {i} mit Determinismus und Suche"
                ),
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(i % 5 == 0, 0),
            };
            let record_bytes = rec.encode().unwrap();
            batches.push(DurableBatch {
                commit_seq: CommitSeq::from_wire(u64::from(i) + 1),
                applied_bytes: 0,
                commit_unix_ms: 0,
                ops: vec![WalOp::PutRecord {
                    tenant,
                    col,
                    gen,
                    slot,
                    record_bytes: record_bytes.into(),
                }],
            });
        }

        // Sequenzielle Referenz
        let seq_applier = EngineApplier::new();
        for batch in &batches {
            seq_applier.apply_batch(batch).unwrap();
        }
        let seq_seq = seq_applier.applied_seq();
        let seq_view = seq_applier.view(tenant, col).unwrap();
        let seq_visible = seq_view.vis.visible_bitmap(seq_seq, 64);
        let seq_tainted = seq_view.state.read().tainted.clone();
        let (seq_postings, seq_lengths) = seq_view.state.read().text.freeze(|_| true);

        for threads in [1usize, 2, 8] {
            let pool = ComputePool::new(ComputePoolConfig {
                l1_permits: threads,
                l2_permits: threads,
                threads,
                max_waiters_per_class: 16,
            })
            .unwrap();
            let par_applier = EngineApplier::new();
            par_applier
                .apply_batches_replay_with(&batches, |work| {
                    pool.par_map(work, |&(batch_idx, op_idx, bytes)| {
                        (batch_idx, op_idx, prepare_put_record(bytes))
                    })
                })
                .unwrap();

            assert_eq!(par_applier.applied_seq(), seq_seq, "threads={threads}");
            let par_view = par_applier.view(tenant, col).unwrap();
            assert_eq!(
                par_view.vis.visible_bitmap(seq_seq, 64),
                seq_visible,
                "threads={threads}"
            );
            assert_eq!(
                par_view.state.read().tainted,
                seq_tainted,
                "threads={threads}"
            );
            let (par_postings, par_lengths) = par_view.state.read().text.freeze(|_| true);
            assert_eq!(par_postings, seq_postings, "threads={threads}");
            assert_eq!(par_lengths, seq_lengths, "threads={threads}");
        }
    }
}
