//! Rangmetriken für Fragen mit genau einer bekannten Fundstelle (E6).

use serde::{Deserialize, Serialize};

/// Mittelwerte über alle Fragen bei Abschneiden nach `k` Treffern.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct RankMetrics {
    pub questions: usize,
    pub recall: f64,
    pub mrr: f64,
    pub ndcg: f64,
}

/// `ranks`: je Frage die Position (ab 1) der Fundstelle, `None` ohne Treffer.
///
/// Mit genau einer relevanten Fundstelle ist der ideale DCG 1, also nDCG = 1 / log2(Rang + 1).
#[must_use]
#[allow(clippy::cast_precision_loss)] // Fragenzahl und Ränge < 2^52
pub fn rank_metrics(ranks: &[Option<usize>], k: usize) -> RankMetrics {
    let n = ranks.len().max(1) as f64;
    let (mut recall, mut mrr, mut ndcg) = (0.0, 0.0, 0.0);
    for rank in ranks.iter().flatten().filter(|&&r| r >= 1 && r <= k) {
        recall += 1.0;
        mrr += 1.0 / *rank as f64;
        ndcg += 1.0 / (*rank as f64 + 1.0).log2();
    }
    RankMetrics {
        questions: ranks.len(),
        recall: recall / n,
        mrr: mrr / n,
        ndcg: ndcg / n,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kennzahlen_mit_bekannten_raengen() {
        // Rang 1, Rang 3, nicht gefunden, Rang 11 (jenseits von k).
        let m = rank_metrics(&[Some(1), Some(3), None, Some(11)], 10);
        assert_eq!(m.questions, 4);
        assert!((m.recall - 0.5).abs() < 1e-12);
        assert!((m.mrr - (1.0 + 1.0 / 3.0) / 4.0).abs() < 1e-12);
        assert!((m.ndcg - (1.0 + 0.5) / 4.0).abs() < 1e-12);
    }
}
