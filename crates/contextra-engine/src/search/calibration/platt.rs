//! Platt-Skalierung (logistische Kalibrierung): `sigmoid(A * logit + B)`.

/// Parametrischer Skalierer für Logits bzw. Scores.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlattScaler {
    a: f32,
    b: f32,
    fingerprint: Option<u64>,
}

impl Default for PlattScaler {
    fn default() -> Self {
        Self::identity()
    }
}

fn sigmoid(z: f32) -> f32 {
    1.0 / (1.0 + (-z).exp())
}

/// Zählwert verlustarm (saturierend) nach `f32`.
fn count_f32(n: usize) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(u16::MAX))
}

impl PlattScaler {
    /// Erzeugt einen Skalierer mit den Parametern `a` und `b`.
    #[must_use]
    pub fn new(a: f32, b: f32) -> Self {
        Self {
            a,
            b,
            fingerprint: None,
        }
    }

    /// Unkalibrierter Standard (`A = 1`, `B = 0`).
    #[must_use]
    pub fn identity() -> Self {
        Self::new(1.0, 0.0)
    }

    /// Ist der Skalierer die Identität?
    #[must_use]
    pub fn is_identity(&self) -> bool {
        (self.a - 1.0).abs() < f32::EPSILON && self.b.abs() < f32::EPSILON
    }

    /// Wurde der Skalierer angepasst?
    #[must_use]
    pub fn is_fitted(&self) -> bool {
        !self.is_identity()
    }

    /// Aktuelle Parameter `(a, b)`.
    #[must_use]
    pub fn params(&self) -> (f32, f32) {
        (self.a, self.b)
    }

    /// Kalibrierte Wahrscheinlichkeit; `NaN` ergibt 0,5.
    #[must_use]
    pub fn transform(&self, logit: f32) -> f32 {
        if logit.is_nan() {
            return 0.5;
        }
        sigmoid(self.a * logit + self.b)
    }

    /// Setzt auf die Identität zurück, wenn sich der Konfigurations-Fingerabdruck ändert.
    pub fn invalidate_on_config_change(&mut self, new_fingerprint: u64) {
        if self.fingerprint != Some(new_fingerprint) {
            self.a = 1.0;
            self.b = 0.0;
            self.fingerprint = Some(new_fingerprint);
        }
    }

    /// Passt `A`, `B` per Gradientenabstieg auf der Log-Likelihood an
    /// (L2-Regularisierung, Zielglättung nach Platt 1999). Nicht endliche
    /// Beobachtungen werden ignoriert; ohne Daten entsteht die Identität.
    #[must_use]
    pub fn fit(observations: &[(f32, bool)]) -> Self {
        let valid: Vec<(f32, bool)> = observations
            .iter()
            .copied()
            .filter(|(logit, _)| logit.is_finite())
            .collect();
        if valid.is_empty() {
            return Self::identity();
        }
        let pos = valid.iter().filter(|(_, rel)| *rel).count();
        let neg = valid.len().saturating_sub(pos);
        let t_pos = (count_f32(pos) + 1.0) / (count_f32(pos) + 2.0);
        let t_neg = 1.0 / (count_f32(neg) + 2.0);
        let n = count_f32(valid.len()).max(1.0);

        let (mut a, mut b, mut lr) = (1.0_f32, 0.0_f32, 0.05_f32);
        for _ in 0..300 {
            let (mut ga, mut gb) = (0.0_f32, 0.0_f32);
            for &(logit, rel) in &valid {
                let target = if rel { t_pos } else { t_neg };
                let err = sigmoid(a * logit + b) - target;
                ga += err * logit;
                gb += err;
            }
            ga = ga / n + 0.001 * (a - 1.0);
            gb = gb / n + 0.001 * b;
            let norm = (ga * ga + gb * gb).sqrt();
            if norm > 10.0 {
                ga = ga / norm * 10.0;
                gb = gb / norm * 10.0;
            }
            a -= lr * ga;
            b -= lr * gb;
            lr *= 0.995;
        }
        if a.is_finite() && b.is_finite() {
            Self::new(a, b)
        } else {
            Self::identity()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn identity_ist_sigmoid() {
        let s = PlattScaler::identity();
        assert!((s.transform(0.0) - 0.5).abs() < 1e-6);
        assert!((s.transform(f32::NAN) - 0.5).abs() < 1e-6);
        assert!(!s.is_fitted());
    }

    #[test]
    fn fit_ohne_daten_ist_identitaet() {
        assert!(PlattScaler::fit(&[]).is_identity());
        assert!(PlattScaler::fit(&[(f32::NAN, true)]).is_identity());
    }

    #[test]
    fn fit_trennt_klassen() {
        let obs: Vec<(f32, bool)> = (0..40)
            .map(|i| {
                if i % 2 == 0 {
                    (2.0, true)
                } else {
                    (-2.0, false)
                }
            })
            .collect();
        let s = PlattScaler::fit(&obs);
        assert!(s.transform(2.0) > 0.8);
        assert!(s.transform(-2.0) < 0.2);
    }

    #[test]
    fn fingerabdruck_setzt_zurueck() {
        let mut s = PlattScaler::new(3.0, 1.0);
        s.invalidate_on_config_change(7);
        assert!(s.is_identity());
        s = PlattScaler::new(3.0, 1.0);
        s.fingerprint = Some(7);
        s.invalidate_on_config_change(7);
        assert!(!s.is_identity());
    }

    proptest! {
        #[test]
        fn ausgabe_im_einheitsintervall(a in -5.0_f32..5.0, b in -5.0_f32..5.0, x in -50.0_f32..50.0) {
            let p = PlattScaler::new(a, b).transform(x);
            prop_assert!((0.0..=1.0).contains(&p));
        }
    }
}
