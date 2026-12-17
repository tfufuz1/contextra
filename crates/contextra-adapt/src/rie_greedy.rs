//! Regularization-Induced Exploration (RIE) Greedy (§10.4.1).
//!
//! Personalisierung ohne stochastische Exploration, gesteuert durch
//! Regularisierung und zeitliches Abklingen. Reine Berechnung.

use std::fmt;

/// Fehlerzustände des RIE-Greedy-Mechanismus.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum RieGreedyError {
    /// Dimension des Kontextvektors passt nicht zum Profil.
    DimensionMismatch {
        /// Erwartete Dimension.
        expected: usize,
        /// Tatsächliche Dimension.
        actual: usize,
    },
    /// Ein Wert ist NaN oder unendlich.
    NonFinite,
}

impl fmt::Display for RieGreedyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DimensionMismatch { expected, actual } => {
                write!(
                    f,
                    "Dimension passt nicht: erwartet {expected}, erhalten {actual}"
                )
            }
            Self::NonFinite => write!(f, "Nicht endlicher Zahlenwert"),
        }
    }
}

impl std::error::Error for RieGreedyError {}

/// Laufzeitzustand eines RIE-Greedy-Profils: zeitlich diskontierte inverse
/// Präzisionsmatrix `Λ⁻¹` (d×d, zeilenweise) und Informationsvektor `η`.
#[derive(Debug, Clone, PartialEq)]
pub struct RieGreedyProfile {
    precision_inv: Vec<f32>,
    info_vector: Vec<f32>,
    dim: usize,
    lambda: f32,
    gamma: f32,
}

impl RieGreedyProfile {
    /// Neues Profil mit `Λ₀ = λ·I`. Ungültiges `lambda` wird zu 1, `gamma` auf `[1e-4, 1]` begrenzt.
    pub fn new(dim: usize, lambda: f32, gamma: f32) -> Self {
        let dim = dim.max(1);
        let lambda = if lambda.is_finite() && lambda > 0.0 {
            lambda
        } else {
            1.0
        };
        let gamma = if gamma.is_finite() {
            gamma.clamp(1e-4, 1.0)
        } else {
            1.0
        };
        let mut precision_inv = vec![0.0f32; dim * dim];
        for (i, row) in precision_inv.chunks_mut(dim).enumerate() {
            if let Some(v) = row.get_mut(i) {
                *v = 1.0 / lambda;
            }
        }
        Self {
            precision_inv,
            info_vector: vec![0.0f32; dim],
            dim,
            lambda,
            gamma,
        }
    }

    /// Feature-Dimension.
    pub fn dim(&self) -> usize {
        self.dim
    }

    /// Regularisierungsparameter `λ`.
    pub fn lambda(&self) -> f32 {
        self.lambda
    }

    /// Abklingfaktor `γ`.
    pub fn gamma(&self) -> f32 {
        self.gamma
    }

    fn check(&self, context: &[f32]) -> Result<(), RieGreedyError> {
        if context.len() != self.dim {
            return Err(RieGreedyError::DimensionMismatch {
                expected: self.dim,
                actual: context.len(),
            });
        }
        if context.iter().any(|v| !v.is_finite()) {
            return Err(RieGreedyError::NonFinite);
        }
        Ok(())
    }

    /// Parameter-Schätzung `μ̂ = Λ⁻¹ η`.
    pub fn mu_hat(&self) -> Result<Vec<f32>, RieGreedyError> {
        mat_vec(&self.precision_inv, &self.info_vector, self.dim)
    }

    /// Gierige Vorhersage `μ̂ · x`.
    pub fn predict(&self, context: &[f32]) -> Result<f32, RieGreedyError> {
        self.check(context)?;
        let mu = self.mu_hat()?;
        let score: f32 = mu.iter().zip(context).map(|(a, b)| a * b).sum();
        if score.is_finite() {
            Ok(score)
        } else {
            Err(RieGreedyError::NonFinite)
        }
    }

