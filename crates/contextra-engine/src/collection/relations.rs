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
        let view = self.scope_view();
        let visible = view.vis.visible_bitmap(
            self.applier.applied_seq(),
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
