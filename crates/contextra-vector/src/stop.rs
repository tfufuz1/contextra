//! Kooperativer Abbruch der Suchschleifen (`B-45d`, `D-186`, `D-204`).
//!
//! Die Prüfung hängt an einer festen Kandidatenzahl, nicht an der Uhr: Der Aufrufer liefert ein
//! `&dyn Fn() -> bool` (typisch `DeadlineGuard`/`SearchBudget`), `StopGate` ruft es alle
//! [`DEADLINE_CHECK_STRIDE`] bewerteten Kandidaten auf. Dieselbe Eingabe mit demselben
//! `should_stop`-Verlauf führt damit zum selben Teilergebnis.

use std::fmt;

pub use contextra_types::DEADLINE_CHECK_STRIDE;

/// Abbruchprüfung einer Suchanfrage; `true` bedeutet „jetzt beenden“.
#[derive(Clone, Copy)]
pub struct StopFn<'a>(pub &'a dyn Fn() -> bool);

impl fmt::Debug for StopFn<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StopFn(..)")
    }
}

/// Zählt bewertete Kandidaten und fragt alle [`DEADLINE_CHECK_STRIDE`] die Prüfung ab.
///
/// Ein einmal gesetzter Abbruch bleibt gesetzt (`stopped`), auch wenn `should_stop` später
/// wieder `false` liefern sollte.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StopGate<'a> {
    stop: Option<StopFn<'a>>,
    seen: usize,
    stopped: bool,
}

impl<'a> StopGate<'a> {
    #[inline]
    pub(crate) fn new(stop: Option<StopFn<'a>>) -> Self {
        Self {
            stop,
            seen: 0,
            stopped: false,
        }
    }

    /// Zählt einen Kandidaten; liefert `true`, sobald abgebrochen werden soll.
    #[inline]
    pub(crate) fn tick(&mut self) -> bool {
        if self.stopped {
            return true;
        }
        let Some(stop) = self.stop else {
            return false;
        };
        self.seen = self.seen.wrapping_add(1);
        if self.seen % DEADLINE_CHECK_STRIDE == 0 && (stop.0)() {
            self.stopped = true;
        }
        self.stopped
    }

    #[inline]
    pub(crate) fn stopped(&self) -> bool {
        self.stopped
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn prueft_nur_alle_stride_kandidaten() {
        let calls = Cell::new(0usize);
        let f = || {
            calls.set(calls.get() + 1);
            false
        };
        let mut g = StopGate::new(Some(StopFn(&f)));
        for _ in 0..(DEADLINE_CHECK_STRIDE * 3) {
            assert!(!g.tick());
        }
        assert_eq!(calls.get(), 3);
    }

    #[test]
    fn abbruch_bleibt_gesetzt() {
        let calls = Cell::new(0usize);
        let f = || {
            calls.set(calls.get() + 1);
            calls.get() >= 2
        };
        let mut g = StopGate::new(Some(StopFn(&f)));
        let mut n = 0;
        while !g.tick() {
            n += 1;
        }
        assert_eq!(n + 1, DEADLINE_CHECK_STRIDE * 2);
        assert!(g.tick() && g.stopped());
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn ohne_pruefung_nie_abbruch() {
        let mut g = StopGate::new(None);
        for _ in 0..1000 {
            assert!(!g.tick());
        }
    }
}
