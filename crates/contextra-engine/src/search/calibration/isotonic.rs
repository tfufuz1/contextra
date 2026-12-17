//! Isotonische Kalibrierung per PAVA (Pool-Adjacent-Violators-Algorithmus).
//!
//! Reine Berechnung: keine Uhr, keine Logausgabe. Eine Änderung der
//! Konfiguration meldet der Aufrufer über [`IsotonicCalibrator::invalidate_on_config_change`]
//! mit einem `u64`-Fingerabdruck.

use std::cmp::Ordering;
use std::collections::VecDeque;

const ECE_BINS: u32 = 10;
const DEFAULT_WARMUP_REQUIRED: usize = 50;
const DEFAULT_MAX_OBSERVATIONS: usize = 2000;
const REBUILD_THRESHOLD_NEW_OBS: usize = 10;

/// Zählwert saturierend nach `f64`.
fn count_f64(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "Wahrscheinlichkeiten und Scores liegen im f32-Bereich"
)]
fn to_f32(v: f64) -> f32 {
    v as f32
}

/// Isotonischer Kalibrierer.
#[derive(Debug, Clone)]
pub struct IsotonicCalibrator {
    observations: VecDeque<(f32, bool)>,
    warmup_required: usize,
    max_observations: usize,
    /// `(größter Score im Block, kalibrierte Wahrscheinlichkeit)`.
    cached_model: Option<Vec<(f32, f32)>>,
    model_dirty: bool,
    observations_since_rebuild: usize,
    fingerprint: Option<u64>,
    rebuilds: u64,
    cached_ece: Option<f32>,
}

impl Default for IsotonicCalibrator {
    fn default() -> Self {
        Self::new(DEFAULT_WARMUP_REQUIRED, DEFAULT_MAX_OBSERVATIONS)
    }
}

impl IsotonicCalibrator {
    /// Erzeugt einen Kalibrierer mit Warmup-Schwelle und Beobachtungsobergrenze.
    #[must_use]
    pub fn new(warmup_required: usize, max_observations: usize) -> Self {
        Self {
            observations: VecDeque::new(),
            warmup_required,
            max_observations,
            cached_model: None,
            model_dirty: true,
            observations_since_rebuild: 0,
            fingerprint: None,
            rebuilds: 0,
            cached_ece: None,
        }
    }

    /// Erfasst eine Beobachtung `(Rohscore, Ergebnis)`; die älteste fällt bei Überlauf heraus.
    pub fn record_outcome(&mut self, raw_score: f32, outcome: bool) {
        if self.observations.len() >= self.max_observations {
            self.observations.pop_front();
        }
        self.observations.push_back((raw_score, outcome));
        self.model_dirty = true;
        self.observations_since_rebuild = self.observations_since_rebuild.saturating_add(1);
    }

    /// Anzahl der Beobachtungen.
    #[must_use]
    pub fn observation_count(&self) -> usize {
        self.observations.len()
    }

    /// `true`, sobald die Warmup-Schwelle erreicht ist.
    #[must_use]
    pub fn is_calibrated(&self) -> bool {
        self.observations.len() >= self.warmup_required
    }

    /// Anzahl der bisherigen Modellneuaufbauten (ersetzt den früheren Zeitstempel).
    #[must_use]
    pub fn rebuild_count(&self) -> u64 {
        self.rebuilds
    }

    /// Zwischengespeicherter Expected Calibration Error.
    #[must_use]
    pub fn cached_ece(&self) -> Option<f32> {
        self.cached_ece
    }

    /// Kalibrierte Wahrscheinlichkeit; `None` unterhalb der Warmup-Schwelle.
    pub fn calibrated_probability(&mut self, raw_score: f32) -> Option<f32> {
        if !self.is_calibrated() {
            return None;
        }
        if self.model_dirty
            && (self.cached_model.is_none()
                || self.observations_since_rebuild >= REBUILD_THRESHOLD_NEW_OBS)
        {
            self.rebuild_model();
        }
        self.lookup(raw_score)
    }

    /// Erzwingt den Neuaufbau des Modells, falls es veraltet ist.
    pub fn force_rebuild(&mut self) {
        if self.model_dirty {
            self.rebuild_model();
        }
    }

    /// Verwirft alle Beobachtungen, wenn sich der Konfigurations-Fingerabdruck ändert (P8).
    pub fn invalidate_on_config_change(&mut self, new_fingerprint: u64) {
        if self.fingerprint != Some(new_fingerprint) {
            self.observations.clear();
            self.cached_model = None;
            self.model_dirty = true;
            self.observations_since_rebuild = 0;
            self.fingerprint = Some(new_fingerprint);
            self.cached_ece = None;
        }
    }

    /// Expected Calibration Error über 10 Bins; `None` unterhalb der Warmup-Schwelle.
    pub fn expected_calibration_error(&mut self) -> Option<f32> {
        if !self.is_calibrated() {
            return None;
        }
        if self.model_dirty {
            self.rebuild_model();
        }
        self.cached_ece
    }

