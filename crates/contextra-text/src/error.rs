//! Fehlerdefinitionen für `contextra-text` (Klasse A / SPEC §4.1).

use thiserror::Error;

/// Typisierter Fehler für Textanalyse, Postings und Bewertung.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum TextError {
    /// Ungültige Eingabedaten (z. B. leere/ungültige Abfrage, ungültige Scoring-Parameter).
    #[error("ungültige Eingabedaten: {0}")]
    InvalidInput(String),

    /// Überschreitung von Kapazitäts- oder Längengrenzen (z. B. MAX_TEXT_BYTES).
    #[error("Kapazitätsgrenze überschritten: gefordert {requested}, maximal {maximum}")]
    CapacityExceeded {
        /// Geforderte Größe oder Länge.
        requested: usize,
        /// Maximal zulässige Grenze.
        maximum: usize,
    },

    /// Ein Slot wurde mit abweichendem Inhalt erneut eingefügt (D-88).
    #[error("Slot {0} ist mit anderem Inhalt belegt")]
    StateConflict(u32),

    /// Beschädigte Segmentdaten.
    #[error("beschädigtes Textsegment: {0}")]
    Corrupt(&'static str),
}

/// Einheitlicher Result-Typ für `contextra-text`.
pub type Result<T> = core::result::Result<T, TextError>;

impl From<TextError> for contextra_types::ContextraError {
    fn from(err: TextError) -> Self {
        match err {
            TextError::InvalidInput(msg) => {
                contextra_types::ContextraError::InvalidInput(msg.into())
            }
            TextError::CapacityExceeded { requested, maximum } => {
                contextra_types::ContextraError::InvalidInput(
                    format!(
                        "Kapazitätsgrenze überschritten: gefordert {requested}, maximal {maximum}"
                    )
                    .into(),
                )
            }
            e @ TextError::StateConflict(_) => {
                contextra_types::ContextraError::Internal(e.to_string().into())
            }
            e @ TextError::Corrupt(_) => {
                contextra_types::ContextraError::Storage(e.to_string().into())
            }
        }
    }
}
