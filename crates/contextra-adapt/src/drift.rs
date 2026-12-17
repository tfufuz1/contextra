//! Drift-Detektoren: Catoni-CUSUM und Ensemble mit dem Lyapunov-Wächter.
//! Die Kopplung an eine Bandit-Policy (DriftPolicyBridge) folgt mit dem Bandit-Port (B-1150).

use crate::lyapunov::LyapunovDriftWatcher;

/// Drift detection signal returned by a [`DriftDetector`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriftSignal {
    /// Signal distribution is stable.
    Stable,
    /// Distributional drift detected.
    Detected,
}

/// Generic interface for sequential O(1) drift detectors.
pub trait DriftDetector {
    /// Observes a reward or non-conformity score and returns the updated drift signal.
    fn observe(&mut self, reward: f32) -> DriftSignal;
    /// Returns `true` if drift is currently detected.
    fn is_drifting(&self) -> bool;
}

/// Catoni-M-estimator based robust drift detector (arXiv:2505.20051 & arXiv:2501.10974).
///
/// Uses influence function $\psi(x) = \frac{x}{1 + |x|}$ for $O(1)$ robust mean estimation,
/// paired with CUSUM sequential change-point accumulation.
/// Deterministic (P28) and robust against isolated reward outliers.
#[derive(Debug, Clone)]
pub struct CatoniDriftDetector {
    /// Robust mean estimate $\mu$.
    pub catoni_mu: f64,
    /// CUSUM sequential change detection accumulator.
    pub cusum_sum: f64,
    /// Threshold for declaring drift detection.
    pub threshold: f64,
    /// Learning rate $\alpha$ for Catoni M-estimator updates.
    pub alpha: f64,
    /// Baseline target mean reward.
    pub baseline_reward: f64,
}

impl Default for CatoniDriftDetector {
    fn default() -> Self {
        Self::new(0.5, 2.0, 0.05)
    }
}

impl CatoniDriftDetector {
    /// Creates a new `CatoniDriftDetector` with specified baseline, threshold, and learning rate.
    pub fn new(baseline_reward: f64, threshold: f64, alpha: f64) -> Self {
        Self {
            catoni_mu: baseline_reward,
            cusum_sum: 0.0,
            threshold: threshold.max(1e-6),
            alpha: alpha.clamp(0.001, 0.5),
            baseline_reward,
        }
    }

    /// Resets the CUSUM accumulator and restores `catoni_mu` to baseline.
    pub fn reset(&mut self) {
        self.cusum_sum = 0.0;
        self.catoni_mu = self.baseline_reward;
    }
}

impl DriftDetector for CatoniDriftDetector {
    fn observe(&mut self, reward: f32) -> DriftSignal {
        let x = f64::from(reward) - self.catoni_mu;
        // Influence function ψ(x) = x / (1 + |x|)
        let psi = x / (1.0 + x.abs());
        self.catoni_mu += self.alpha * psi;

        let slack = 0.05;
        let dev = (self.catoni_mu - self.baseline_reward).abs();
        if dev > slack {
            self.cusum_sum += dev - slack;
        } else {
            self.cusum_sum = (self.cusum_sum - 0.01).max(0.0);
        }

        if self.is_drifting() {
            DriftSignal::Detected
        } else {
            DriftSignal::Stable
        }
    }

    fn is_drifting(&self) -> bool {
        self.cusum_sum >= self.threshold
    }
}

/// Ensemble combination of [`LyapunovDriftWatcher`] and [`CatoniDriftDetector`].
///
/// Triggers drift response ONLY if BOTH detectors independently detect drift,
/// significantly reducing false positive rates under noisy or outlier-prone reward streams.
#[derive(Debug, Clone)]
pub struct EnsembleDriftWatcher {
    /// Primary Lyapunov drift watcher instance.
    pub lyapunov: LyapunovDriftWatcher,
    /// Secondary Catoni robust drift detector instance.
    pub catoni: CatoniDriftDetector,
}

impl Default for EnsembleDriftWatcher {
    fn default() -> Self {
        Self::new(
            LyapunovDriftWatcher::default(),
            CatoniDriftDetector::default(),
        )
    }
}

impl EnsembleDriftWatcher {
    /// Creates a new `EnsembleDriftWatcher`.
    pub fn new(lyapunov: LyapunovDriftWatcher, catoni: CatoniDriftDetector) -> Self {
        Self { lyapunov, catoni }
    }

    /// Observes a new reward / score and decides if drift is detected by BOTH detectors.
    pub fn observe_and_decide(&mut self, reward: f32) -> bool {
        let l = self.lyapunov.observe_score(reward);
        let c = self.catoni.observe(reward);
        l.is_drift_detected() && matches!(c, DriftSignal::Detected)
    }

    /// Sets the baseline distribution for the Lyapunov watcher and baseline mean for the Catoni detector.
    pub fn set_baseline(&mut self, baseline_scores: &[f32]) {
        self.lyapunov.set_baseline(baseline_scores);
        if !baseline_scores.is_empty() {
            let mean = baseline_scores.iter().map(|&v| f64::from(v)).sum::<f64>()
                / (baseline_scores.len() as f64);
            self.catoni.baseline_reward = mean;
            self.catoni.catoni_mu = mean;
            self.catoni.cusum_sum = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_catoni_drift_detector_stable_stream() {
        let mut detector = CatoniDriftDetector::new(0.5, 1.0, 0.05);
        for _ in 0..100 {
            let sig = detector.observe(0.5);
            assert_eq!(sig, DriftSignal::Stable);
        }
        assert!(!detector.is_drifting());
    }

    #[test]
    fn test_catoni_drift_detector_robust_to_single_outlier() {
        let mut detector = CatoniDriftDetector::new(0.5, 1.0, 0.05);
        for _ in 0..50 {
            detector.observe(0.5);
        }
        // Extreme single outlier
        let sig = detector.observe(100.0);
        assert_eq!(sig, DriftSignal::Stable);
        assert!(!detector.is_drifting());
    }

    #[test]
    fn test_catoni_drift_detector_detects_sustained_shift() {
        let mut detector = CatoniDriftDetector::new(0.5, 0.5, 0.1);
        for _ in 0..20 {
            detector.observe(0.5);
        }
        assert!(!detector.is_drifting());

        let mut detected = false;
        for _ in 0..30 {
            if detector.observe(0.9) == DriftSignal::Detected {
                detected = true;
                break;
            }
        }
        assert!(
            detected,
            "CatoniDriftDetector should detect sustained shift"
        );
    }

    #[test]
    fn test_ensemble_drift_watcher_requires_both() {
        let mut ensemble = EnsembleDriftWatcher::default();
        let baseline: Vec<f32> = (0..100).map(|i| (i as f32 / 100.0) * 0.2).collect();
        ensemble.set_baseline(&baseline);

        // Single outlier: neither or only one triggers drift
        let result = ensemble.observe_and_decide(100.0);
        assert!(!result, "Ensemble must not trigger drift on single outlier");
    }
}
