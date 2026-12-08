//! # Modul: links.rs
//!
//! **Zweck:** Verwaltung von Hyperlinks und Kanten zwischen Dokumenten.
//!
//! **Architektur:** Gehört zur Crate `contextra-engine` (Ring 3).
//! Eingehaltene Invarianten: Fail-Closed bei Fehlern, strikte Mandanten- und Indexisolation.

use crate::collection::{Collection, StoredDocument, StoredDocumentMeta};
use contextra_ports::{StorageEngine, VectorIndex};
use contextra_types::{DocId, Result};

impl<S: StorageEngine, V: VectorIndex> Collection<S, V> {
    /// Links two memories together with a specific relation (Zettelkasten A-MEM).
    #[tracing::instrument(level = "trace", skip(self))]
    #[expect(
        clippy::disallowed_methods,
        reason = "D-93/none-is-meaning: unparsbarer optionaler Wert gilt als nicht gesetzt"
    )]
    pub async fn link_memories(
        &self,
        from: DocId,
        to: DocId,
        relation: contextra_types::domain::LinkRelation,
    ) -> Result<()> {
        if from == to {
            return Err(contextra_types::ContextraError::InvalidInput(
                "Cannot link a document to itself".into(),
            ));
        }

        let from_str = from.inner().to_string();
        let to_str = to.inner().to_string();
        let _guards = self
            .lock_keys_sorted([from_str.as_str(), to_str.as_str()])
            .await;

        self.check_link_cycle(from, to, relation).await?;

        let tx = self.allocate_tx()?;
        let doc_key = self.namespaced_key(&from.inner().to_le_bytes(), 1);

        if let Some(bytes) = self
            .storage
            .get_at_seq_tracked(tx, &doc_key, u64::MAX)
            .await?
        {
            let (doc_id_str, updated_links) = self
                .update_metadata_links(tx, &doc_key, &bytes, to, relation)
                .await?;

            // Der Eintrag kann fehlen, obwohl die Quelle den Link schon trägt: Das Löschen
            // des Ziels entfernt ihn. Erneutes Verknüpfen legt ihn wieder an.
            let missing_entry = relation == contextra_types::domain::LinkRelation::Supersedes
                && self
                    .storage
                    .get_at_seq_tracked(tx, &self.superseded_key(to, from), u64::MAX)
                    .await?
                    .is_none();

            if updated_links || missing_entry {
                if relation == contextra_types::domain::LinkRelation::Supersedes {
                    self.put_superseded_entry(tx, to, from).await?;
                }
                if let Some(ref id_str) = doc_id_str {
                    let user_key = self.namespaced_key(id_str.as_bytes(), 0);
                    if let Some(user_bytes) = self
                        .storage
                        .get_at_seq_tracked(tx, &user_key, u64::MAX)
                        .await?
                    {
                        if let Ok(mut full_doc) =
                            serde_json::from_slice::<StoredDocument>(&user_bytes)
                        {
                            let doc_obj = full_doc
                                .metadata
                                .get_or_insert_with(|| serde_json::json!({}));
                            if let Some(obj) = doc_obj.as_object_mut() {
                                let mut links: Vec<contextra_types::domain::MemoryLink> = obj
                                    .get("links")
                                    .and_then(|v| serde_json::from_value(v.clone()).ok())
                                    .unwrap_or_default();
                                if !links
                                    .iter()
                                    .any(|l| l.target == to && l.relation == relation)
                                {
                                    links.push(contextra_types::domain::MemoryLink {
                                        target: to,
                                        relation,
                                        created_at_tx: tx,
                                    });
                                    let links_val = serde_json::to_value(links).map_err(|e| {
                                        contextra_types::ContextraError::Serialization(
                                            e.to_string().into(),
                                        )
                                    })?;
                                    obj.insert("links".to_string(), links_val);
                                    let new_user_bytes = serde_json::to_vec(&full_doc)?;
                                    self.storage.put(tx, &user_key, &new_user_bytes).await?;
                                }
                            }
                        }
                    }
                }

                if relation == contextra_types::domain::LinkRelation::Supersedes {
                    contextra_graph::cascade_invalidate_edges_for_superseded_doc(
                        &self.graph_index,
                        to,
                        tx.inner(),
                    )
                    .await?;
                }

                self.storage.commit(tx).await?;
            }
        }

        Ok(())
    }

    /// Entfernt den Link `from -> to`. Nur dies hebt eine Verdrängung auf (`E-53`); beim
    /// Verdrängen tombstonete Graph-Kanten werden dadurch nicht wiederhergestellt.
    /// Wirkt auch, wenn `from` bereits gelöscht ist.
    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn unlink_memories(
        &self,
        from: DocId,
        to: DocId,
        relation: contextra_types::domain::LinkRelation,
    ) -> Result<()> {
        let from_str = from.inner().to_string();
        let to_str = to.inner().to_string();
        let _guards = self
            .lock_keys_sorted([from_str.as_str(), to_str.as_str()])
            .await;
        let tx = self.allocate_tx()?;
        let doc_key = self.namespaced_key(&from.inner().to_le_bytes(), 1);

        if let Some(bytes) = self
            .storage
            .get_at_seq_tracked(tx, &doc_key, u64::MAX)
            .await?
        {
            let mut meta: StoredDocumentMeta = serde_json::from_slice(&bytes)?;
            if remove_link(&mut meta.metadata, to, relation)? {
                self.storage
                    .put(tx, &doc_key, &serde_json::to_vec(&meta)?)
                    .await?;
            }
            let user_key = self.namespaced_key(meta.id.as_bytes(), 0);
            if let Some(user_bytes) = self
                .storage
                .get_at_seq_tracked(tx, &user_key, u64::MAX)
                .await?
            {
                let mut full: StoredDocument = serde_json::from_slice(&user_bytes)?;
                if remove_link(&mut full.metadata, to, relation)? {
                    self.storage
                        .put(tx, &user_key, &serde_json::to_vec(&full)?)
                        .await?;
                }
            }
        }
        if relation == contextra_types::domain::LinkRelation::Supersedes {
            self.storage
                .delete(tx, &self.superseded_key(to, from))
                .await?;
        }
        self.storage.commit(tx).await
    }

    /// BFS cycle check to prevent self-referential or transitive cycles along relation links.
    async fn check_link_cycle(
        &self,
        from: DocId,
        to: DocId,
        relation: contextra_types::domain::LinkRelation,
    ) -> Result<()> {
        let mut visited = std::collections::BTreeSet::new();
        let mut queue = std::collections::VecDeque::new();
        visited.insert(to);
        queue.push_back(to);

        let mut steps = 0u32;
        const MAX_BFS_STEPS: u32 = 1000;
        while let Some(curr) = queue.pop_front() {
            steps += 1;
            if steps > MAX_BFS_STEPS {
                break;
            }
            if curr == from {
                return Err(contextra_types::ContextraError::InvalidInput(
                    format!(
                        "Cyclic {:?} relation detected: document {:?} transitively reaches {:?}",
                        relation, to, from
                    )
                    .into(),
                ));
            }
            let links = self.get_links(curr).await?;
            for link in links {
                if link.relation == relation && visited.insert(link.target) {
                    queue.push_back(link.target);
                }
            }
        }
        Ok(())
    }

    /// Appends memory link to stored document metadata/full struct.
    #[expect(
        clippy::disallowed_methods,
        reason = "D-93/none-is-meaning: unparsbarer optionaler Wert gilt als nicht gesetzt"
    )]
    async fn update_metadata_links(
        &self,
        tx: contextra_types::TxId,
        doc_key: &[u8],
        bytes: &[u8],
        to: DocId,
        relation: contextra_types::domain::LinkRelation,
    ) -> Result<(Option<String>, bool)> {
        let mut doc_id_str = None;
        let mut updated_links = false;

        if let Ok(mut meta) = serde_json::from_slice::<StoredDocumentMeta>(bytes) {
            doc_id_str = Some(meta.id.clone());
            let meta_obj = meta.metadata.get_or_insert_with(|| serde_json::json!({}));
            if let Some(obj) = meta_obj.as_object_mut() {
                let mut links: Vec<contextra_types::domain::MemoryLink> = obj
                    .get("links")
                    .and_then(|v| serde_json::from_value(v.clone()).ok())
                    .unwrap_or_default();

                if !links
                    .iter()
                    .any(|l| l.target == to && l.relation == relation)
                {
                    links.push(contextra_types::domain::MemoryLink {
                        target: to,
                        relation,
                        created_at_tx: tx,
                    });

                    let links_val = serde_json::to_value(links).map_err(|e| {
                        contextra_types::ContextraError::Serialization(e.to_string().into())
                    })?;
                    obj.insert("links".to_string(), links_val);
                    obj.insert("updated_at_tx".to_string(), serde_json::json!(tx.inner()));
                    let updated_bytes = serde_json::to_vec(&meta)?;
                    self.storage.put(tx, doc_key, &updated_bytes).await?;
                    updated_links = true;
                }
            }
        } else if let Ok(mut full) = serde_json::from_slice::<StoredDocument>(bytes) {
            doc_id_str = Some(full.id.clone());
            let full_obj = full.metadata.get_or_insert_with(|| serde_json::json!({}));
            if let Some(obj) = full_obj.as_object_mut() {
                let mut links: Vec<contextra_types::domain::MemoryLink> = obj
                    .get("links")
                    .and_then(|v| serde_json::from_value(v.clone()).ok())
                    .unwrap_or_default();

                if !links
                    .iter()
                    .any(|l| l.target == to && l.relation == relation)
                {
                    links.push(contextra_types::domain::MemoryLink {
                        target: to,
                        relation,
                        created_at_tx: tx,
                    });

                    let links_val = serde_json::to_value(links).map_err(|e| {
                        contextra_types::ContextraError::Serialization(e.to_string().into())
                    })?;
                    obj.insert("links".to_string(), links_val);
                    obj.insert("updated_at_tx".to_string(), serde_json::json!(tx.inner()));
                    let updated_bytes = serde_json::to_vec(&full)?;
                    self.storage.put(tx, doc_key, &updated_bytes).await?;
                    updated_links = true;
                }
            }
        }

        Ok((doc_id_str, updated_links))
    }

    /// Retrieves all links for a given document.
    pub async fn get_links(
        &self,
        doc_id: DocId,
    ) -> Result<Vec<contextra_types::domain::MemoryLink>> {
        let seq = self.snapshot_seq().await?;
        self.get_links_at(doc_id, seq).await
    }

    /// Links eines Dokuments zum Stand `seq`.
    async fn get_links_at(
        &self,
        doc_id: DocId,
        seq: u64,
    ) -> Result<Vec<contextra_types::domain::MemoryLink>> {
        let doc_key = self.namespaced_key(&doc_id.inner().to_le_bytes(), 1);
        // SSI: nicht tx-gebunden — reiner Lesezugriff für Link-Abfrage
        let Some(bytes) = self.storage.get_at_seq(&doc_key, seq).await? else {
            return Ok(Vec::new());
        };
        let metadata = match serde_json::from_slice::<StoredDocumentMeta>(&bytes) {
            Ok(meta) => meta.metadata,
            Err(_) => serde_json::from_slice::<StoredDocument>(&bytes)?.metadata,
        };
        match metadata.as_ref().and_then(|m| m.get("links")) {
            Some(links) => Ok(serde_json::from_value(links.clone())?),
            None => Ok(Vec::new()),
        }
    }
}

/// Streicht den Link aus den Metadaten; `true`, falls er vorhanden war.
fn remove_link(
    metadata: &mut Option<serde_json::Value>,
    to: DocId,
    relation: contextra_types::domain::LinkRelation,
) -> Result<bool> {
    let Some(obj) = metadata.as_mut().and_then(|m| m.as_object_mut()) else {
        return Ok(false);
    };
    let Some(value) = obj.get("links") else {
        return Ok(false);
    };
    let mut links: Vec<contextra_types::domain::MemoryLink> =
        serde_json::from_value(value.clone())?;
    let before = links.len();
    links.retain(|l| l.target != to || l.relation != relation);
    if links.len() == before {
        return Ok(false);
    }
    obj.insert("links".to_string(), serde_json::to_value(links)?);
    Ok(true)
}
