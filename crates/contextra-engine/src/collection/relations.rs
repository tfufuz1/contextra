//! Relationsabfragen und Kaskaden über Ableitungskanten.

use std::collections::{BTreeMap, BTreeSet};

use bytes::Bytes;
use contextra_ports::{CommitRequest, StagedOp};
use contextra_store::record::{record_key, vector_key};
use contextra_types::{AwaitLevel, ChunkSlot, ContextraError, DocKey, GenerationId, Result, TxId};

use super::{CollectionHandle, MAX_ANY_ATTEMPTS, MAX_ERASE_BATCH_DOCS, MAX_RECORD_BYTES};
use crate::commit::prepare::{
    prepare_sealed_write_with_chunk_offset, prepare_write, PendingSealed, WriteTarget,
};
use crate::commit::{DocumentWrite, ExpectedVersion, IngestChunk};
use crate::erasure::driver::{encode_intent, intent_key};
use crate::erasure::{EraseOptions, EraseTarget};
use crate::relations::{
    path, CascadeOutcome, ChunkRelations, PathQuery, RelationHit, RelationPath, TimeScope,
    RELATIONS_KEY,
};
use crate::search::{Principal, QueryScope, ScopeOpts};

/// Höchstzahl der Dokumente einer Kaskade. Darüber wird nichts verändert.
pub const MAX_CASCADE_DOCUMENTS: usize = 10_000;

enum Cascade {
    Retire,
    Erase(AwaitLevel),
}

impl CollectionHandle {
    fn relation_scope(&self, principal: &Principal, opts: ScopeOpts) -> Result<QueryScope> {
        self.ensure_open()?;
        self.build_scope(principal, opts)
    }

    /// Alle für `principal` sichtbaren Relationen, an denen `entity` beteiligt ist.
    pub fn relations_of(
        &self,
        entity: &str,
        principal: &Principal,
        opts: ScopeOpts,
        time: &TimeScope,
    ) -> Result<Vec<RelationHit>> {
        let scope = self.relation_scope(principal, opts)?;
        let st = scope.view.state.read();
        Ok(st.relations.hits(entity, &scope.allowed, time))
    }

    /// PathRAG: die flussstärksten Pfade ab `starts` über sichtbare Relationen.
    ///
    /// Jeder Schritt nennt Dokument und Chunk seines Belegs.
    pub fn find_paths(
        &self,
        starts: &BTreeSet<String>,
        query: &PathQuery,
        principal: &Principal,
        opts: ScopeOpts,
        time: &TimeScope,
    ) -> Result<Vec<RelationPath>> {
        let (paths, _) =
            self.find_paths_stoppable(starts, query, principal, opts, time, &|| false)?;
        Ok(paths)
    }

    /// Kooperativ abbrechbare PathRAG-Pfadsuche (`SPEC §2.2`, `§8.1`, `B-708`).
    ///
    /// Gibt `(Pfade, deadline_hit)` zurück. Bei aktivem `should_stop` wird die Expansion
    /// spätestens nach [`contextra_types::DEADLINE_CHECK_STRIDE`] Schritten beendet.
    pub fn find_paths_stoppable(
        &self,
        starts: &BTreeSet<String>,
        query: &PathQuery,
        principal: &Principal,
        opts: ScopeOpts,
        time: &TimeScope,
        should_stop: &dyn Fn() -> bool,
    ) -> Result<(Vec<RelationPath>, bool)> {
        let scope = self.relation_scope(principal, opts)?;
        let st = scope.view.state.read();
        Ok(path::find_paths_stoppable(
            &st.relations,
            starts,
            query,
            &scope.allowed,
            time,
            should_stop,
        ))
    }

