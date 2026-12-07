//! # Serializable Snapshot Isolation (SSI) — Read-Set Tracking und Konfliktvalidierung
//!
//! Dieses Modul implementiert die serialisierbare Snapshot-Isolation (SSI) im Hauptspeicher.
//! Transaktionen unter Standard-Snapshot-Isolation sind anfällig für bestimmte Anomalien
//! wie *Write-Skew* (z. B. zwei parallele Transaktionen heben gleichzeitig Geld ab, weil beide
//! den gemeinsamen Mindestkontostand zu ihrem Snapshot-Beginn noch erfüllt sehen).
//!
//! SSI erkennt solche Konflikte, indem es während der Transaktion protokolliert, welche
//! Schlüssel gelesen wurden ([`ReadSet`]), und vor dem Commit prüft, ob eine nebenläufige
//! Transaktion diese Schlüssel in der Zwischenzeit verändert hat ([`SsiValidator`]).
//!
//! ## Relevanz im Gesamtsystem (Ring 0)
//! - **Ring 0 (Kern)**: Reine In-Memory-Konflikterkennung ohne Abhängigkeit von Festplattenstrukturen.
//! - **Phantom-Protection**: Schützt nicht nur Einzelpunkt-Lesezugriffe, sondern auch Bereichsleser
//!   (Range Scans) durch Präfix-Tracking vor Phantom-Einfügungen.
//! - **Fail-Closed Pruning**: Werden historische Commit-Informationen aus Speichermangel
//!   bereinigt (geprunt), schlägt die Validierung älterer Transaktionen deterministisch
//!   mit einem Konfliktfehler fehl (Fail-Closed-Sicherheitsarchitektur).
//! - **Vergröberung (Coarsening, B-16)**: Um Speichergrenzen einzuhalten, ohne ältere
//!   Transaktionen sofort abbrechen zu müssen, werden alte Schlüssel zu gemeinsamen
//!   Präfixen aggregiert (0 % False Negatives, konservative Konflikterkennung).

// FILE-CONTEXT
// ZWECK: In-memory SSI Read-Set Tracking, Write-Skew-Konfliktvalidierung, Fail-Closed Pruning und atomare Commit-Registrierung.
// INVARIANTEN: INV-MVCC-SSI-1: Konfliktauflösung ist rein datengetrieben (Sequenznummernvergleich) und deterministisch.
// HOTSPOTS: 35-220
// NICHT-OFFENSICHTLICH: Pruning unter `committed_writes` Schreib-Lock sichert den atomaren Wasserstand. Fail-closed Protection verweigert Reads mit snapshot_seq < pruned_through.
// SIEHE AUCH: crates/contextra-store/src/txn/seq_log.rs, crates/contextra-store/src/txn/buffer.rs

use super::committed::{CommittedWrites, Hit};
use super::pins::SnapshotRegistry;
use super::seq_log::{SequenceLog, DEFAULT_MAX_PIN_DURATION};
use ahash::AHashMap;
use bytes::Bytes;
use contextra_ports::{Clock, SystemClock};
use contextra_sync::{
    atomic::{AtomicU64, Ordering},
    Arc, RwLock, StdArc, StdRwLock,
};
use contextra_types::error::{ContextraError, Result};
use contextra_types::types::{DocId, TxId};
use std::hash::Hasher;
use std::time::Duration;

/// Standard-Höchstgrenze für im Speicher gehaltene bestätigte Schreib-Schlüssel (1.000.000 Schlüssel).
pub const DEFAULT_MAX_TRACKED_COMMIT_KEYS: usize = 1_000_000;

/// Protokolliert gelesene Einzelschlüssel, Präfixe und deren jeweilige Snapshot-Sequenznummer für SSI.
///
/// ### Speicher- und Risikoanalyse:
/// Der Speicherbedarf pro Transaktion wächst linear $O(R + P)$ mit der Anzahl der gelesenen Schlüssel $R$
/// und Präfixe $P$. Bei massiven Lese-Transaktionen muss die Obergrenze über
/// [`super::buffer::TxBuffer::try_register_read`] überwacht werden, um Speichererschöpfung zu verhindern.
///
/// ### Phantom-Schutz:
/// Normale Einzelschlüssel-Leser registrieren Keys via [`ReadSet::record_read`]. Bereichsscans (Range Scans)
/// müssen [`ReadSet::record_prefix`] aufrufen, um neu eingefügte Phantome zu erkennen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadSet {
    /// Zuordnung von gelesenen Schlüsseln (Bytefolgen) zur zugehörigen Snapshot-Sequenznummer.
    keys: AHashMap<Vec<u8>, u64>,
    /// Zuordnung von Scan-Präfixen zu deren Snapshot-Sequenznummer (Phantom-Schutz).
    prefixes: AHashMap<Vec<u8>, u64>,
    /// Kleinste Snapshot-Sequenznummer aller in diesem Set registrierten Schlüssel und Präfixe.
    min_snapshot_seq: Option<u64>,
}

impl ReadSet {
    /// Erstellt ein neues, leeres [`ReadSet`].
    pub fn new() -> Self {
        Self {
            keys: AHashMap::default(),
            prefixes: AHashMap::default(),
            min_snapshot_seq: None,
        }
    }

    /// Zeichnet einen Lesezugriff auf `key` zu einer bestimmten Snapshot-Sequenznummer `snapshot_seq` auf.
    ///
    /// ### Ablauf:
    /// 1. Maskiere das Tombstone-Bit der Sequenznummer aus.
    /// 2. Falls der Schlüssel in dieser Transaktion bereits gelesen wurde, wird die früheste
    ///    (kleinste) Sequenznummer beibehalten, um strikte Isolationsgrenzen zu garantieren.
    /// 3. Aktualisiere `min_snapshot_seq` mit dem Minimum.
    pub fn record_read(&mut self, key: impl Into<Vec<u8>>, snapshot_seq: u64) {
        let snapshot_seq = snapshot_seq & !contextra_types::types::TOMBSTONE_BIT;
        let k = key.into();
        self.keys
            .entry(k)
            .and_modify(|existing_seq| {
                if snapshot_seq < *existing_seq {
                    *existing_seq = snapshot_seq;
                }
            })
            .or_insert(snapshot_seq);

        self.min_snapshot_seq = Some(
            self.min_snapshot_seq
                .map_or(snapshot_seq, |curr| curr.min(snapshot_seq)),
        );
    }

