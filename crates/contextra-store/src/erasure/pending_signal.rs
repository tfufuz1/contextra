//! Weck- und Stoppsignal des Aufräum-Arbeiters für Pending-Deletes (`B-556`).
//!
//! Beide Signale sind Pegel unter der Sperre, keine Flanken: Ein Signal vor dem ersten Warten
//! geht so nicht verloren. Blockierende Schnittstelle, nur von eigenen Threads aus warten.

use std::time::Duration;

use contextra_types::Result;

use crate::lsm::ranked_mutex::{LockScope, RankedMutex, RANK_PENDING_SIGNAL};
use crate::sync::Condvar;

#[derive(Debug, Default)]
struct Signals {
    stop: bool,
    wake: bool,
}

/// Signal eines Stores an seinen Aufräum-Arbeiter.
///
/// Ein Stopp ist endgültig: Danach endet jeder Arbeiter dieses Stores sofort.
#[derive(Debug)]
pub struct PendingSignal {
    state: RankedMutex<Signals, RANK_PENDING_SIGNAL>,
    /// Arbeit oder Stopp.
    work: Condvar,
    /// Nur Stopp: Ein Wecken darf den Backoff nicht abkürzen.
    stopped: Condvar,
}

impl Default for PendingSignal {
    fn default() -> Self {
        Self::new()
    }
}

impl PendingSignal {
    /// Neues Signal ohne Stopp und ohne Arbeit.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: RankedMutex::new(Signals::default()),
            work: Condvar::new(),
            stopped: Condvar::new(),
        }
    }

    /// Beendet den Arbeiter, auch wenn er noch nicht wartet.
    ///
    /// # Fehler
    /// Nur, wenn der Thread schon einen `LockScope` offen hält.
    pub fn stop(&self) -> Result<()> {
        LockScope::with_root(|root| self.state.lock(root).stop = true)?;
        self.work.notify_all();
        self.stopped.notify_all();
        Ok(())
    }

    /// Meldet Arbeit.
    ///
    /// # Fehler
    /// Wie [`Self::stop`].
    pub fn wake(&self) -> Result<()> {
        LockScope::with_root(|root| self.wake_with(root))
    }

    /// Wie [`Self::wake`] unter schon gehaltenen Sperren.
    pub(crate) fn wake_with<const HELD: u8>(&self, scope: &mut LockScope<HELD>) {
        self.state.lock(scope).wake = true;
        self.work.notify_all();
    }

    /// Ob gestoppt wurde.
    ///
    /// # Fehler
    /// Wie [`Self::stop`].
    pub fn is_stopped(&self) -> Result<bool> {
        LockScope::with_root(|root| self.state.lock(root).stop)
    }

    /// Wartet auf Arbeit und verbraucht sie; `false` heißt Stopp.
    ///
    /// # Fehler
    /// Wie [`Self::stop`].
    pub fn wait_for_work(&self) -> Result<bool> {
        LockScope::with_root(|root| {
            let mut state = self.state.lock(root);
            while !state.stop && !state.wake {
                state = state.wait(&self.work);
            }
            state.wake = false;
            !state.stop
        })
    }

    /// Wartet `timeout` ab; `false` heißt Stopp.
    ///
    /// # Fehler
    /// Wie [`Self::stop`].
    pub fn sleep(&self, timeout: Duration) -> Result<bool> {
        LockScope::with_root(|root| {
            let mut state = self.state.lock(root);
            while !state.stop {
                let (next, timed_out) = state.wait_timeout(&self.stopped, timeout);
                state = next;
                if timed_out {
                    break;
                }
            }
            !state.stop
        })
    }
}

#[cfg(all(test, not(contextra_loom)))]
mod tests {
    use super::*;

    #[test]
    fn stopp_vor_dem_ersten_warten_bleibt_erhalten() {
        let signal = PendingSignal::new();
        assert!(signal.stop().is_ok());
        assert!(matches!(signal.wait_for_work(), Ok(false)));
        assert!(matches!(signal.sleep(Duration::from_secs(60)), Ok(false)));
    }

    #[test]
    fn arbeit_vor_dem_warten_bleibt_erhalten() {
        let signal = PendingSignal::new();
        assert!(signal.wake().is_ok());
        assert!(matches!(signal.wait_for_work(), Ok(true)));
        assert!(matches!(signal.sleep(Duration::from_millis(1)), Ok(true)));
    }
}
