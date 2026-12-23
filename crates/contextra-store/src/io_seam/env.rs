//! Injizierte Umgebung des Stores: Dateisystem, Uhr und Zufall (ST-15, Zielentwurf G).
//!
//! `StoreEnv::system()` ist die einzige Stelle im Store, die das echte Dateisystem, die
//! Systemuhr und Entropie erzeugt; `tests/arch` prüft das. Alles andere erhält die
//! Umgebung über `LsmConfig::env`.

use super::StoreIo;
use crate::key_source::{KeyMaterialSource, OsKeyMaterialSource};
use contextra_ports::{Clock, SystemClock};
use std::path::Path;
use std::sync::Arc;

/// Liefert den freien Platz in Bytes auf dem Dateisystem, das den Pfad enthält.
pub type FreeSpaceProbe = dyn Fn(&Path) -> std::io::Result<u64> + Send + Sync;

/// Dateisystem, Uhr und Zufallsquelle eines Stores.
#[derive(Clone)]
pub struct StoreEnv {
    /// Datei- und Verzeichniszugriffe (WAL, SST, Manifest, Erasure).
    pub io: StoreIo,
    /// Zeitquelle (Commit-Zeitstempel, Pin-Alter, Sperr-Wartezeit).
    pub clock: Arc<dyn Clock>,
    /// Kryptografische Zufallsquelle für das WAL-Nonce-Präfix `boot_random`. Alle Segmente
    /// teilen einen Schlüssel; ein vorhersagbares Präfix könnte sich nach einem Neustart
    /// wiederholen (`DR1-10`).
    pub entropy: Arc<dyn KeyMaterialSource>,
    /// Freier Platz; entscheidet über die Rückkehr aus `ReadOnlyDegraded` (SPEC §9.1).
    pub free_space: Arc<FreeSpaceProbe>,
}

impl StoreEnv {
    /// Echtes Dateisystem, Systemuhr und Entropie.
    pub fn system() -> Self {
        Self {
            io: StoreIo::real(),
            clock: Arc::new(SystemClock::new()),
            entropy: Arc::new(OsKeyMaterialSource),
            free_space: Arc::new(contextra_sys::available_space),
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