    /// Zeichnet einen Bereichsscan-Präfix zu `snapshot_seq` auf, um Phantom-Reads zu erkennen.
    ///
    /// Wenn nach diesem Lesezugriff eine andere Transaktion einen neuen Schlüssel committet,
    /// der mit diesem Präfix beginnt, schlägt die spätere SSI-Validierung fehl.
    pub fn record_prefix(&mut self, prefix: impl Into<Vec<u8>>, snapshot_seq: u64) {
        let snapshot_seq = snapshot_seq & !contextra_types::types::TOMBSTONE_BIT;
        let p = prefix.into();
        self.prefixes
            .entry(p)
            .and_modify(|existing_seq| {
                if snapshot_seq < *existing_seq {
                    *existing_seq = snapshot_seq;
                }
            })
            .or_insert(snapshot_seq);

        self.min_snapshot_seq = Some(
            self.min_snapshot_seq
                .map_or(snapshot_seq, |curr| curr.min(snapshot_seq)),
        );
    }

    /// Alias-Funktion für [`ReadSet::record_read`].
    pub fn register_read(&mut self, key: impl Into<Vec<u8>>, snapshot_seq: u64) {
        self.record_read(key, snapshot_seq);
    }

    /// Liefert die registrierte Snapshot-Sequenznummer für einen Schlüssel, falls vorhanden.
    pub fn get(&self, key: &[u8]) -> Option<u64> {
        self.keys.get(key).copied()
    }

    /// Liefert `true`, falls weder Einzelschlüssel noch Präfixe im ReadSet enthalten sind.
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty() && self.prefixes.is_empty()
    }

    /// Liefert die Gesamtzahl aller getrackten Schlüssel und Präfixe.
    pub fn len(&self) -> usize {
        self.keys.len() + self.prefixes.len()
    }

    /// Leert das ReadSet vollständig und setzt die kleinste Sequenznummer zurück.
    pub fn clear(&mut self) {
        self.keys.clear();
        self.prefixes.clear();
        self.min_snapshot_seq = None;
    }

    /// Liefert die kleinste Snapshot-Sequenznummer aller gelesenen Schlüssel und Präfixe.
    pub fn min_snapshot_seq(&self) -> Option<u64> {
        self.min_snapshot_seq
    }

    /// Liefert einen Iterator über alle gelesenen Schlüssel und deren Snapshot-Sequenzen.
    pub fn iter(&self) -> impl Iterator<Item = (&Vec<u8>, &u64)> {
        self.keys.iter()
    }

    /// Liefert einen Iterator über alle Bereichs-Präfixe und deren Snapshot-Sequenzen.
    pub fn prefixes_iter(&self) -> impl Iterator<Item = (&Vec<u8>, &u64)> {
        self.prefixes.iter()
    }

    /// Liefert die interne Schlüssel-Map als Referenz.
    pub fn keys_map(&self) -> &AHashMap<Vec<u8>, u64> {
        &self.keys
    }

    /// Liefert die interne Präfix-Map als Referenz.
    pub fn prefixes_map(&self) -> &AHashMap<Vec<u8>, u64> {
        &self.prefixes
    }
}

/// Schnittstelle (Trait) für die Validierung von Transaktionen unter Serializable Snapshot Isolation (SSI).
///
/// Prüft vor dem Festschreiben (Commit) einer Transaktion, ob nebenläufige Transaktionen
/// Schlüssel oder Präfixe verändert haben, die im [`ReadSet`] dieser Transaktion enthalten sind.
pub trait SsiValidator {
    /// Validiert das [`ReadSet`] der Transaktion `tx_id`.
    ///
    /// ### Fehlerfälle:
    /// Gibt `Err(ContextraError::Conflict(...))` zurück, falls:
    /// - Ein Schlüssel im ReadSet nach dem Lese-Snapshot von einer anderen Transaktion committet wurde (Write-Skew).
    /// - Ein neuer Schlüssel committet wurde, der auf einen gelesenen Bereichsscan-Präfix zutrifft (Phantom-Read).
    /// - Der Snapshot-Wasserstand der Transaktion älter ist als die bereits bereinigte Historie (`pruned_through`).
    ///
    /// ### Nebenläufigkeits-Invariante:
    /// Aufrufer koordinieren Validierung und Commit-Registrierung (z. B. via Commit-Gate-Lock),
    /// um atomare, konfliktfreie Zustandsübergänge sicherzustellen.
    fn validate(&self, tx_id: TxId, read_set: &ReadSet) -> Result<()>;
}

/// Diagnoseinformationen über aktive Snapshots oder Sequenznummern, die das Pruning im Validator blockieren.
///
/// Wird erzeugt, wenn der Speicher für Commit-Schlüssel zu mehr als 80 % gefüllt ist,
/// um im Tracing und Monitoring exakt zu erkennen, welcher langlaufende Leser das Aufräumen blockiert.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PruningBlockerInfo {
    /// Kleinste Sequenznummer, die noch unbereinigt im Register liegt.
    pub min_unpruned_seq: u64,
    /// Aktueller `pruned_through`-Wasserstand.
    pub pruned_through_seq: u64,
    /// Gesamtanzahl der aktuell gehaltenen Commit-Schlüssel.
    pub tracked_commit_keys: usize,
    /// Gesamtanzahl der Sequenz-Buckets.
    pub total_seq_buckets: usize,
    /// Anzahl der bereits vergröberten (coarsened) Buckets.
    pub coarsened_seq_buckets: usize,
    /// Konfigurierte Kapazitätsobergrenze an Schlüsseln.
    pub max_tracked_keys: usize,
    /// Sequenznummer des am längsten aktiven Lese-Snapshots (falls vorhanden).
    pub longest_active_snapshot_seq: Option<u64>,
    /// Dauer, seit der dieser Snapshot aktiv ist.
    pub longest_pin_duration: Option<Duration>,
    /// Gibt an, ob der älteste Pin das konfigurierte Zeitlimit (z. B. 300 s) überschritten hat.
    pub is_pin_expired: bool,
}

