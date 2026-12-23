//! # Modul: search::deadline
//!
//! **Zweck:** Frist einer Suche (`D-186`, `B-45e`): Warten mit äußerer Schranke und die
//! kooperative Abbruchprüfung der Rechenphasen.

use std::future::Future;
use std::sync::Arc;

use contextra_ports::{Clock, DeadlineTimer};
use contextra_types::SearchBudget;

/// Frist eines Aufrufs. Budget und Timer müssen auf derselben monotonen Uhr laufen wie der
/// Store.
#[derive(Clone, Copy)]
pub(crate) struct Deadline<'a> {
    pub(crate) budget: &'a SearchBudget,
    pub(crate) timer: &'a dyn DeadlineTimer,
}

/// Wartet auf `wait`, höchstens bis zur Frist. `None`: Die Frist lief beim Warten ab.
pub(crate) async fn wait_within<T>(
    deadline: Option<Deadline<'_>>,
    wait: impl Future<Output = T>,
) -> Option<T> {
    let Some(d) = deadline else {
        return Some(wait.await);
    };
    tokio::select! {
        biased;
        out = wait => Some(out),
        () = d.timer.sleep_until_mono_ns(d.budget.deadline_ns) => None,
    }
}

/// Abbruchprüfung, die in den Rechenauftrag wandert. Ohne Budget läuft nichts ab.
#[derive(Clone)]
pub(crate) struct DeadlineGuard {
    clock: Arc<dyn Clock>,
    budget: Option<SearchBudget>,
}

impl DeadlineGuard {
    pub(crate) fn new(clock: Arc<dyn Clock>, deadline: Option<Deadline<'_>>) -> Self {
        Self {
            clock,
            budget: deadline.map(|d| d.budget.clone()),
        }
    }

    /// Gesamtfrist abgelaufen oder Budget abgebrochen.
    pub(crate) fn expired(&self) -> bool {
        self.budget
            .as_ref()
            .is_some_and(|b| b.is_expired(self.clock.monotonic_nanos()))
    }

    /// Wie [`Self::expired`], aber mit der früheren Grenze der Signale: Der Rest des Budgets
    /// gehört Fusion und Hydration.
    pub(crate) fn signals_expired(&self) -> bool {
        self.budget.as_ref().is_some_and(|b| {
            let now = self.clock.monotonic_nanos();
            now >= b.signal_deadline_ns || b.is_expired(now)
        })
    }
}
