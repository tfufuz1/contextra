//! # Modul: purge_schedule
//!
//! **Zweck:** Fristgesteuerte Bereinigung (`INV-DELETE-5`): Ausgeblendete Quellen, entfernte
//! Dateien und überschriebene Fassungen verschwinden spätestens zur Löschfrist von der Platte.
//!
//! Der Beginn der Frist ist die Wanduhrzeit des Retire-Commits aus der Uhr des Stores und gilt
//! damit über Neustarts. Ein Lauf steht an, sobald die älteste zurückgezogene Fassung die halbe
//! Frist erreicht hat; fällig ist auch Unbekanntes (nach einer Verdichtung) und alles, wenn die
//! Wanduhr hinter den Retire zurückgestellt wurde. Zugesagt ist die Frist nur, wenn
//! [`PurgeSchedule::run_if_due`] mindestens im Abstand der halben Frist aufgerufen wird; für
//! Zeiten, in denen kein Prozess läuft, gibt es keine Zusage, der nächste Aufruf holt nach.

use std::sync::Arc;
use std::time::Duration;

use contextra_engine::EraseStage;
use contextra_ports::clock::{Clock, SystemClock};
use contextra_types::constants::{PURGE_DEADLINE_HOURS_BASE, PURGE_DEADLINE_HOURS_REGULATED};
use contextra_types::{ContextraError, DeploymentProfile};

use crate::{Contextra, EraseReport};

/// Löschfrist des Betriebsprofils (`SPEC §5.6`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurgeDeadline {
    /// 7 Tage.
    Base,
    /// 24 Stunden (`Regulated`).
    Regulated,
}

impl PurgeDeadline {
    /// Löschfrist für das angegebene Betriebsprofil (`B-598`, `B-812`, `SPEC §5.6`).
    pub fn for_profile(profile: DeploymentProfile) -> Self {
        match profile {
            DeploymentProfile::Regulated => Self::Regulated,
            DeploymentProfile::Standard | DeploymentProfile::Edge | DeploymentProfile::Micro => {
                Self::Base
            }
        }
    }

    /// Die Frist als Dauer.
    pub fn duration(self) -> Duration {
        let hours = match self {
            Self::Base => PURGE_DEADLINE_HOURS_BASE,
            Self::Regulated => PURGE_DEADLINE_HOURS_REGULATED,
        };
        Duration::from_secs(u64::from(hours) * 3600)
    }
}

/// Taktgeber für [`Contextra::purge`]. Das Alter liest er aus dem Store; der Aufrufer (Server,
/// Dienst, CLI) ruft [`Self::run_if_due`] regelmäßig auf.
pub struct PurgeSchedule {
    clock: Arc<dyn Clock>,
    interval: Duration,
    /// Monotone Uhr, als erstmals Zurückgezogenes vorlag: Frist trotz stehender Wanduhr.
    pending_since: Option<u64>,
    /// Der letzte Lauf erreichte `Purged` nicht.
    retry: bool,
    /// Monotone Uhr der letzten Prüfung auf abgelaufene Löschbelege.
    receipts_checked: Option<u64>,
}

impl PurgeSchedule {
    /// Taktgeber mit der Systemuhr.
    pub fn new(deadline: PurgeDeadline) -> Self {
        Self::with_clock(deadline, Arc::new(SystemClock::new()))
    }

    /// Taktgeber mit eigener Uhr. Sie muss der Uhr des Stores entsprechen.
    pub fn with_clock(deadline: PurgeDeadline, clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            interval: deadline.duration() / 2,
            pending_since: None,
            retry: false,
            receipts_checked: None,
        }
    }

    /// Größter zulässiger Abstand zwischen zwei Aufrufen (halbe Frist).
    pub fn interval(&self) -> Duration {
        self.interval
    }

    /// `true`, wenn ein Lauf ansteht.
    ///
    /// # Fehler
    /// Store-Fehler beim Lesen des Rückstands.
    pub async fn is_due(&mut self, db: &Contextra) -> Result<bool, ContextraError> {
        let backlog = db.retired_backlog().await?;
        if backlog.records == 0 {
            self.pending_since = None;
            return Ok(self.retry);
        }
        let mono = self.clock.monotonic_nanos();
        let since = *self.pending_since.get_or_insert(mono);
        let now_ms = self.clock.now_unix_nanos() / 1_000_000;
        let aged = backlog.oldest_unix_ms.is_some_and(|retired| {
            now_ms < retired || Duration::from_millis(now_ms - retired) >= self.interval
        });
        Ok(self.retry
            || backlog.unknown_age > 0
            || aged
            || Duration::from_nanos(mono.saturating_sub(since)) >= self.interval)
    }

    /// Ruft [`Contextra::purge`] auf, wenn der Lauf ansteht, sonst `None`. Abgelaufene
    /// Löschbelege entfernt er beim ersten Aufruf und dann je halbe Frist, auch ohne Rückstand
    /// (`B-779`). Nur ein Lauf mit
    /// Stufe `Purged` gilt als gelungen; sonst steht er beim nächsten Aufruf wieder an.
    ///
    /// # Fehler
    /// Wie [`Contextra::purge`]; der Lauf bleibt dann fällig.
    pub async fn run_if_due(
        &mut self,
        db: &Contextra,
    ) -> Result<Option<EraseReport>, ContextraError> {
        let mono = self.clock.monotonic_nanos();
        if !self.is_due(db).await? {
            // Ein Fehler hier hält keinen fälligen Lauf auf; `purge` räumt Belege selbst ab.
            if self
                .receipts_checked
                .is_none_or(|at| Duration::from_nanos(mono.saturating_sub(at)) >= self.interval)
            {
                db.purge_expired_receipts().await?;
                self.receipts_checked = Some(mono);
            }
            return Ok(None);
        }
        // Vorab gesetzt: Scheitert der Lauf, nachdem die Datensätze entfernt sind, steht er
        // trotzdem wieder an.
        self.retry = true;
        let report = db.purge().await?;
        self.receipts_checked = Some(mono);
        if report.stage == Some(EraseStage::Purged) {
            self.retry = false;
            self.pending_since = None;
        }
        Ok(Some(report))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn for_profile_waehlt_24h_fuer_regulated_und_7d_sonst() {
        assert_eq!(
            PurgeDeadline::for_profile(DeploymentProfile::Regulated),
            PurgeDeadline::Regulated
        );
        assert_eq!(
            PurgeDeadline::for_profile(DeploymentProfile::Regulated).duration(),
            Duration::from_secs(24 * 3600)
        );
        for profile in [
            DeploymentProfile::Standard,
            DeploymentProfile::Edge,
            DeploymentProfile::Micro,
        ] {
            assert_eq!(PurgeDeadline::for_profile(profile), PurgeDeadline::Base);
            assert_eq!(
                PurgeDeadline::for_profile(profile).duration(),
                Duration::from_secs(7 * 24 * 3600)
            );
        }
    }
}
