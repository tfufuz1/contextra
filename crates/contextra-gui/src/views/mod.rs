//! Ansichten. Sie lesen [`UiState`] und melden Klicks als [`UiAction`]; sonst nichts.
//! Dokumentdaten werden nur als Klartext-Label gezeigt (kein Markdown, keine Links).

use eframe::egui;

use crate::actions::{Rejected, UiAction};
use crate::api::SearchMode;
use crate::state::{DbState, Notice, UiState};
use crate::text;

mod diagnostics;
mod document;
mod erase;
mod search;

/// Reiter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Tab {
    #[default]
    Search,
    Document,
    Erase,
    Diagnostics,
}

/// Eingabefelder, die nicht zum fachlichen Zustand gehören.
#[derive(Debug)]
pub(crate) struct ViewState {
    pub tab: Tab,
    pub query: String,
    pub k: usize,
    pub reason: String,
}

impl Default for ViewState {
    fn default() -> Self {
        Self {
            tab: Tab::default(),
            query: String::new(),
            k: 10,
            reason: String::new(),
        }
    }
}

pub(crate) fn rejection_text(rejected: Rejected) -> &'static str {
    match rejected {
        Rejected::EmptyQuery => "Bitte einen Suchtext eingeben",
        Rejected::LimitOutOfRange => "Trefferzahl muss zwischen 1 und 50 liegen",
        Rejected::NoCollection => "Bitte eine Collection wählen",
        Rejected::SingleDocumentDeletionDisabled => text::SINGLE_DELETE_DISABLED,
        Rejected::NoPlan => "Bitte zuerst den Löschplan anzeigen",
    }
}

pub(crate) fn header(ui: &mut egui::Ui, state: &UiState, data_dir: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(format!("Datenverzeichnis: {data_dir}"));
        ui.separator();
        match &state.db {
            DbState::Opening => ui.label("Öffnet…"),
            DbState::Ready(health) => ui.label(match health.search_mode {
                Some(SearchMode::Hybrid) => "bereit · Suche: Hybrid",
                Some(SearchMode::Bm25Only) => "bereit · Suche: BM25",
                None => "bereit",
            }),
            DbState::Locked { .. } => {
                ui.label("Gesperrt, anderer Prozess nutzt dieses Verzeichnis")
            }
            DbState::Failed(e) => ui.label(e.to_string()),
            DbState::Closing => ui.label("Schließt…"),
            DbState::Closed => ui.label("Geschlossen"),
        };
    });
}

pub(crate) fn status(ui: &mut egui::Ui, state: &UiState) {
    ui.horizontal_wrapped(|ui| {
        ui.label(state.status_line());
        ui.separator();
        match &state.notice {
            Some(Notice::Error(e)) => ui.label(e.to_string()),
            Some(Notice::PlanChanged) => ui.label(text::PLAN_CHANGED),
            Some(Notice::Deleted) => ui.label("Dokument gelöscht"),
            None => ui.label(""),
        };
    });
}

pub(crate) fn collections(ui: &mut egui::Ui, state: &UiState, actions: &mut Vec<UiAction>) {
    ui.heading("Collections");
    for info in &state.collections {
        let label = match info.documents {
            Some(n) => format!("{} ({n})", info.name),
            None => info.name.clone(),
        };
        let selected = state.selected.as_deref() == Some(info.name.as_str());
        if ui.selectable_label(selected, label).clicked() {
            actions.push(UiAction::SelectCollection(info.name.clone()));
        }
    }
}

pub(crate) fn main_area(
    ui: &mut egui::Ui,
    state: &UiState,
    view: &mut ViewState,
    actions: &mut Vec<UiAction>,
) {
    ui.horizontal(|ui| {
        ui.selectable_value(&mut view.tab, Tab::Search, "Suche");
        ui.selectable_value(&mut view.tab, Tab::Document, "Dokument");
        ui.selectable_value(&mut view.tab, Tab::Erase, "Löschen");
        ui.selectable_value(&mut view.tab, Tab::Diagnostics, "Diagnose");
    });
    ui.separator();
    if !matches!(state.db, DbState::Ready(_)) {
        return;
    }
    match view.tab {
        Tab::Search => search::show(ui, state, view, actions),
        Tab::Document => document::show(ui, state, actions),
        Tab::Erase => erase::show(ui, state, view, actions),
        Tab::Diagnostics => diagnostics::show(ui, state, actions),
    }
}
