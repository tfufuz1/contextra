//! Synchroner Legal-Hold-Koordinator für den Löschkern (`AP4`, `D-222` Nr. 12).
//!
//! Rein auf [`crate::sync::Mutex`], [`crate::sync::Condvar`] und [`StoreGate`] aufgebaut:
//! kein `tokio`, kein I/O — kompiliert unverändert im Produktions- und im Loom-Profil
//! (`cfg(contextra_loom)`).
//!
//! ## Sperrordnung (`lsm::lock_order`)
//! `HoldCoordinator::state` trägt Rang `955` (`RANK_HOLD_COORD`) und liegt strikt vor
//! `StoreGate::snap` (`RANK_ERASURE_GATE = 960`). `gate_and_decide_erase` prüft den
//! Hold-Zustand und installiert den Gate-Snapshot unter derselben Sperre, sodass kein
//! TOCTOU zwischen `set_hold` und `erase` entsteht.

#[cfg(not(contextra_loom))]
use crate::erasure::gate::{GatePhase, JobGate, StoreGate};
#[cfg(contextra_loom)]
use crate::gate_model::{GatePhase, JobGate, StoreGate};
use crate::sync::{Condvar, Mutex};
use contextra_ports::erasure::KeyScope;
use contextra_types::{ErasureId, Seq};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

/// Rangprüfung der Koordinator-Sperre; unter Loom gibt es das Laufzeit-Sperrenregister nicht.
macro_rules! ranked_hold {
    ($acquire:expr) => {{
        #[cfg(not(contextra_loom))]
        let guard =
            crate::lsm::lock_order::ranked(crate::lsm::lock_order::RANK_HOLD_COORD, || $acquire);
        #[cfg(contextra_loom)]
        let guard = $acquire;
        guard
    }};
}

/// Lebenszyklus eines Dokument-Schlüssels in Bezug auf Legal Hold und Löschung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocHoldState {
    /// Reguläres Dokument ohne aktiven Hold und ohne laufende Löschung.
    Live,
    /// Ein `set_hold` führt gerade das Schlüssel-Rekeying durch; paralleles `erase` muss
    /// warten (`RetryAfterHold`), damit kein TOCTOU entsteht.
    HoldRekeying {
        /// Neu hinzukommende Hold-Kennung.
        hold_id: String,
        /// Bereits vor diesem `begin_hold` bestätigte Holds (leer bei Vorzustand `Live`).
        existing_holds: BTreeSet<String>,
        /// Monotone Token-ID zur Absicherung gegen veraltete `commit_hold`/`abort_hold`-Aufrufe.
        token_id: u64,
    },
    /// Dokument steht unter mindestens einem bestätigten Legal Hold.
    Held {
        /// Aktive Hold-Kennungen.
        hold_ids: BTreeSet<String>,
    },
    /// Dokument ist ohne Hold im `StoreGate` zur physischen Bereinigung freigegeben.
    Gated {
        /// Verantwortlicher Löschauftrag.
        erasure_id: ErasureId,
    },
    /// Löschauftrag traf auf aktiven Hold: für reguläre Leser `Restricted`, physisch `Keep`.
    Restricted {
        /// Verbleibende aktive Hold-Kennungen.
        hold_ids: BTreeSet<String>,
        /// Zugehöriger Löschauftrag, falls bereits über `gate_and_decide_erase` verknüpft.
        erasure_id: Option<ErasureId>,
    },
    /// Physische Bereinigung abgeschlossen.
    Purged,
}

/// Nachweis eines begonnenen, noch nicht bestätigten Hold-Übergangs (`begin_hold`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoldToken {
    hold_id: String,
    token_id: u64,
}

impl HoldToken {
    /// Liefert die Hold-Kennung dieses Tokens.
    #[must_use]
    pub fn hold_id(&self) -> &str {
        &self.hold_id
    }
}

