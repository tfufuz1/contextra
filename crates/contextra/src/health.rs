//! # Modul: health
//!
//! **Zweck:** Zustandsabfragen, die `cli` und `mcp` ohne Engine-Kante brauchen (I-FAS-1).
//! Freie Funktionen, weil `Contextra` das Methodenlimit erreicht hat (`I-FAS-2`).

use crate::Contextra;

/// `true`, solange Textsuchen Treffer vermissen können: Der Textindex wird nach dem Öffnen
/// noch nachgezogen, oder der Nachzug ist gescheitert (dann bis zum nächsten Öffnen).
///
/// [`Contextra::search_text`] und [`Contextra::recall`] tragen das selbst als
/// [`DegradedSignal::Text`](crate::DegradedSignal::Text) ein. Wer über
/// [`CollectionHandle`](crate::CollectionHandle) sucht, fragt hier **nach** der Suche.
#[must_use]
pub fn text_index_incomplete(db: &Contextra) -> bool {
    let health = db.engine.health();
    health.text_index_rebuilding || health.text_rebuild_failures > 0
}
