//! Compile- und Laufzeit-Vertrag für den `Reranker`-Port (`PLAN` `contextra-ports` Schritt 4, `D-127`).
//!
//! Der Mock implementiert den Port mit `async fn`. Mit der alten Signatur (`BoxFuture`,
//! `Vec<RerankResult>`) lässt sich dieser Test nicht übersetzen; das ist der rote Zustand.

#![allow(clippy::expect_used)] // Testcode: ein fehlgeschlagenes Rerank ist ein Testfehler.

use contextra_ports::reranker::Reranker;
use contextra_types::ContextraError;

/// Deterministischer Mock: Score = Zeichenlänge des Dokuments.
struct LaengenRanker;

impl Reranker for LaengenRanker {
    async fn rerank(&self, _query: &str, docs: &[&str]) -> Result<Vec<f32>, ContextraError> {
        Ok(docs.iter().map(|d| d.len() as f32).collect())
    }
}

/// Der Future eines Rerankers muss `Send` sein, sonst lässt er sich nicht auf einem
/// Multi-Thread-Executor (z. B. Tokio) spawnen. Das prüft der Compiler hier.
fn rerank_future_ist_send<R: Reranker>(r: &R) {
    fn ist_send<T: Send>(_: &T) {}
    let f = r.rerank("q", &[]);
    ist_send(&f);
}

#[tokio::test]
async fn rerank_liefert_einen_score_je_dokument_in_eingabereihenfolge() {
    let scores = LaengenRanker
        .rerank("frage", &["a", "bbb", ""])
        .await
        .expect("rerank");
    assert_eq!(scores, vec![1.0, 3.0, 0.0]);
}

#[test]
fn rerank_future_ist_send_fuer_mock() {
    rerank_future_ist_send(&LaengenRanker);
}
