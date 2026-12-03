//! Schnittstelle zwischen Worker und Datenbank. Implementierer füllen [`facade`].

use crate::api::{
    CollectionInfo, DocumentView, EraseStatusView, GuiEraseTarget, Health, PlanSnapshot, SearchHit,
    SearchLimit,
};
use crate::error::GuiError;
use contextra_types::ErasureId;

pub mod facade;
#[cfg(any(test, feature = "mock"))]
pub mod mock;

/// Datenbankoperationen aus Sicht der Oberfläche. Läuft ausschließlich im Worker-Thread,
/// deshalb ohne `Send`-Schranke auf den Futures.
#[allow(async_fn_in_trait)]
pub trait Backend {
    /// Zustand der Datenbank.
    async fn health(&mut self) -> Result<Health, GuiError>;
    /// Collections.
    async fn collections(&mut self) -> Result<Vec<CollectionInfo>, GuiError>;
    /// Suche in einer vorhandenen Collection.
    async fn search(
        &mut self,
        collection: &str,
        query: &str,
        limit: SearchLimit,
    ) -> Result<Vec<SearchHit>, GuiError>;
    /// Dokument lesen.
    async fn document(
        &mut self,
        collection: &str,
        id: &str,
    ) -> Result<Option<DocumentView>, GuiError>;
    /// Dokument löschen.
    async fn delete_document(&mut self, collection: &str, id: &str) -> Result<(), GuiError>;
    /// Löschplan ohne Wirkung.
    async fn erase_plan(&mut self, target: &GuiEraseTarget) -> Result<PlanSnapshot, GuiError>;
    /// Löschen. Der Planvergleich geschieht vorher im Worker.
    async fn erase(
        &mut self,
        target: &GuiEraseTarget,
        reason: &str,
    ) -> Result<EraseStatusView, GuiError>;
    /// Löschstatus.
    async fn erase_status(&mut self, id: ErasureId) -> Result<EraseStatusView, GuiError>;
    /// Schließt die Datenbank und gibt die Sperre frei.
    async fn close(self) -> Result<(), GuiError>;
}