/// Fehler des [`HoldCoordinator`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HoldCoordError {
    /// Hold-Kennung ist leer.
    InvalidHoldId,
    /// Das Dokument befindet sich bereits in Löschung (`Gated`, `Restricted` oder `Purged`).
    AlreadyErasing,
    /// Für das Dokument läuft bereits ein `HoldRekeying`.
    RekeyInProgress,
    /// Das übergebene [`HoldToken`] passt nicht zum aktuellen Zustand.
    InvalidToken,
    /// `finish_purge` ist nur aus `Gated` mit passender `erasure_id` zulässig.
    InvalidPurgeTransition,
    /// Die freizugebende Hold-Kennung ist für dieses Dokument nicht aktiv.
    HoldNotFound,
}

impl fmt::Display for HoldCoordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidHoldId => f.write_str("ungültige (leere) Hold-Kennung"),
            Self::AlreadyErasing => {
                f.write_str("Dokument befindet sich bereits in Löschung oder ist gelöscht")
            }
            Self::RekeyInProgress => f.write_str("Hold-Rekeying für dieses Dokument läuft bereits"),
            Self::InvalidToken => f.write_str("Hold-Token passt nicht zum laufenden Übergang"),
            Self::InvalidPurgeTransition => {
                f.write_str("finish_purge nur aus Gated mit passender Auftrags-ID zulässig")
            }
            Self::HoldNotFound => f.write_str("Hold-Kennung für dieses Dokument nicht gefunden"),
        }
    }
}

impl std::error::Error for HoldCoordError {}

/// Atomare Entscheidung von [`HoldCoordinator::gate_and_decide_erase`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EraseHoldDecision {
    /// Kein aktiver Hold: Gate steht auf `GatePhase::Erased`, physische Bereinigung erlaubt.
    ProceedToPurge,
    /// Aktiver Hold: Gate steht auf `GatePhase::Restricted` (`DiscardRule::Keep`), kein Purge.
    Restricted {
        /// Aktive Hold-Kennungen, die die Bereinigung blockieren.
        hold_ids: BTreeSet<String>,
    },
    /// Paralleles `begin_hold` läuft noch: Aufrufer muss warten und erneut entscheiden.
    RetryAfterHold,
    /// Dokument ist bereits physisch bereinigt.
    AlreadyPurged,
}

/// Ergebnis von [`HoldCoordinator::release_hold`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleaseOutcome {
    /// Mindestens ein weiterer Hold bleibt aktiv.
    StillHeld {
        /// Verbleibende Hold-Kennungen.
        remaining_holds: BTreeSet<String>,
        /// `true`, wenn bereits ein Löschauftrag im Zustand `Restricted` wartet.
        restricted: bool,
    },
    /// Letzter Hold eines nicht gelöschten Dokuments fiel → wieder `Live`.
    Live,
    /// Letzter Hold eines `Restricted`-Dokuments fiel → bleibt für reguläre Leser gesperrt
    /// und darf nun physisch bereinigt werden.
    ProceedToPurge {
        /// Zugehörige Auftrags-ID, sofern bereits bekannt.
        erasure_id: Option<ErasureId>,
    },
}

#[derive(Debug, Default)]
struct CoordState {
    docs: BTreeMap<Vec<u8>, DocHoldState>,
    next_token_id: u64,
}

/// Koordinator für die nebenläufigkeitsfeste Serialisierung von Legal Hold und Löschung.
#[derive(Debug)]
pub struct HoldCoordinator {
    state: Mutex<CoordState>,
    rekey_done: Condvar,
}

impl Default for HoldCoordinator {
    fn default() -> Self {
        Self::new()
    }
}

