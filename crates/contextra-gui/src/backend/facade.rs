//! Backend über die Fassade `contextra`. Öffnen, Zustand, Collections und Schließen sind
//! echt; alles Übrige ist Platzhalter mit Paketangabe (`PLAN.md` §13).

use std::path::{Path, PathBuf};

use contextra::{Contextra, Document, SearchResult};
use contextra_types::{ErasureId, TenantId};

use super::Backend;
use crate::api::{
    CollectionInfo, DocumentView, EraseStatusView, GuiEraseTarget, Health, PlanSnapshot, SearchHit,
    SearchLimit, SearchMode,
};
use crate::error::GuiError;

/// Standard-Mandant der Oberfläche, wie beim MCP-Server (`D-37`).
const GUI_TENANT: u64 = 1;

/// Besitzt die einzige Datenbankinstanz des Prozesses.
pub struct FacadeBackend {
    db: Contextra,
    data_dir: PathBuf,
    tenant: TenantId,
}

impl FacadeBackend {
    /// Öffnet die Datenbank.
    ///
    /// # Errors
    /// [`GuiError::Locked`], wenn ein anderer Prozess das Verzeichnis hält, sonst
    /// der abgebildete Engine-Fehler.
    pub async fn open(data_dir: &Path) -> Result<Self, GuiError> {
        let tenant = TenantId::try_new(GUI_TENANT).map_err(|_| GuiError::Internal)?;
        let db = contextra::open(data_dir)
            .await
            .map_err(|e| GuiError::from_engine(&e, data_dir))?;
        Ok(Self {
            db,
            data_dir: data_dir.to_path_buf(),
            tenant,
        })
    }
    /// Prüft, dass die Collection in der Liste steht. `collection_for_tenant` würde eine
    /// fehlende Collection anlegen, die Oberfläche darf beim Lesen nichts erzeugen (GU-5).
    async fn require_known(&self, collection: &str) -> Result<(), GuiError> {
        let names = self
            .db
            .list_collections_for_tenant(self.tenant)
            .await
            .map_err(|e| GuiError::from_engine(&e, &self.data_dir))?;
        if names.iter().any(|name| name == collection) {
            Ok(())
        } else {
            Err(GuiError::NotFound)
        }
    }
}

/// Höchstlänge der angezeigten Metadaten in Zeichen. Schützt die Ansicht vor Riesendokumenten.
const MAX_METADATA_CHARS: usize = 64 * 1024;

/// Bildet ein Engine-Ergebnis auf einen Treffer ab. Die Quelle kommt aus dem Metadatum
/// `source`, sofern es ein String ist; alles andere gilt als „keine Quelle gespeichert“.
fn hit_from(collection: &str, result: SearchResult) -> SearchHit {
    let source = result
        .metadata
        .as_ref()
        .and_then(|meta| meta.get("source"))
        .and_then(|value| value.as_str())
        .map(str::to_owned);
    SearchHit {
        collection: collection.to_owned(),
        id: result.id,
        score: result.score,
        signals: result.matched_signals,
        source,
    }
}

/// Bildet ein Dokument auf die Anzeige ab. Metadaten erscheinen als eingerückter JSON-Text
/// und sind gekürzt; sie bleiben Klartext und werden nie interpretiert.
fn view_from(collection: &str, document: Document) -> DocumentView {
    let metadata = document.metadata.map(|value| {
        format!("{value:#}")
            .chars()
            .take(MAX_METADATA_CHARS)
            .collect()
    });
    DocumentView {
        collection: collection.to_owned(),
        id: document.id,
        metadata,
    }
}

impl Backend for FacadeBackend {
    async fn health(&mut self) -> Result<Health, GuiError> {
        let stats = self
            .db
            .stats()
            .await
            .map_err(|e| GuiError::from_engine(&e, &self.data_dir))?;
        Ok(Health {
            // Die Oberfläche richtet noch keinen Embedding-Provider ein (V4).
            search_mode: Some(SearchMode::Bm25Only),
            drift_status: stats.drift_status,
            default_vectors: stats.index_stats.num_vectors,
            storage_bytes: stats.storage_stats.total_size_bytes,
            memtable_bytes: stats.storage_stats.memtable_size_bytes,
        })
    }

    async fn collections(&mut self) -> Result<Vec<CollectionInfo>, GuiError> {
        let names = self
            .db
            .list_collections_for_tenant(self.tenant)
            .await
            .map_err(|e| GuiError::from_engine(&e, &self.data_dir))?;
        Ok(names
            .into_iter()
            .map(|name| CollectionInfo {
                name,
                documents: None,
            })
            .collect())
    }

    async fn search(
        &mut self,
        collection: &str,
        query: &str,
        limit: SearchLimit,
    ) -> Result<Vec<SearchHit>, GuiError> {
        // GU-2: ohne Embedder reine Stichwortsuche über den Query-Builder. Es gibt keinen
        // stillen Rückfall; ein Fehler der Engine wird angezeigt (GU-4).
        self.require_known(collection).await?;
        let col = self
            .db
            .collection_for_tenant(collection, self.tenant)
            .await
            .map_err(|e| GuiError::from_engine(&e, &self.data_dir))?;
        let results = col
            .query()
            .text(query)
            .k(limit.get())
            .execute()
            .await
            .map_err(|e| GuiError::from_engine(&e, &self.data_dir))?;
        Ok(results
            .into_iter()
            .map(|result| hit_from(collection, result))
            .collect())
    }

    async fn document(
        &mut self,
        collection: &str,
        id: &str,
    ) -> Result<Option<DocumentView>, GuiError> {
        // GU-1: Snapshot-Lesen. `snapshot_seq` liefert die letzte committete Sequenz und
        // propagiert Speicherfehler, statt auf `u64::MAX` zu fallen (P3).
        self.require_known(collection).await?;
        let col = self
            .db
            .collection_for_tenant(collection, self.tenant)
            .await
            .map_err(|e| GuiError::from_engine(&e, &self.data_dir))?;
        let seq = col
            .snapshot_seq()
            .await
            .map_err(|e| GuiError::from_engine(&e, &self.data_dir))?;
        let document = col
            .get_at_snapshot(id, seq)
            .await
            .map_err(|e| GuiError::from_engine(&e, &self.data_dir))?;
        Ok(document.map(|doc| view_from(collection, doc)))
    }

    async fn delete_document(&mut self, _collection: &str, _id: &str) -> Result<(), GuiError> {
        Err(GuiError::NotImplemented("G.2"))
    }

    async fn erase_plan(&mut self, _target: &GuiEraseTarget) -> Result<PlanSnapshot, GuiError> {
        Err(GuiError::NotImplemented("G.2"))
    }

    async fn erase(
        &mut self,
        _target: &GuiEraseTarget,
        _reason: &str,
    ) -> Result<EraseStatusView, GuiError> {
        Err(GuiError::NotImplemented("G.2"))
    }

    async fn erase_status(&mut self, _id: ErasureId) -> Result<EraseStatusView, GuiError> {
        Err(GuiError::NotImplemented("G.2"))
    }

    async fn close(self) -> Result<(), GuiError> {
        let data_dir = self.data_dir;
        self.db
            .close()
            .await
            .map_err(|e| GuiError::from_engine(&e, &data_dir))
    }
}
