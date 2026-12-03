//! Reiter „Diagnose“ (nur lesend).

use eframe::egui;

use crate::actions::UiAction;
use crate::state::{DbState, UiState};

pub(super) fn show(ui: &mut egui::Ui, state: &UiState, actions: &mut Vec<UiAction>) {
    if ui.button("Aktualisieren").clicked() {
        actions.push(UiAction::Refresh);
    }
    if let DbState::Ready(health) = &state.db {
        ui.label(format!("Driftstatus: {}", health.drift_status));
        ui.label(format!(
            "Vektoren (Collection default): {}",
            health.default_vectors
        ));
        ui.label(format!("SSTables: {} Bytes", health.storage_bytes));
        ui.label(format!("MemTables: {} Bytes", health.memtable_bytes));
    }
}
