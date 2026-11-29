//! Stufen-Telemetrie des WAL-Flushers (WP-S9, B1/B3).
//!
//! Der Flusher misst Fensterwartezeit, Write, fsync und Batchgröße getrennt, damit das
//! Sammelfenster (B1b) von der Medienlatenz unterscheidbar ist. Zeit kommt ausschließlich
//! über den injizierten [`Clock`]-Port (kein `Instant::now`, siehe `clippy.toml`).
//!
//! Die Zellen sind dieselben `Arc<RwLock<..>>` wie in `LsmStorage`: `set_clock` und
//! `set_metrics_sink` wirken damit auch auf einen bereits laufenden Flusher.

use contextra_ports::{Clock, MetricsSink};
use std::sync::Arc;

/// Histogramm der Stufen (Label `stage`), geteilt mit dem Commit-Pfad.
pub(crate) const STAGE_METRIC: &str = "lsm_commit_stage_seconds";
/// Histogramm der Batchgröße (Anzahl zusammengefasster Commits je fsync).
pub(crate) const BATCH_SIZE_METRIC: &str = "lsm_flusher_batch_size";

pub(crate) const STAGE_WINDOW_WAIT: &str = "flusher_window_wait";
pub(crate) const STAGE_WRITE: &str = "flusher_write";
pub(crate) const STAGE_FSYNC: &str = "flusher_fsync";

/// Gemeinsame Clock- und Sink-Zellen des Besitzers (`LsmStorage`).
#[derive(Clone)]
pub(crate) struct WalTelemetry {
    clock: Arc<parking_lot::RwLock<Arc<dyn Clock>>>,
    sink: Arc<parking_lot::RwLock<Arc<dyn MetricsSink>>>,
}

impl WalTelemetry {
    pub(crate) fn new(
        clock: Arc<parking_lot::RwLock<Arc<dyn Clock>>>,
        sink: Arc<parking_lot::RwLock<Arc<dyn MetricsSink>>>,
    ) -> Self {
        Self { clock, sink }
    }

    /// Monotone Nanosekunden aus dem Clock-Port.
    #[inline]
    pub(crate) fn now(&self) -> u64 {
        self.clock.read().monotonic_nanos()
    }

    /// Zeichnet die seit `start_nanos` vergangene Zeit als Stufe auf und liefert die neue Zeit.
    #[inline]
    pub(crate) fn lap(&self, stage: &'static str, start_nanos: u64) -> u64 {
        let now = self.now();
        let secs = now.saturating_sub(start_nanos) as f64 / 1_000_000_000.0;
        self.sink
            .read()
            .record_histogram(STAGE_METRIC, secs, &[("stage", stage)]);
        now
    }

    pub(crate) fn batch_size(&self, acks: usize) {
        self.sink
            .read()
            .record_histogram(BATCH_SIZE_METRIC, acks as f64, &[]);
    }
}

/// Zelle am [`super::Wal`]; leer, solange kein Besitzer Telemetrie angeschlossen hat.
pub(crate) type TelemetryCell = Arc<parking_lot::RwLock<Option<WalTelemetry>>>;

pub(crate) fn new_cell() -> TelemetryCell {
    Arc::new(parking_lot::RwLock::new(None))
}
