//! Persistenz-Port `IndexCache` für ableitbare Schichten (`SPEC §5.9`, `Z-9`, `B-43`, `B-152`).
//!
//! Ableitbare Indizes (`Kind 4`, `idx-{id:016x}.cseg`) sind ausdrücklich keine Wahrheitsquelle.
//! Eine fehlende, beschädigte oder im Fingerabdruck abweichende Datei ist deshalb **kein**
//! Fehler des Öffnens, sondern wird bei [`IndexCache::load`] fail-soft als `Ok(None)` gemeldet.

use std::sync::Arc;

use contextra_types::{CommitSeq, Result};

/// Metadaten eines persistierten, ableitbaren Index-Caches (`Z-9`, `B-43`, `B-152`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndexCacheMeta {
    /// Höchste Commit-Sequenz, die im Cache abgedeckt ist.
    pub covered_seq: CommitSeq,
    /// Fingerabdruck der erzeugenden Konfiguration (z. B. Analyzer-/Format-/Modell-Hash).
    pub fingerprint: [u8; 32],
}

/// Synchroner Persistenz-Port für ableitbare Index-Schichten (`SPEC §5.9`, `Z-9`, `B-152`).
///
/// Frei von `tokio`, `async fn` und `BoxFuture` (`INV-LAYER-2`). Objektsicher
/// (`Arc<dyn IndexCache>`).
pub trait IndexCache: Send + Sync {
    /// Lädt den Cache `name`, sofern er existiert, integer ist und `expected_fingerprint` trägt.
    ///
    /// Fehlende, defekte oder veraltete Dateien liefern **fail-soft** `Ok(None)` und dürfen
    /// das Öffnen nicht abbrechen (`Z-9`, `B-43`).
    fn load(
        &self,
        name: &str,
        expected_fingerprint: &[u8; 32],
    ) -> Result<Option<(IndexCacheMeta, Vec<u8>)>>;

    /// Persistiert `payload` samt `meta` (`covered_seq` + `fingerprint`) atomar unter `name`.
    fn store(&self, name: &str, meta: IndexCacheMeta, payload: &[u8]) -> Result<()>;

    /// Verwirft den Cache `name` (z. B. nach `erase`/`Purged`).
    ///
    /// Fehlt `name`, gilt dies als erfolgreicher No-Op (`Ok(())`).
    fn invalidate(&self, name: &str) -> Result<()>;
}

impl<T: IndexCache + ?Sized> IndexCache for Arc<T> {
    fn load(
        &self,
        name: &str,
        expected_fingerprint: &[u8; 32],
    ) -> Result<Option<(IndexCacheMeta, Vec<u8>)>> {
        (**self).load(name, expected_fingerprint)
    }

    fn store(&self, name: &str, meta: IndexCacheMeta, payload: &[u8]) -> Result<()> {
        (**self).store(name, meta, payload)
    }

    fn invalidate(&self, name: &str) -> Result<()> {
        (**self).invalidate(name)
    }
}
