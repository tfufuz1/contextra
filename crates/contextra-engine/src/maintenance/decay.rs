//! Adaptiver Decay-Controller: zeitgewichteter Verfall mit Systemtemperatur.
//!
//! `T = w_t * tombstone_ratio + w_q * query_load_inverse` (auf `[0,1]` begrenzt),
//! `half_life_eff = base * (1 + κ * (1 - T))`,
//! `score = base_score * exp(-(ln 2 / half_life_eff) * elapsed_tx)`.
//!
//! Zeit ist die `TxId`-Differenz (ADR-016, kein Wanduhr-Zugriff, replay-sicher).
//! Nicht endliche Eingaben werden als neutral behandelt, das Ergebnis ist immer endlich und `>= 0`.

/// Signale aus bestehenden Systemmetriken.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DecaySignalInputs {
    /// Tombstone-Anteil des Vektorindex in `[0,1]`.
    pub tombstone_ratio: f32,
    /// Normalisierte inverse Abfragelast in `[0,1]` (hoch = wenig Last).
    pub query_load_inverse: f32,
    pub w_tombstone: f32,
    pub w_query: f32,
}

impl Default for DecaySignalInputs {
    fn default() -> Self {
        Self {
            tombstone_ratio: 0.0,
            query_load_inverse: 0.5,
            w_tombstone: 0.6,
            w_query: 0.4,
        }
    }
}

/// Konfiguration des Controllers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DecayControllerConfig {
    /// Verstärkungsfaktor κ (Standard 2,0).
    pub kappa: f32,
    /// Basis-Halbwertszeit in `TxId`-Einheiten (Standard 10 000).
    pub base_half_life_tx: u64,
    /// Scores unterhalb dieser Schwelle gelten als verfallen (Standard 0,01).
    pub eviction_threshold: f32,
}

impl Default for DecayControllerConfig {
    fn default() -> Self {
        Self {
            kappa: 2.0,
            base_half_life_tx: 10_000,
            eviction_threshold: 0.01,
        }
    }
}

/// Zustandsloser Controller.
#[derive(Debug, Clone, Copy, Default)]
pub struct AdaptiveDecayController {
    config: DecayControllerConfig,
}

fn finite_or(x: f32, fallback: f32) -> f32 {
    if x.is_finite() {
        x
    } else {
        fallback
    }
}

impl AdaptiveDecayController {
    #[must_use]
    pub fn new(config: DecayControllerConfig) -> Self {
        Self { config }
    }

    /// Systemtemperatur `T ∈ [0,1]`.
    #[must_use]
    pub fn system_temperature(&self, inputs: &DecaySignalInputs) -> f32 {
        let t = finite_or(inputs.w_tombstone, 0.0) * finite_or(inputs.tombstone_ratio, 0.0)
            + finite_or(inputs.w_query, 0.0) * finite_or(inputs.query_load_inverse, 0.0);
        finite_or(t, 0.0).clamp(0.0, 1.0)
    }

    /// Effektive Halbwertszeit unter Temperatur `temperature` (immer `>= 1`).
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "Halbwertszeit ist eine Näherungsgröße"
    )]
    pub fn effective_half_life(&self, temperature: f32) -> f32 {
        let t = finite_or(temperature, 0.0).clamp(0.0, 1.0);
        let kappa = finite_or(self.config.kappa, 0.0).max(0.0);
        (self.config.base_half_life_tx as f32 * (1.0 + kappa * (1.0 - t))).max(1.0)
    }

    /// Temperaturangepasster Score; `elapsed_tx = TxId(jetzt) - TxId(Erstellung)`.
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "Exponent ist eine Näherungsgröße"
    )]
    pub fn effective_score(
        &self,
        base_score: f32,
        elapsed_tx: u64,
        inputs: &DecaySignalInputs,
    ) -> f32 {
        let half_life = self.effective_half_life(self.system_temperature(inputs));
        let exponent = -(std::f32::consts::LN_2 / half_life) * elapsed_tx as f32;
        let score = finite_or(base_score, 0.0).max(0.0) * exponent.exp();
        finite_or(score, 0.0).max(0.0)
    }

    /// `true`, wenn der Score unter der Schwelle liegt.
    #[must_use]
    pub fn should_evict(
        &self,
        base_score: f32,
        elapsed_tx: u64,
        inputs: &DecaySignalInputs,
    ) -> bool {
        self.effective_score(base_score, elapsed_tx, inputs) < self.config.eviction_threshold
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn hot() -> DecaySignalInputs {
        DecaySignalInputs {
            tombstone_ratio: 1.0,
            query_load_inverse: 1.0,
            ..Default::default()
        }
    }

    fn cold() -> DecaySignalInputs {
        DecaySignalInputs {
            tombstone_ratio: 0.0,
            query_load_inverse: 0.0,
            ..Default::default()
        }
    }

    #[test]
    fn temperatur_im_intervall() {
        let c = AdaptiveDecayController::default();
        assert!((0.0..=1.0).contains(&c.system_temperature(&hot())));
    }

    #[test]
    fn hohe_temperatur_verkuerzt_halbwertszeit() {
        let c = AdaptiveDecayController::default();
        let h = c.effective_half_life(c.system_temperature(&hot()));
        let k = c.effective_half_life(c.system_temperature(&cold()));
        assert!(h < k);
    }

    #[test]
    fn score_faellt_mit_der_zeit() {
        let c = AdaptiveDecayController::default();
        let i = DecaySignalInputs::default();
        assert!(c.effective_score(1.0, 100, &i) > c.effective_score(1.0, 10_000, &i));
    }

    #[test]
    fn frischer_chunk_bleibt_alter_chunk_faellt() {
        let c = AdaptiveDecayController::default();
        assert!(!c.should_evict(1.0, 0, &DecaySignalInputs::default()));
        assert!(c.should_evict(1.0, 1_000_000, &hot()));
    }

    #[test]
    fn nicht_endliche_eingaben_bleiben_endlich() {
        let c = AdaptiveDecayController::default();
        let i = DecaySignalInputs {
            tombstone_ratio: f32::NAN,
            query_load_inverse: f32::INFINITY,
            w_tombstone: f32::NAN,
            w_query: f32::NEG_INFINITY,
        };
        let s = c.effective_score(f32::NAN, u64::MAX, &i);
        assert!(s.is_finite() && s >= 0.0);
        assert!(c.effective_score(f32::INFINITY, 0, &i) == 0.0);
    }

    proptest! {
        #[test]
        fn score_endlich_nichtnegativ_monoton(
            base in -10.0f32..10.0,
            a in 0u64..u64::MAX / 2,
            d in 0u64..1_000_000,
            tr in 0.0f32..1.0,
            ql in 0.0f32..1.0,
        ) {
            let c = AdaptiveDecayController::default();
            let i = DecaySignalInputs { tombstone_ratio: tr, query_load_inverse: ql, ..Default::default() };
            let s1 = c.effective_score(base, a, &i);
            let s2 = c.effective_score(base, a.saturating_add(d), &i);
            prop_assert!(s1.is_finite() && s1 >= 0.0);
            prop_assert!(s2 <= s1 + f32::EPSILON);
        }
    }
}
