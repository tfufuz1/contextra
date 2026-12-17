//! Kantenverstärkung (Hebb-Lernen, Pheromon, Homöostase) als reine Numerik.
//!
//! Feature `edge-reinforcement` (Default aus). Das Modul besitzt weder Speicher noch Uhr noch
//! Zufall: Aufrufer übergeben Gewichte und erhalten neue Gewichte. Die Wirkung auf den
//! Graphen (Persistenz, Rangierung) läuft ausschließlich über die kanonischen Nähte.
//! Aktualisierung geschieht nach dem Retrieval, nie währenddessen.
//!
//! (restored from 7bc666616, restore/quarantine/06-edge-reinforcement)

/// Fehler bei ungültiger Konfiguration oder Eingabe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ReinforcementError {
    /// Ein Parameter ist nicht endlich oder außerhalb seines Wertebereichs.
    #[error("ungültiger Parameter: {0}")]
    InvalidParam(&'static str),
}

/// Verstärkungsgewichte einer Kante.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EdgeWeights {
    /// Hebb-Gewicht (>= 0, endlich).
    pub hebbian: f32,
    /// Pheromon-Gewicht (>= 0, endlich).
    pub pheromone: f32,
}

/// Konfiguration der Verstärkung.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReinforcementConfig {
    /// Lernrate η, `[0, 1]`.
    pub eta: f32,
    /// Passiver Zerfall δ, `[0, 1]`.
    pub delta: f32,
    /// Maximales Gesamtgewicht je Knoten (> 0).
    pub w_max: f32,
    /// Verdunstungsrate ρ, `[0, 1]`.
    pub rho: f32,
    /// Belohnungskonstante Q (>= 0).
    pub q: f32,
    /// Mischkoeffizient α, `[0, 1]`.
    pub alpha: f32,
}

impl Default for ReinforcementConfig {
    fn default() -> Self {
        Self {
            eta: 0.01,
            delta: 0.001,
            w_max: 10.0,
            rho: 0.05,
            q: 1.0,
            alpha: 0.5,
        }
    }
}

fn unit(v: f32, name: &'static str) -> Result<(), ReinforcementError> {
    if v.is_finite() && (0.0..=1.0).contains(&v) {
        Ok(())
    } else {
        Err(ReinforcementError::InvalidParam(name))
    }
}

impl ReinforcementConfig {
    /// Prüft alle Parameter auf Endlichkeit und Wertebereich.
    pub fn validate(&self) -> Result<(), ReinforcementError> {
        unit(self.eta, "eta")?;
        unit(self.delta, "delta")?;
        unit(self.rho, "rho")?;
        unit(self.alpha, "alpha")?;
        if !(self.w_max.is_finite() && self.w_max > 0.0) {
            return Err(ReinforcementError::InvalidParam("w_max"));
        }
        if !(self.q.is_finite() && self.q >= 0.0) {
            return Err(ReinforcementError::InvalidParam("q"));
        }
        Ok(())
    }
}

fn check_weight(v: f32, name: &'static str) -> Result<(), ReinforcementError> {
    if v.is_finite() && v >= 0.0 {
        Ok(())
    } else {
        Err(ReinforcementError::InvalidParam(name))
    }
}

/// Gemischter Score `α·hebbian + (1−α)·pheromone`.
pub fn mixed_score(w: EdgeWeights, alpha: f32) -> Result<f32, ReinforcementError> {
    unit(alpha, "alpha")?;
    check_weight(w.hebbian, "hebbian")?;
    check_weight(w.pheromone, "pheromone")?;
    Ok(alpha * w.hebbian + (1.0 - alpha) * w.pheromone)
}

/// Hebb-Schritt. Liefert `true`, wenn das Einzelgewicht `w_max` überschreitet
/// (Aufrufer skaliert dann homöostatisch).
pub fn hebbian_step(
    w: &mut EdgeWeights,
    co_activation: f32,
    cfg: &ReinforcementConfig,
) -> Result<bool, ReinforcementError> {
    cfg.validate()?;
    check_weight(w.hebbian, "hebbian")?;
    check_weight(co_activation, "co_activation")?;
    let delta = cfg.eta * co_activation - cfg.delta * w.hebbian;
    w.hebbian = (w.hebbian + delta).max(0.0);
    Ok(w.hebbian > cfg.w_max)
}

