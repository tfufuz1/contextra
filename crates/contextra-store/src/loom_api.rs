//! Loom-Oberflaeche des Stores (nur `cfg(contextra_loom)`).
//!
//! Die Loom-Tests in `tests/loom_*.rs` treiben ausschliesslich diese Typen. Sie kapseln
//! echten Produktionscode (`erasure::gate::StoreGate`, `erasure::hold_coord::HoldCoordinator`),
//! damit kein Mock-Modell den Test ersetzt.

use crate::gate_model::{GatePhase, GateSnapshot, JobGate, StoreGate};
pub use crate::hold_coord::{
    DocHoldState, EraseHoldDecision, HoldCoordError, HoldCoordinator, HoldToken, ReleaseOutcome,
};
use contextra_ports::erasure::{KeyPattern, KeyScope, Verdict};
use contextra_ports::gate::{DiscardRule, GateDecision, ReadGate};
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

/// Produktions-[`HoldCoordinator`] + [`StoreGate`] fuer Loom-Races zwischen `set_hold` und `erase`.
pub struct HoldRaceModel {
    coord: HoldCoordinator,
    gate: StoreGate,
}

impl Default for HoldRaceModel {
    fn default() -> Self {
        Self::new()
    }
}

impl HoldRaceModel {
    pub fn new() -> Self {
        Self {
            coord: HoldCoordinator::new(),
            gate: StoreGate::new(),
        }
    }

    pub fn begin_hold(&self, doc_key: &[u8], hold_id: &str) -> Result<HoldToken, HoldCoordError> {
        self.coord.begin_hold(doc_key.to_vec(), hold_id)
    }

    pub fn commit_hold(&self, doc_key: &[u8], token: HoldToken) -> Result<(), HoldCoordError> {
        self.coord.commit_hold(doc_key, token)
    }

    pub fn abort_hold(&self, doc_key: &[u8], token: HoldToken) -> Result<(), HoldCoordError> {
        self.coord.abort_hold(doc_key, token)
    }

    pub fn wait_while_rekeying(&self, doc_key: &[u8]) {
        self.coord.wait_while_rekeying(doc_key);
    }

    pub fn gate_and_decide_erase(&self, doc_key: &[u8], erasure_id: u8) -> EraseHoldDecision {
        let scope = match KeyScope::new(vec![(KeyPattern::Exact(doc_key.to_vec()), Verdict::In)]) {
            Ok(s) => s,
            Err(_) => KeyScope::default(),
        };
        self.coord.gate_and_decide_erase(
            doc_key.to_vec(),
            ErasureId([erasure_id; 16]),
            &self.gate,
            scope,
        )
    }

    pub fn finish_purge(&self, doc_key: &[u8], erasure_id: u8) -> Result<(), HoldCoordError> {
        self.coord
            .finish_purge(doc_key, ErasureId([erasure_id; 16]))
    }

    pub fn release_hold(
        &self,
        doc_key: &[u8],
        hold_id: &str,
    ) -> Result<ReleaseOutcome, HoldCoordError> {
        self.coord.release_hold(doc_key, hold_id)
    }

    pub fn doc_state(&self, doc_key: &[u8]) -> DocHoldState {
        self.coord.state(doc_key)
    }

    pub fn gate_check(&self, raw_key: &[u8]) -> GateDecision {
        ReadGate::check(&self.gate, raw_key)
    }

    pub fn gate_discard_rule(&self, raw_key: &[u8], version_seq: u64) -> DiscardRule {
        ReadGate::discard_rule(&self.gate, raw_key, Seq(version_seq))
    }

    pub fn gate_is_active(&self) -> bool {
        ReadGate::is_active(&self.gate)
    }
}