impl HoldCoordinator {
    /// Erzeugt einen leeren [`HoldCoordinator`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: Mutex::new(CoordState::default()),
            rekey_done: Condvar::new(),
        }
    }

    /// Liefert den aktuellen Zustand eines Dokument-Schlüssels (`Live`, wenn nicht verzeichnet).
    #[must_use]
    pub fn state(&self, doc_key: &[u8]) -> DocHoldState {
        let guard = ranked_hold!(self.state.lock());
        guard
            .docs
            .get(doc_key)
            .cloned()
            .unwrap_or(DocHoldState::Live)
    }

    /// Beginnt einen Legal-Hold-Übergang für `doc_key` (`Live`/`Held` → `HoldRekeying`).
    ///
    /// Lehnt ab mit [`HoldCoordError::AlreadyErasing`] bei `Gated`/`Restricted`/`Purged` und
    /// mit [`HoldCoordError::RekeyInProgress`], solange bereits ein anderes `begin_hold` läuft.
    pub fn begin_hold(
        &self,
        doc_key: Vec<u8>,
        hold_id: impl Into<String>,
    ) -> Result<HoldToken, HoldCoordError> {
        let hold_id = hold_id.into();
        if hold_id.is_empty() {
            return Err(HoldCoordError::InvalidHoldId);
        }
        let mut guard = ranked_hold!(self.state.lock());
        let existing_holds = match guard.docs.get(&doc_key) {
            None | Some(DocHoldState::Live) => BTreeSet::new(),
            Some(DocHoldState::Held { hold_ids }) => hold_ids.clone(),
            Some(DocHoldState::HoldRekeying { .. }) => return Err(HoldCoordError::RekeyInProgress),
            Some(
                DocHoldState::Gated { .. } | DocHoldState::Restricted { .. } | DocHoldState::Purged,
            ) => return Err(HoldCoordError::AlreadyErasing),
        };
        guard.next_token_id = guard.next_token_id.saturating_add(1);
        let token_id = guard.next_token_id;
        guard.docs.insert(
            doc_key,
            DocHoldState::HoldRekeying {
                hold_id: hold_id.clone(),
                existing_holds,
                token_id,
            },
        );
        Ok(HoldToken { hold_id, token_id })
    }

    /// Bestätigt ein begonnenes Hold-Rekeying (`HoldRekeying` → `Held`) und weckt wartende
    /// Löschaufträge.
    pub fn commit_hold(&self, doc_key: &[u8], token: HoldToken) -> Result<(), HoldCoordError> {
        let mut guard = ranked_hold!(self.state.lock());
        let next_holds = match guard.docs.get(doc_key) {
            Some(DocHoldState::HoldRekeying {
                hold_id,
                existing_holds,
                token_id,
            }) if *token_id == token.token_id && *hold_id == token.hold_id => {
                let mut holds = existing_holds.clone();
                holds.insert(hold_id.clone());
                holds
            }
            _ => return Err(HoldCoordError::InvalidToken),
        };
        guard.docs.insert(
            doc_key.to_vec(),
            DocHoldState::Held {
                hold_ids: next_holds,
            },
        );
        self.rekey_done.notify_all();
        Ok(())
    }

    /// Bricht ein begonnenes Hold-Rekeying ab und stellt den exakten Vorzustand (`Live` oder
    /// bisheriges `Held`) wieder her; weckt wartende Löschaufträge.
    pub fn abort_hold(&self, doc_key: &[u8], token: HoldToken) -> Result<(), HoldCoordError> {
        let mut guard = ranked_hold!(self.state.lock());
        let restored = match guard.docs.get(doc_key) {
            Some(DocHoldState::HoldRekeying {
                hold_id,
                existing_holds,
                token_id,
            }) if *token_id == token.token_id && *hold_id == token.hold_id => {
                existing_holds.clone()
            }
            _ => return Err(HoldCoordError::InvalidToken),
        };
        if restored.is_empty() {
            guard.docs.remove(doc_key);
        } else {
            guard
                .docs
                .insert(doc_key.to_vec(), DocHoldState::Held { hold_ids: restored });
        }
        self.rekey_done.notify_all();
        Ok(())
    }

    /// Wartet synchron, bis ein laufendes `HoldRekeying` für `doc_key` durch `commit_hold`
    /// oder `abort_hold` beendet wurde.
    pub fn wait_while_rekeying(&self, doc_key: &[u8]) {
        #[cfg(not(contextra_loom))]
        let _held = crate::lsm::lock_order::enter(crate::lsm::lock_order::RANK_HOLD_COORD);
        let mut guard = self.state.lock();
        while matches!(
            guard.docs.get(doc_key),
            Some(DocHoldState::HoldRekeying { .. })
        ) {
            guard = self.rekey_done.wait(guard);
        }
    }

    /// Entscheidet unter derselben Sperre über den Löschpfad und installiert atomar das
    /// passende Gate im [`StoreGate`] (`RANK_HOLD_COORD = 955` → `RANK_ERASURE_GATE = 960`).
    ///
    /// - `Held` → `GatePhase::Restricted` (`DiscardRule::Keep`), Zustand `Restricted`.
    /// - `HoldRekeying` → `RetryAfterHold` ohne Zustands- oder Gate-Änderung (verhindert TOCTOU).
    /// - `Live` → `GatePhase::Erased`, Zustand `Gated`, `ProceedToPurge`.
    /// - `Restricted` (mit aktiven Holds) → idempotent `GatePhase::Restricted` + `Restricted`.
    /// - `Restricted` (ohne verbleibende Holds) → `GatePhase::Erased`, `Gated`, `ProceedToPurge`.
    // Wird ab AP4-Verdrahtung im Store-Löschpfad aufgerufen (bereits live in loom_api).
    #[allow(dead_code)]
    pub(crate) fn gate_and_decide_erase(
        &self,
        doc_key: Vec<u8>,
        erasure_id: ErasureId,
        gate: &StoreGate,
        key_scope: KeyScope,
    ) -> EraseHoldDecision {
        let mut guard = ranked_hold!(self.state.lock());
        match guard.docs.get(&doc_key).cloned() {
            Some(DocHoldState::HoldRekeying { .. }) => EraseHoldDecision::RetryAfterHold,
            Some(DocHoldState::Purged) => EraseHoldDecision::AlreadyPurged,
            Some(DocHoldState::Held { hold_ids }) => {
                install_doc_gate(gate, erasure_id, key_scope, GatePhase::Restricted);
                guard.docs.insert(
                    doc_key,
                    DocHoldState::Restricted {
                        hold_ids: hold_ids.clone(),
                        erasure_id: Some(erasure_id),
                    },
                );
                EraseHoldDecision::Restricted { hold_ids }
            }
            Some(DocHoldState::Restricted {
                hold_ids,
                erasure_id: existing,
            }) => {
                if hold_ids.is_empty() {
                    install_doc_gate(gate, erasure_id, key_scope, GatePhase::Erased);
                    guard
                        .docs
                        .insert(doc_key, DocHoldState::Gated { erasure_id });
                    EraseHoldDecision::ProceedToPurge
                } else {
                    install_doc_gate(gate, erasure_id, key_scope, GatePhase::Restricted);
                    let stored_id = existing.or(Some(erasure_id));
                    guard.docs.insert(
                        doc_key,
                        DocHoldState::Restricted {
                            hold_ids: hold_ids.clone(),
                            erasure_id: stored_id,
                        },
                    );
                    EraseHoldDecision::Restricted { hold_ids }
                }
            }
            None | Some(DocHoldState::Live) | Some(DocHoldState::Gated { .. }) => {
                install_doc_gate(gate, erasure_id, key_scope, GatePhase::Erased);
                guard
                    .docs
                    .insert(doc_key, DocHoldState::Gated { erasure_id });
                EraseHoldDecision::ProceedToPurge
            }
        }
    }

    /// Markiert ein Dokument nach Abschluss der physischen Bereinigung als `Purged`.
    ///
    /// Nur aus [`DocHoldState::Gated`] mit identischer `erasure_id` zulässig — ein Dokument
    /// unter Hold (`Held`, `HoldRekeying`, `Restricted`) kann niemals nach `Purged` wechseln.
    pub fn finish_purge(
        &self,
        doc_key: &[u8],
        erasure_id: ErasureId,
    ) -> Result<(), HoldCoordError> {
        let mut guard = ranked_hold!(self.state.lock());
        match guard.docs.get(doc_key) {
            Some(DocHoldState::Gated { erasure_id: cur }) if *cur == erasure_id => {
                guard.docs.insert(doc_key.to_vec(), DocHoldState::Purged);
                Ok(())
            }
            _ => Err(HoldCoordError::InvalidPurgeTransition),
        }
    }

    /// Gibt eine aktive Hold-Kennung frei.
    ///
    /// Fällt der letzte Hold im Zustand `Restricted`, bleibt das Dokument für reguläre Leser
    /// gesperrt und der Aufrufer erhält [`ReleaseOutcome::ProceedToPurge`]; sonst `Live`.
    pub fn release_hold(
        &self,
        doc_key: &[u8],
        hold_id: &str,
    ) -> Result<ReleaseOutcome, HoldCoordError> {
        let mut guard = ranked_hold!(self.state.lock());
        match guard.docs.get_mut(doc_key) {
            Some(DocHoldState::Held { hold_ids }) => {
                if !hold_ids.remove(hold_id) {
                    return Err(HoldCoordError::HoldNotFound);
                }
                if hold_ids.is_empty() {
                    guard.docs.remove(doc_key);
                    Ok(ReleaseOutcome::Live)
                } else {
                    Ok(ReleaseOutcome::StillHeld {
                        remaining_holds: hold_ids.clone(),
                        restricted: false,
                    })
                }
            }
            Some(DocHoldState::Restricted {
                hold_ids,
                erasure_id,
            }) => {
                if !hold_ids.remove(hold_id) {
                    return Err(HoldCoordError::HoldNotFound);
                }
                if hold_ids.is_empty() {
                    let stored_id = *erasure_id;
                    if let Some(eid) = stored_id {
                        guard
                            .docs
                            .insert(doc_key.to_vec(), DocHoldState::Gated { erasure_id: eid });
                    }
                    Ok(ReleaseOutcome::ProceedToPurge {
                        erasure_id: stored_id,
                    })
                } else {
                    Ok(ReleaseOutcome::StillHeld {
                        remaining_holds: hold_ids.clone(),
                        restricted: true,
                    })
                }
            }
            Some(DocHoldState::HoldRekeying { .. }) => Err(HoldCoordError::RekeyInProgress),
            None | Some(DocHoldState::Live | DocHoldState::Gated { .. } | DocHoldState::Purged) => {
                Err(HoldCoordError::HoldNotFound)
            }
        }
    }

    /// Entscheidet atomar unter derselben Sperre für ein bereits gehaltenes Dokument auf
    /// `GatePhase::Restricted` (`DiscardRule::Keep`), ohne ungeschützte Dokumente (`Live`)
    /// versehentlich als `Erased` zu gaten (`AP4`).
    #[cfg(not(contextra_loom))]
    pub(crate) fn mark_restricted_if_held(
        &self,
        doc_key: Vec<u8>,
        gate_id: ErasureId,
        tracked_erasure_id: Option<ErasureId>,
        gate: &StoreGate,
        key_scope: KeyScope,
    ) -> EraseHoldDecision {
        let mut guard = ranked_hold!(self.state.lock());
        match guard.docs.get(&doc_key).cloned() {
            Some(DocHoldState::HoldRekeying { .. }) => EraseHoldDecision::RetryAfterHold,
            Some(DocHoldState::Purged) => EraseHoldDecision::AlreadyPurged,
            Some(DocHoldState::Held { hold_ids }) if !hold_ids.is_empty() => {
                install_doc_gate(gate, gate_id, key_scope, GatePhase::Restricted);
                guard.docs.insert(
                    doc_key,
                    DocHoldState::Restricted {
                        hold_ids: hold_ids.clone(),
                        erasure_id: tracked_erasure_id,
                    },
                );
                EraseHoldDecision::Restricted { hold_ids }
            }
            Some(DocHoldState::Restricted {
                hold_ids,
                erasure_id: existing,
            }) if !hold_ids.is_empty() => {
                install_doc_gate(gate, gate_id, key_scope, GatePhase::Restricted);
                let stored_id = existing.or(tracked_erasure_id);
                guard.docs.insert(
                    doc_key,
                    DocHoldState::Restricted {
                        hold_ids: hold_ids.clone(),
                        erasure_id: stored_id,
                    },
                );
                EraseHoldDecision::Restricted { hold_ids }
            }
            _ => EraseHoldDecision::ProceedToPurge,
        }
    }

    /// Prüft, ob ein Dokument mit den ersten 16 Hash-Bytes `prefix16` aktuell unter Hold steht
    /// oder sich im laufenden `HoldRekeying` befindet (Fail-Closed-Guard für `accept_with_keys`
    /// und `destroy_keys`).
    #[cfg(not(contextra_loom))]
    #[must_use]
    pub(crate) fn has_active_or_rekeying_prefix16(&self, prefix16: &[u8; 16]) -> bool {
        let guard = ranked_hold!(self.state.lock());
        guard.docs.iter().any(|(key, state)| {
            key.first_chunk::<16>() == Some(prefix16)
                && match state {
                    DocHoldState::HoldRekeying { .. } => true,
                    DocHoldState::Held { hold_ids } | DocHoldState::Restricted { hold_ids, .. } => {
                        !hold_ids.is_empty()
                    }
                    DocHoldState::Live | DocHoldState::Gated { .. } | DocHoldState::Purged => false,
                }
        })
    }

    /// Stellt beim Öffnen des Stores persistierte Legal-Hold-Zustände wieder her (Recovery).
    pub fn restore_held(&self, doc_key: Vec<u8>, hold_ids: BTreeSet<String>, restricted: bool) {
        self.restore_held_with_erasure(doc_key, hold_ids, restricted, None);
    }

    /// Stellt beim Öffnen des Stores persistierte Legal-Hold-Zustände inklusive optionaler
    /// `erasure_id` wieder her (Recovery).
    pub fn restore_held_with_erasure(
        &self,
        doc_key: Vec<u8>,
        hold_ids: BTreeSet<String>,
        restricted: bool,
        erasure_id: Option<ErasureId>,
    ) {
        let mut guard = ranked_hold!(self.state.lock());
        if restricted {
            guard.docs.insert(
                doc_key,
                DocHoldState::Restricted {
                    hold_ids,
                    erasure_id,
                },
            );
        } else if !hold_ids.is_empty() {
            guard.docs.insert(doc_key, DocHoldState::Held { hold_ids });
        } else {
            guard.docs.remove(&doc_key);
        }
    }
}