    /// Ableitungen ab `root` aus allen gespeicherten Datensätzen, auch zurückgezogenen und
    /// solchen älterer Generationen. Der Relationsindex kennt nur Sichtbares; eine Löschung
    /// darf sich darauf nicht verlassen.
    async fn stored_lineage(&self, root: &DocKey) -> Result<BTreeMap<DocKey, BTreeSet<DocKey>>> {
        self.refresh_lineage().await?;
        let mut out: BTreeMap<DocKey, BTreeSet<DocKey>> = BTreeMap::new();
        let mut seen = BTreeSet::from([root.clone()]);
        let mut queue = vec![root.clone()];
        while let Some(source) = queue.pop() {
            let direct = self.stored_dependents(&source).await?;
            for dependent in &direct {
                // Darüber hinaus meldet `cascade_plan` den Fehler.
                if seen.len() <= MAX_CASCADE_DOCUMENTS && seen.insert(dependent.clone()) {
                    queue.push(dependent.clone());
                }
            }
            if !direct.is_empty() {
                out.insert(source, direct);
            }
        }
        Ok(out)
    }

    /// Unmittelbare Ableitungen von `source`, deren Datensatz noch im Store liegt. Setzt einen
    /// aufgefrischten Ableitungsindex voraus ([`Self::refresh_lineage`]).
    async fn stored_dependents(&self, source: &DocKey) -> Result<BTreeSet<DocKey>> {
        let id = (self.tenant, self.col);
        let candidates = self
            .erasure
            .lineage
            .lock()
            .get(&id)
            .and_then(|l| l.by_source.get(source).cloned())
            .unwrap_or_default();
        let mut out = BTreeSet::new();
        for derivation in candidates {
            let (dependent, gen, slot) = derivation.clone();
            if out.contains(&dependent) {
                continue;
            }
            let key = record_key(self.tenant, self.col, GenerationId(gen), ChunkSlot(slot));
            let raw = self.storage.get_tracked(TxId::new(0), &key).await?;
            let record = match raw {
                Some(raw) => {
                    let record =
                        crate::sealed::decode_record(&self.storage, self.tenant, self.col, raw)
                            .await;
                    let gated = self.erasure_gate.is_blocked(
                        self.tenant,
                        self.col,
                        GenerationId(gen),
                        ChunkSlot(slot),
                    );
                    match crate::sealed::unless_gated(record, gated)? {
                        Some(record) => Some(record),
                        // Gesperrt und nicht öffenbar ist nicht gelöscht: Die Kante bleibt.
                        None => {
                            out.insert(dependent);
                            continue;
                        }
                    }
                }
                None => None,
            };
            // Physisch gelöschte Fundstellen zählen nicht mehr und verlassen den Index.
            if record.is_none_or(|r| {
                self.count_read();
                r.doc_key != dependent
            }) {
                if let Some(lineage) = self.erasure.lineage.lock().get_mut(&id) {
                    lineage.remove(source, &derivation);
                }
                continue;
            }
            out.insert(dependent);
        }
        Ok(out)
    }

    /// Je Quelle ihre eigenen Quellen außerhalb von `sources`, über `sources` hinweg aufgelöst.
    fn surviving_sources(&self, sources: &BTreeSet<DocKey>) -> BTreeMap<DocKey, BTreeSet<DocKey>> {
        let lineage = self.erasure.lineage.lock();
        let mut parents: BTreeMap<&DocKey, BTreeSet<&DocKey>> = BTreeMap::new();
        if let Some(lineage) = lineage.get(&(self.tenant, self.col)) {
            for (parent, edges) in &lineage.by_source {
                for (dependent, _, _) in edges {
                    parents.entry(dependent).or_default().insert(parent);
                }
            }
        }
        sources
            .iter()
            .map(|source| {
                let mut surviving = BTreeSet::new();
                let mut seen = BTreeSet::from([source]);
                let mut queue = vec![source];
                while let Some(current) = queue.pop() {
                    for &parent in parents.get(current).into_iter().flatten() {
                        if !sources.contains(parent) {
                            surviving.insert(parent.clone());
                        } else if seen.insert(parent) {
                            queue.push(parent);
                        }
                    }
                }
                (source.clone(), surviving)
            })
            .collect()
    }

