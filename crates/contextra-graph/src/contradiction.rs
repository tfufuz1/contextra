//! Widerspruchsregister („Antikörper“): lernt wiederkehrende Widerspruchsmuster und
//! meldet ab einer Schwelle deren Unterdrückung.
//!
//! Feature `edge-reinforcement` (Default aus). Reine Erkennung: das Modul löscht nichts.
//! Tombstones oder Erasure setzt ausschließlich der Aufrufer über `ErasureLayer`.
//! Der Zeitbezug ist die übergebene `CommitSeq`, keine Wanduhr.
//!
//! Gegenüber dem Original korrigiert: `check_before_insert` zählte jede Prüfung als
//! Widerspruch; jetzt zählt nur `record_contradiction` nach tatsächlicher Erkennung.
//!
//! (restored from a8f95726a, restore/quarantine/06-edge-reinforcement)

use std::collections::BTreeMap;

use contextra_types::CommitSeq;

/// Aussage über eine Kante: Subjekt, Prädikat-Hash, Objektdarstellung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeAssertion {
    /// Subjektknoten.
    pub subject: u64,
    /// Hash des Prädikats.
    pub predicate_hash: [u8; 32],
    /// Objektdarstellung.
    pub object_repr: Vec<u8>,
}

impl EdgeAssertion {
    /// Blake3-Muster-Hash, längenpräfixiert (kein Aliasing zwischen Feldern).
    pub fn pattern_hash(&self) -> [u8; 32] {
        let mut h = blake3::Hasher::new();
        h.update(&self.subject.to_le_bytes());
        h.update(&self.predicate_hash);
        h.update(&(self.object_repr.len() as u64).to_le_bytes());
        h.update(&self.object_repr);
        *h.finalize().as_bytes()
    }
}

/// Strategie zur Widerspruchserkennung.
pub trait ContradictionDetector {
    /// `true`, wenn `a` und `b` sich widersprechen.
    fn conflicts(&self, a: &EdgeAssertion, b: &EdgeAssertion) -> bool;
}

/// Gleiches Subjekt und Prädikat, aber unterschiedliches Objekt.
#[derive(Debug, Clone, Copy, Default)]
pub struct ExactPredicateConflict;

impl ContradictionDetector for ExactPredicateConflict {
    fn conflicts(&self, a: &EdgeAssertion, b: &EdgeAssertion) -> bool {
        a.subject == b.subject
            && a.predicate_hash == b.predicate_hash
            && a.object_repr != b.object_repr
    }
}

/// Eintrag je Muster.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Antibody {
    /// Muster-Hash.
    pub pattern_hash: [u8; 32],
    /// Anzahl erkannter Widersprüche.
    pub contradiction_count: u32,
    /// Erste Erkennung.
    pub first_detected: CommitSeq,
    /// Letzte Erkennung.
    pub last_detected: CommitSeq,
    /// Schwelle erreicht.
    pub suppressed: bool,
}

/// Register der Muster; Iterationsreihenfolge deterministisch (Hash-sortiert).
#[derive(Debug, Clone)]
pub struct ContradictionRegistry {
    entries: BTreeMap<[u8; 32], Antibody>,
    threshold: u32,
}

impl ContradictionRegistry {
    /// Standardschwelle.
    pub const DEFAULT_THRESHOLD: u32 = 3;

    /// Neues Register; Schwelle 0 wird als 1 behandelt.
    pub fn new(threshold: u32) -> Self {
        Self {
            entries: BTreeMap::new(),
            threshold: threshold.max(1),
        }
    }

    /// Registriert einen erkannten Widerspruch.
    pub fn record_contradiction(&mut self, pattern_hash: [u8; 32], at: CommitSeq) -> &Antibody {
        let threshold = self.threshold;
        let e = self.entries.entry(pattern_hash).or_insert(Antibody {
            pattern_hash,
            contradiction_count: 0,
            first_detected: at,
            last_detected: at,
            suppressed: false,
        });
        e.contradiction_count = e.contradiction_count.saturating_add(1);
        e.last_detected = at;
        if e.contradiction_count >= threshold {
            e.suppressed = true;
        }
        e
    }

    /// Prüft `candidate` gegen `existing`; bei Widerspruch wird er registriert.
    pub fn check_against<D: ContradictionDetector>(
        &mut self,
        detector: &D,
        existing: &EdgeAssertion,
        candidate: &EdgeAssertion,
        at: CommitSeq,
    ) -> Option<Antibody> {
        if detector.conflicts(existing, candidate) {
            Some(
                self.record_contradiction(candidate.pattern_hash(), at)
                    .clone(),
            )
        } else {
            None
        }
    }

    /// Ist das Muster unterdrückt?
    pub fn is_suppressed(&self, pattern_hash: &[u8; 32]) -> bool {
        self.entries.get(pattern_hash).is_some_and(|a| a.suppressed)
    }

    /// Eintrag zum Muster.
    pub fn get(&self, pattern_hash: &[u8; 32]) -> Option<&Antibody> {
        self.entries.get(pattern_hash)
    }

    /// Unterdrückte Einträge in Hash-Reihenfolge.
    pub fn suppressed(&self) -> impl Iterator<Item = &Antibody> {
        self.entries.values().filter(|a| a.suppressed)
    }

    /// Konfigurierte Schwelle.
    pub fn threshold(&self) -> u32 {
        self.threshold
    }
}

impl Default for ContradictionRegistry {
    fn default() -> Self {
        Self::new(Self::DEFAULT_THRESHOLD)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(obj: &[u8]) -> EdgeAssertion {
        EdgeAssertion {
            subject: 1,
            predicate_hash: [7; 32],
            object_repr: obj.to_vec(),
        }
    }

    #[test]
    fn schwelle_unterdrueckt() {
        let mut r = ContradictionRegistry::new(3);
        let h = [1u8; 32];
        assert!(
            !r.record_contradiction(h, CommitSeq::from_wire(1))
                .suppressed
        );
        assert!(
            !r.record_contradiction(h, CommitSeq::from_wire(2))
                .suppressed
        );
        let ab = r.record_contradiction(h, CommitSeq::from_wire(3));
        assert!(ab.suppressed && ab.contradiction_count == 3);
        assert_eq!(ab.first_detected, CommitSeq::from_wire(1));
        assert!(r.is_suppressed(&h));
        assert_eq!(r.suppressed().count(), 1);
    }

    #[test]
    fn nur_echter_widerspruch_zaehlt() {
        let mut r = ContradictionRegistry::default();
        let d = ExactPredicateConflict;
        let at = CommitSeq::from_wire(5);
        assert!(r.check_against(&d, &a(b"x"), &a(b"x"), at).is_none());
        assert!(r.get(&a(b"x").pattern_hash()).is_none());
        let ab = r.check_against(&d, &a(b"x"), &a(b"y"), at).unwrap();
        assert_eq!(ab.contradiction_count, 1);
    }

    #[test]
    fn hash_ohne_feldaliasing() {
        let x = EdgeAssertion {
            subject: 1,
            predicate_hash: [0; 32],
            object_repr: vec![1, 2],
        };
        let y = EdgeAssertion {
            subject: 1,
            predicate_hash: [0; 32],
            object_repr: vec![1],
        };
        assert_ne!(x.pattern_hash(), y.pattern_hash());
    }

    #[test]
    fn schwelle_null_wird_eins() {
        assert_eq!(ContradictionRegistry::new(0).threshold(), 1);
    }
}