fn install_doc_gate(
    gate: &StoreGate,
    erasure_id: ErasureId,
    key_scope: KeyScope,
    phase: GatePhase,
) {
    let scope = Arc::new(key_scope);
    gate.install_snapshot(move |s, ep| {
        let job = JobGate {
            id: erasure_id,
            scope: Arc::clone(&scope),
            docs: Vec::new(),
            up_to: Seq(u64::MAX),
            phase,
            reinsert_after_sealed: false,
            sealed: false,
        };
        s.with_upserted_job(ep, job)
    });
}

#[cfg(all(test, not(contextra_loom)))]
mod tests {
    use super::*;
    use contextra_ports::erasure::{KeyPattern, Verdict};
    use contextra_ports::gate::{DiscardRule, GateDecision, ReadGate};

    fn scope_for(key: &[u8]) -> KeyScope {
        KeyScope::new(vec![(KeyPattern::Exact(key.to_vec()), Verdict::In)]).unwrap()
    }

    #[test]
    fn held_doc_becomes_restricted_with_keep_and_rejects_finish_purge() {
        let coord = HoldCoordinator::new();
        let gate = StoreGate::new();
        let doc = b"t:1:doc:held".to_vec();
        let eid = ErasureId([0x11; 16]);

        let tok = coord.begin_hold(doc.clone(), "hold-1").unwrap();
        assert_eq!(
            coord.gate_and_decide_erase(doc.clone(), eid, &gate, scope_for(&doc)),
            EraseHoldDecision::RetryAfterHold
        );
        assert_eq!(
            coord.begin_hold(doc.clone(), "hold-2"),
            Err(HoldCoordError::RekeyInProgress)
        );

        coord.commit_hold(&doc, tok).unwrap();
        let decision = coord.gate_and_decide_erase(doc.clone(), eid, &gate, scope_for(&doc));
        let mut expected = BTreeSet::new();
        expected.insert("hold-1".to_string());
        assert_eq!(
            decision,
            EraseHoldDecision::Restricted {
                hold_ids: expected.clone()
            }
        );
        assert_eq!(gate.check(&doc), GateDecision::Restricted);
        assert_eq!(gate.discard_rule(&doc, Seq(1)), DiscardRule::Keep);
        assert_eq!(
            coord.finish_purge(&doc, eid),
            Err(HoldCoordError::InvalidPurgeTransition)
        );

        // Idempotenter Wiederaufruf bleibt Restricted.
        assert_eq!(
            coord.gate_and_decide_erase(doc.clone(), eid, &gate, scope_for(&doc)),
            EraseHoldDecision::Restricted { hold_ids: expected }
        );
    }

