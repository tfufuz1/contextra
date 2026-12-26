//! Suchbudget und Degradierungssignale für fristgebundene Suche (`B-45a`, `D-186`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

pub use crate::constants::DEADLINE_CHECK_STRIDE;

/// Komponente, die bei Fristablauf oder Engpass ein Degradierungssignal auslöst (`D-186`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DegradedSignal {
    /// Wartezeit auf einen Such-Slot war erschöpft.
    AdmissionQueue,
    /// Aufbau des Suchbereichs (`QueryScope`) wurde unterbrochen.
    Scope,
    /// Volltextsuche lieferte ein Teilergebnis.
    Text,
    /// Vektorsuche lieferte ein Teilergebnis.
    Vector,
    /// Die Graph-Suche wurde abgebrochen oder ausgelassen.
    Graph,
    /// Einbetten der Suchanfrage fiel aus oder überschritt die Frist.
    Embedder,
    /// Nachladen von Treffertexten wurde wegen Fristablauf gekürzt.
    Hydration,
    /// Ein Index holt noch auf und ist nur teilweise sichtbar.
    IndexCatchingUp,
}

/// Geteiltes Suchbudget mit harter Frist und 80-%-Signalgrenze (`B-45a`, `D-186`).
///
/// Klone teilen sich denselben Abbruchzustand (`cancel`).
#[derive(Debug, Clone)]
pub struct SearchBudget {
    /// Monotone Startzeit in Nanosekunden (`Clock::monotonic_nanos`).
    pub start_ns: u64,
    /// Harte Gesamtfrist in Nanosekunden (über `saturating_add` berechnet).
    pub deadline_ns: u64,
    /// Frist für parallele Suchsignale (80 % des Gesamtbudgets ab `start_ns`).
    pub signal_deadline_ns: u64,
    /// Gemeinsames Abbruchflag über alle Klone hinweg.
    pub cancel: Arc<AtomicBool>,
}

impl SearchBudget {
    /// Erzeugt ein Budget ab `start_ns` für die Gesamtdauer `total`.
    #[must_use]
    pub fn new(start_ns: u64, total: Duration) -> Self {
        let total_ns = u64::try_from(total.as_nanos()).unwrap_or(u64::MAX);
        let signal_ns = total_ns / 5 * 4;
        Self {
            start_ns,
            deadline_ns: start_ns.saturating_add(total_ns),
            signal_deadline_ns: start_ns.saturating_add(signal_ns),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    /// `true`, wenn `now_ns >= deadline_ns` oder über `cancel` abgebrochen wurde.
    #[must_use]
    pub fn is_expired(&self, now_ns: u64) -> bool {
        now_ns >= self.deadline_ns || self.is_cancelled()
    }

    /// Wie [`Self::is_expired`], aber mit der früheren Grenze der Signalsuche: Der Rest des
    /// Budgets gehört Fusion und Hydration.
    #[must_use]
    pub fn signal_expired(&self, now_ns: u64) -> bool {
        now_ns >= self.signal_deadline_ns || self.is_expired(now_ns)
    }

    /// Verbleibende Zeit bis zur Gesamtfrist; `0` nach Ablauf oder Abbruch.
    #[must_use]
    pub fn remaining_ns(&self, now_ns: u64) -> u64 {
        if self.is_cancelled() {
            0
        } else {
            self.deadline_ns.saturating_sub(now_ns)
        }
    }

    /// Bricht die Suche ab; wirkt auf alle Klone.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
    }

    /// `true` nach [`Self::cancel`] an diesem oder einem Klon.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Acquire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_abgelaufen_bei_now_gleich_deadline() {
        let budget = SearchBudget::new(1_000, Duration::from_millis(100));
        assert_eq!(budget.deadline_ns, 100_001_000);
        assert_eq!(budget.signal_deadline_ns, 80_001_000);
        assert!(!budget.is_expired(100_000_999));
        assert!(budget.is_expired(budget.deadline_ns));
    }

    #[test]
    fn budget_saturiert_bei_ueberlauf() {
        let budget = SearchBudget::new(u64::MAX - 10, Duration::from_secs(10));
        assert_eq!(budget.deadline_ns, u64::MAX);
    }

    #[test]
    fn signalgrenze_liegt_vor_der_gesamtfrist() {
        let budget = SearchBudget::new(0, Duration::from_nanos(100));
        assert!(!budget.signal_expired(79));
        assert!(budget.signal_expired(80));
        assert!(!budget.is_expired(80));
        assert_eq!(budget.remaining_ns(80), 20);
        assert_eq!(budget.remaining_ns(101), 0);
    }

    #[test]
    fn cancel_beendet_beide_grenzen() {
        let budget = SearchBudget::new(0, Duration::from_secs(1));
        let klon = budget.clone();
        assert!(!klon.is_cancelled());
        budget.cancel();
        assert!(klon.is_cancelled());
        assert!(klon.signal_expired(0) && klon.is_expired(0));
        assert_eq!(klon.remaining_ns(0), 0);
    }

    #[test]
    fn abbruch_wirkt_ueber_klone() {
        let budget = SearchBudget::new(0, Duration::from_secs(5));
        let clone = budget.clone();
        assert!(!clone.cancel.load(Ordering::Acquire));
        budget.cancel.store(true, Ordering::Release);
        assert!(clone.cancel.load(Ordering::Acquire));
        assert!(clone.is_expired(1));
    }
}
