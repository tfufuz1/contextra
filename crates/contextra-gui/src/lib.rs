//! Lokale Oberfläche für Betrieb, Suche und Löschung einer Contextra-Datenbank
//! (`docs/SPEC.md` §8.10, `D-65`). Verbindliche Detailspezifikation: `PLAN.md`.
//!
//! Schichten: [`api`] (Nachrichten) → [`state`]/[`actions`] (reine Logik) →
//! [`worker`] (Thread mit Tokio-Laufzeit) → [`backend`] (Fassade oder Mock).
//! Nur `app` und `views` kennen egui; sie liegen hinter dem Feature `window`.

#![forbid(unsafe_code)]

pub mod actions;
pub mod api;
pub mod backend;
pub mod error;
pub mod state;
pub mod text;
pub mod worker;

#[cfg(feature = "window")]
mod app;
#[cfg(feature = "window")]
mod views;

use std::path::PathBuf;

pub use error::GuiError;

/// Startparameter der Oberfläche.
#[derive(Debug, Clone)]
pub struct GuiOptions {
    /// Datenverzeichnis. Wird von der Engine angelegt, falls es fehlt.
    pub data_dir: PathBuf,
    /// Demo-Backend statt echter Datenbank (nur mit Feature `mock`).
    pub demo: bool,
}

/// Startet die Oberfläche und blockiert bis zum Schließen des Fensters.
///
/// # Errors
/// [`GuiError::WindowUnavailable`] ohne Feature `window`, sonst Start- oder Fensterfehler.
pub fn run(options: GuiOptions) -> Result<(), GuiError> {
    #[cfg(feature = "window")]
    {
        app::run(options)
    }
    #[cfg(not(feature = "window"))]
    {
        let _unused = options;
        Err(GuiError::WindowUnavailable)
    }
}
