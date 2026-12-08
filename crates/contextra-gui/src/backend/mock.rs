//! Demo-Backend mit erfundenen Daten, für Ansichten und Worker-Tests.

use std::collections::{BTreeMap, BTreeSet};

use contextra_types::ErasureId;

use super::Backend;
use crate::api::{
    CollectionInfo, DocumentView, EraseStatusView, GuiEraseTarget, Health, PlanSnapshot, SearchHit,
    SearchLimit, SearchMode,
};
use crate::error::GuiError;

/// Collection → Dokument-ID → Text.
#[derive(Debug, Default)]
pub struct MockBackend {
    /// Datenbestand; Tests ändern ihn direkt.
    pub data: BTreeMap<String, BTreeMap<String, String>>,
    /// Simuliert ein Dokument, das zwischen zwei Löschplänen hinzukommt.
    pub grow_on_plan: bool,
}

impl MockBackend {
    /// Kleiner Beispielbestand.
    pub fn demo() -> Self {
        let docs = BTreeMap::from([
            ("demo-1".to_string(), "Erfundener Beispieltext eins".into()),
            ("demo-2".to_string(), "Erfundener Beispieltext zwei".into()),
        ]);
        Self {
            data: BTreeMap::from([("demo".to_string(), docs)]),
            grow_on_plan: false,
        }
    }

    fn status(id: ErasureId) -> EraseStatusView {
        EraseStatusView {
            id,
            gated: true,
            purged: true,
        }
    }
}

impl Backend for MockBackend {
    async fn health(&mut self) -> Result<Health, GuiError> {
        Ok(Health {
            search_mode: Some(SearchMode::Bm25Only),
            drift_status: "Demo".into(),
            ..Health::default()
        })
    }

    async fn collections(&mut self) -> Result<Vec<CollectionInfo>, GuiError> {
        Ok(self
            .data
            .iter()
            .map(|(name, docs)| CollectionInfo {
                name: name.clone(),
                documents: contextra_types::try_narrow(docs.len()),
            })
            .collect())
    }

    async fn search(
        &mut self,
        collection: &str,
        query: &str,
        limit: SearchLimit,
    ) -> Result<Vec<SearchHit>, GuiError> {
        let docs = self.data.get(collection).ok_or(GuiError::NotFound)?;
        Ok(docs
            .iter()
            .filter(|(_, text)| text.contains(query))
            .take(limit.get())
            .map(|(id, _)| SearchHit {
                collection: collection.into(),
                id: id.clone(),
                score: 1.0,
                signals: vec!["text".into()],
                source: None,
            })
            .collect())
    }

    async fn document(
        &mut self,
        collection: &str,
        id: &str,
    ) -> Result<Option<DocumentView>, GuiError> {
        let docs = self.data.get(collection).ok_or(GuiError::NotFound)?;
        Ok(docs.get(id).map(|text| DocumentView {
            collection: collection.into(),
            id: id.into(),
            metadata: Some(text.clone()),
        }))
    }

    async fn delete_document(&mut self, collection: &str, id: &str) -> Result<(), GuiError> {
        self.data
            .get_mut(collection)
            .and_then(|docs| docs.remove(id))
            .map(|_| ())
            .ok_or(GuiError::NotFound)
    }

    async fn erase_plan(&mut self, target: &GuiEraseTarget) -> Result<PlanSnapshot, GuiError> {
        let documents = match target {
            GuiEraseTarget::Collection { collection } => {
                let docs = self.data.get_mut(collection).ok_or(GuiError::NotFound)?;
                let count = docs.len();
                if self.grow_on_plan {
                    docs.insert(format!("neu-{count}"), String::new());
                }
                contextra_types::try_narrow(count)
            }
            GuiEraseTarget::Document { .. } => Some(1),
        };
        Ok(PlanSnapshot {
            target: target.clone(),
            rules: 1,
            documents,
            unprovenanced: 0,
            layers: BTreeSet::from(["text".to_string()]),
        })
    }

    async fn erase(
        &mut self,
        target: &GuiEraseTarget,
        _reason: &str,
    ) -> Result<EraseStatusView, GuiError> {
        match target {
            GuiEraseTarget::Collection { collection } => {
                self.data.remove(collection).ok_or(GuiError::NotFound)?;
            }
            GuiEraseTarget::Document { collection, id } => {
                self.delete_document(collection, id).await?;
            }
        }
        Ok(Self::status(ErasureId::new([1; 16])))
    }

    async fn erase_status(&mut self, id: ErasureId) -> Result<EraseStatusView, GuiError> {
        Ok(Self::status(id))
    }

    async fn close(self) -> Result<(), GuiError> {
        Ok(())
    }
}
