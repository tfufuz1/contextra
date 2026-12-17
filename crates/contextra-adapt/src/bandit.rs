//! LinUCB-Kontext-Bandit für das Profil-Routing (Feature `bandit`, Default aus).
//!
//! Wiederhergestellt aus `restore/quarantine/07-adapt-pid-bandit` (ba8a1832b). Entfernt
//! gegenüber dem Original: `serde`, `thiserror`, `contextra_types::ContextraError`-Brücke und die
//! Variante `SketchedProjection` (braucht BLAKE3, `SeededRng` und `TenantId`; zurückgestellt).
//! Reine Berechnung: keine Uhr, kein Zufall, keine Indexierung per `[]`.

use core::fmt;

/// Intervall für die Re-Faktorisierung der Sherman-Morrison-Inversen.
pub const SHERMAN_MORRISON_REFACTORIZATION_INTERVAL: u64 = 1000;

/// Fehlerzustände des Bandits.
#[derive(Debug, PartialEq, Clone)]
#[non_exhaustive]
pub enum BanditError {
    /// Dimension des Eingabevektors passt nicht zum Zustand.
    DimensionMismatch {
        /// Erwartete Dimension.
        expected: usize,
        /// Tatsächliche Dimension.
        actual: usize,
    },
    /// Varianzterm vor `sqrt()` ist nicht endlich oder negativ.
    NonFiniteVariance(f32),
    /// Numerische Drift der Präzisionsmatrix; `A⁻¹` muss neu aufgebaut werden.
    PrecisionMatrixDriftDetected {
        /// `update()`-Aufrufe seit dem letzten Aufbau von `A⁻¹`.
        updates_since_reset: u64,
        /// Nenner `1 + xᵀ v_disc`.
        denominator: f32,
    },
}

impl fmt::Display for BanditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DimensionMismatch { expected, actual } => {
                write!(
                    f,
                    "Dimension passt nicht: erwartet {expected}, erhalten {actual}"
                )
            }
            Self::NonFiniteVariance(v) => write!(f, "Varianz nicht endlich oder negativ: {v}"),
            Self::PrecisionMatrixDriftDetected {
                updates_since_reset,
                denominator,
            } => write!(
                f,
                "Sherman-Morrison-Drift nach {updates_since_reset} Updates (Nenner = {denominator})"
            ),
        }
    }
}

impl std::error::Error for BanditError {}

/// LinUCB-Variante.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum BanditImplementation {
    /// Sherman-Morrison O(d²): Standard.
    #[default]
    ShermanMorrison,
    /// Diagonal-Näherung O(d).
    DiagonalApproximation,
    /// Verhält sich im Zustand wie `ShermanMorrison`; die Transportkorrektur lebt in `flow_thompson`.
    FlowCorrectedThompson,
}

/// Bandit-Policy mit Konzeptdrift-Anpassung.
pub trait BanditPolicy: Send + Sync {
    /// Wendet Drift-Penalty und Kovarianz-Discounting an.
    fn apply_drift_penalty(&mut self, k_drift: f32, alpha_max: f32, gamma: f32);
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

fn identity(d: usize) -> Vec<f32> {
    let mut m = vec![0.0f32; d.saturating_mul(d)];
    for (i, row) in m.chunks_exact_mut(d.max(1)).enumerate() {
        if let Some(v) = row.get_mut(i) {
            *v = 1.0;
        }
    }
    m
}

/// Laufzeitzustand eines LinUCB-Bandits je Profil.
///
/// Score: `θᵀx + α·√(xᵀA⁻¹x) − λ·c − μ·1[Cloud]`.
#[derive(Debug, Clone, PartialEq)]
pub struct BanditProfileState {
    /// Gewichtsvektor θ.
    pub theta: Vec<f32>,
    /// Diagonale Kovarianzterme σ².
    pub sigma_sq: Vec<f32>,
    /// Inverse Kovarianz `A⁻¹` (d×d, zeilenweise).
    pub inv_a: Vec<f32>,
    updates_since_reset: u64,
    work_buf: Vec<f32>,
    /// Aktuelles Exploration-α.
    pub alpha: f32,
    /// Basis-α (Cold-Start).
    pub alpha_base: f32,
    /// Maximale α-Eskalation als Vielfaches von `alpha_base`.
    pub alpha_max_multiplier: f32,
    /// Kostensensitivität λ.
    pub lambda: f32,
    /// Privacy-Malus μ für Cloud-Transport.
    pub mu: f32,
    /// Diskontfaktor γ im Normalbetrieb.
    pub gamma: f32,
    /// Beschleunigter Diskontfaktor nach Drift.
    pub drift_gamma: f32,
    /// Verbleibende Schritte mit beschleunigtem Decay.
    pub drift_steps_remaining: usize,
    /// Länge des Post-Drift-Fensters.
    pub drift_decay_window: usize,
    /// Variante.
    pub implementation: BanditImplementation,
}

impl BanditPolicy for BanditProfileState {
    fn apply_drift_penalty(&mut self, k_drift: f32, alpha_max: f32, gamma: f32) {
        self.alpha = (self.alpha * k_drift).min(self.alpha_base * alpha_max);
        self.drift_steps_remaining = self.drift_decay_window;
        let gamma_inv = 1.0 / gamma.clamp(0.01, 1.0);
        for v in &mut self.inv_a {
            *v *= gamma_inv;
        }
        for v in &mut self.sigma_sq {
            *v = (*v * gamma).max(1.0);
        }
    }
}

impl BanditProfileState {
    /// Cold-Start für Dimension `d`: θ = 0, σ² = 1, `A⁻¹ = I`.
    #[must_use]
    pub fn cold_start(d: usize, alpha_base: f32) -> Self {
        Self {
            theta: vec![0.0; d],
            sigma_sq: vec![1.0; d],
            inv_a: identity(d),
            updates_since_reset: 0,
            work_buf: vec![0.0; d],
            alpha: alpha_base,
            alpha_base,
            alpha_max_multiplier: 4.0,
            lambda: 0.1,
            mu: 0.2,
            gamma: 0.999,
            drift_gamma: 0.95,
            drift_steps_remaining: 0,
            drift_decay_window: 50,
            implementation: BanditImplementation::default(),
        }
    }

