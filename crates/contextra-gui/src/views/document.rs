//! Reiter „Dokument“ (Grundgerüst, Ausbau in G.1).

use eframe::egui;

use crate::actions::{UiAction, SINGLE_DOCUMENT_DELETION_ENABLED};
use crate::state::UiState;
use crate::text;

pub(super) fn show(ui: &mut egui::Ui, state: &UiState, actions: &mut Vec<UiAction>) {
    let Some(document) = &state.document else {
        ui.label("Kein Dokument geöffnet");
        return;
    };
    ui.label(format!("{} / {}", document.collection, document.id));
    ui.label(document.metadata.as_deref().unwrap_or("keine Metadaten"));
    let delete = ui.add_enabled(
        SINGLE_DOCUMENT_DELETION_ENABLED,
        egui::Button::new("Dokument löschen"),
    );
    if delete.clicked() {
        // G.2: Bestätigungsdialog, bevor diese Aktion gesendet wird.
        actions.push(UiAction::DeleteDocument {
            collection: document.collection.clone(),
            id: document.id.clone(),
        });
    }
    if !SINGLE_DOCUMENT_DELETION_ENABLED {
        ui.label(text::SINGLE_DELETE_DISABLED);
    }
}
