//! Reiter „Löschen“ (Grundgerüst, Ausbau in G.2).

use eframe::egui;

use super::ViewState;
use crate::actions::UiAction;
use crate::api::GuiEraseTarget;
use crate::state::UiState;
use crate::text;

pub(super) fn show(
    ui: &mut egui::Ui,
    state: &UiState,
    view: &mut ViewState,
    actions: &mut Vec<UiAction>,
) {
    if let Some(collection) = &state.selected {
        if ui.button("Löschplan anzeigen").clicked() {
            actions.push(UiAction::ShowErasePlan(GuiEraseTarget::Collection {
                collection: collection.clone(),
            }));
        }
    } else {
        ui.label("Bitte eine Collection wählen");
    }
    if let Some(plan) = &state.plan {
        ui.group(|ui| {
            ui.heading("Löschen bestätigen");
            ui.label(text::erase_dialog(plan));
            ui.label("Begründung:");
            ui.text_edit_singleline(&mut view.reason);
            ui.horizontal(|ui| {
                if ui.button("Abbrechen").clicked() {
                    actions.push(UiAction::CancelErase);
                }
                if ui.button("Endgültig löschen").clicked() {
                    actions.push(UiAction::ConfirmErase {
                        reason: view.reason.clone(),
                    });
                }
            });
        });
    }
    if let Some(status) = &state.erase_status {
        // G.2: Status im Hintergrund pollen statt per Klick.
        ui.label(format!("Sperre aktiv (G1): {}", yes_no(status.gated)));
        ui.label(format!(
            "Physisch bereinigt (G3): {}",
            yes_no(status.purged)
        ));
        if ui.button("Status aktualisieren").clicked() {
            actions.push(UiAction::PollEraseStatus(status.id));
        }
    }
}

fn yes_no(value: bool) -> &'static str {
    if value {
        "ja"
    } else {
        "noch nicht"
    }
}