/// Referenz-Implementierung von [`SsiValidator`] auf Basis von [`SequenceLog`] und In-Memory-Commit-Tracking.
///
/// Arbeitet vollständig ohne Festplatten-I/O im Arbeitsspeicher und bietet deterministische
/// Konflikterkennung für Transaktionen.
///
/// ### Deterministische Invariante (INV-MVCC-SSI-1):
/// Die Konfliktauflösung basiert rein auf den Sequenznummern der Lese- und Schreiboperationen.
/// Gleiche Eingabereihenfolgen führen stets zu exakt identischen Validierungsergebnissen.
#[derive(Clone)]
pub struct SequenceLogSsiValidator {
    committed_writes: Arc<RwLock<CommittedWrites>>,
    sequence_log: Option<StdArc<RwLock<SequenceLog>>>,
    snapshot_registry: Option<StdArc<SnapshotRegistry>>,
    pruned_through: Arc<AtomicU64>,
    max_tracked_keys: usize,
    max_pin_duration: Duration,
    metrics_sink: Option<StdArc<StdRwLock<StdArc<dyn contextra_ports::MetricsSink>>>>,
    clock: StdArc<dyn Clock>,
}

impl std::fmt::Debug for SequenceLogSsiValidator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SequenceLogSsiValidator")
            .field("committed_writes", &self.committed_writes)
            .field("sequence_log", &self.sequence_log)
            .field("snapshot_registry", &self.snapshot_registry)
            .field("pruned_through", &self.pruned_through)
            .field("max_tracked_keys", &self.max_tracked_keys)
            .field("max_pin_duration", &self.max_pin_duration)
            .field("has_metrics_sink", &self.metrics_sink.is_some())
            .finish()
    }
}

impl Default for SequenceLogSsiValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl SequenceLogSsiValidator {
    /// Erstellt einen neuen [`SequenceLogSsiValidator`] mit Standard-Obergrenze (1.000.000 Schlüssel)
    /// und Standard-[`SystemClock`].
    pub fn new() -> Self {
        Self::new_with_bounds(DEFAULT_MAX_TRACKED_COMMIT_KEYS)
    }

    /// Erstellt einen neuen Validator mit benutzerdefinierter Kapazitätsgrenze für Schlüssel.
    pub fn new_with_bounds(max_tracked_keys: usize) -> Self {
        Self::new_with_clock_and_bounds(StdArc::new(SystemClock::new()), max_tracked_keys)
    }

    /// Erstellt einen neuen Validator mit benutzerdefiniertem [`Clock`]-Port und Kapazitätsgrenze.
    pub fn new_with_clock_and_bounds(clock: StdArc<dyn Clock>, max_tracked_keys: usize) -> Self {
        Self {
            committed_writes: Arc::new(RwLock::new(CommittedWrites::default())),
            sequence_log: None,
            snapshot_registry: None,
            pruned_through: Arc::new(AtomicU64::new(0)),
            max_tracked_keys,
            max_pin_duration: DEFAULT_MAX_PIN_DURATION,
            metrics_sink: None,
            clock,
        }
    }

