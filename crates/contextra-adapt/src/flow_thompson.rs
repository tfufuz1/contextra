//! Flow-Corrected Thompson Sampling (FC-TS) pro Arm (§21.3).
//!
//! Konfidenzgewichtete Sherman-Morrison-Updates, transportierte Belohnungen bezüglich der
//! geschätzten Drift-Rate, Ringpuffer fester Kapazität und deterministisches Thompson-Sampling.
//! Reine Berechnung: kein `serde`, keine Wanduhr, Zufall nur über [`FcTsRng`].
//!
//! Gegenüber dem Original bewusst entfallen: die Stub-`select_arm` des Einzel-Bandits
//! (lieferte immer `0`), die `HashMap`-Propensitätstypen (siehe `offpolicy`) und der
//! `serde`-Bericht (siehe `BanditShadowReport` ohne Serialisierung).

use std::fmt;
use std::sync::Arc;

use crate::shadow_mode::{ShadowDiscrepancy, ShadowSink};

/// Fehlerzustände für FC-TS.
#[derive(Debug, PartialEq, Eq, Clone)]
#[non_exhaustive]
pub enum FcTsError {
    /// Dimension des Eingabevektors passt nicht zur Arm-Dimension.
    DimensionMismatch {
        /// Erwartete Dimension.
        expected: usize,
        /// Tatsächliche Dimension.
        actual: usize,
    },
    /// Ein Wert ist NaN oder unendlich.
    NonFinite,
    /// Ungültige Konfiguration.
    InvalidConfig(&'static str),
}

impl fmt::Display for FcTsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DimensionMismatch { expected, actual } => {
                write!(
                    f,
                    "Dimension passt nicht: erwartet {expected}, erhalten {actual}"
                )
            }
            Self::NonFinite => f.write_str("nicht endlicher Zahlenwert"),
            Self::InvalidConfig(msg) => write!(f, "ungültige Konfiguration: {msg}"),
        }
    }
}

impl std::error::Error for FcTsError {}

/// Deterministischer Zufallsgenerator für das Thompson-Sampling.
pub trait FcTsRng {
    /// Nächste 64-Bit-Zufallszahl.
    fn next_u64(&mut self) -> u64;

    /// Gleichverteilte Zahl in `[0, 1)` (24 Bit Auflösung).
    fn next_f32(&mut self) -> f32 {
        let v = u32::try_from(self.next_u64() >> 40).unwrap_or(0);
        #[expect(
            clippy::cast_precision_loss,
            reason = "24 Bit passen exakt in die f32-Mantisse"
        )]
        let f = v as f32;
        f / 16_777_216.0
    }

    /// Standardnormalverteilte Zahl (Box-Muller).
    fn next_standard_normal(&mut self) -> f32 {
        let mut u1 = self.next_f32();
        while u1 <= 1e-7 {
            u1 = self.next_f32();
        }
        let u2 = self.next_f32();
        (-2.0 * u1.ln()).sqrt() * (std::f32::consts::TAU * u2).cos()
    }
}

/// Deterministische `SplitMix64`-Referenzimplementierung von [`FcTsRng`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// Neue Instanz mit Seed.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }
}

impl FcTsRng for SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// Konfiguration für FC-TS (§21.3).
#[derive(Debug, Clone, PartialEq)]
pub struct FcTsConfig {
    /// Feature-Dimension `d`.
    pub dim: usize,
    /// Ridge-Prior `λ > 0`.
    pub lambda: f32,
    /// Rauschvarianz `σ² > 0`.
    pub noise_var: f32,
    /// Kapazität des Drift-Fensters.
    pub window_capacity: usize,
    /// Explorations-Skalierung `v ≥ 0`.
    pub explore_scale: f32,
    /// Ridge-Regularisierung der Drift-Regression `ρ > 0`.
    pub drift_ridge: f32,
    /// Maximale euklidische Norm der Drift-Rate.
    pub max_drift_norm: f32,
}

impl Default for FcTsConfig {
    fn default() -> Self {
        Self {
            dim: 64,
            lambda: 1.0,
            noise_var: 1.0,
            window_capacity: 200,
            explore_scale: 1.0,
            drift_ridge: 10.0,
            max_drift_norm: 5.0,
        }
    }
}

fn pos_finite(v: f32) -> bool {
    v.is_finite() && v > 0.0
}

