//! Stufenmessung des Commit-Pfads (WP-S9, B3).
//!
//! Jeder Commit akkumuliert die Zeit je Stufe lokal und emittiert am Ende genau **eine**
//! Beobachtung je betretener Stufe in `lsm_commit_stage_seconds{stage=…}`. Damit lässt sich
//! der Entscheidungsbaum aus der Spezifikation (Linger vs. fsync vs. Mutex vs. Apply)
//! aus Messwerten statt Hypothesen beantworten.
//!
//! Kosten: eine Clock-Lesung je Stufengrenze. Zeit kommt ausschließlich vom injizierten
//! [`Clock`]-Port (nicht `Instant::now`, `clippy.toml`). Mit `NoopMetricsSink` bleibt nur
//! diese Lesung übrig.

use contextra_ports::{Clock, MetricsSink};
use std::sync::Arc;

/// Histogramm-Name, geteilt mit den Flusher-Stufen (`wal::telemetry`).
pub(crate) const STAGE_METRIC: &str = "lsm_commit_stage_seconds";

/// Stufen eines Commits in Ausführungsreihenfolge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stage {
    /// `apply_backpressure` und Budgetprüfung vor dem Einreihen.
    Backpressure,
    /// Warten auf `commit_mutex` (erstes Mal).
    MutexWait,
    /// ReadSet, `drain_kv`, SSI-Validierung.
    Validate,
    /// Sequenzvergabe, Gate-Prüfung, HMAC-Kette (`prepare_batch`).
    Prepare,
    /// Gruppenfenster (Leader) bzw. Mutex-Neuerwerb nach dem Fenster.
    Linger,
    /// Append bis Ack (Write + fsync + Flusher-Fenster) bzw. Warten des Followers.
    WalAck,
    /// Anwenden auf die MemTable und Sichtbarkeit.
    Apply,
}

impl Stage {
    const COUNT: usize = 7;

    const fn index(self) -> usize {
        self as usize
    }

    /// Label-Wert `stage`.
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Stage::Backpressure => "backpressure",
            Stage::MutexWait => "mutex_wait",
            Stage::Validate => "validate",
            Stage::Prepare => "prepare",
            Stage::Linger => "linger",
            Stage::WalAck => "wal_ack",
            Stage::Apply => "apply",
        }
    }

    const ALL: [Stage; Stage::COUNT] = [
        Stage::Backpressure,
        Stage::MutexWait,
        Stage::Validate,
        Stage::Prepare,
        Stage::Linger,
        Stage::WalAck,
        Stage::Apply,
    ];
}

/// Akkumulator je Commit.
pub(crate) struct CommitStages {
    clock: Arc<dyn Clock>,
    start: u64,
    last: u64,
    acc: [u64; Stage::COUNT],
    entered: [bool; Stage::COUNT],
}

impl CommitStages {
    pub(crate) fn start(clock: Arc<dyn Clock>) -> Self {
        let now = clock.monotonic_nanos();
        Self {
            clock,
            start: now,
            last: now,
            acc: [0; Stage::COUNT],
            entered: [false; Stage::COUNT],
        }
    }

    /// Schließt die laufende Stufe ab: Die seit der letzten Grenze vergangene Zeit
    /// wird `stage` gutgeschrieben (mehrfaches Betreten summiert sich).
    #[inline]
    pub(crate) fn lap(&mut self, stage: Stage) {
        let now = self.clock.monotonic_nanos();
        let slot = stage.index();
        let elapsed = now.saturating_sub(self.last);
        if let Some(acc) = self.acc.get_mut(slot) {
            *acc = acc.saturating_add(elapsed);
        }
        if let Some(entered) = self.entered.get_mut(slot) {
            *entered = true;
        }
        self.last = now;
    }

    /// Gesamtdauer seit `start` in Nanosekunden.
    pub(crate) fn total_nanos(&self) -> u64 {
        self.clock.monotonic_nanos().saturating_sub(self.start)
    }

    /// Emittiert je betretener Stufe eine Beobachtung sowie `total`.
    pub(crate) fn emit(&self, sink: &dyn MetricsSink) {
        for stage in Stage::ALL {
            let slot = stage.index();
            if self.entered.get(slot).copied().unwrap_or(false) {
                sink.record_histogram(
                    STAGE_METRIC,
                    nanos_to_secs(self.acc.get(slot).copied().unwrap_or(0)),
                    &[("stage", stage.label())],
                );
            }
        }
        sink.record_histogram(
            STAGE_METRIC,
            nanos_to_secs(self.total_nanos()),
            &[("stage", "total")],
        );
    }
}

#[inline]
fn nanos_to_secs(nanos: u64) -> f64 {
    nanos as f64 / 1_000_000_000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use contextra_ports::InMemoryMetricsSink;
    use contextra_testkit::manual_clock::ManualClock;

    #[test]
    fn laps_accumulate_per_stage_and_emit_once() {
        let clock = Arc::new(ManualClock::new(0));
        let mut stages = CommitStages::start(clock.clone());
        clock.advance(std::time::Duration::from_nanos(1_000));
        stages.lap(Stage::MutexWait);
        clock.advance(std::time::Duration::from_nanos(2_000));
        stages.lap(Stage::Prepare);
        clock.advance(std::time::Duration::from_nanos(3_000));
        stages.lap(Stage::Prepare); // zweites Betreten summiert
        let sink = InMemoryMetricsSink::new();
        stages.emit(&sink);
        let snap = sink.snapshot();
        let obs = |stage: &str| {
            snap.histograms
                .iter()
                .find(|(k, _)| k.name == STAGE_METRIC && k.labels.iter().any(|(_, v)| v == stage))
                .map(|(_, h)| (h.count, h.sum))
        };
        assert_eq!(obs("mutex_wait").map(|(c, _)| c), Some(1));
        let (count, sum) = obs("prepare").expect("prepare emitted");
        assert_eq!(count, 1, "ein Commit = eine Beobachtung je Stufe");
        assert!((sum - 5e-6).abs() < 1e-12, "2 us + 3 us, war {sum}");
        assert!(
            obs("linger").is_none(),
            "nie betretene Stufe wird nicht emittiert"
        );
        assert_eq!(obs("total").map(|(c, _)| c), Some(1));
    }
}
