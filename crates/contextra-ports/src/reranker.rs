//! Reranker-Port für die Nachsortierung mit einem Cross-Encoder (`SPEC §8.2`, `D-124`).
//!
//! Netz-Port: die Methode ist `async`, aber ohne `tokio`-Typen (I-PORT-1). Der Future ist
//! `Send`, damit ein Aufrufer ihn auf einem Multi-Thread-Executor spawnen kann.
//!
//! Das Zeitlimit (`SPEC §11`: Rerank 10 s) legt der Aufrufer um den Future; der Port kennt keine
//! eigene Frist. Ein Port-Feld für Frist oder Rückmeldung gibt es nicht (PLAN Schritt 4).

use crate::ContextraError;

/// Bewertet Dokumente zu einer Anfrage mit einem Cross-Encoder.
///
/// Vertrag:
/// - Liefert genau einen Score je Dokument, in Eingabereihenfolge (`docs[i]` → `scores[i]`).
/// - Höherer Score = relevanter. Die Sortierung übernimmt der Aufrufer.
/// - Bei einem Fehler gibt es keinen Teilerfolg: `Err` statt halber Liste.
/// - Ein abgebrochener Future hinterlässt keinen Zustand, weil der Port zustandslos ist.
pub trait Reranker: Send + Sync {
    /// Berechnet je Dokument einen Relevanz-Score zur Anfrage `query`.
    fn rerank(
        &self,
        query: &str,
        docs: &[&str],
    ) -> impl std::future::Future<Output = Result<Vec<f32>, ContextraError>> + Send;
}