    #[test]
    fn abort_hold_restores_prior_state_and_allows_purge() {
        let coord = HoldCoordinator::new();
        let gate = StoreGate::new();
        let doc = b"t:1:doc:abort".to_vec();
        let eid = ErasureId([0x22; 16]);

        let tok = coord.begin_hold(doc.clone(), "hold-a").unwrap();
        coord.abort_hold(&doc, tok).unwrap();
        assert_eq!(coord.state(&doc), DocHoldState::Live);

        assert_eq!(
            coord.gate_and_decide_erase(doc.clone(), eid, &gate, scope_for(&doc)),
            EraseHoldDecision::ProceedToPurge
        );
        assert_eq!(gate.check(&doc), GateDecision::Erased);
        assert_eq!(gate.discard_rule(&doc, Seq(1)), DiscardRule::MayDrop);
        assert_eq!(
            coord.begin_hold(doc.clone(), "hold-late"),
            Err(HoldCoordError::AlreadyErasing)
        );
        coord.finish_purge(&doc, eid).unwrap();
        assert_eq!(coord.state(&doc), DocHoldState::Purged);
        assert_eq!(
            coord.gate_and_decide_erase(doc.clone(), eid, &gate, scope_for(&doc)),
            EraseHoldDecision::AlreadyPurged
        );
    }