    /// Diskontierung vor dem Sherman-Morrison-Rang-1-Update; bei Fehler bleibt der Zustand unverändert.
    pub fn update(&mut self, context: &[f32], reward: f32) -> Result<(), RieGreedyError> {
        self.check(context)?;
        if !reward.is_finite() {
            return Err(RieGreedyError::NonFinite);
        }
        let d = self.dim;
        let gamma_inv = 1.0 / self.gamma;
        let mut prec: Vec<f32> = self.precision_inv.iter().map(|v| v * gamma_inv).collect();
        let mut info: Vec<f32> = self.info_vector.iter().map(|v| v * self.gamma).collect();

        let v = mat_vec(&prec, context, d)?;
        let xt_v: f32 = context.iter().zip(&v).map(|(a, b)| a * b).sum();
        let denom = 1.0 + xt_v;
        if !denom.is_finite() || denom <= 1e-8 {
            return Err(RieGreedyError::NonFinite);
        }
        for (i, row) in prec.chunks_mut(d).enumerate() {
            let vi = v.get(i).copied().unwrap_or(0.0);
            for (cell, vj) in row.iter_mut().zip(&v) {
                *cell -= (vi * vj) / denom;
            }
        }
        for (e, x) in info.iter_mut().zip(context) {
            *e += reward * x;
        }
        if !prec.iter().all(|v| v.is_finite()) || !info.iter().all(|v| v.is_finite()) {
            return Err(RieGreedyError::NonFinite);
        }
        self.precision_inv = prec;
        self.info_vector = info;
        Ok(())
    }

    /// Spur der inversen Präzisionsmatrix.
    pub fn trace_precision_inv(&self) -> f32 {
        self.precision_inv
            .chunks(self.dim)
            .enumerate()
            .filter_map(|(i, row)| row.get(i))
            .sum()
    }
}

fn mat_vec(m: &[f32], x: &[f32], d: usize) -> Result<Vec<f32>, RieGreedyError> {
    let out: Vec<f32> = m
        .chunks(d)
        .map(|row| row.iter().zip(x).map(|(a, b)| a * b).sum::<f32>())
        .collect();
    if out.iter().all(|v| v.is_finite()) {
        Ok(out)
    } else {
        Err(RieGreedyError::NonFinite)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialisierung() {
        let p = RieGreedyProfile::new(4, 1.0, 0.9);
        assert_eq!(p.dim(), 4);
        assert_eq!(p.trace_precision_inv(), 4.0);
    }

    #[test]
    fn lernt_lineares_signal_und_ist_deterministisch() {
        let mut a = RieGreedyProfile::new(2, 1.0, 1.0);
        let mut b = a.clone();
        for _ in 0..200 {
            for p in [&mut a, &mut b] {
                assert!(p.update(&[1.0, 0.0], 2.0).is_ok());
                assert!(p.update(&[0.0, 1.0], -1.0).is_ok());
            }
        }
        assert_eq!(a, b);
        let s = a.predict(&[1.0, 1.0]).unwrap_or(f32::NAN);
        assert!((s - 1.0).abs() < 0.1, "score {s}");
    }

    #[test]
    fn dimensions_und_nan_guards_lassen_zustand_unveraendert() {
        let mut p = RieGreedyProfile::new(2, 1.0, 0.9);
        let before = p.clone();
        assert_eq!(
            p.update(&[1.0], 1.0),
            Err(RieGreedyError::DimensionMismatch {
                expected: 2,
                actual: 1
            })
        );
        assert_eq!(
            p.update(&[f32::NAN, 0.0], 1.0),
            Err(RieGreedyError::NonFinite)
        );
        assert_eq!(
            p.update(&[1.0, 0.0], f32::INFINITY),
            Err(RieGreedyError::NonFinite)
        );
        assert_eq!(p, before);
        assert!(p.predict(&[1.0]).is_err());
    }

    #[test]
    fn ungueltige_parameter_werden_normalisiert() {
        let p = RieGreedyProfile::new(0, -1.0, f32::NAN);
        assert_eq!((p.dim(), p.lambda(), p.gamma()), (1, 1.0, 1.0));
    }
}