impl FcTsConfig {
    /// Validiert die Parameter.
    pub fn validate(&self) -> Result<(), FcTsError> {
        if self.dim == 0 {
            return Err(FcTsError::InvalidConfig("dim muss > 0 sein"));
        }
        if !pos_finite(self.lambda) {
            return Err(FcTsError::InvalidConfig("lambda muss endlich und > 0 sein"));
        }
        if !pos_finite(self.noise_var) {
            return Err(FcTsError::InvalidConfig(
                "noise_var muss endlich und > 0 sein",
            ));
        }
        if self.window_capacity == 0 {
            return Err(FcTsError::InvalidConfig("window_capacity muss > 0 sein"));
        }
        if !self.explore_scale.is_finite() || self.explore_scale < 0.0 {
            return Err(FcTsError::InvalidConfig(
                "explore_scale muss endlich und >= 0 sein",
            ));
        }
        if !pos_finite(self.drift_ridge) {
            return Err(FcTsError::InvalidConfig(
                "drift_ridge muss endlich und > 0 sein",
            ));
        }
        if !pos_finite(self.max_drift_norm) {
            return Err(FcTsError::InvalidConfig(
                "max_drift_norm muss endlich und > 0 sein",
            ));
        }
        Ok(())
    }
}

/// Token, das Drift-Neuberechnungen auf Ring-3-Hintergrundtasks beschränkt (AK-18).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ring3Token {
    _private: (),
}

/// Erzeugt einen [`Ring3Token`]; nur im Ring-3-Hintergrundtask aufzurufen.
pub fn ring3_background_task_token() -> Ring3Token {
    Ring3Token { _private: () }
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn u64_to_f32(v: u64) -> f32 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "Zeitdifferenzen sind klein; Rundung unkritisch"
    )]
    let f = v as f32;
    f
}

/// Laufzeitzustand eines FC-TS-Arms.
#[derive(Clone)]
pub struct FlowCorrectedThompsonBandit {
    config: FcTsConfig,
    inv_a: Vec<f32>,
    eta: Vec<f32>,
    mu: Vec<f32>,
    drift_rate: Vec<f32>,
    ctx: Box<[f32]>,
    rewards: Box<[f32]>,
    times: Box<[u64]>,
    head: usize,
    len: usize,
    time_step: u64,
    backup_inv_a: Vec<f32>,
    backup_eta: Vec<f32>,
    backup_mu: Vec<f32>,
    scratch_vx: Vec<f32>,
    shadow_sink: Option<Arc<dyn ShadowSink<u32>>>,
}

impl fmt::Debug for FlowCorrectedThompsonBandit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FlowCorrectedThompsonBandit")
            .field("config", &self.config)
            .field("mu", &self.mu)
            .field("drift_rate", &self.drift_rate)
            .field("len", &self.len)
            .field("time_step", &self.time_step)
            .field("has_shadow_sink", &self.shadow_sink.is_some())
            .finish_non_exhaustive()
    }
}

impl FlowCorrectedThompsonBandit {
    /// Neue Instanz; validiert die Konfiguration.
    pub fn new(config: FcTsConfig) -> Result<Self, FcTsError> {
        config.validate()?;
        let d = config.dim;
        let cap = config.window_capacity;
        let mut inv_a = vec![0.0f32; d * d];
        let inv_lambda = 1.0 / config.lambda;
        for (i, row) in inv_a.chunks_exact_mut(d).enumerate() {
            if let Some(c) = row.get_mut(i) {
                *c = inv_lambda;
            }
        }
        Ok(Self {
            config,
            backup_inv_a: inv_a.clone(),
            inv_a,
            eta: vec![0.0; d],
            mu: vec![0.0; d],
            drift_rate: vec![0.0; d],
            ctx: vec![0.0; cap * d].into_boxed_slice(),
            rewards: vec![0.0; cap].into_boxed_slice(),
            times: vec![0; cap].into_boxed_slice(),
            head: 0,
            len: 0,
            time_step: 0,
            backup_eta: vec![0.0; d],
            backup_mu: vec![0.0; d],
            scratch_vx: vec![0.0; d],
            shadow_sink: None,
        })
    }

    /// Hängt eine Diskrepanz-Senke für den Schattenvergleich an (§12).
    #[must_use]
    pub fn with_shadow_sink(mut self, sink: Arc<dyn ShadowSink<u32>>) -> Self {
        self.shadow_sink = Some(sink);
        self
    }

    /// Konfigurierte Senke.
    pub fn shadow_sink(&self) -> Option<&Arc<dyn ShadowSink<u32>>> {
        self.shadow_sink.as_ref()
    }