    /// Entfernt die Schlüssel von `sources` aus allen unmittelbaren Ableitungen (`D-219`), bevor
    /// die Quellen physisch gelöscht werden. Liefert die Ableitungen, die dabei ganz
    /// verschwunden sind, weil sie nur noch ausgeblendet vorlagen.
    ///
    /// An die Stelle einer Quelle treten deren eigene Quellen: Die Ableitung enthält auch deren
    /// Inhalt, eine spätere Löschung dort muss sie weiter finden.
    ///
    /// Lebende Ableitungen werden mit geändertem Verweis neu geschrieben, Text, Metadaten und Vektor
    /// bleiben gleich. Die alten Fassungen tragen den Schlüssel noch und werden physisch
    /// entfernt. Der Aufrufer hält keine Dokumentsperren: Sie werden hier genommen, und
    /// Ableitung und Quelle können in beliebiger Streifenfolge liegen.
    pub(super) async fn detach_sources(
        &self,
        sources: &BTreeSet<DocKey>,
        options: &EraseOptions,
    ) -> Result<BTreeSet<DocKey>> {
        self.refresh_lineage().await?;
        let mut dependents = BTreeSet::new();
        for source in sources {
            dependents.extend(self.stored_dependents(source).await?);
        }
        let dependents: Vec<DocKey> = dependents.difference(sources).cloned().collect();
        if dependents.is_empty() {
            return Ok(BTreeSet::new());
        }
        let replacements = self.surviving_sources(sources);
        // `B-737`: Bevor `derived_from`-Kanten aus Ableitungen entfernt werden, werden noch
        // lebende Quellen dauerhaft zurückgezogen (`Retire` + `erase-intent:` + `erase-slots:`
        // im selben WAL-Commit). Ein Absturz zwischen `detach_sources` und dem nachfolgenden
        // `erase_batch_impl` hinterlässt damit niemals eine verwaiste lebende Quelle ohne
        // Ableitungskante; nach Neustart bereinigt `resume_erasures` sie automatisch.
        let mut live_sources = Vec::new();
        for source in sources {
            if self
                .read_existing_manifest_under_pin(source)
                .await?
                .is_some()
            {
                live_sources.push(source.clone());
            }
        }
        if !live_sources.is_empty() {
            let _source_docs = self
                .doc_locks
                .purge_many(self.tenant, self.col, live_sources.iter())
                .await;
            let retired = self
                .retire_documents(&live_sources, AwaitLevel::Purged, options)
                .await?;
            for (doc_key, manifest) in live_sources.iter().zip(retired) {
                if let Some(manifest) = manifest {
                    self.remember_uri(doc_key, &manifest.source.uri);
                }
            }
        }
        let intent = encode_intent(options, &self.name)?;
        let mut gone = BTreeSet::new();
        for chunk in dependents.chunks(MAX_ERASE_BATCH_DOCS) {
            let _docs = self
                .doc_locks
                .purge_many(self.tenant, self.col, chunk.iter())
                .await;
            let _run = self.erasure.run.lock().await;
            let mut plan = Vec::with_capacity(chunk.len());
            for doc_key in chunk {
                if !self
                    .detach_document(doc_key, &replacements, &intent)
                    .await?
                {
                    gone.insert(doc_key.clone());
                }
                plan.push((doc_key.clone(), self.retired_records(doc_key).await?));
            }
            // Zuletzt: Wechselt die Generation währenddessen, liegt die eben abgelöste Fassung
            // schon in einer älteren.
            let mut older = self
                .older_generations(Some(&chunk.iter().cloned().collect()))
                .await?;
            for (doc_key, records) in &mut plan {
                if let Some(more) = older.remove(doc_key) {
                    records.absorb(more);
                }
            }
            self.purge_documents(plan, options, false).await?;
        }
        Ok(gone)
    }

