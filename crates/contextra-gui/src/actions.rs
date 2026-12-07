//! Einziger Ort, an dem Commands entstehen: aus einer [`UiAction`], also einem Nutzerklick.
//! Nie aus Dokumentinhalt, Metadaten oder Trefferdaten.

use contextra_types::ErasureId;

use crate::api::{CmdId, Command, GuiEraseTarget, SearchLimit};
use crate::state::UiState;

/// Einzellöschung bleibt gesperrt, bis das atomare Dokumentmodell (`D-49`, WP `F0.3`)
/// umgesetzt ist. Das gilt für `delete` **und** `erase` auf Dokumentebene: Beide lösen
/// heute nur den Basisschlüssel auf, Chunks `{id}:chunk:{i}` blieben auffindbar.
pub const SINGLE_DOCUMENT_DELETION_ENABLED: bool = false;

/// Nutzerklick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    /// Collections und Zustand neu laden.
    Refresh,
    /// Collection auswählen.
    SelectCollection(String),
    /// Suchen.
    Search {
        /// Suchtext.
        query: String,
        /// Trefferzahl.
        k: usize,
    },
    /// Treffer öffnen.
    OpenDocument {
        /// Collection.
        collection: String,
        /// Dokument-ID.
        id: String,
    },
    /// Dokument löschen.
    DeleteDocument {
        /// Collection.
        collection: String,
        /// Dokument-ID.
        id: String,
    },
    /// Löschplan anzeigen.
    ShowErasePlan(GuiEraseTarget),
    /// „Endgültig löschen“ im Dialog; wirkt nur auf den angezeigten Plan.
    ConfirmErase {
        /// Begründung.
        reason: String,
    },
    /// Dialog abbrechen.
    CancelErase,
    /// Löschstatus abfragen.
    PollEraseStatus(ErasureId),
}

/// Warum aus einer Aktion kein Command wurde.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejected {
    /// Leerer Suchtext.
    EmptyQuery,
    /// `k` außerhalb 1 bis 50.
    LimitOutOfRange,
    /// Keine Collection gewählt.
    NoCollection,
    /// Einzellöschung gesperrt.
    SingleDocumentDeletionDisabled,
    /// Kein Löschplan angezeigt.
    NoPlan,
}

/// Vergibt monotone Command-Kennungen.
#[derive(Debug, Default)]
pub struct Dispatcher {
    last: u64,
}

impl Dispatcher {
    fn next_id(&mut self) -> CmdId {
        self.last = self.last.saturating_add(1);
        CmdId(self.last)
    }

    /// Wandelt eine Aktion in Commands; reine UI-Aktionen ergeben keinen Command.
    ///
    /// # Errors
    /// [`Rejected`] bei ungültiger oder gesperrter Aktion; der Zustand bleibt unverändert.
    pub fn dispatch(
        &mut self,
        state: &mut UiState,
        action: UiAction,
    ) -> Result<Vec<Command>, Rejected> {
        Ok(match action {
            UiAction::Refresh => vec![
                Command::ListCollections { id: self.next_id() },
                Command::Health { id: self.next_id() },
            ],
            UiAction::SelectCollection(name) => {
                state.selected = Some(name);
                state.hits.clear();
                state.document = None;
                state.latest_search = None;
                state.search_done = false;
                Vec::new()
            }
            UiAction::Search { query, k } => {
                let collection = state.selected.clone().ok_or(Rejected::NoCollection)?;
                if query.trim().is_empty() {
                    return Err(Rejected::EmptyQuery);
                }
                let limit = SearchLimit::new(k).ok_or(Rejected::LimitOutOfRange)?;
                let id = self.next_id();
                state.latest_search = Some(id);
                state.search_done = false;
                vec![Command::Search {
                    id,
                    collection,
                    query,
                    limit,
                }]
            }
            UiAction::OpenDocument { collection, id } => vec![Command::GetDocument {
                id: self.next_id(),
                collection,
                doc_id: id,
            }],
            UiAction::DeleteDocument { collection, id } => {
                if !SINGLE_DOCUMENT_DELETION_ENABLED {
                    return Err(Rejected::SingleDocumentDeletionDisabled);
                }
                vec![Command::DeleteDocument {
                    id: self.next_id(),
                    collection,
                    doc_id: id,
                }]
            }
            UiAction::ShowErasePlan(target) => {
                if matches!(target, GuiEraseTarget::Document { .. })
                    && !SINGLE_DOCUMENT_DELETION_ENABLED
                {
                    return Err(Rejected::SingleDocumentDeletionDisabled);
                }
                state.plan = None;
                vec![Command::ErasePlan {
                    id: self.next_id(),
                    target,
                }]
            }
            UiAction::ConfirmErase { reason } => {
                // `take`: ein Doppelklick kann nicht zweimal löschen.
                let expected = state.plan.take().ok_or(Rejected::NoPlan)?;
                vec![Command::EraseExecute {
                    id: self.next_id(),
                    expected,
                    reason,
                }]
            }
            UiAction::CancelErase => {
                state.plan = None;
                Vec::new()
            }
            UiAction::PollEraseStatus(erasure_id) => vec![Command::EraseStatus {
                id: self.next_id(),
                erasure_id,
            }],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::PlanSnapshot;

    fn search(k: usize, query: &str) -> Result<Vec<Command>, Rejected> {
        let mut state = UiState {
            selected: Some("c".into()),
            ..UiState::default()
        };
        let action = UiAction::Search {
            query: query.into(),
            k,
        };
        Dispatcher::default().dispatch(&mut state, action)
    }

    #[test]
    fn search_bounds() {
        assert_eq!(search(0, "q"), Err(Rejected::LimitOutOfRange));
        assert_eq!(search(51, "q"), Err(Rejected::LimitOutOfRange));
        assert_eq!(search(1, "  "), Err(Rejected::EmptyQuery));
        assert_eq!(search(50, "q").map(|c| c.len()), Ok(1));
    }

    #[test]
    fn single_document_deletion_is_blocked_for_delete_and_erase() {
        let mut state = UiState::default();
        let mut dispatcher = Dispatcher::default();
        let delete = UiAction::DeleteDocument {
            collection: "c".into(),
            id: "d".into(),
        };
        let erase = UiAction::ShowErasePlan(GuiEraseTarget::Document {
            collection: "c".into(),
            id: "d".into(),
        });
        for action in [delete, erase] {
            assert_eq!(
                dispatcher.dispatch(&mut state, action),
                Err(Rejected::SingleDocumentDeletionDisabled)
            );
        }
    }

    #[test]
    fn confirm_needs_a_shown_plan_and_consumes_it() {
        let mut state = UiState::default();
        let mut dispatcher = Dispatcher::default();
        let confirm = UiAction::ConfirmErase { reason: "r".into() };
        assert_eq!(
            dispatcher.dispatch(&mut state, confirm.clone()),
            Err(Rejected::NoPlan)
        );
        state.plan = Some(PlanSnapshot {
            target: GuiEraseTarget::Collection {
                collection: "c".into(),
            },
            rules: 1,
            documents: None,
            unprovenanced: 0,
            layers: Default::default(),
        });
        let sent = dispatcher.dispatch(&mut state, confirm.clone());
        assert_eq!(sent.map(|c| c.len()), Ok(1));
        assert_eq!(
            dispatcher.dispatch(&mut state, confirm),
            Err(Rejected::NoPlan)
        );
    }
}