    /// Konfiguration.
    pub fn config(&self) -> &FcTsConfig {
        &self.config
    }

    /// Mittelwert-Vektor `μ`.
    pub fn mu(&self) -> &[f32] {
        &self.mu
    }

    /// Drift-Rate `δ`.
    pub fn drift_rate(&self) -> &[f32] {
        &self.drift_rate
    }

    /// Inverse Kovarianz `A⁻¹` (`d × d`, zeilenweise).
    pub fn inv_a(&self) -> &[f32] {
        &self.inv_a
    }

    fn check_context(&self, context: &[f32]) -> Result<(), FcTsError> {
        if context.len() != self.config.dim {
            return Err(FcTsError::DimensionMismatch {
                expected: self.config.dim,
                actual: context.len(),
            });
        }
        if context.iter().any(|v| !v.is_finite()) {
            return Err(FcTsError::NonFinite);
        }
        Ok(())
    }

    /// Akkumuliert eine Beobachtung mit konfidenzgewichtetem Transport (§21.3).
    ///
    /// Bei Nicht-Finitheit wird der Zustand vollständig zurückgerollt (keine Allokation).
    pub fn update_with_flow(
        &mut self,
        context: &[f32],
        reward: f32,
        observation_time: u64,
        confidence_weight: f32,
    ) -> Result<(), FcTsError> {
        let d = self.config.dim;
        self.check_context(context)?;
        if !reward.is_finite() || !confidence_weight.is_finite() || confidence_weight < 0.0 {
            return Err(FcTsError::NonFinite);
        }

        self.backup_inv_a.copy_from_slice(&self.inv_a);
        self.backup_eta.copy_from_slice(&self.eta);
        self.backup_mu.copy_from_slice(&self.mu);

        // Transportierte Belohnung r̂ = r + Δt·⟨δ, x⟩.
        let dt = u64_to_f32(self.time_step.saturating_sub(observation_time));
        let r_hat = reward + dt * dot(&self.drift_rate, context);

        // Sherman-Morrison mit s = ω / σ².
        let s = confidence_weight / self.config.noise_var;
        let mut xt_v = 0.0f32;
        for ((row, out), x) in self
            .inv_a
            .chunks_exact(d)
            .zip(self.scratch_vx.iter_mut())
            .zip(context)
        {
            let row_dot = dot(row, context);
            *out = row_dot;
            xt_v += x * row_dot;
        }
        let factor = s / (1.0 + s * xt_v).max(1e-8);
        for (row, vi) in self.inv_a.chunks_exact_mut(d).zip(&self.scratch_vx) {
            for (cell, vj) in row.iter_mut().zip(&self.scratch_vx) {
                *cell -= factor * vi * vj;
            }
        }

        let s_rhat = s * r_hat;
        for (e, x) in self.eta.iter_mut().zip(context) {
            *e += s_rhat * x;
        }
        for (m, row) in self.mu.iter_mut().zip(self.inv_a.chunks_exact(d)) {
            *m = dot(row, &self.eta);
        }

        let valid = r_hat.is_finite()
            && self.inv_a.iter().all(|v| v.is_finite())
            && self.eta.iter().all(|v| v.is_finite())
            && self.mu.iter().all(|v| v.is_finite());
        if !valid {
            self.inv_a.copy_from_slice(&self.backup_inv_a);
            self.eta.copy_from_slice(&self.backup_eta);
            self.mu.copy_from_slice(&self.backup_mu);
            return Err(FcTsError::NonFinite);
        }

        let cap = self.config.window_capacity;
        let slot = self.head;
        if let Some(dst) = self.ctx.chunks_exact_mut(d).nth(slot) {
            dst.copy_from_slice(context);
        }
        if let Some(r) = self.rewards.get_mut(slot) {
            *r = reward;
        }
        if let Some(t) = self.times.get_mut(slot) {
            *t = observation_time;
        }
        self.head = (self.head + 1) % cap;
        self.len = (self.len + 1).min(cap);
        self.time_step = self.time_step.saturating_add(1);
        Ok(())
    }

    /// Thompson-Sample-Score `⟨w, x⟩` mit `wᵢ = μᵢ + v·√max(A⁻¹ᵢᵢ,0)·zᵢ`.
    pub fn sample_score(&self, context: &[f32], rng: &mut dyn FcTsRng) -> Result<f32, FcTsError> {
        let d = self.config.dim;
        self.check_context(context)?;
        let v = self.config.explore_scale;
        let mut score = 0.0f32;
        for (i, ((row, mu), x)) in self
            .inv_a
            .chunks_exact(d)
            .zip(&self.mu)
            .zip(context)
            .enumerate()
        {
            let diag = row.get(i).copied().unwrap_or(0.0).max(0.0);
            let z = rng.next_standard_normal();
            score += (mu + v * diag.sqrt() * z) * x;
        }
        if score.is_finite() {
            Ok(score)
        } else {
            Err(FcTsError::NonFinite)
        }
    }