    #[test]
    fn abort_second_hold_preserves_first_hold_and_release_transitions() {
        let coord = HoldCoordinator::new();
        let gate = StoreGate::new();
        let doc = b"t:1:doc:multi".to_vec();
        let eid = ErasureId([0x33; 16]);

        let t1 = coord.begin_hold(doc.clone(), "h1").unwrap();
        coord.commit_hold(&doc, t1).unwrap();

        let t2 = coord.begin_hold(doc.clone(), "h2").unwrap();
        coord.abort_hold(&doc, t2).unwrap();
        assert!(matches!(coord.state(&doc), DocHoldState::Held { .. }));

        let t3 = coord.begin_hold(doc.clone(), "h2").unwrap();
        coord.commit_hold(&doc, t3).unwrap();

        assert!(matches!(
            coord.gate_and_decide_erase(doc.clone(), eid, &gate, scope_for(&doc)),
            EraseHoldDecision::Restricted { .. }
        ));
        assert!(matches!(
            coord.release_hold(&doc, "h1").unwrap(),
            ReleaseOutcome::StillHeld {
                restricted: true,
                ..
            }
        ));
        assert_eq!(
            coord.release_hold(&doc, "h2").unwrap(),
            ReleaseOutcome::ProceedToPurge {
                erasure_id: Some(eid)
            }
        );
        // Reguläre Leser bleiben im Gate gesperrt, bis der Purge übernimmt.
        assert_eq!(gate.check(&doc), GateDecision::Restricted);
        assert_eq!(
            coord.begin_hold(doc.clone(), "h3"),
            Err(HoldCoordError::AlreadyErasing)
        );
    }

    #[test]
    fn restore_held_supports_held_and_restricted_recovery() {
        let coord = HoldCoordinator::new();
        let gate = StoreGate::new();
        let doc_h = b"t:1:doc:rec-held".to_vec();
        let doc_r = b"t:1:doc:rec-rest".to_vec();
        let mut holds = BTreeSet::new();
        holds.insert("rec-1".to_string());

        coord.restore_held(doc_h.clone(), holds.clone(), false);
        assert_eq!(
            coord.release_hold(&doc_h, "rec-1").unwrap(),
            ReleaseOutcome::Live
        );

        coord.restore_held(doc_r.clone(), holds, true);
        assert_eq!(
            coord.release_hold(&doc_r, "rec-1").unwrap(),
            ReleaseOutcome::ProceedToPurge { erasure_id: None }
        );
        let eid = ErasureId([0x44; 16]);
        assert_eq!(
            coord.gate_and_decide_erase(doc_r.clone(), eid, &gate, scope_for(&doc_r)),
            EraseHoldDecision::ProceedToPurge
        );
        coord.finish_purge(&doc_r, eid).unwrap();
        assert_eq!(coord.state(&doc_r), DocHoldState::Purged);
    }
}