    /// Erwartete Dimension der Feature-Vektoren.
    #[must_use]
    pub fn expected_dim(&self) -> usize {
        self.theta.len()
    }

    fn check_dim(&self, x: &[f32]) -> Result<usize, BanditError> {
        let d = self.expected_dim();
        if x.len() == d {
            Ok(d)
        } else {
            Err(BanditError::DimensionMismatch {
                expected: d,
                actual: x.len(),
            })
        }
    }

    fn diag_variance(&self, x: &[f32]) -> f32 {
        self.sigma_sq
            .iter()
            .zip(x.iter())
            .map(|(s, xi)| xi * xi / s.max(1e-8))
            .sum::<f32>()
            .sqrt()
    }

    /// UCB-Score für Kontext `x`, Profilkosten `cost` und Transport.
    ///
    /// # Errors
    /// `DimensionMismatch` bei falscher Länge, `NonFiniteVariance` bei numerischem Defekt.
    pub fn score(
        &self,
        x: &[f32],
        cost: f32,
        is_cloud_transport: bool,
    ) -> Result<f32, BanditError> {
        let d = self.check_dim(x)?;
        let base = dot(&self.theta, x);
        let variance_term = match self.implementation {
            BanditImplementation::DiagonalApproximation => self.diag_variance(x),
            _ if self.inv_a.len() == d.saturating_mul(d) && d > 0 => {
                let var_sum: f32 = self
                    .inv_a
                    .chunks_exact(d)
                    .zip(x.iter())
                    .map(|(row, &xi)| xi * dot(row, x))
                    .sum();
                if !var_sum.is_finite() || var_sum < 0.0 {
                    return Err(BanditError::NonFiniteVariance(var_sum));
                }
                var_sum.sqrt()
            }
            _ => self.diag_variance(x),
        };
        let privacy = if is_cloud_transport { self.mu } else { 0.0 };
        Ok(base + self.alpha * variance_term - self.lambda * cost - privacy)
    }

    /// Aktualisiert θ, σ² und `A⁻¹` nach beobachtetem Ergebnis (mit Discounting).
    ///
    /// # Errors
    /// `DimensionMismatch`, oder `PrecisionMatrixDriftDetected`, wenn `A⁻¹` neu aufgebaut werden muss
    /// (der Zustand bleibt dann unverändert bis auf den Schrittzähler).
    pub fn update(
        &mut self,
        x: &[f32],
        r_outcome: f32,
        cost: f32,
        is_cloud_transport: bool,
    ) -> Result<(), BanditError> {
        let d = self.check_dim(x)?;
        let privacy = if is_cloud_transport { self.mu } else { 0.0 };
        let r_adj = r_outcome - self.lambda * cost - privacy;
        let effective_gamma = if self.drift_steps_remaining > 0 {
            self.drift_steps_remaining -= 1;
            self.drift_gamma
        } else {
            self.gamma
        };

        if self.implementation == BanditImplementation::DiagonalApproximation {
            for ((s, t), &xi) in self.sigma_sq.iter_mut().zip(self.theta.iter_mut()).zip(x) {
                *s = (*s * effective_gamma).max(1.0);
                *t += r_adj * xi / s.max(1e-8);
                *s += xi * xi;
            }
            return Ok(());
        }

        if self.inv_a.len() != d.saturating_mul(d) {
            self.inv_a = identity(d);
            self.updates_since_reset = 0;
        }
        if self.work_buf.len() != d {
            self.work_buf = vec![0.0; d];
        }
        if d == 0 {
            return Ok(());
        }
        self.updates_since_reset = self.updates_since_reset.saturating_add(1);
        let gamma_inv = 1.0 / effective_gamma.max(1e-5);

        // v_disc = γ⁻¹ A⁻¹ x und xᵀ v_disc.
        let mut xt_v = 0.0f32;
        for ((w, row), &xi) in self
            .work_buf
            .iter_mut()
            .zip(self.inv_a.chunks_exact(d))
            .zip(x)
        {
            *w = gamma_inv * dot(row, x);
            xt_v += xi * *w;
        }
        let denominator = 1.0 + xt_v;
        if self.updates_since_reset > SHERMAN_MORRISON_REFACTORIZATION_INTERVAL
            || denominator <= 0.0
        {
            return Err(BanditError::PrecisionMatrixDriftDetected {
                updates_since_reset: self.updates_since_reset,
                denominator,
            });
        }
        let denom_safe = denominator.max(1e-8);
        let residual = r_adj - dot(&self.theta, x);

        let work = &self.work_buf;
        for ((((row, theta), sigma), &w), &xi) in self
            .inv_a
            .chunks_exact_mut(d)
            .zip(self.theta.iter_mut())
            .zip(self.sigma_sq.iter_mut())
            .zip(work.iter())
            .zip(x)
        {
            let k_i = w / denom_safe;
            for (r, &v) in row.iter_mut().zip(work.iter()) {
                *r = gamma_inv * *r - k_i * v;
            }
            *theta += residual * k_i;
            *sigma = (*sigma * effective_gamma).max(1.0) + xi * xi;
        }
        Ok(())
    }