    /// Baseline-Score `⟨μ, x⟩` ohne Exploration.
    pub fn baseline_score(&self, context: &[f32]) -> Result<f32, FcTsError> {
        self.check_context(context)?;
        let score = dot(&self.mu, context);
        if score.is_finite() {
            Ok(score)
        } else {
            Err(FcTsError::NonFinite)
        }
    }

    /// Berechnet `δ` aus dem Fenster per Ridge-Regression (CG-Löser); einzige Schreibstelle
    /// von `drift_rate`. Bei nicht endlichem Ergebnis bleibt die bisherige Rate erhalten und
    /// `false` wird gemeldet.
    ///
    /// ```compile_fail
    /// use contextra_adapt::flow_thompson::{FcTsConfig, FlowCorrectedThompsonBandit};
    /// let mut bandit = FlowCorrectedThompsonBandit::new(FcTsConfig::default()).unwrap();
    /// bandit.recompute_drift_rate_from_window(); // Token fehlt
    /// ```
    pub fn recompute_drift_rate_from_window(&mut self, _token: &Ring3Token) -> bool {
        let d = self.config.dim;
        if self.len == 0 {
            self.drift_rate.fill(0.0);
            return true;
        }
        let cap = self.config.window_capacity;
        let rho = self.config.drift_ridge;

        let mut ztz = vec![0.0f32; d * d];
        for (i, row) in ztz.chunks_exact_mut(d).enumerate() {
            if let Some(c) = row.get_mut(i) {
                *c = rho;
            }
        }
        let mut zte = vec![0.0f32; d];
        let mut z = vec![0.0f32; d];

        for k in 0..self.len {
            let idx = (self.head + cap - self.len + k) % cap;
            let (Some(x_s), Some(&r_s), Some(&t_s)) = (
                self.ctx.chunks_exact(d).nth(idx),
                self.rewards.get(idx),
                self.times.get(idx),
            ) else {
                continue;
            };
            let dt_s = u64_to_f32(self.time_step.saturating_sub(t_s));
            let e_s = r_s - dot(&self.mu, x_s);
            for (zi, x) in z.iter_mut().zip(x_s) {
                *zi = dt_s * x;
            }
            for ((row, zte_i), zi) in ztz.chunks_exact_mut(d).zip(zte.iter_mut()).zip(&z) {
                *zte_i += zi * e_s;
                for (cell, zj) in row.iter_mut().zip(&z) {
                    *cell += zi * zj;
                }
            }
        }

        // Conjugate Gradient für (ZᵀZ + ρI) δ = Zᵀe.
        let mut delta = vec![0.0f32; d];
        let mut r = zte;
        let mut p = r.clone();
        let mut ap = vec![0.0f32; d];
        let mut r_sq = dot(&r, &r);
        if r_sq >= 1e-12 {
            for _ in 0..d {
                for (a, row) in ap.iter_mut().zip(ztz.chunks_exact(d)) {
                    *a = dot(row, &p);
                }
                let p_ap = dot(&p, &ap);
                if p_ap <= 1e-12 || !p_ap.is_finite() {
                    break;
                }
                let alpha = r_sq / p_ap;
                for (dl, pi) in delta.iter_mut().zip(&p) {
                    *dl += alpha * pi;
                }
                for (ri, api) in r.iter_mut().zip(&ap) {
                    *ri -= alpha * api;
                }
                let r_sq_new = dot(&r, &r);
                if r_sq_new < 1e-10 || !r_sq_new.is_finite() {
                    break;
                }
                let beta = r_sq_new / r_sq;
                r_sq = r_sq_new;
                for (pi, ri) in p.iter_mut().zip(&r) {
                    *pi = ri + beta * *pi;
                }
            }
        }

        if delta.iter().any(|v| !v.is_finite()) {
            return false;
        }
        let norm = dot(&delta, &delta).sqrt();
        if norm > self.config.max_drift_norm && norm > 1e-8 {
            let scale = self.config.max_drift_norm / norm;
            for v in &mut delta {
                *v *= scale;
            }
        }
        self.drift_rate = delta;
        true
    }
}