/// Pheromon-Schritt (Verdunstung plus Verstärkung `Q / Pfadlänge`).
pub fn pheromone_step(
    w: &mut EdgeWeights,
    path_len: u32,
    cfg: &ReinforcementConfig,
) -> Result<(), ReinforcementError> {
    cfg.validate()?;
    check_weight(w.pheromone, "pheromone")?;
    let gain = if path_len > 0 {
        cfg.q / path_len as f32
    } else {
        0.0
    };
    w.pheromone = ((1.0 - cfg.rho) * w.pheromone + gain).max(0.0);
    Ok(())
}

/// Homöostase: übersteigt `Σ hebbian` den Wert `w_max`, werden alle proportional skaliert.
pub fn homeostatic_scale(edges: &mut [EdgeWeights], w_max: f32) -> Result<(), ReinforcementError> {
    if !(w_max.is_finite() && w_max > 0.0) {
        return Err(ReinforcementError::InvalidParam("w_max"));
    }
    let mut sum = 0.0f64;
    for e in edges.iter() {
        check_weight(e.hebbian, "hebbian")?;
        sum += f64::from(e.hebbian);
    }
    let cap = f64::from(w_max);
    if sum > cap {
        // Verhältnis liegt in (0, 1): die Verengung auf f32 ist beabsichtigt und verlustarm.
        #[allow(clippy::cast_possible_truncation)]
        let scale = (cap / sum) as f32;
        for e in edges.iter_mut() {
            e.hebbian = (e.hebbian * scale).max(0.0);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn mischscore() {
        let s = mixed_score(
            EdgeWeights {
                hebbian: 0.3,
                pheromone: 0.7,
            },
            0.5,
        )
        .unwrap();
        assert!((s - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn hebb_zerfall() {
        let cfg = ReinforcementConfig::default();
        let mut w = EdgeWeights {
            hebbian: 1.0,
            pheromone: 0.0,
        };
        for _ in 0..1000 {
            hebbian_step(&mut w, 0.0, &cfg).unwrap();
        }
        assert!(w.hebbian < 0.4 && w.hebbian >= 0.0);
    }

    #[test]
    fn homoeostase_kappt() {
        let mut e = [EdgeWeights {
            hebbian: 8.0,
            pheromone: 0.0,
        }; 2];
        homeostatic_scale(&mut e, 10.0).unwrap();
        assert!((e[0].hebbian - 5.0).abs() < 1e-5 && (e[1].hebbian - 5.0).abs() < 1e-5);
    }

    #[test]
    fn pheromon_verdunstung() {
        let cfg = ReinforcementConfig::default();
        let mut w = EdgeWeights {
            hebbian: 0.0,
            pheromone: 1.0,
        };
        pheromone_step(&mut w, 0, &cfg).unwrap();
        assert!((w.pheromone - 0.95).abs() < 1e-5);
    }

    #[test]
    fn nan_und_inf_abgelehnt() {
        let cfg = ReinforcementConfig::default();
        let mut w = EdgeWeights::default();
        assert!(hebbian_step(&mut w, f32::NAN, &cfg).is_err());
        assert!(hebbian_step(&mut w, f32::INFINITY, &cfg).is_err());
        assert!(hebbian_step(&mut w, -1.0, &cfg).is_err());
        let bad = ReinforcementConfig {
            eta: f32::NAN,
            ..cfg
        };
        assert!(pheromone_step(&mut w, 1, &bad).is_err());
        let mut e = [EdgeWeights {
            hebbian: f32::NAN,
            pheromone: 0.0,
        }];
        assert!(homeostatic_scale(&mut e, 1.0).is_err());
    }

    proptest! {
        #[test]
        fn homoeostase_summe_und_nichtnegativ(ws in proptest::collection::vec(0.0f32..1e6, 0..64), cap in 0.1f32..100.0) {
            let mut e: Vec<EdgeWeights> = ws.iter().map(|h| EdgeWeights { hebbian: *h, pheromone: 0.0 }).collect();
            homeostatic_scale(&mut e, cap).unwrap();
            let sum: f64 = e.iter().map(|x| f64::from(x.hebbian)).sum();
            prop_assert!(sum <= f64::from(cap) * (1.0 + 1e-4));
            prop_assert!(e.iter().all(|x| x.hebbian >= 0.0 && x.hebbian.is_finite()));
        }
    }
}
