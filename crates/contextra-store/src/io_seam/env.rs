//! Injizierte Umgebung des Stores: Dateisystem, Uhr und Zufall (ST-15, Zielentwurf G).
//!
//! `StoreEnv::system()` ist die einzige Stelle im Store, die das echte Dateisystem, die
//! Systemuhr und Entropie erzeugt; `tests/arch` prüft das. Alles andere erhält die
//! Umgebung über `LsmConfig::env`.

use super::StoreIo;
use contextra_ports::{Clock, Rng, SeededRng, SystemClock};
use std::sync::Arc;

/// Dateisystem, Uhr und Zufallsquelle eines Stores.
#[derive(Clone)]
pub struct StoreEnv {
    /// Datei- und Verzeichniszugriffe (WAL, SST, Manifest, Erasure).
    pub io: StoreIo,
    /// Zeitquelle (Commit-Zeitstempel, Pin-Alter, Sperr-Wartezeit).
    pub clock: Arc<dyn Clock>,
    /// Zufallsquelle (WAL-Nonce-Präfix `boot_random`).
    pub rng: Arc<dyn Rng>,
}

impl StoreEnv {
    /// Echtes Dateisystem, Systemuhr und Entropie.
    pub fn system() -> Self {
        Self {
            io: StoreIo::real(),
            clock: Arc::new(SystemClock::new()),
            rng: Arc::new(SeededRng::from_entropy()),
        }
    }

    /// Eigenes Dateisystem (z. B. Fehlerinjektion), sonst Systemuhr und Entropie.
    pub fn with_io(io: StoreIo) -> Self {
        Self {
            io,
            ..Self::system()
        }
    }
}

impl Default for StoreEnv {
    fn default() -> Self {
        Self::system()
    }
}

impl std::fmt::Debug for StoreEnv {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoreEnv").finish_non_exhaustive()
    }
}