/// Menge von FC-TS-Armen; Auswahl per Argmax über Thompson-Samples.
#[derive(Debug, Clone, Default)]
pub struct FcTsArmSet {
    /// Bandit-Arme (Index = Arm-ID).
    pub arms: Vec<FlowCorrectedThompsonBandit>,
}

impl FcTsArmSet {
    /// Hängt die Senke an alle Arme.
    #[must_use]
    pub fn with_shadow_sink(mut self, sink: Arc<dyn ShadowSink<u32>>) -> Self {
        for arm in &mut self.arms {
            arm.shadow_sink = Some(Arc::clone(&sink));
        }
        self
    }

    /// Arm mit höchstem Sample (bei Gleichstand kleinster Index). Mit Senke wird zusätzlich
    /// die Baseline-Wahl protokolliert; Ergebnis ist stets der Kandidat (INV-ROB-8).
    pub fn select_arm(&self, context: &[f32], rng: &mut dyn FcTsRng) -> Result<u32, FcTsError> {
        if self.arms.is_empty() {
            return Err(FcTsError::InvalidConfig("FcTsArmSet ist leer"));
        }
        let mut best = (0usize, f32::NEG_INFINITY);
        for (i, arm) in self.arms.iter().enumerate() {
            let sample = arm.sample_score(context, rng)?;
            if sample > best.1 {
                best = (i, sample);
            }
        }
        let candidate = u32::try_from(best.0).unwrap_or(u32::MAX);

        if let Some(sink) = self.arms.iter().find_map(|a| a.shadow_sink.as_ref()) {
            let mut base = (0usize, f32::NEG_INFINITY);
            for (i, arm) in self.arms.iter().enumerate() {
                let s = arm.baseline_score(context)?;
                if s > base.1 {
                    base = (i, s);
                }
            }
            sink.record(ShadowDiscrepancy {
                baseline: u32::try_from(base.0).unwrap_or(u32::MAX),
                candidate,
                context_id: 0,
            });
        }
        Ok(candidate)
    }
}

/// Minimale Zahl Schattenproben für den Default-Flip.
pub const MIN_BANDIT_SHADOW_SAMPLES: u64 = 10_000;
/// Maximales kumulatives Regret für den Default-Flip.
pub const MAX_CUMULATIVE_REGRET_THRESHOLD: f64 = 0.0;

/// Aggregierter Schattenbericht für den Bandit-Default-Flip.
#[derive(Debug, Clone, PartialEq)]
pub struct BanditShadowReport {
    /// Anzahl ausgewerteter Proben.
    pub sample_count: u64,
    /// Kumulatives Regret des Kandidaten gegenüber der Baseline.
    pub cumulative_regret: f64,
    /// p99-Latenzdifferenz (FC-TS − Baseline) in Mikrosekunden.
    pub p99_latency_delta_us: f64,
    /// Optionale Reward-Verbesserung.
    pub reward_improvement_ratio: Option<f32>,
}

/// Default-Flip-Gate für den Bandit.
pub trait BanditDefaultFlipGate {
    /// `true` ⇔ ≥ 10 000 Proben, Regret ≤ 0 und p99-Delta ≤ 0.
    fn should_flip(&self, report: &BanditShadowReport) -> bool;
}

/// Standardimplementierung von [`BanditDefaultFlipGate`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DefaultBanditFlipGate;