    /// Schreibt ein lebendes Dokument mit ersetzten Quellverweisen neu; `false`, wenn es keines
    /// gibt. Der Commit enthält die Löschabsicht für die alte Fassung: Nach einem Absturz
    /// entfernt sie der Wiederaufnahme-Worker. Der Aufrufer hält die Dokumentsperre exklusiv.
    async fn detach_document(
        &self,
        doc_key: &DocKey,
        replacements: &BTreeMap<DocKey, BTreeSet<DocKey>>,
        intent: &Bytes,
    ) -> Result<bool> {
        let mut attempt = 1;
        loop {
            match self
                .detach_document_once(doc_key, replacements, intent)
                .await
            {
                // Unter der exklusiven Sperre kann nur ein Generationswechsel dazwischenkommen.
                Err(ContextraError::Conflict(_)) if attempt < MAX_ANY_ATTEMPTS => {
                    attempt += 1;
                    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                }
                other => return other,
            }
        }
    }

    async fn detach_document_once(
        &self,
        doc_key: &DocKey,
        replacements: &BTreeMap<DocKey, BTreeSet<DocKey>>,
        intent: &Bytes,
    ) -> Result<bool> {
        let snapshot = self.acquire_consistent_snapshot()?;
        let seq = snapshot.pin.seq_no();
        let Some((manifest, was_sealed)) = self
            .read_existing_manifest_at_seq_with_flag(doc_key, seq)
            .await?
        else {
            return Ok(false);
        };
        let manifest = self.without_retired(manifest);
        let mut chunks = Vec::with_capacity(manifest.chunk_slots.len());
        let mut changed = false;
        for &slot in &manifest.chunk_slots {
            let key = record_key(self.tenant, self.col, manifest.gen, slot);
            let raw = self
                .storage
                .get_at_seq_tracked(TxId::new(0), &key, seq)
                .await?
                .ok_or_else(|| {
                    ContextraError::Internal(
                        format!(
                            "Manifest verweist auf fehlenden Datensatz in Slot {}",
                            slot.0
                        )
                        .into(),
                    )
                })?;
            // Nicht überspringbar: Die Ableitung wird daraus neu geschrieben.
            let record =
                crate::sealed::decode_record(&self.storage, self.tenant, self.col, raw).await?;
            let mut chunk = IngestChunk {
                chunk_index: record.chunk_index,
                section_id: record.section_id,
                text: record.text,
                vector: None,
                metadata: record.metadata,
                flags: record.flags,
            };
            changed |= replace_sources(&mut chunk, doc_key, replacements)?;
            let key = vector_key(self.tenant, self.col, manifest.gen, slot);
            if let Some(raw) = self
                .storage
                .get_at_seq_tracked(TxId::new(0), &key, seq)
                .await?
            {
                let (_dim, values) = crate::sealed::decode_vector(
                    &self.storage,
                    self.tenant,
                    self.col,
                    doc_key,
                    raw,
                )
                .await?;
                chunk.vector = Some(values);
            }
            chunks.push(chunk);
        }
        if !changed {
            // Nur abgelöste Fassungen nennen die Quelle; sie entfernt der Aufrufer.
            return Ok(true);
        }
        {
            let state = snapshot.view.state.read();
            for (chunk, &slot) in chunks.iter().zip(&manifest.chunk_slots) {
                // Ein stillschweigend verlorener Vektor machte die Ableitung unauffindbar.
                if chunk.vector.is_none() && state.has_vector.contains(slot.as_u32()) {
                    return Err(ContextraError::Internal(
                        format!("Vektor in Slot {} nicht lesbar", slot.0).into(),
                    ));
                }
            }
        }
        // Der eigene Pin hielte die alte Fassung sonst im folgenden Löschauftrag fest
        // und darf auch nicht über Schlüssel-I/O gehalten werden.
        drop(snapshot);

        let write = DocumentWrite {
            collection: self.name.clone(),
            doc_key: doc_key.clone(),
            chunks,
            source: manifest.source.clone(),
            acl_labels: manifest
                .acl_labels
                .iter()
                .map(|label| label.as_str().into())
                .collect(),
            expected_version: ExpectedVersion::Any,
            embedding_fingerprint: manifest.embedding_fingerprint.clone(),
            ingested_at_ms: manifest.ingested_at_ms,
        };
        let seal = self.storage.seals_documents() || was_sealed;
        let (mut ops, pending) = if seal {
            self.storage
                .ensure_document_keys(self.tenant, self.col, std::slice::from_ref(doc_key))
                .await?;
            let tenant = self.tenant;
            let col = self.col;
            let gen = manifest.gen;
            let name = self.name.clone();
            let dim = self.expected_dim;
            let prepared = self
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
                        &write,
                        Some(&manifest),
                        false,
                        0,
                        MAX_RECORD_BYTES,
                    )
                })
                .await?;
            let Some((CommitRequest::SubmitBatch { ops }, pending)) =
                prepared.map(|(p, pend)| (p.request, pend))
            else {
                return Err(ContextraError::Internal(
                    "geänderte Ableitung ergab keinen Schreibvorgang".into(),
                ));
            };
            (ops, pending)
        } else {
            let prepared = prepare_write(
                WriteTarget {
                    tenant: self.tenant,
                    col: self.col,
                    gen: manifest.gen,
                    name: &self.name,
                    dim: self.expected_dim,
                },
                &write,
                Some(&manifest),
                false,
            )?;
            let Some(CommitRequest::SubmitBatch { ops }) = prepared.map(|p| p.request) else {
                return Err(ContextraError::Internal(
                    "geänderte Ableitung ergab keinen Schreibvorgang".into(),
                ));
            };
            (ops, PendingSealed::default())
        };
        ops.push(StagedOp::KvPut {
            key: intent_key(self.tenant, self.col, doc_key),
            value: intent.clone(),
        });
        let seq = self
            .submit_with_sealed(CommitRequest::SubmitBatch { ops }, &pending)
            .await
            .into_result()?;
        self.wait_visible(seq).await?;
        Ok(true)
    }

    /// Liest die seit dem letzten Mal hinzugekommenen Datensätze in den Ableitungsindex.
    async fn refresh_lineage(&self) -> Result<()> {
        let id = (self.tenant, self.col);
        for gen in 0..=self.current_gen().0 {
            let start = self
                .erasure
                .lineage
                .lock()
                .get(&id)
                .and_then(|l| l.next.get(&gen).copied())
                .unwrap_or(0);
            let mut next = start;
            let mut found = Vec::new();
            let mut failed = None;
            self.scan_generation_from(GenerationId(gen), start, |_, slot, record| {
                next = next.max(slot.0.saturating_add(1));
                let Some(value) = record.metadata.get(RELATIONS_KEY) else {
                    return;
                };
                match ChunkRelations::decode(value) {
                    Ok(data) => found.extend(
                        data.derived_from
                            .into_iter()
                            .map(|source| (source, (record.doc_key.clone(), gen, slot.0))),
                    ),
                    Err(e) => failed = Some(e),
                }
            })
            .await?;
            if let Some(e) = failed {
                return Err(e);
            }
            let mut all = self.erasure.lineage.lock();
            let lineage = all.entry(id).or_default();
            for (source, derivation) in found {
                lineage
                    .by_source
                    .entry(source)
                    .or_default()
                    .insert(derivation);
            }
            let known = lineage.next.entry(gen).or_default();
            *known = (*known).max(next);
        }
        Ok(())
    }

    /// Transitiv abgeleitete Dokumente von `root`, tiefste zuerst, ohne `root`.
    fn cascade_plan(
        &self,
        root: &DocKey,
        stored: &BTreeMap<DocKey, BTreeSet<DocKey>>,
    ) -> Result<Vec<DocKey>> {
        // Pin und Sicht gemeinsam (`INV-CUTOVER-1`): Eine frisch umgeschlüsselte Sicht ist
        // unter einem älteren Stand leer, die Kaskade fände dann keine Ableitungen.
        let snapshot = self.acquire_consistent_snapshot()?;
        snapshot.pin.check_valid()?;
        let seq = snapshot.pin.commit_seq();
        let view = &snapshot.view;
        let _reader = view.enter(seq);
        let visible = view.vis.visible_bitmap(
            seq,
            view.next_slot.load(std::sync::atomic::Ordering::Acquire),
        );
        let st = view.state.read();
        let mut seen = BTreeSet::from([root.clone()]);
        let mut order: Vec<DocKey> = vec![root.clone()];
        let mut cursor = 0;
        while let Some(current) = order.get(cursor).cloned() {
            cursor += 1;
            let mut dependents = st.relations.dependents(&current, &visible);
            if let Some(more) = stored.get(&current) {
                dependents.extend(more.iter().cloned());
            }
            for dependent in dependents {
                if seen.insert(dependent.clone()) {
                    if order.len() > MAX_CASCADE_DOCUMENTS {
                        return Err(ContextraError::InvalidInput(
                            format!("Kaskade überschreitet {MAX_CASCADE_DOCUMENTS} Dokumente")
                                .into(),
                        ));
                    }
                    order.push(dependent);
                }
            }
        }
        Ok(order.into_iter().skip(1).rev().collect())
    }

    /// Transitiv aus `root` abgeleitete Dokumente, tiefste zuerst. Mit `hidden` auch über
    /// ausgeblendete und abgelöste Datensätze, sonst nur sichtbare. Der erste Aufruf mit
    /// `hidden` liest den ganzen Bestand, spätere nur neue Datensätze.
    ///
    /// # Fehler
    /// `InvalidInput` über [`MAX_CASCADE_DOCUMENTS`], sonst Store-Fehler.
    pub async fn derived_documents(&self, root: &DocKey, hidden: bool) -> Result<Vec<DocKey>> {
        self.ensure_open()?;
        let stored = if hidden {
            self.stored_lineage(root).await?
        } else {
            BTreeMap::new()
        };
        self.cascade_plan(root, &stored)
    }

    async fn run_cascade(&self, root: &DocKey, mode: Cascade) -> Result<CascadeOutcome> {
        self.ensure_open()?;
        let mut outcome = CascadeOutcome::default();
        let mut done = BTreeSet::new();
        // Wiederholen bis zum Fixpunkt: während der Kaskade geschriebene Ableitungen zählen mit.
        loop {
            let stored = match mode {
                Cascade::Retire => BTreeMap::new(),
                Cascade::Erase(_) => self.stored_lineage(root).await?,
            };
            let pending: Vec<DocKey> = self
                .cascade_plan(root, &stored)?
                .into_iter()
                .filter(|d| !done.contains(d))
                .collect();
            if pending.is_empty() {
                break;
            }
            if done.len() + pending.len() > MAX_CASCADE_DOCUMENTS {
                return Err(ContextraError::InvalidInput(
                    format!("Kaskade überschreitet {MAX_CASCADE_DOCUMENTS} Dokumente").into(),
                ));
            }
            for doc in pending {
                self.cascade_one(&doc, &mode).await?;
                done.insert(doc.clone());
                outcome.documents.push(doc);
            }
        }
        self.cascade_one(root, &mode).await?;
        outcome.documents.push(root.clone());
        Ok(outcome)
    }

    async fn cascade_one(&self, doc: &DocKey, mode: &Cascade) -> Result<()> {
        match mode {
            Cascade::Retire => self.delete(doc, ExpectedVersion::Any).await.map(|_| ()),
            Cascade::Erase(level) => self
                .erase(
                    EraseTarget::Document {
                        doc_key: doc.clone(),
                    },
                    *level,
                )
                .await
                .map(|_| ()),
        }
    }

    /// Kaskadierende Invalidierung: zieht `root` und alle transitiv daraus abgeleiteten
    /// Dokumente zurück (Retire).
    ///
    /// Abgeleitete Dokumente zuerst, `root` zuletzt. Bricht der Lauf ab (Fehler, Absturz),
    /// steht `root` noch und derselbe Aufruf setzt die Kaskade fort. Die Kaskade ist eine
    /// Folge einzelner Commits, keine Transaktion.
    pub async fn delete_cascade(&self, root: &DocKey) -> Result<CascadeOutcome> {
        self.run_cascade(root, Cascade::Retire).await
    }

    /// Wie [`Self::delete_cascade`], aber jedes Dokument wird bis `level` gelöscht.
    pub async fn erase_cascade(&self, root: &DocKey, level: AwaitLevel) -> Result<CascadeOutcome> {
        self.run_cascade(root, Cascade::Erase(level)).await
    }
}

