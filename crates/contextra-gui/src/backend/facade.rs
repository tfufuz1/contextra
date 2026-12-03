//! Backend über die Fassade `contextra`. Öffnen, Zustand, Collections und Schließen sind
//! echt; alles Übrige ist Platzhalter mit Paketangabe (`PLAN.md` §13).

use std::path::{Path, PathBuf};

use contextra::Contextra;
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
        _collection: &str,
        _query: &str,
        _limit: SearchLimit,
    ) -> Result<Vec<SearchHit>, GuiError> {
        // G.1: `Collection::search_text` (nicht `Contextra::search_text`: nur `default`).
        // `collection_for_tenant` legt fehlende Collections an: vorher Liste prüfen.
        Err(GuiError::NotImplemented("G.1"))
    }

    async fn document(
        &mut self,
        _collection: &str,
        _id: &str,
    ) -> Result<Option<DocumentView>, GuiError> {
        // G.1: Snapshot-Lesen, nicht `Collection::get` (liest bei `u64::MAX`, P3).
        Err(GuiError::NotImplemented("G.1"))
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