    fn rebuild_model(&mut self) {
        let mut sorted: Vec<(f32, f64)> = self
            .observations
            .iter()
            .map(|&(score, outcome)| (score, if outcome { 1.0 } else { 0.0 }))
            .collect();
        sorted.sort_by(|a, b| a.0.total_cmp(&b.0));

        // (Score, Label-Summe, Anzahl) je eindeutigem Score.
        let mut aggregated: Vec<(f32, f64, usize)> = Vec::with_capacity(sorted.len());
        for (score, label) in sorted {
            if let Some(last) = aggregated.last_mut() {
                if last.0.total_cmp(&score) == Ordering::Equal {
                    last.1 += label;
                    last.2 += 1;
                    continue;
                }
            }
            aggregated.push((score, label, 1));
        }

        let mut blocks: Vec<(f32, f64, usize)> = Vec::with_capacity(aggregated.len());
        for block in aggregated {
            blocks.push(block);
            while let Some(last) = blocks.last().copied() {
                let Some(prev) = blocks.iter().rev().nth(1).copied() else {
                    break;
                };
                let last_avg = last.1 / count_f64(last.2);
                let prev_avg = prev.1 / count_f64(prev.2);
                if last_avg > prev_avg {
                    break;
                }
                blocks.pop();
                if let Some(merged) = blocks.last_mut() {
                    merged.0 = last.0;
                    merged.1 += last.1;
                    merged.2 += last.2;
                }
            }
        }

        self.cached_model = Some(
            blocks
                .iter()
                .map(|&(score, sum, n)| (score, to_f32(sum / count_f64(n))))
                .collect(),
        );
        self.model_dirty = false;
        self.observations_since_rebuild = 0;
        self.rebuilds = self.rebuilds.saturating_add(1);
        self.cached_ece = self.calculate_ece();
    }

    fn lookup(&self, raw_score: f32) -> Option<f32> {
        let model = self.cached_model.as_ref()?;
        let last = model.last()?;
        match model.binary_search_by(|(threshold, _)| threshold.total_cmp(&raw_score)) {
            Ok(idx) => model.get(idx).map(|&(_, p)| p),
            Err(idx) => Some(model.get(idx).map_or(last.1, |&(_, p)| p)),
        }
    }

    fn calculate_ece(&self) -> Option<f32> {
        if !self.is_calibrated() {
            return None;
        }
        let n = count_f64(self.observations.len());
        if n == 0.0 {
            return Some(0.0);
        }
        let pairs: Vec<(f64, bool)> = self
            .observations
            .iter()
            .filter_map(|&(score, outcome)| self.lookup(score).map(|p| (f64::from(p), outcome)))
            .collect();

        let width = 1.0 / f64::from(ECE_BINS);
        let mut ece = 0.0_f64;
        for bin in 0..ECE_BINS {
            let lo = f64::from(bin) * width;
            let hi = lo + width;
            let last_bin = bin == ECE_BINS - 1;
            let (mut count, mut conf, mut hits) = (0_usize, 0.0_f64, 0_usize);
            for &(p, outcome) in &pairs {
                if p >= lo && (p < hi || (last_bin && p <= hi)) {
                    count += 1;
                    conf += p;
                    hits += usize::from(outcome);
                }
            }
            if count == 0 {
                continue;
            }
            let c = count_f64(count);
            ece += (c / n) * (conf / c - count_f64(hits) / c).abs();
        }
        Some(to_f32(ece))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unter_warmup_keine_wahrscheinlichkeit() {
        let mut c = IsotonicCalibrator::new(3, 100);
        c.record_outcome(0.1, false);
        assert_eq!(c.calibrated_probability(0.1), None);
        assert_eq!(c.expected_calibration_error(), None);
    }

    #[test]
    fn pava_ist_monoton_und_pooled_verletzungen() {
        let mut c = IsotonicCalibrator::new(2, 100);
        for (s, o) in [
            (0.1, false),
            (0.2, true),
            (0.3, false),
            (0.4, true),
            (0.5, true),
            (0.6, true),
        ] {
            c.record_outcome(s, o);
        }
        c.force_rebuild();
        let mut last = 0.0;
        for s in [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.9] {
            let p = c.calibrated_probability(s).unwrap_or(-1.0);
            assert!((0.0..=1.0).contains(&p), "p={p}");
            assert!(p >= last, "nicht monoton bei {s}");
            last = p;
        }
        // 0.2 und 0.3 werden zu 0.5 gepoolt.
        assert!((c.calibrated_probability(0.2).unwrap_or(-1.0) - 0.5).abs() < 1e-6);
        assert!((c.calibrated_probability(0.3).unwrap_or(-1.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn deterministisch_und_zaehlt_neuaufbauten() {
        let build = || {
            let mut c = IsotonicCalibrator::new(2, 100);
            c.record_outcome(0.1, false);
            c.record_outcome(0.9, true);
            c.force_rebuild();
            c
        };
        let (a, b) = (build(), build());
        assert_eq!(a.rebuild_count(), 1);
        assert_eq!(a.cached_ece(), b.cached_ece());
        assert_eq!(a.cached_model, b.cached_model);
    }

    #[test]
    fn ueberlauf_verwirft_aelteste() {
        let mut c = IsotonicCalibrator::new(1, 3);
        for i in 0..5_u8 {
            c.record_outcome(f32::from(i), true);
        }
        assert_eq!(c.observation_count(), 3);
    }

    #[test]
    fn fingerprint_wechsel_setzt_zurueck() {
        let mut c = IsotonicCalibrator::new(1, 10);
        c.invalidate_on_config_change(1);
        c.record_outcome(0.5, true);
        c.invalidate_on_config_change(1);
        assert_eq!(c.observation_count(), 1);
        c.invalidate_on_config_change(2);
        assert_eq!(c.observation_count(), 0);
    }
}
