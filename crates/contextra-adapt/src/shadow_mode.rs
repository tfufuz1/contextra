//! Generisches Schattenmodus-Protokoll (§12 Integrationsregel, `INV-ROB-8`).
//!
//! Typunabhängige Datenstrukturen und Senken-Schnittstelle, um Diskrepanzen
//! zwischen Baseline- und Kandidaten-Algorithmus zu protokollieren, ohne das
//! dem Nutzer gelieferte Ergebnis zu beeinflussen.

use std::sync::Mutex;

/// Diskrepanz-Eintrag: Baseline-Ergebnis gegen Kandidaten-Ergebnis.
#[derive(Debug, Clone, PartialEq)]
pub struct ShadowDiscrepancy<T> {
    /// Ergebnis des etablierten Baseline-Algorithmus.
    pub baseline: T,
    /// Ergebnis des neuen Kandidaten-Algorithmus.
    pub candidate: T,
    /// Kontext- oder Anfrage-ID für das Tracing.
    pub context_id: u64,
}

/// Dyn-kompatibler Port für Diskrepanz-Senken.
pub trait ShadowSink<T>: Send + Sync {
    /// Zeichnet einen Diskrepanz-Eintrag auf. Darf das Nutzerergebnis nicht beeinflussen.
    fn record(&self, discrepancy: ShadowDiscrepancy<T>);
}

/// Begrenzte In-Memory-Senke (Ringpuffer, ältester Eintrag fällt zuerst heraus).
#[derive(Debug)]
pub struct BoundedShadowSink<T> {
    capacity: usize,
    entries: Mutex<Vec<ShadowDiscrepancy<T>>>,
}

impl<T> BoundedShadowSink<T> {
    /// Neue Senke mit mindestens einem Platz.
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            entries: Mutex::new(Vec::new()),
        }
    }

    /// Anzahl der gehaltenen Einträge (bei vergiftetem Lock: 0).
    pub fn len(&self) -> usize {
        match self.entries.lock() {
            Ok(g) => g.len(),
            Err(_) => 0,
        }
    }

    /// `true`, wenn keine Einträge gehalten werden.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T: Clone> BoundedShadowSink<T> {
    /// Kopie der gehaltenen Einträge, älteste zuerst.
    pub fn snapshot(&self) -> Vec<ShadowDiscrepancy<T>> {
        match self.entries.lock() {
            Ok(g) => g.clone(),
            Err(_) => Vec::new(),
        }
    }
}

impl<T: Send> ShadowSink<T> for BoundedShadowSink<T> {
    fn record(&self, discrepancy: ShadowDiscrepancy<T>) {
        if let Ok(mut g) = self.entries.lock() {
            if g.len() >= self.capacity {
                g.remove(0);
            }
            g.push(discrepancy);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(id: u64) -> ShadowDiscrepancy<u32> {
        ShadowDiscrepancy {
            baseline: 0,
            candidate: 1,
            context_id: id,
        }
    }

    #[test]
    fn senke_haelt_hoechstens_kapazitaet_und_verwirft_aelteste() {
        let s = BoundedShadowSink::new(2);
        assert!(s.is_empty());
        s.record(d(1));
        s.record(d(2));
        s.record(d(3));
        let ids: Vec<u64> = s.snapshot().iter().map(|e| e.context_id).collect();
        assert_eq!(ids, vec![2, 3]);
    }

    #[test]
    fn kapazitaet_null_wird_auf_eins_angehoben() {
        let s = BoundedShadowSink::new(0);
        s.record(d(1));
        s.record(d(2));
        assert_eq!(s.len(), 1);
    }
}
