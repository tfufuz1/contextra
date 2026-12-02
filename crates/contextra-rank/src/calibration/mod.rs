//! # Kalibrierungssubsystem (`calibration`)
//!
//! **Ring:** Ring 0 (Ranking & Kalibrierung)
//!
//! Dieses Modul bündelt Algorithmen zur Wahrscheinlichkeitskalibrierung von Roh-Scores
//! mittels Isotonischer Regression (PAVA).
pub mod isotonic;

pub use isotonic::{Clock, IsotonicCalibrator};

use crate::error::{RankError, Result};
use serde::{Deserialize, Serialize};

/// Versionierter Container für Kalibrierungsmodelle (Klassenvertrag RANK-1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Calibrator {
    /// Isotonische Regression via PAVA mit Format-Version 1.
    #[serde(rename = "isotonic_v1")]
    Isotonic {
        /// Format-Versionsfeld für defensive Dekodierung.
        format_version: u8,
        /// Isotonischer Kalibrierer.
        calibrator: IsotonicCalibrator,
    },
}

impl Calibrator {
    /// Erzeugt einen neuen `Calibrator` basierend auf einem `IsotonicCalibrator`.
    pub fn isotonic(calibrator: IsotonicCalibrator) -> Self {
        Self::Isotonic {
            format_version: 1,
            calibrator,
        }
    }
}

/// Kalibriert einen Roh-Score anhand eines übergebenen Kalibrierers (Klassenvertrag RANK-1).
///
/// # Fehler
/// Gibt `RankError::InvalidInput` zurück, wenn `raw` nicht endlich ist (NaN oder Inf)
/// oder wenn die Format-Version des Kalibrierers inkompatibel ist.
pub fn calibrate_score(raw: f32, calibrator: &Calibrator) -> Result<f32> {
    if !raw.is_finite() {
        return Err(RankError::InvalidInput(format!(
            "Cannot calibrate non-finite score {raw}"
        )));
    }

    match calibrator {
        Calibrator::Isotonic {
            format_version,
            calibrator,
        } => {
            if *format_version != 1 {
                return Err(RankError::Calibration(format!(
                    "Unsupported Isotonic calibrator format version: {format_version}"
                )));
            }
            let mut cal_clone = calibrator.clone();
            cal_clone.calibrated_probability(raw).ok_or_else(|| {
                RankError::Calibration("Isotonic calibrator not yet warm".to_string())
            })
        }
    }
}
