//! Kalibrierung von Relevanzwerten (Gruppe 09, EPAG): Platt-Skalierung und
//! adaptive Konformalkalibrierung. Reine, deterministische Berechnung ohne
//! Uhr, ohne I/O und ohne Zugriff auf Speicher (Feature `calibration`).

pub mod conformal;
pub mod platt;

pub use conformal::{AdaptiveConformalCalibrator, ConformalCalibrator, ConformalError};
pub use platt::PlattScaler;
