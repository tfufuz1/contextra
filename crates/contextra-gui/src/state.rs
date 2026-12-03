//! Zustand der Oberfläche und seine Übergänge. Rein und ohne Display testbar.

use std::path::PathBuf;

use crate::api::{
    CmdId, CollectionInfo, DocumentView, EraseStatusView, Event, Health, PlanSnapshot, Reply,
    SearchHit,
};
use crate::error::GuiError;

/// Lebenszyklus der Datenbank.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum DbState {
    /// Wird geöffnet.
    #[default]
    Opening,
    /// Bereit.
    Ready(Health),
    /// Anderer Prozess hält die Sperre.
    Locked {
        /// Datenverzeichnis.
        data_dir: PathBuf,
    },
    /// Öffnen fehlgeschlagen.
    Failed(GuiError),
    /// Wird geschlossen.
    Closing,
    /// Geschlossen.
    Closed,
}

/// Hinweis an den Nutzer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// Fehler einer Aktion.
    Error(GuiError),
    /// Datenlage hat sich geändert; Plan neu prüfen.
    PlanChanged,
    /// Dokument gelöscht.
    Deleted,
}

/// Gesamter Anzeigezustand.
#[derive(Debug, Default)]
pub struct UiState {
    /// Datenbankzustand.
    pub db: DbState,
    /// Seitenleiste.
    pub collections: Vec<CollectionInfo>,
    /// Ausgewählte Collection.
    pub selected: Option<String>,
    /// Treffer der neuesten Suche.
    pub hits: Vec<SearchHit>,
    /// Kennung der neuesten Suche; ältere Antworten werden verworfen.
    pub latest_search: Option<CmdId>,
    /// Geöffnetes Dokument.
    pub document: Option<DocumentView>,
    /// Zuletzt angezeigter Löschplan.
    pub plan: Option<PlanSnapshot>,
    /// Löschstatus.
    pub erase_status: Option<EraseStatusView>,
    /// Aktueller Hinweis.
    pub notice: Option<Notice>,
}

impl UiState {
    /// Verarbeitet ein Event des Workers.
    pub fn apply(&mut self, event: Event) {
        match event {
            Event::Opened(health) => self.db = DbState::Ready(health),
            Event::OpenFailed(GuiError::Locked { data_dir }) => {
                self.db = DbState::Locked { data_dir };
            }
            Event::OpenFailed(e) => self.db = DbState::Failed(e),
            Event::Closed(result) => {
                self.db = DbState::Closed;
                if let Err(e) = result {
                    self.notice = Some(Notice::Error(e));
                }
            }
            // Fehler lassen den Löschplan bestehen; es folgt keine automatische Aktion.
            Event::Done { result: Err(e), .. } => self.notice = Some(Notice::Error(e)),
            Event::Done {
                id,
                result: Ok(reply),
            } => self.apply_reply(id, reply),
        }
    }

    fn apply_reply(&mut self, id: CmdId, reply: Reply) {
        match reply {
            Reply::Collections(collections) => self.collections = collections,
            Reply::Health(health) => self.db = DbState::Ready(health),
            Reply::Hits(hits) => {
                if self.latest_search == Some(id) {
                    self.hits = hits;
                }
            }
            Reply::Document(Some(document)) => self.document = Some(document),
            Reply::Document(None) => {
                self.document = None;
                self.notice = Some(Notice::Error(GuiError::NotFound));
            }
            Reply::Deleted => {
                self.document = None;
                self.notice = Some(Notice::Deleted);
            }
            Reply::Plan(plan) => self.plan = Some(plan),
            Reply::PlanChanged => {
                self.plan = None;
                self.notice = Some(Notice::PlanChanged);
            }
            Reply::Erase(status) => {
                self.plan = None;
                self.erase_status = Some(status);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locked_open_has_its_own_state() {
        let mut state = UiState::default();
        state.apply(Event::OpenFailed(GuiError::Locked {
            data_dir: "/d".into(),
        }));
        assert!(matches!(state.db, DbState::Locked { .. }));
        state.apply(Event::OpenFailed(GuiError::Corrupt));
        assert_eq!(state.db, DbState::Failed(GuiError::Corrupt));
    }

    #[test]
    fn stale_search_reply_is_dropped() {
        let mut state = UiState {
            latest_search: Some(CmdId(2)),
            ..UiState::default()
        };
        let hit = SearchHit {
            collection: "c".into(),
            id: "a".into(),
            score: 1.0,
            signals: Vec::new(),
            source: None,
        };
        state.apply(Event::Done {
            id: CmdId(1),
            result: Ok(Reply::Hits(vec![hit.clone()])),
        });
        assert!(state.hits.is_empty());
        state.apply(Event::Done {
            id: CmdId(2),
            result: Ok(Reply::Hits(vec![hit])),
        });
        assert_eq!(state.hits.len(), 1);
    }
}