impl BanditDefaultFlipGate for DefaultBanditFlipGate {
    fn should_flip(&self, report: &BanditShadowReport) -> bool {
        report.sample_count >= MIN_BANDIT_SHADOW_SAMPLES
            && report.cumulative_regret <= MAX_CUMULATIVE_REGRET_THRESHOLD
            && report.p99_latency_delta_us <= 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shadow_mode::BoundedShadowSink;

    fn cfg(dim: usize) -> FcTsConfig {
        FcTsConfig {
            dim,
            window_capacity: 8,
            ..FcTsConfig::default()
        }
    }

    #[test]
    fn splitmix_reproduzierbar() {
        let mut a = SplitMix64::new(42);
        let mut b = SplitMix64::new(42);
        assert!((0..10).all(|_| a.next_u64() == b.next_u64()));
    }

    #[test]
    fn normalverteilung_endlich_und_zentriert() {
        let mut r = SplitMix64::new(7);
        let n = 4000;
        let sum: f32 = (0..n).map(|_| r.next_standard_normal()).sum();
        assert!(sum.is_finite());
        assert!((sum / 4000.0).abs() < 0.1);
    }

    #[test]
    fn konfig_validierung() {
        assert!(FcTsConfig::default().validate().is_ok());
        let bad = FcTsConfig {
            dim: 0,
            ..FcTsConfig::default()
        };
        assert!(bad.validate().is_err());
        let bad = FcTsConfig {
            lambda: f32::NAN,
            ..FcTsConfig::default()
        };
        assert!(bad.validate().is_err());
    }

    #[test]
    fn dimension_und_nonfinite_abgelehnt() {
        let Ok(mut b) = FlowCorrectedThompsonBandit::new(cfg(3)) else {
            return;
        };
        assert_eq!(
            b.update_with_flow(&[1.0, 0.0], 1.0, 0, 1.0),
            Err(FcTsError::DimensionMismatch {
                expected: 3,
                actual: 2
            })
        );
        assert_eq!(
            b.update_with_flow(&[1.0, f32::NAN, 0.0], 1.0, 0, 1.0),
            Err(FcTsError::NonFinite)
        );
        assert_eq!(
            b.update_with_flow(&[1.0, 0.0, 0.0], f32::INFINITY, 0, 1.0),
            Err(FcTsError::NonFinite)
        );
    }

    #[test]
    fn lernt_belohnungsrichtung() {
        let Ok(mut b) = FlowCorrectedThompsonBandit::new(cfg(2)) else {
            return;
        };
        for t in 0..20u64 {
            assert!(b.update_with_flow(&[1.0, 0.0], 1.0, t, 1.0).is_ok());
        }
        let hoch = b.baseline_score(&[1.0, 0.0]).unwrap_or(f32::NAN);
        let null = b.baseline_score(&[0.0, 1.0]).unwrap_or(f32::NAN);
        assert!(hoch > 0.8, "hoch = {hoch}");
        assert!(null.abs() < 1e-3, "null = {null}");
    }

    #[test]
    fn drift_rate_geklemmt_und_nur_mit_token() {
        let Ok(mut b) = FlowCorrectedThompsonBandit::new(cfg(2)) else {
            return;
        };
        for t in 0..8u64 {
            let r = 0.5 * u64_to_f32(t);
            assert!(b.update_with_flow(&[1.0, 1.0], r, t, 1.0).is_ok());
        }
        assert!(b.recompute_drift_rate_from_window(&ring3_background_task_token()));
        let norm = dot(b.drift_rate(), b.drift_rate()).sqrt();
        assert!(norm.is_finite() && norm <= b.config().max_drift_norm + 1e-4);
    }

    #[test]
    fn armset_leer_und_gleichstand() {
        let leer = FcTsArmSet::default();
        let mut rng = SplitMix64::new(1);
        assert!(leer.select_arm(&[0.0], &mut rng).is_err());

        let arms = (0..3)
            .flat_map(|_| {
                FlowCorrectedThompsonBandit::new(FcTsConfig {
                    explore_scale: 0.0,
                    ..cfg(2)
                })
            })
            .collect();
        let set = FcTsArmSet { arms };
        assert_eq!(set.select_arm(&[1.0, 1.0], &mut rng), Ok(0));
    }

    #[test]
    fn schattensenke_protokolliert_baseline_und_kandidat() {
        let sink = Arc::new(BoundedShadowSink::<u32>::new(4));
        let arms = (0..2)
            .flat_map(|_| FlowCorrectedThompsonBandit::new(cfg(2)))
            .collect();
        let set = FcTsArmSet { arms }.with_shadow_sink(sink.clone());
        let mut rng = SplitMix64::new(3);
        assert!(set.select_arm(&[1.0, 0.5], &mut rng).is_ok());
        assert_eq!(sink.len(), 1);
    }

    #[test]
    fn flip_gate_verlangt_alle_bedingungen() {
        let gate = DefaultBanditFlipGate;
        let ok = BanditShadowReport {
            sample_count: MIN_BANDIT_SHADOW_SAMPLES,
            cumulative_regret: 0.0,
            p99_latency_delta_us: 0.0,
            reward_improvement_ratio: None,
        };
        assert!(gate.should_flip(&ok));
        assert!(!gate.should_flip(&BanditShadowReport {
            sample_count: 9_999,
            ..ok.clone()
        }));
        assert!(!gate.should_flip(&BanditShadowReport {
            cumulative_regret: 0.1,
            ..ok.clone()
        }));
        assert!(!gate.should_flip(&BanditShadowReport {
            p99_latency_delta_us: 1.0,
            ..ok
        }));
    }
}