    /// Erstellt einen neuen Validator mit einer Zeitstempel-Closure (State-Passing per `Fn() -> u64`) und Kapazitätsgrenze.
    pub fn new_with_time_fn_and_bounds<F>(time_fn: F, max_tracked_keys: usize) -> Self
    where
        F: Fn() -> u64 + Send + Sync + 'static,
    {
        struct ClosureClock<F>(F);
        impl<F: Fn() -> u64 + Send + Sync + 'static> Clock for ClosureClock<F> {
            fn now_unix_nanos(&self) -> u64 {
                (self.0)()
            }
            fn monotonic_nanos(&self) -> u64 {
                (self.0)()
            }
        }
        Self::new_with_clock_and_bounds(StdArc::new(ClosureClock(time_fn)), max_tracked_keys)
    }

    /// Bindet eine benutzerdefinierte Implementierung des [`Clock`]-Ports an den Validator.
    pub fn with_clock(mut self, clock: StdArc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// Bindet eine Zeitstempel-Closure (State-Passing per `Fn() -> u64`) an den Validator.
    pub fn with_time_fn<F>(self, time_fn: F) -> Self
    where
        F: Fn() -> u64 + Send + Sync + 'static,
    {
        struct ClosureClock<F>(F);
        impl<F: Fn() -> u64 + Send + Sync + 'static> Clock for ClosureClock<F> {
            fn now_unix_nanos(&self) -> u64 {
                (self.0)()
            }
            fn monotonic_nanos(&self) -> u64 {
                (self.0)()
            }
        }
        self.with_clock(StdArc::new(ClosureClock(time_fn)))
    }

    /// Ersetzt die aktive [`Clock`]-Instanz.
    pub fn set_clock(&mut self, clock: StdArc<dyn Clock>) {
        self.clock = clock;
    }

    /// Liefert eine Referenz auf den aktiven [`Clock`]-Port.
    pub fn clock(&self) -> &StdArc<dyn Clock> {
        &self.clock
    }

    /// Erstellt einen Validator, der an ein bestehendes [`SequenceLog`] angebunden ist.
    pub fn with_sequence_log(seq_log: StdArc<RwLock<SequenceLog>>) -> Self {
        Self {
            committed_writes: Arc::new(RwLock::new(CommittedWrites::default())),
            sequence_log: Some(seq_log),
            snapshot_registry: None,
            pruned_through: Arc::new(AtomicU64::new(0)),
            max_tracked_keys: DEFAULT_MAX_TRACKED_COMMIT_KEYS,
            max_pin_duration: DEFAULT_MAX_PIN_DURATION,
            metrics_sink: None,
            clock: StdArc::new(SystemClock::new()),
        }
    }

    /// Verknüpft eine [`SnapshotRegistry`] zur Überwachung aktiver Snapshot-Pins.
    pub fn with_snapshot_registry(mut self, registry: StdArc<SnapshotRegistry>) -> Self {
        self.snapshot_registry = Some(registry);
        self
    }

    /// Setzt die verknüpfte [`SnapshotRegistry`].
    pub fn set_snapshot_registry(&mut self, registry: StdArc<SnapshotRegistry>) {
        self.snapshot_registry = Some(registry);
    }

    /// Bindet einen Metrik-Empfänger ([`contextra_ports::MetricsSink`]) für Monitoring an.
    pub fn with_metrics_sink(
        mut self,
        sink: StdArc<StdRwLock<StdArc<dyn contextra_ports::MetricsSink>>>,
    ) -> Self {
        self.metrics_sink = Some(sink);
        self
    }

    /// Aktualisiert den Metrik-Empfänger.
    pub fn set_metrics_sink(
        &mut self,
        sink: StdArc<StdRwLock<StdArc<dyn contextra_ports::MetricsSink>>>,
    ) {
        self.metrics_sink = Some(sink);
    }

    /// Konfiguriert die maximale Pin-Dauer für Diagnosealarme.
    pub fn with_max_pin_duration(mut self, duration: Duration) -> Self {
        self.max_pin_duration = duration;
        self
    }

    /// Bereinigt (prunt) bestätigte Schreib-Einträge mit `commit_seq <= bound_seq`.
    ///
    /// Aktualisiert den atomaren `pruned_through`-Wasserstand.
    ///
    /// ### Fail-Closed-Sicherheit & Sentinel-Schutz:
    /// Sobald ein Stand `bound_seq` bereinigt wurde, schlägt jede Transaktion, die einen Snapshot
    /// mit `snapshot_seq < bound_seq` nutzt, sofort fehl, um unerkannte Write-Skews zu verhindern.
    ///
    /// Sentinel-Werte (`u64::MAX`), Sequenzen mit gesetztem Tombstone-Bit oder Werte
    /// `>= i64::MAX as u64` sind als Prune-Bound unzulässig und werden ignoriert (liefern 0),
    /// um eine unbeabsichtigte Vorzeit-Invalidierung aller Transaktionen zu verhindern.
    pub fn prune_through(&self, bound_seq: u64) -> usize {
        if bound_seq == u64::MAX
            || (bound_seq & contextra_types::types::TOMBSTONE_BIT) != 0
            || bound_seq >= (i64::MAX as u64)
        {
            return 0;
        }
        let mut writes = self.committed_writes.write();
        let removed = writes.prune_through(bound_seq);
        self.pruned_through.fetch_max(bound_seq, Ordering::SeqCst);
        removed
    }

    /// Bereinigt bestätigte Schreib-Einträge bis zu einem optionalen Grenzwert mit expliziter Fehlerbehandlung.
    ///
    /// ### Fehlerfälle:
    /// Liefert `Err(ContextraError::InvalidState(...))`, wenn der Sentinel-Wert `u64::MAX`
    /// oder das `TOMBSTONE_BIT` gesetzt ist. `None` führt kein Pruning aus und liefert `Ok(0)`.
    pub fn prune_through_checked(&self, bound: Option<u64>) -> Result<usize> {
        match bound {
            None => Ok(0),
            Some(seq) => {
                if seq == u64::MAX {
                    return Err(ContextraError::InvalidInput(format!(
                        "Invalid sequence number {seq} for prune_through: sentinel MAX not allowed"
                    )));
                }
                if (seq & contextra_types::types::TOMBSTONE_BIT) != 0 {
                    return Err(ContextraError::InvalidInput(format!(
                        "Invalid sequence number {seq} for prune_through: TOMBSTONE_BIT must not be set"
                    )));
                }
                if seq >= (i64::MAX as u64) {
                    return Err(ContextraError::InvalidInput(format!(
                        "Invalid sequence number {seq} for prune_through: sequence exceeds maximum allowable range"
                    )));
                }
                Ok(self.prune_through(seq))
            }
        }
    }

    /// Entfernt alle Commit-Registrierungen mit `commit_seq >= first_seq` (Recovery).
    pub fn forget_from(&self, first_seq: u64) -> usize {
        self.forget_range(first_seq, u64::MAX & !contextra_types::types::TOMBSTONE_BIT)
    }

    /// Entfernt nur die Registrierungen mit `first <= commit_seq <= last`.
    ///
    /// Ältere Commits derselben Schlüssel bleiben wirksam. O(R · log K).
    pub fn forget_range(&self, first: u64, last: u64) -> usize {
        let first = first & !contextra_types::types::TOMBSTONE_BIT;
        let last = last & !contextra_types::types::TOMBSTONE_BIT;
        self.committed_writes.write().forget_range(first, last)
    }

    /// Validiert `read_set` und registriert `writes` atomar unter **einem** Write-Lock.
    ///
    /// Die Registrierung ist vorläufig: ohne [`Registration::confirm`] nimmt das
    /// Droppen sie zurück (auch beim Unwinding oder Abbruch des Aufrufers).
    ///
    /// # Fehler
    /// [`ContextraError::Conflict`] wie [`SsiValidator::validate`]; dann wird nichts registriert.
    pub fn validate_and_register(
        &self,
        tx_id: TxId,
        read_set: &ReadSet,
        writes: impl IntoIterator<Item = (Bytes, u64)>,
    ) -> Result<Registration> {
        let mut committed = self.committed_writes.write();
        self.validate_internal(&committed, tx_id, read_set)?;
        let mut range: Option<(u64, u64)> = None;
        for (key, seq) in writes {
            let seq = seq & !contextra_types::types::TOMBSTONE_BIT;
            range = Some(range.map_or((seq, seq), |(lo, hi)| (lo.min(seq), hi.max(seq))));
            committed.insert(key, seq);
        }
        let coarsen_target = if let Some((lo, _)) = range {
            self.check_and_coarsen_if_needed_before(&mut committed, Some(lo));
            let threshold = (self.max_tracked_keys * 80) / 100;
            if committed.len() >= threshold {
                Some((self.max_tracked_keys * 60) / 100)
            } else {
                None
            }
        } else {
            None
        };
        Ok(Registration {
            committed_writes: Arc::clone(&self.committed_writes),
            range,
            coarsen_target,
        })
    }

    /// Liefert den aktuellen `pruned_through`-Wasserstand.
    pub fn pruned_through(&self) -> u64 {
        self.pruned_through.load(Ordering::SeqCst)
    }

    /// Liefert die Anzahl aktuell gehaltener Commit-Schlüssel.
    pub fn tracked_commit_keys(&self) -> usize {
        self.committed_writes.read().len()
    }

    /// Liefert die konfigurierte Obergrenze für Schlüssel.
    pub fn max_tracked_keys(&self) -> usize {
        self.max_tracked_keys
    }

    /// Checks register capacity utilization and triggers coarsening or diagnostic warnings if threshold is reached.
    fn check_and_coarsen_if_needed(&self, writes: &mut CommittedWrites) {
        self.check_and_coarsen_if_needed_before(writes, None);
    }

    fn check_and_coarsen_if_needed_before(
        &self,
        writes: &mut CommittedWrites,
        before_seq: Option<u64>,
    ) {
        let threshold = (self.max_tracked_keys * 80) / 100;
        let initial_len = writes.len();
        let reached_threshold = initial_len >= threshold;

        if reached_threshold {
            writes.coarsen_to_before((self.max_tracked_keys * 60) / 100, before_seq);
        }

        let mut now_nanos_cache: Option<u64> = None;
        let mut get_now = || *now_nanos_cache.get_or_insert_with(|| self.clock.monotonic_nanos());

        if let Some(ref sink_lock) = self.metrics_sink {
            let sink = sink_lock.read().clone();
            let ratio = initial_len as f64 / self.max_tracked_keys.max(1) as f64;
            sink.record_gauge("mvcc_ssi_commit_register_utilization_ratio", ratio, &[]);

            if reached_threshold {
                let now_nanos = get_now();
                if let Some(ref blocker) = self.diagnose_pruning_blocker_internal(writes, now_nanos)
                {
                    sink.record_gauge(
                        "mvcc_ssi_coarsened_buckets_total",
                        blocker.coarsened_seq_buckets as f64,
                        &[],
                    );
                    if let Some(dur) = blocker.longest_pin_duration {
                        sink.record_gauge(
                            "mvcc_ssi_longest_pin_duration_seconds",
                            dur.as_secs_f64(),
                            &[],
                        );
                    }
                }
            }
        }

        if writes.len() >= threshold {
            let now_nanos = get_now();
            if let Some(blocker) = self.diagnose_pruning_blocker_internal(writes, now_nanos) {
                tracing::warn!(
                    min_unpruned_seq = blocker.min_unpruned_seq,
                    pruned_through_seq = blocker.pruned_through_seq,
                    tracked_commit_keys = blocker.tracked_commit_keys,
                    total_seq_buckets = blocker.total_seq_buckets,
                    coarsened_seq_buckets = blocker.coarsened_seq_buckets,
                    max_tracked_keys = blocker.max_tracked_keys,
                    longest_active_snapshot_seq = ?blocker.longest_active_snapshot_seq,
                    longest_pin_duration = ?blocker.longest_pin_duration,
                    is_pin_expired = blocker.is_pin_expired,
                    "SequenceLogSsiValidator capacity utilization reached threshold (>= 80%). Coarsening active. Pruning may be blocked by active snapshot or unpruned sequence."
                );
            }
        }
    }

    /// Diagnostiziert, welcher unbereinigte Stand oder aktiver Snapshot das Pruning im Validator blockiert.
    pub fn diagnose_pruning_blocker(&self) -> Option<PruningBlockerInfo> {
        self.diagnose_pruning_blocker_at(self.clock.monotonic_nanos())
    }

    /// Diagnostiziert Blockaden bezüglich eines expliziten Zeitstempels `now_nanos`.
    pub fn diagnose_pruning_blocker_at(&self, now_nanos: u64) -> Option<PruningBlockerInfo> {
        let writes = self.committed_writes.read();
        self.diagnose_pruning_blocker_internal(&writes, now_nanos)
    }

    fn diagnose_pruning_blocker_internal(
        &self,
        writes: &CommittedWrites,
        now_nanos: u64,
    ) -> Option<PruningBlockerInfo> {
        let min_unpruned_seq = writes.oldest_seq()?;
        let (total_seq_buckets, coarsened_seq_buckets) = writes.bucket_counts();

        let longest_pin = self
            .snapshot_registry
            .as_ref()
            .and_then(|reg| reg.longest_active_pin_at(now_nanos));

        let longest_active_snapshot_seq = longest_pin.map(|(seq, _)| seq);
        let longest_pin_duration = longest_pin.map(|(_, dur)| dur);
        let is_pin_expired = longest_pin.is_some_and(|(_, dur)| dur > self.max_pin_duration);

        Some(PruningBlockerInfo {
            min_unpruned_seq,
            pruned_through_seq: self.pruned_through(),
            tracked_commit_keys: writes.len(),
            total_seq_buckets,
            coarsened_seq_buckets,
            max_tracked_keys: self.max_tracked_keys,
            longest_active_snapshot_seq,
            longest_pin_duration,
            is_pin_expired,
        })
    }

    /// Zeichnet einen committeten Schlüssel zu einer Sequenznummer auf.
    ///
    /// ### Ablauf:
    /// 1. Tombstone-Bit der Commit-Sequenznummer ausmaskieren.
    /// 2. Schlüssel im Schreibregister unter Mutex eintragen.
    /// 3. Kapazitätsprüfung durchführen: Liegt der Füllstand über 80 %, werden ältere Buckets
    ///    automatisch zu Präfixen vergröbert (Coarsening).
    pub fn record_commit_key(&self, key: &[u8], commit_seq: u64) {
        let commit_seq = commit_seq & !contextra_types::types::TOMBSTONE_BIT;
        let mut writes = self.committed_writes.write();
        writes.insert(Bytes::copy_from_slice(key), commit_seq);
        self.check_and_coarsen_if_needed(&mut writes);
    }

    /// Zeichnet eine Menge committeter Schlüssel stapelweise (Batch) zu einer Commit-Sequenznummer auf.
    pub fn record_commit_keys<'a>(
        &self,
        keys: impl IntoIterator<Item = &'a [u8]>,
        commit_seq: u64,
    ) {
        let commit_seq = commit_seq & !contextra_types::types::TOMBSTONE_BIT;
        let mut writes = self.committed_writes.write();
        for key in keys {
            writes.insert(Bytes::copy_from_slice(key), commit_seq);
        }
        self.check_and_coarsen_if_needed(&mut writes);
    }

    /// Zeichnet einen Stapel committeter Schlüssel mit individuellen Commit-Sequenzen auf.
    ///
    /// Das Tombstone-Bit wird pro Schlüssel maskiert. Damit wird die SSI-Registrierung
    /// fuer einen Batch in einem einzigen Schreibzugriff durchgefuehrt.
    pub fn record_commit_keys_with_seq<'a>(&self, keys: impl IntoIterator<Item = (&'a [u8], u64)>) {
        let mut writes = self.committed_writes.write();
        for (key, commit_seq) in keys {
            writes.insert(
                Bytes::copy_from_slice(key),
                commit_seq & !contextra_types::types::TOMBSTONE_BIT,
            );
        }
        self.check_and_coarsen_if_needed(&mut writes);
    }

    /// Validates point reads against committed write keys and coarsened prefix buckets.
    fn validate_point_reads(
        &self,
        committed_writes: &CommittedWrites,
        tx_id: TxId,
        entries: &[(&Vec<u8>, &u64)],
        pruned_through: u64,
    ) -> Result<()> {
        for &(key, &snapshot_seq) in entries {
            if snapshot_seq < pruned_through {
                return Err(ContextraError::Conflict(format!(
                    "Serializable isolation violation for TxId({}): snapshot too old (snapshot_seq {} < pruned_through {}) for key '{:?}'",
                    tx_id.inner(),
                    snapshot_seq,
                    pruned_through,
                    String::from_utf8_lossy(key)
                )));
            }

            if let Some(hit) = committed_writes.point_conflict(key, snapshot_seq) {
                return Err(conflict(tx_id, "key", key, snapshot_seq, &hit));
            }

            self.validate_sequence_log_for_key(tx_id, key, snapshot_seq)?;
        }
        Ok(())
    }

    /// Validates `SequenceLog` entries for a point read key.
    fn validate_sequence_log_for_key(
        &self,
        tx_id: TxId,
        key: &[u8],
        snapshot_seq: u64,
    ) -> Result<()> {
        if let Some(ref seq_log_lock) = self.sequence_log {
            let seq_log = seq_log_lock.read();
            let doc_id = derive_doc_id_for_key(key);

            let changes = seq_log.changes_since(snapshot_seq);
            for change in changes {
                if change.doc_id() == doc_id && change.seq() > snapshot_seq {
                    return Err(ContextraError::Conflict(format!(
                        "Serializable isolation violation for TxId({}): doc_id {} modified at seq {} > snapshot_seq {}",
                        tx_id.inner(),
                        doc_id,
                        change.seq(),
                        snapshot_seq
                    )));
                }
            }
        }
        Ok(())
    }

    /// Validates range scan prefix reads against committed writes and coarsened prefix buckets for phantom protection.
    fn validate_range_reads(
        &self,
        committed_writes: &CommittedWrites,
        tx_id: TxId,
        prefixes: &[(&Vec<u8>, &u64)],
        pruned_through: u64,
    ) -> Result<()> {
        for &(prefix, &snapshot_seq) in prefixes {
            if snapshot_seq < pruned_through {
                return Err(ContextraError::Conflict(format!(
                    "Serializable isolation violation for TxId({}): snapshot too old (snapshot_seq {} < pruned_through {}) for range prefix '{:?}'",
                    tx_id.inner(),
                    snapshot_seq,
                    pruned_through,
                    String::from_utf8_lossy(prefix)
                )));
            }

            if let Some(hit) = committed_writes.range_conflict(prefix, snapshot_seq) {
                return Err(conflict(tx_id, "range prefix", prefix, snapshot_seq, &hit));
            }
        }
        Ok(())
    }

    /// Validates `read_set` against `committed_writes` map and `sequence_log`.
    fn validate_internal(
        &self,
        committed_writes: &CommittedWrites,
        tx_id: TxId,
        read_set: &ReadSet,
    ) -> Result<()> {
        if read_set.is_empty() {
            return Ok(());
        }

        if committed_writes.len() >= self.max_tracked_keys {
            return Err(ContextraError::Conflict(format!(
                "Serializable isolation validation failed for TxId({}): commit key capacity limit reached ({} >= {})",
                tx_id.inner(),
                committed_writes.len(),
                self.max_tracked_keys
            )));
        }

        let pruned_through = self.pruned_through.load(Ordering::SeqCst);

        let mut entries: Vec<(&Vec<u8>, &u64)> = read_set.iter().collect();
        entries.sort_unstable_by(|(k1, _), (k2, _)| k1.cmp(k2));

        self.validate_point_reads(committed_writes, tx_id, &entries, pruned_through)?;

        let mut prefixes: Vec<(&Vec<u8>, &u64)> = read_set.prefixes_iter().collect();
        prefixes.sort_unstable_by(|(p1, _), (p2, _)| p1.cmp(p2));

        self.validate_range_reads(committed_writes, tx_id, &prefixes, pruned_through)?;

        Ok(())
    }

    /// Atomically validates `read_set` and records `write_keys` at `commit_seq` under a single write lock.
    /// Führt die Validierung und das Eintragen der Commit-Schlüssel atomar unter demselben Schreib-Lock aus.
    ///
    /// Verhindert Race Conditions zwischen der Validierung eines ReadSets und dem Hinzufügen
    /// neuer Commits durch parallele Worker.
    ///
    /// ### Ablauf:
    /// 1. Schreib-Sperre auf `committed_writes` anfordern.
    /// 2. `pruned_through`-Wasserstand abfragen.
    /// 3. Validierung gegen committed writes und range reads durchführen.
    /// 4. Bei Erfolg: Alle Schlüssel mit `commit_seq` eintragen und Kapazität prüfen.
    /// 5. Bei Konflikt: Sofortigen Abbruch mit `Err(ContextraError::Conflict)` zurückgeben.
    #[deprecated(note = "validate_and_register nutzen: Rücknahme bei Abbruch inklusive")]
    pub fn validate_and_record<'a>(
        &self,
        tx_id: TxId,
        read_set: &ReadSet,
        write_keys: impl IntoIterator<Item = &'a [u8]>,
        commit_seq: u64,
    ) -> Result<()> {
        let commit_seq = commit_seq & !contextra_types::types::TOMBSTONE_BIT;
        let mut writes = self.committed_writes.write();
        self.validate_internal(&writes, tx_id, read_set)?;

        for key in write_keys {
            writes.insert(Bytes::copy_from_slice(key), commit_seq);
        }
        self.check_and_coarsen_if_needed(&mut writes);

        Ok(())
    }
}

