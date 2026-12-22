//! Relationsabfragen und Kaskaden über Ableitungskanten.

use std::collections::{BTreeMap, BTreeSet};

use contextra_types::GenerationId;

use contextra_types::DocKey;
use contextra_types::{AwaitLevel, ContextraError, Result};

use super::CollectionHandle;
use crate::commit::ExpectedVersion;
use crate::erasure::EraseTarget;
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
        let snapshot = self.acquire_consistent_snapshot()?;
        QueryScope::build(
            snapshot,
            None,
            principal,
            std::sync::Arc::clone(&self.erasure_gate),
            opts,
        )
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

    /// Ableitungen aus allen gespeicherten Datensätzen, auch zurückgezogenen und solchen
    /// älterer Generationen. Der Relationsindex kennt nur Sichtbares; eine Löschung darf
    /// sich darauf nicht verlassen.
    async fn stored_lineage(&self) -> Result<BTreeMap<DocKey, BTreeSet<DocKey>>> {
        let mut out: BTreeMap<DocKey, BTreeSet<DocKey>> = BTreeMap::new();
        let mut failed = None;
        for gen in 0..=self.current_gen().0 {
            self.scan_generation(GenerationId(gen), |_, _, record| {
                let Some(value) = record.metadata.get(RELATIONS_KEY) else {
                    return;
                };
                match ChunkRelations::decode(value) {
                    Ok(data) => {
                        for source in data.derived_from {
                            out.entry(source)
                                .or_default()
                                .insert(record.doc_key.clone());
                        }
                    }
                    Err(e) => failed = Some(e),
                }
            })
            .await?;
        }
        match failed {
            Some(e) => Err(e),
            None => Ok(out),
        }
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
    /// ausgeblendete und abgelöste Datensätze (liest den ganzen Bestand), sonst nur sichtbare.
    ///
    /// # Fehler
    /// `InvalidInput` über [`MAX_CASCADE_DOCUMENTS`], sonst Store-Fehler.
    pub async fn derived_documents(&self, root: &DocKey, hidden: bool) -> Result<Vec<DocKey>> {
        self.ensure_open()?;
        let stored = if hidden {
            self.stored_lineage().await?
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
                Cascade::Erase(_) => self.stored_lineage().await?,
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
}
