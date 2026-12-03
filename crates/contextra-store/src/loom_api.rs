//! Loom-Oberflaeche des Stores (nur `cfg(contextra_loom)`).
//!
//! Die Loom-Tests in `tests/loom_*.rs` treiben ausschliesslich diese Typen. Sie kapseln
//! echten Produktionscode (`erasure::gate::StoreGate`), damit kein Mock-Modell den Test ersetzt.

use crate::gate_model::{GatePhase, GateSnapshot, JobGate, StoreGate};
use contextra_ports::erasure::{KeyPattern, KeyScope, Verdict};
use contextra_ports::gate::{GateDecision, ReadGate};
use contextra_types::{ErasureId, Seq};
use std::sync::Arc;

/// Produktions-`StoreGate` mit einer schmalen, Loom-tauglichen Schnittstelle.
pub struct GateModel {
    inner: StoreGate,
}

impl Default for GateModel {
    fn default() -> Self {
        Self::new()
    }
}

impl GateModel {
    pub fn new() -> Self {
        Self {
            inner: StoreGate::new(),
        }
    }

    /// Installiert einen Restricted-Auftrag fuer alle Schluessel mit dem Praefix `prefix`.
    /// Liefert die neue Epoche.
    pub fn install_restricted(&self, id: u8, prefix: &[u8]) -> u64 {
        let pattern = (KeyPattern::Prefix(prefix.to_vec()), Verdict::In);
        // Ein ungültiger Scope liefert Epoche 0, die jedes Modell als Fehler erkennt.
        let Ok(scope) = KeyScope::new(vec![pattern]) else {
            return 0;
        };
        self.inner.install_snapshot(move |s, ep| {
            let job = JobGate {
                id: ErasureId([id; 16]),
                scope: Arc::new(scope.clone()),
                docs: Vec::new(),
                up_to: Seq(10),
                phase: GatePhase::Restricted,
                reinsert_after_sealed: false,
                sealed: false,
            };
            s.with_upserted_job(ep, job)
        })
    }

    /// Installiert einen leeren Snapshot (entspricht dem Ende aller Auftraege).
    pub fn install_empty(&self) -> u64 {
        self.inner
            .install_snapshot(|_old, ep| GateSnapshot::from_jobs(ep, Vec::new()))
    }

    /// Aktiviert den Fail-Closed-Modus (korruptes Journal, I-7).
    pub fn set_fail_closed(&self) {
        self.inner.set_fail_closed();
    }

    pub fn is_fail_closed(&self) -> bool {
        self.inner.is_fail_closed()
    }

    /// Schnellpfad, den Leser vor jeder Gate-Filterung pruefen.
    pub fn is_active(&self) -> bool {
        ReadGate::is_active(&self.inner)
    }

    pub fn check(&self, raw_key: &[u8]) -> GateDecision {
        ReadGate::check(&self.inner, raw_key)
    }
}
