//! Hardware-Thermoschutz (`ThermalGuard`) für lokale LLM- und Benchmark-Läufe.
//!
//! Schützt Laptops mit fehlerhaften ACPI-Trip-Points (z. B. ASUS Ryzen 5 3500U:
//! `critical = 103 °C`, `passive = 110 °C`), indem vor und zwischen rechenintensiven
//! Schritten die Linux-Sensoren (`acpitz`, `k10temp`, `amdgpu`) gelesen werden.
//!
//! - Ab `soft_limit_c` (Standard 86 °C): automatische Abkühlpause bis `resume_temp_c` (78 °C).
//! - Ab `hard_abort_c` (Standard 94 °C): sofortiger geordneter Abbruch (Fail-Closed).

use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::time::Duration;

/// Aktuelle Momentaufnahme der relevanten Temperatursensoren (in °C).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct ThermalReading {
    pub acpitz_c: Option<f64>,
    pub k10temp_c: Option<f64>,
    pub amdgpu_c: Option<f64>,
    pub max_c: f64,
}

/// Konfigurierbarer Thermoschutz-Wächter.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermalGuard {
    /// Temperatur in °C, ab der eine Abkühlpause eingelegt wird.
    pub soft_limit_c: f64,
    /// Zieltemperatur in °C, unter der nach einer Pause weitergearbeitet wird.
    pub resume_temp_c: f64,
    /// Kritische Abbruchschwelle in °C (deutlich unter dem BIOS-Not-Aus von 103 °C).
    pub hard_abort_c: f64,
    /// Maximale Wartezeit je Abkühlphase in Sekunden.
    pub max_cooldown_secs: u64,
    /// Höchste während des gesamten Laufs gemessene Temperatur.
    pub peak_observed_c: f64,
    /// Anzahl ausgelöster Abkühlpausen.
    pub cooldown_events: usize,
}

impl Default for ThermalGuard {
    fn default() -> Self {
        Self {
            soft_limit_c: 86.0,
            resume_temp_c: 78.0,
            hard_abort_c: 94.0,
            max_cooldown_secs: 90,
            peak_observed_c: 0.0,
            cooldown_events: 0,
        }
    }
}

impl ThermalGuard {
    /// Liest die aktuellen Linux-`sysfs`-Temperatursensoren ohne Root-Rechte.
    pub fn read_sensors() -> ThermalReading {
        let acpitz_c = read_millideg_file(Path::new("/sys/class/thermal/thermal_zone0/temp"));
        let mut k10temp_c = None;
        let mut amdgpu_c = None;

        if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
            for entry in entries.flatten() {
                let path = entry.path();
                let name = fs::read_to_string(path.join("name"))
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                match name.as_str() {
                    "k10temp" => {
                        k10temp_c = read_millideg_file(&path.join("temp1_input"));
                    }
                    "amdgpu" => {
                        amdgpu_c = read_millideg_file(&path.join("temp1_input"));
                    }
                    _ => {}
                }
            }
        }

        let max_c = [acpitz_c, k10temp_c, amdgpu_c]
            .into_iter()
            .flatten()
            .fold(0.0f64, f64::max);

        ThermalReading {
            acpitz_c,
            k10temp_c,
            amdgpu_c,
            max_c,
        }
    }

    /// Prüft die aktuelle Temperatur, wartet bei Bedarf auf Abkühlung oder bricht fail-closed ab.
    pub async fn ensure_safe(&mut self, stage: &str) -> Result<ThermalReading> {
        let reading = Self::read_sensors();
        if reading.max_c > self.peak_observed_c {
            self.peak_observed_c = reading.max_c;
        }

        if reading.max_c >= self.hard_abort_c {
            bail!(
                "Thermoschutz-Notabbruch bei '{stage}': {:.1} °C >= Hard-Limit {:.1} °C (Schutz vor BIOS-Not-Aus bei 103 °C)",
                reading.max_c,
                self.hard_abort_c
            );
        }

        if reading.max_c < self.soft_limit_c {
            return Ok(reading);
        }

        self.cooldown_events += 1;
        eprintln!(
            "  [ThermalGuard] {:.1} °C >= {:.1} °C vor '{stage}' -> kühle auf <= {:.1} °C ab...",
            reading.max_c, self.soft_limit_c, self.resume_temp_c
        );

        let mut waited = 0u64;
        loop {
            tokio::time::sleep(Duration::from_secs(2)).await;
            waited += 2;
            let now = Self::read_sensors();
            if now.max_c > self.peak_observed_c {
                self.peak_observed_c = now.max_c;
            }
            if now.max_c >= self.hard_abort_c {
                bail!(
                    "Thermoschutz-Notabbruch während Abkühlung ('{stage}'): {:.1} °C >= {:.1} °C",
                    now.max_c,
                    self.hard_abort_c
                );
            }
            if now.max_c <= self.resume_temp_c {
                eprintln!(
                    "  [ThermalGuard] Abgekühlt auf {:.1} °C nach {} s -> setze '{stage}' fort.",
                    now.max_c, waited
                );
                return Ok(now);
            }
            if waited >= self.max_cooldown_secs {
                if now.max_c < self.soft_limit_c {
                    return Ok(now);
                }
                bail!(
                    "Thermoschutz-Abbruch: Temperatur sank nach {} s nicht unter {:.1} °C (aktuell {:.1} °C). Bitte Lüfter/TLP prüfen.",
                    waited,
                    self.soft_limit_c,
                    now.max_c
                );
            }
        }
    }
}

fn read_millideg_file(path: &Path) -> Option<f64> {
    let raw = fs::read_to_string(path).ok()?;
    let milli: f64 = raw.trim().parse().ok()?;
    Some(milli / 1000.0)
}