impl SsiValidator for SequenceLogSsiValidator {
    fn validate(&self, tx_id: TxId, read_set: &ReadSet) -> Result<()> {
        let committed_writes = self.committed_writes.read();
        self.validate_internal(&committed_writes, tx_id, read_set)
    }
}

fn conflict(
    tx_id: TxId,
    what: &str,
    read: &[u8],
    snapshot_seq: u64,
    hit: &Hit<'_>,
) -> ContextraError {
    let kind = if hit.coarse {
        "coarsened commit prefix"
    } else {
        "commit key"
    };
    ContextraError::Conflict(format!(
        "Serializable isolation violation for TxId({}): {what} '{}' overlaps {kind} '{}' at commit_seq {} > snapshot_seq {snapshot_seq}",
        tx_id.inner(),
        String::from_utf8_lossy(read),
        String::from_utf8_lossy(hit.matched),
        hit.commit_seq,
    ))
}

/// Vorläufige Commit-Registrierung aus [`SequenceLogSsiValidator::validate_and_register`].
///
/// `Drop` ohne [`Registration::confirm`] nimmt sie per `forget_range` zurück.
#[must_use = "ohne confirm() wird die Registrierung sofort zurückgenommen"]
#[derive(Debug)]
pub struct Registration {
    committed_writes: Arc<RwLock<CommittedWrites>>,
    range: Option<(u64, u64)>,
    coarsen_target: Option<usize>,
}

