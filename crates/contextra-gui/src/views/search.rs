//! Reiter „Suche“.

use eframe::egui;

use super::{Tab, ViewState};
use crate::actions::UiAction;
use crate::state::{DbState, UiState};
use crate::{api::SearchLimit, api::SearchMode, text};

pub(super) fn show(
    ui: &mut egui::Ui,
    state: &UiState,
    view: &mut ViewState,
    actions: &mut Vec<UiAction>,
) {
    if matches!(&state.db, DbState::Ready(h) if h.search_mode == Some(SearchMode::Bm25Only)) {
        ui.label(text::BM25_ONLY);
    }
    ui.horizontal(|ui| {
        ui.text_edit_singleline(&mut view.query);
        ui.add(egui::DragValue::new(&mut view.k).range(1..=SearchLimit::MAX));
        if ui.button("Suchen").clicked() {
            actions.push(UiAction::Search {
                query: view.query.clone(),
                k: view.k,
            });
        }
    });
    if state.search_done && state.hits.is_empty() {
        ui.label(text::NO_HITS);
    }
    for hit in &state.hits {
        ui.group(|ui| {
            ui.label(format!(
                "{} / {} · {:.2}",
                hit.collection, hit.id, hit.score
            ));
            ui.label(hit.signals.join(", "));
            ui.label(hit.source.as_deref().unwrap_or(text::NO_SOURCE));
            if ui.button("Dokument öffnen").clicked() {
                view.tab = Tab::Document;
                actions.push(UiAction::OpenDocument {
                    collection: hit.collection.clone(),
                    id: hit.id.clone(),
                });
            }
        });
    }
}
