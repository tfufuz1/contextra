//! Rangmetriken für Fragen mit genau einer bekannten Fundstelle (E6).

use crate::r1::SplitMix;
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

/// Beitrag jeder Frage zu (Recall@k, MRR@k, nDCG@k).
#[must_use]
#[allow(clippy::cast_precision_loss)] // Ränge < 2^52
pub fn per_query(ranks: &[Option<usize>], k: usize) -> Vec<[f64; 3]> {
    ranks
        .iter()
        .map(|rank| match rank {
            Some(r) if (1..=k).contains(r) => {
                [1.0, 1.0 / *r as f64, 1.0 / (*r as f64 + 1.0).log2()]
            }
            _ => [0.0; 3],
        })
        .collect()
}

/// Mittlere Differenz `a - b` mit 95-%-Intervall aus gepaartem Bootstrap.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Difference {
    pub mean: f64,
    pub low: f64,
    pub high: f64,
}

/// Zieht `resamples`-mal Fragen mit Zurücklegen; beide Varianten behalten dieselben Fragen.
///
/// `a` und `b` sind Werte je Frage in gleicher Reihenfolge.
#[must_use]
#[allow(clippy::cast_precision_loss)] // Fragenzahl < 2^52
pub fn paired_bootstrap(a: &[f64], b: &[f64], resamples: usize, seed: u64) -> Difference {
    let diffs: Vec<f64> = a.iter().zip(b).map(|(x, y)| x - y).collect();
    let n = diffs.len();
    if n == 0 || resamples == 0 {
        return Difference::default();
    }
    let mut rng = SplitMix::new(seed);
    let mut means: Vec<f64> = (0..resamples)
        .map(|_| {
            let sum: f64 = (0..n)
                .filter_map(|_| {
                    #[allow(clippy::cast_possible_truncation)] // Rest ist kleiner als n
                    let i = (rng.next_u64() % n as u64) as usize;
                    diffs.get(i)
                })
                .sum();
            sum / n as f64
        })
        .collect();
    means.sort_by(f64::total_cmp);
    let at = |per_mille: usize| {
        means
            .get((resamples - 1) * per_mille / 1000)
            .copied()
            .unwrap_or(0.0)
    };
    Difference {
        mean: diffs.iter().sum::<f64>() / n as f64,
        low: at(25),
        high: at(975),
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

    #[test]
    fn bootstrap_ist_reproduzierbar_und_trennt_klare_unterschiede() {
        let a = [1.0; 50];
        let b: Vec<f64> = (0..50).map(|i| f64::from(i % 2)).collect();
        let d = paired_bootstrap(&a, &b, 2000, 42);
        assert_eq!(d, paired_bootstrap(&a, &b, 2000, 42));
        assert!((d.mean - 0.5).abs() < 1e-12);
        assert!(d.low > 0.3 && d.high < 0.7, "{d:?}");
        let gleich = paired_bootstrap(&b, &b, 100, 42);
        assert_eq!((gleich.low, gleich.high), (0.0, 0.0));
    }
}