impl Registration {
    /// Macht die Registrierung endgültig.
    pub fn confirm(mut self) {
        self.range = None;
        if let Some(target) = self.coarsen_target.take() {
            self.committed_writes.write().coarsen_to(target);
        }
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        if let Some((first, last)) = self.range.take() {
            self.committed_writes.write().forget_range(first, last);
        }
    }
}

// Leitet eine DocId deterministisch aus einem Schlüssel-Byte-Array ab.
// Falls der Schlüssel valider UTF-8-Text ist, wird DocId::from_key verwendet, andernfalls AHasher.
fn derive_doc_id_for_key(key: &[u8]) -> DocId {
    if let Ok(s) = std::str::from_utf8(key) {
        if let Ok(doc_id) = DocId::from_key(s) {
            return doc_id;
        }
    }
    let mut hasher = ahash::AHasher::default();
    hasher.write(key);
    DocId::from(hasher.finish())
}

#[cfg(all(test, not(contextra_loom)))]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    // Prüft Grundoperationen des ReadSets (Einfügen, Minimum-Tracking und Überschreiben älterer Snapshots).
    #[test]
    fn test_read_set_basic() {
        let mut rs = ReadSet::new();
        assert!(rs.is_empty());
        assert_eq!(rs.len(), 0);
        assert_eq!(rs.min_snapshot_seq(), None);

        rs.record_read(b"key1".to_vec(), 10);
        rs.record_read(b"key2".to_vec(), 15);

        assert!(!rs.is_empty());
        assert_eq!(rs.len(), 2);
        assert_eq!(rs.get(b"key1"), Some(10));
        assert_eq!(rs.get(b"key2"), Some(15));
        assert_eq!(rs.get(b"key3"), None);
        assert_eq!(rs.min_snapshot_seq(), Some(10));

        // Lower snapshot sequence replaces higher
        rs.record_read(b"key1".to_vec(), 5);
        assert_eq!(rs.get(b"key1"), Some(5));
        assert_eq!(rs.min_snapshot_seq(), Some(5));

        // Higher snapshot sequence ignored for key1, min remains 5
        rs.record_read(b"key1".to_vec(), 20);
        assert_eq!(rs.get(b"key1"), Some(5));
        assert_eq!(rs.min_snapshot_seq(), Some(5));

        rs.clear();
        assert!(rs.is_empty());
        assert_eq!(rs.min_snapshot_seq(), None);
    }

    // Prüft, dass ein Commit zur gleichen Sequenznummer wie der Snapshot keinen Konflikt auslöst.
    #[test]
    fn test_validator_no_conflict() {
        let validator = SequenceLogSsiValidator::new();
        let tx = TxId::new(1);

        let mut rs = ReadSet::new();
        rs.record_read(b"key1".to_vec(), 10);

        // Record a commit for key1 at seq 10 (equal to snapshot_seq)
        validator.record_commit_key(b"key1", 10);

        assert!(validator.validate(tx, &rs).is_ok());
    }

    // Prüft, dass eine Schreiboperation mit commit_seq > snapshot_seq zuverlässig als Konflikt erkannt wird.
    #[test]
    fn test_validator_conflict_detected() {
        let validator = SequenceLogSsiValidator::new();
        let tx = TxId::new(2);

        let mut rs = ReadSet::new();
        rs.record_read(b"key1".to_vec(), 10);

        // Record a commit for key1 at seq 11 (> snapshot_seq 10)
        validator.record_commit_key(b"key1", 11);

        let res = validator.validate(tx, &rs);
        assert!(res.is_err());
        assert!(matches!(res, Err(ContextraError::Conflict(_))));
    }

    // Prüft die Erkennung von Konflikten bei Batch-Registrierung mehrerer Schlüssel.
    #[test]
    fn test_validator_batch_commit_keys() {
        let validator = SequenceLogSsiValidator::new();
        let tx = TxId::new(5);

        let mut rs = ReadSet::new();
        rs.record_read(b"key_a".to_vec(), 10);
        rs.record_read(b"key_b".to_vec(), 10);

        let keys = vec![b"key_a".as_slice(), b"key_b".as_slice()];
        validator.record_commit_keys(keys, 15);

        let res = validator.validate(tx, &rs);
        assert!(res.is_err());
        assert!(matches!(res, Err(ContextraError::Conflict(_))));
    }

    // Prüft das Zusammenspiel des Validators mit einem SequenceLog für Dokumentänderungen.
    #[test]
    fn test_validator_with_sequence_log() {
        let seq_log = Arc::new(RwLock::new(SequenceLog::new()));
        let validator = SequenceLogSsiValidator::with_sequence_log(seq_log.clone());
        let tx = TxId::new(3);

        let doc_key = "doc_alpha";
        let doc_id = DocId::from_key(doc_key).expect("valid doc_id"); // #[cfg(test)]

        let mut rs = ReadSet::new();
        rs.record_read(doc_key.as_bytes(), 5);

        // No changes in sequence log -> OK
        assert!(validator.validate(tx, &rs).is_ok());

        // Record insert in sequence log at seq 8 (> snapshot_seq 5)
        seq_log.write().record_insert(doc_id, 8);

        let res = validator.validate(tx, &rs);
        assert!(res.is_err());
        assert!(matches!(res, Err(ContextraError::Conflict(_))));
    }

    fn visits(v: &SequenceLogSsiValidator) -> usize {
        v.committed_writes
            .read()
            .visits
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    fn reads(key: &[u8], snapshot: u64) -> ReadSet {
        let mut rs = ReadSet::new();
        rs.record_read(key.to_vec(), snapshot);
        rs
    }

    // WP-M0 / M-1: Ohne Leser ist `min_active_seqno` der Sentinel; nur `min_for_compaction` prunt.
    #[test]
    fn m1_prune_bound_must_come_from_min_for_compaction() {
        let registry = SnapshotRegistry::new();
        let validator = SequenceLogSsiValidator::new();
        validator.record_commit_key(b"k", 5);
        assert_eq!(validator.prune_through(registry.min_active_seqno()), 0);
        assert_eq!(validator.tracked_commit_keys(), 1);
        assert_eq!(validator.prune_through(registry.min_for_compaction(7)), 1);
        assert_eq!(validator.pruned_through(), 7);
    }

    // WP-M0 / M-2: Merge + forget_from darf den älteren Commit nicht verlieren.
    #[test]
    fn m2_forget_after_merge_keeps_older_conflict() {
        let validator = SequenceLogSsiValidator::new();
        validator.record_commit_key(b"older", 5);
        validator.record_commit_key(b"newer", 10);
        {
            let mut writes = validator.committed_writes.write();
            writes.coarsen_oldest_exact();
            writes.coarsen_oldest_exact();
            writes.merge_oldest_coarse();
        }
        validator.forget_from(10);
        assert!(validator
            .validate(TxId::new(1), &reads(b"older", 3))
            .is_err());
    }

    // INV-MVCC-SSI-1: Eine später registrierte kleinere Sequenz verdrängt die größere nicht.
    #[test]
    fn out_of_order_record_keeps_newest_commit_seq() {
        let validator = SequenceLogSsiValidator::new();
        validator.record_commit_key(b"k", 12);
        validator.record_commit_key(b"k", 7);
        assert!(validator.validate(TxId::new(1), &reads(b"k", 10)).is_err());
    }

    // M-3: Ein Insert in einen vergröberten Bucket darf nach dem Prune nichts zurücklassen.
    #[test]
    fn m3_insert_into_coarsened_bucket_is_pruned_with_it() {
        let validator = SequenceLogSsiValidator::new();
        validator.record_commit_key(b"a", 5);
        validator.committed_writes.write().coarsen_oldest_exact();
        validator.record_commit_key(b"b", 5);
        assert!(validator.validate(TxId::new(1), &reads(b"b", 4)).is_err());
        validator.prune_through(5);
        assert_eq!(validator.tracked_commit_keys(), 0);
    }

    // WP-M0 / M-4: Rücknahme des letzten Commits ohne Historien-Scan.
    #[test]
    fn m4_forget_does_not_scan_history() {
        let validator = SequenceLogSsiValidator::new();
        validator.record_commit_key(b"hot", 1);
        for seq in 2..=1001u64 {
            validator.record_commit_key(&seq.to_be_bytes(), seq);
        }
        validator.record_commit_key(b"hot", 1002);
        let before = visits(&validator);
        validator.forget_from(1002);
        assert!(visits(&validator) - before <= 4);
    }

    // WP-M0 / M-5: Punkt-Validierung unabhängig von der Historienlänge.
    #[test]
    fn m5_point_validation_does_not_scan_history() {
        let validator = SequenceLogSsiValidator::new();
        for seq in 1..=1000u64 {
            validator.record_commit_key(&seq.to_be_bytes(), seq);
        }
        let before = visits(&validator);
        assert!(validator
            .validate(TxId::new(1), &reads(b"absent", 0))
            .is_ok());
        assert!(visits(&validator) - before <= 4);
    }

    // WP-M0 / M-7: Volle Kapazität darf disjunkte Transaktionen nicht dauerhaft abweisen.
    #[test]
    #[allow(deprecated)]
    fn m7_full_register_does_not_reject_disjoint_transactions() {
        let validator = SequenceLogSsiValidator::new_with_bounds(8);
        for seq in 1..=32u64 {
            validator
                .validate_and_record(
                    TxId::new(seq),
                    &ReadSet::new(),
                    [seq.to_be_bytes().as_slice()],
                    seq,
                )
                .unwrap();
        }
        assert!(validator.tracked_commit_keys() <= 8);
        assert!(validator
            .validate(TxId::new(99), &reads(b"zzz", 32))
            .is_ok());
    }

    // E3: Überschreiben, dann Forget – der ältere Commit bleibt wirksam.
    #[test]
    fn forget_range_keeps_older_commit_of_same_key() {
        let validator = SequenceLogSsiValidator::new();
        validator.record_commit_key(b"k", 7);
        validator.record_commit_key(b"k", 12);
        assert_eq!(validator.forget_range(12, 12), 1);
        assert!(validator.validate(TxId::new(1), &reads(b"k", 6)).is_err());
        assert!(validator.validate(TxId::new(1), &reads(b"k", 7)).is_ok());
        assert_eq!(validator.forget_range(9, 8), 0);
    }

    // Unwinding ohne confirm() nimmt die Registrierung zurück, confirm() behält sie.
    #[test]
    fn registration_rolls_back_on_panic_and_persists_on_confirm() {
        let validator = SequenceLogSsiValidator::new();
        let write = |seq| [(Bytes::from_static(b"k"), seq)];
        let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _registration = validator
                .validate_and_register(TxId::new(1), &ReadSet::new(), write(5))
                .unwrap();
            panic!("Abbruch vor confirm");
        }));
        assert!(unwound.is_err());
        assert_eq!(validator.tracked_commit_keys(), 0);

        validator
            .validate_and_register(TxId::new(2), &ReadSet::new(), write(6))
            .unwrap()
            .confirm();
        assert!(validator.validate(TxId::new(3), &reads(b"k", 5)).is_err());
        assert!(validator
            .validate_and_register(TxId::new(3), &reads(b"k", 5), write(7))
            .is_err());
        assert_eq!(validator.tracked_commit_keys(), 1);
    }
}
