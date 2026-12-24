//! # Modul: purge_schedule
//!
//! **Zweck:** Fristgesteuerte Bereinigung (`INV-DELETE-5`): Ausgeblendete Quellen, entfernte
//! Dateien und überschriebene Fassungen verschwinden spätestens zur Löschfrist von der Platte.
//!
//! Engine und Store speichern nicht, wann ein Datensatz zurückgezogen wurde (`B-761`). Der Lauf
//! bereinigt deshalb nicht „Fälliges“, sondern alles, und zwar im Abstand der halben Frist: Was
//! direkt nach einem Lauf zurückgezogen wird, ist mit dem nächsten fort. Nach einem Neustart
//! ist das Alter unbekannt, der erste Aufruf läuft immer. Zugesagt ist die Frist nur, solange
//! der Aufrufer die Instanz offen hält und [`PurgeSchedule::run_if_due`] mindestens im Abstand
//! der halben Frist aufruft; für Zeiten, in denen kein Prozess läuft, gibt es keine Zusage.

use std::sync::Arc;
use std::time::Duration;

use contextra_engine::EraseStage;
use contextra_ports::clock::{Clock, SystemClock};
use contextra_types::constants::{PURGE_DEADLINE_HOURS_BASE, PURGE_DEADLINE_HOURS_REGULATED};
use contextra_types::ContextraError;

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
    /// Die Frist als Dauer.
    pub fn duration(self) -> Duration {
        let hours = match self {
            Self::Base => PURGE_DEADLINE_HOURS_BASE,
            Self::Regulated => PURGE_DEADLINE_HOURS_REGULATED,
        };
        Duration::from_secs(u64::from(hours) * 3600)
    }
}

/// Taktgeber für [`Contextra::purge`]. Hält nur den Zeitpunkt des letzten gelungenen Laufs im
/// Speicher; der Aufrufer (Server, Dienst) ruft [`Self::run_if_due`] regelmäßig auf.
pub struct PurgeSchedule {
    clock: Arc<dyn Clock>,
    interval: Duration,
    /// Wanduhr und monotone Uhr beim Beginn des letzten gelungenen Laufs.
    last: Option<(u64, u64)>,
}

impl PurgeSchedule {
    /// Taktgeber mit der Systemuhr.
    pub fn new(deadline: PurgeDeadline) -> Self {
        Self::with_clock(deadline, Arc::new(SystemClock::new()))
    }

    /// Taktgeber mit eigener Uhr.
    pub fn with_clock(deadline: PurgeDeadline, clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            interval: deadline.duration() / 2,
            last: None,
        }
    }

    /// Größter zulässiger Abstand zwischen zwei Läufen (halbe Frist).
    pub fn interval(&self) -> Duration {
        self.interval
    }

    /// `true`, wenn der nächste Lauf ansteht. Es genügt eine der beiden Uhren: Die monotone
    /// steht im Ruhezustand, die Wanduhr kann verstellt sein; läuft sie rückwärts, gilt das
    /// Alter als unbekannt.
    pub fn is_due(&self) -> bool {
        let Some((wall, mono)) = self.last else {
            return true;
        };
        let elapsed = |now: u64, then: u64| Duration::from_nanos(now.saturating_sub(then));
        let now = self.clock.now_unix_nanos();
        now < wall
            || elapsed(now, wall) >= self.interval
            || elapsed(self.clock.monotonic_nanos(), mono) >= self.interval
    }

    /// Ruft [`Contextra::purge`] auf, wenn der Lauf ansteht, sonst `None`. Nur ein Lauf mit
    /// Stufe `Purged` gilt als gelungen; sonst steht er beim nächsten Aufruf wieder an.
    ///
    /// # Fehler
    /// Wie [`Contextra::purge`]; der Lauf bleibt dann fällig.
    pub async fn run_if_due(
        &mut self,
        db: &Contextra,
    ) -> Result<Option<EraseReport>, ContextraError> {
        if !self.is_due() {
            return Ok(None);
        }
        // Zeit vor dem Lauf: Was währenddessen zurückgezogen wird, zählt zum nächsten Abstand.
        let started = (self.clock.now_unix_nanos(), self.clock.monotonic_nanos());
        let report = db.purge().await?;
        if report.stage == Some(EraseStage::Purged) {
            self.last = Some(started);
        }
        Ok(Some(report))
    }
}