/// Ersetzt in den Ableitungskanten eines Chunks von `doc_key` jede Quelle aus `replacements`
/// durch deren Nachfolger; `true` bei Änderung.
fn replace_sources(
    chunk: &mut IngestChunk,
    doc_key: &DocKey,
    replacements: &BTreeMap<DocKey, BTreeSet<DocKey>>,
) -> Result<bool> {
    let Some(value) = chunk.metadata.get(RELATIONS_KEY) else {
        return Ok(false);
    };
    let mut relations = ChunkRelations::decode(value)?;
    let (removed, mut kept): (Vec<DocKey>, Vec<DocKey>) = relations
        .derived_from
        .into_iter()
        .partition(|source| replacements.contains_key(source));
    if removed.is_empty() {
        return Ok(false);
    }
    for successor in removed.iter().filter_map(|s| replacements.get(s)).flatten() {
        if successor != doc_key && !kept.contains(successor) {
            kept.push(successor.clone());
        }
    }
    relations.derived_from = kept;
    if relations == ChunkRelations::default() {
        chunk.metadata.remove(RELATIONS_KEY);
    } else {
        relations.attach(chunk)?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::Arc;

    use contextra_store::record::{ManifestSource, RecordFlags};
    use contextra_store::LsmConfig;
    use contextra_types::{CollectionName, CommitSeq, DocKey, GenerationId, TenantId};

    use crate::apply::views::CollectionView;
    use crate::relations::ChunkRelations;
    use crate::{DocumentWrite, Engine, EngineConfig, ExpectedVersion, IngestChunk};

    /// F-11: Der Applier hat den Cutover veröffentlicht, `applied_seq` steht noch davor.
    /// Die Kaskade muss die Ableitungen trotzdem finden.
    #[tokio::test(flavor = "multi_thread")]
    async fn kaskadenplan_uebersteht_cutover_vor_sichtbarkeit() {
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
        let root = DocKey::try_new(b"quelle".to_vec()).unwrap();
        let derived = DocKey::try_new(b"ableitung".to_vec()).unwrap();
        for (key, relations) in [
            (&root, ChunkRelations::default()),
            (
                &derived,
                ChunkRelations {
                    derived_from: vec![root.clone()],
                    ..ChunkRelations::default()
                },
            ),
        ] {
            let mut chunk = IngestChunk {
                chunk_index: 0,
                section_id: "s".to_string(),
                text: "text".to_string(),
                vector: None,
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            };
            relations.attach(&mut chunk).unwrap();
            col.insert(DocumentWrite {
                collection: name.clone(),
                doc_key: key.clone(),
                chunks: vec![chunk],
                source: ManifestSource {
                    uri: "mem://d".to_string(),
                    mime: "text/plain".to_string(),
                    pages: 1,
                },
                acl_labels: BTreeSet::new(),
                expected_version: ExpectedVersion::Any,
                embedding_fingerprint: b"fp-v1".to_vec(),
                ingested_at_ms: 1_700_000_000_000,
            })
            .await
            .unwrap();
        }
        let next = CommitSeq::from_wire(col.storage.pin_current().commit_seq().as_u64() + 1);
        col.scope_view_slot()
            .publish_cutover(Arc::new(CollectionView::with_cutover_seq(
                col.tenant,
                col.col,
                GenerationId(1),
                next,
            )));
        let plan = col.cascade_plan(&root, &BTreeMap::new()).unwrap();
        assert_eq!(plan, vec![derived]);
    }

    /// `B-737`: Bricht ein `DerivedPolicy::Keep`-Lauf direkt nach `detach_sources` und vor dem
    /// abschließenden Purge der Quelle ab, lebt die Quelle nicht ohne Ableitungskante weiter:
    /// Sie ist bereits dauerhaft retired mit `erase-intent:` und wird nach Neustart über
    /// `resume_erasures` physisch bereinigt.
    #[tokio::test(flavor = "multi_thread")]
    async fn b737_keep_crash_after_detach_sources_leaves_no_live_orphan_source() {
        use crate::erasure::{DerivedPolicy, EraseOptions, ErasureEvidence};

        let dir = tempfile::tempdir().unwrap();
        let name = CollectionName::try_new("b737".to_string()).unwrap();
        let root = DocKey::try_new(b"quelle-b737".to_vec()).unwrap();
        let derived = DocKey::try_new(b"ableitung-b737".to_vec()).unwrap();

        {
            let engine = Engine::open(EngineConfig::new(LsmConfig {
                path: dir.path().to_path_buf(),
                ..LsmConfig::default()
            }))
            .await
            .unwrap();
            let col = engine
                .create_collection(TenantId::SYSTEM, name.clone(), 0, b"")
                .await
                .unwrap();

            for (key, relations) in [
                (&root, ChunkRelations::default()),
                (
                    &derived,
                    ChunkRelations {
                        derived_from: vec![root.clone()],
                        ..ChunkRelations::default()
                    },
                ),
            ] {
                let mut chunk = IngestChunk {
                    chunk_index: 0,
                    section_id: "s".to_string(),
                    text: format!("inhalt-{}", String::from_utf8_lossy(key.as_bytes())),
                    vector: None,
                    metadata: BTreeMap::new(),
                    flags: RecordFlags::new(false, 0),
                };
                relations.attach(&mut chunk).unwrap();
                col.insert(DocumentWrite {
                    collection: name.clone(),
                    doc_key: key.clone(),
                    chunks: vec![chunk],
                    source: ManifestSource {
                        uri: format!("mem://{}", String::from_utf8_lossy(key.as_bytes())),
                        mime: "text/plain".to_string(),
                        pages: 1,
                    },
                    acl_labels: BTreeSet::new(),
                    expected_version: ExpectedVersion::Any,
                    embedding_fingerprint: Vec::new(),
                    ingested_at_ms: 1_700_000_000_000,
                })
                .await
                .unwrap();
            }

            let keep_opts = EraseOptions {
                derived: DerivedPolicy::Keep,
                ..EraseOptions::default()
            };
            // Simuliert Absturz exakt nach `detach_sources` (ohne nachfolgendes `erase_batch_impl`).
            let sources = BTreeSet::from([root.clone()]);
            let gone = col.detach_sources(&sources, &keep_opts).await.unwrap();
            assert!(gone.is_empty());

            // Quelle lebt nicht mehr weiter, sondern steht bereits mit Absicht auf `Pending`.
            assert_eq!(
                col.erasure_evidence(&root).await.unwrap(),
                ErasureEvidence::Pending
            );
            assert_eq!(
                col.erasure_evidence(&derived).await.unwrap(),
                ErasureEvidence::Active
            );
            drop(col);
            engine.close().await.unwrap();
        }

        // Neustart + Wiederaufnahme bereinigt die zurückgezogene Quelle automatisch physisch.
        let engine = Engine::open(EngineConfig::new(LsmConfig {
            path: dir.path().to_path_buf(),
            ..LsmConfig::default()
        }))
        .await
        .unwrap();
        let backlog = engine.resume_erasures().await.unwrap();
        assert!(backlog.is_empty(), "{backlog:?}");
        let col = engine.collection(TenantId::SYSTEM, &name).await.unwrap();
        assert!(matches!(
            col.erasure_evidence(&root).await.unwrap(),
            ErasureEvidence::Purged { .. } | ErasureEvidence::Unscanned
        ));
        assert_eq!(
            col.erasure_evidence(&derived).await.unwrap(),
            ErasureEvidence::Active
        );
        drop(col);
        engine.close().await.unwrap();
    }
}
