//! Adaptive Konformalkalibrierung mit Propensity-Gewichtung: Online-Schätzung
//! eines Schwellenwerts für die Zielüberdeckung `1 - alpha`.

use core::fmt;

/// Fehler der Konformalkalibrierung.
#[derive(Debug, Clone, PartialEq)]
pub enum ConformalError {
    /// `alpha` ist nicht endlich oder nicht in (0, 1).
    Alpha(f32),
    /// Gewicht nicht endlich oder nicht strikt positiv.
    PropensityWeight(f32),
    /// Nonkonformitätswert nicht endlich.
    NonConformityScore(f32),
    /// Schwelle nicht endlich oder Grenzen inkonsistent.
    Threshold(f32),
    /// Lernrate nicht endlich oder nicht strikt positiv.
    LearningRate(f32),
}

impl fmt::Display for ConformalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Alpha(v) => write!(f, "ungültiges alpha: {v}"),
            Self::PropensityWeight(v) => write!(f, "ungültiges Propensity-Gewicht: {v}"),
            Self::NonConformityScore(v) => write!(f, "ungültiger Nonkonformitätswert: {v}"),
            Self::Threshold(v) => write!(f, "ungültige Schwelle: {v}"),
            Self::LearningRate(v) => write!(f, "ungültige Lernrate: {v}"),
        }
    }
}

impl std::error::Error for ConformalError {}

/// Deterministische Online-Kalibrierung eines Schwellenwerts.
pub trait ConformalCalibrator {
    /// Aktualisiert die Schwelle; `Ok(true)`, wenn sie sich geändert hat.
    ///
    /// # Errors
    /// Bei nicht endlichen Eingaben oder nicht positivem Gewicht.
    fn update(&mut self, score: f32, propensity_weight: f32) -> Result<bool, ConformalError>;

    /// Aktuelle Schwelle.
    fn threshold(&self) -> f32;
}

/// Quantilschätzer per stochastischem Gradienten auf dem gewichteten Pinball-Verlust.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AdaptiveConformalCalibrator {
    alpha: f32,
    threshold: f32,
    learning_rate: f32,
    min_threshold: f32,
    max_threshold: f32,
    observation_count: u64,
    fingerprint: Option<u64>,
}

impl AdaptiveConformalCalibrator {
    /// Standard-Lernrate.
    pub const DEFAULT_LEARNING_RATE: f32 = 0.02;
    /// Standard-Anfangsschwelle.
    pub const DEFAULT_INITIAL_THRESHOLD: f32 = 0.5;

    /// Mit Standard-Anfangsschwelle und -Lernrate.
    ///
    /// # Errors
    /// Bei ungültigem `alpha`.
    pub fn new(alpha: f32) -> Result<Self, ConformalError> {
        Self::with_params(
            alpha,
            Self::DEFAULT_INITIAL_THRESHOLD,
            Self::DEFAULT_LEARNING_RATE,
        )
    }

    /// Mit eigenen Parametern.
    ///
    /// # Errors
    /// Bei ungültigem `alpha`, Schwelle oder Lernrate.
    pub fn with_params(
        alpha: f32,
        initial_threshold: f32,
        learning_rate: f32,
    ) -> Result<Self, ConformalError> {
        if !alpha.is_finite() || alpha <= 0.0 || alpha >= 1.0 {
            return Err(ConformalError::Alpha(alpha));
        }
        if !initial_threshold.is_finite() {
            return Err(ConformalError::Threshold(initial_threshold));
        }
        if !learning_rate.is_finite() || learning_rate <= 0.0 {
            return Err(ConformalError::LearningRate(learning_rate));
        }
        Ok(Self {
            alpha,
            threshold: initial_threshold,
            learning_rate,
            min_threshold: 0.0,
            max_threshold: 1.0,
            observation_count: 0,
            fingerprint: None,
        })
    }

    /// Begrenzt die Schwelle auf `[min, max]`.
    ///
    /// # Errors
    /// Bei nicht endlichen oder vertauschten Grenzen.
    pub fn with_bounds(mut self, min: f32, max: f32) -> Result<Self, ConformalError> {
        if !min.is_finite() || min > max {
            return Err(ConformalError::Threshold(min));
        }
        if !max.is_finite() {
            return Err(ConformalError::Threshold(max));
        }
        self.min_threshold = min;
        self.max_threshold = max;
        self.threshold = self.threshold.clamp(min, max);
        Ok(self)
    }

    /// Zielfehlerrate.
    #[must_use]
    pub fn alpha(&self) -> f32 {
        self.alpha
    }

    /// Lernrate.
    #[must_use]
    pub fn learning_rate(&self) -> f32 {
        self.learning_rate
    }

    /// Anzahl verarbeiteter Beobachtungen.
    #[must_use]
    pub fn observation_count(&self) -> u64 {
        self.observation_count
    }

    /// Setzt den Zustand zurück, wenn sich der Konfigurations-Fingerabdruck ändert.
    pub fn invalidate_on_config_change(&mut self, new_fingerprint: u64) {
        if self.fingerprint != Some(new_fingerprint) {
            self.threshold =
                Self::DEFAULT_INITIAL_THRESHOLD.clamp(self.min_threshold, self.max_threshold);
            self.observation_count = 0;
            self.fingerprint = Some(new_fingerprint);
        }
    }
}

impl ConformalCalibrator for AdaptiveConformalCalibrator {
    fn update(&mut self, score: f32, w: f32) -> Result<bool, ConformalError> {
        if !w.is_finite() || w <= 0.0 {
            return Err(ConformalError::PropensityWeight(w));
        }
        if !score.is_finite() {
            return Err(ConformalError::NonConformityScore(score));
        }
        let step = if score > self.threshold {
            self.learning_rate * w * (1.0 - self.alpha)
        } else {
            -self.learning_rate * w * self.alpha
        };
        if !step.is_finite() {
            return Err(ConformalError::PropensityWeight(w));
        }
        let next = (self.threshold + step).clamp(self.min_threshold, self.max_threshold);
        let changed = next.to_bits() != self.threshold.to_bits();
        self.threshold = next;
        self.observation_count = self.observation_count.saturating_add(1);
        Ok(changed)
    }

    fn threshold(&self) -> f32 {
        self.threshold
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn ungueltige_parameter_werden_abgelehnt() {
        assert!(AdaptiveConformalCalibrator::new(0.0).is_err());
        assert!(AdaptiveConformalCalibrator::new(f32::NAN).is_err());
        assert!(AdaptiveConformalCalibrator::with_params(0.1, 0.5, 0.0).is_err());
    }

    #[test]
    fn schwelle_steigt_bei_ueberschreitung() {
        let mut c = AdaptiveConformalCalibrator::new(0.1).unwrap();
        assert!(c.update(0.9, 1.0).unwrap());
        assert!(c.threshold() > 0.5);
        assert_eq!(c.observation_count(), 1);
    }

    #[test]
    fn ungueltige_eingaben_aendern_zustand_nicht() {
        let mut c = AdaptiveConformalCalibrator::new(0.1).unwrap();
        assert!(c.update(f32::NAN, 1.0).is_err());
        assert!(c.update(0.5, 0.0).is_err());
        assert_eq!(c.observation_count(), 0);
    }

    proptest! {
        #[test]
        fn schwelle_bleibt_in_grenzen(scores in proptest::collection::vec(-10.0_f32..10.0, 0..100)) {
            let mut c = AdaptiveConformalCalibrator::new(0.2).unwrap();
            for s in scores {
                let _ = c.update(s, 1.0);
                prop_assert!((0.0..=1.0).contains(&c.threshold()));
            }
        }
    }
}