    /// Drift-Kopplung: α temporär erhöhen und beschleunigten Decay aktivieren.
    pub fn on_drift_detected(&mut self, k_drift: f32) {
        let (max, gamma) = (self.alpha_max_multiplier, self.drift_gamma);
        self.apply_drift_penalty(k_drift, max, gamma);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_ist_sherman_morrison() {
        let s = BanditProfileState::cold_start(4, 0.5);
        assert_eq!(s.implementation, BanditImplementation::ShermanMorrison);
    }

    #[test]
    fn score_und_update_verschieben_theta() {
        let mut s = BanditProfileState::cold_start(4, 0.5);
        let x = [1.0f32, 0.0, 0.0, 0.0];
        let vorher = s.score(&x, 0.0, false);
        assert!(vorher.clone().is_ok_and(|v| v > 0.0));
        assert!(s.update(&x, 1.0, 0.0, false).is_ok());
        assert!(s.theta.first().is_some_and(|&t| t > 0.0));
        assert_ne!(s.score(&x, 0.0, false), vorher);
    }

    #[test]
    fn falsche_dimension_wird_abgelehnt() {
        let mut s = BanditProfileState::cold_start(3, 0.5);
        assert_eq!(
            s.score(&[1.0], 0.0, false),
            Err(BanditError::DimensionMismatch {
                expected: 3,
                actual: 1
            })
        );
        assert!(s.update(&[1.0], 1.0, 0.0, false).is_err());
    }

    #[test]
    fn kosten_und_cloud_malus_senken_score() {
        let s = BanditProfileState::cold_start(2, 0.5);
        let x = [1.0f32, 1.0];
        let a = s.score(&x, 0.0, false).unwrap_or(f32::NAN);
        let b = s.score(&x, 1.0, true).unwrap_or(f32::NAN);
        assert!((a - b - (s.lambda + s.mu)).abs() < 1e-5);
    }

    #[test]
    fn drift_penalty_erhoeht_alpha_gedeckelt_und_skaliert_inv_a() {
        let mut s = BanditProfileState::cold_start(2, 0.5);
        let inv0 = s.inv_a.first().copied().unwrap_or(0.0);
        s.apply_drift_penalty(2.0, 4.0, 0.95);
        assert!((s.alpha - 1.0).abs() < 1e-6);
        assert_eq!(s.drift_steps_remaining, s.drift_decay_window);
        assert!(s.inv_a.first().copied().unwrap_or(0.0) > inv0);
        s.on_drift_detected(100.0);
        assert!((s.alpha - 2.0).abs() < 1e-6);
    }

    #[test]
    fn diagonal_variante_lernt() {
        let mut s = BanditProfileState::cold_start(2, 0.5);
        s.implementation = BanditImplementation::DiagonalApproximation;
        let x = [1.0f32, 0.0];
        for _ in 0..10 {
            assert!(s.update(&x, 1.0, 0.0, false).is_ok());
        }
        assert!(s.theta.first().is_some_and(|&t| t > 0.5));
    }

    #[test]
    fn drift_nach_intervall_wird_gemeldet() {
        let mut s = BanditProfileState::cold_start(2, 0.5);
        let x = [0.1f32, 0.1];
        let mut fehler = None;
        for _ in 0..=SHERMAN_MORRISON_REFACTORIZATION_INTERVAL {
            if let Err(e) = s.update(&x, 0.0, 0.0, false) {
                fehler = Some(e);
                break;
            }
        }
        assert!(matches!(
            fehler,
            Some(BanditError::PrecisionMatrixDriftDetected { .. })
        ));
    }

    #[test]
    fn nach_drift_laeuft_decay_fenster_ab() {
        let mut s = BanditProfileState::cold_start(2, 0.5);
        s.drift_decay_window = 3;
        s.on_drift_detected(2.0);
        let x = [1.0f32, 0.0];
        assert!(s.update(&x, 1.0, 0.0, false).is_ok());
        assert_eq!(s.drift_steps_remaining, 2);
    }
}
