//! # RAII-Guards für Snapshot-Pinning und Transaktions-Sicherheit
//!
//! Dieses Modul implementiert RAII-Guards (Resource Acquisition Is Initialization), die sicherstellen,
//! dass Transaktionen entweder explizit committet werden oder andernfalls ein sicheres Rollback auslösen.
//!
//! ## Ring & Rolle
//! Gehört zu **Ring 1 (Persistenz)**. Bildet die Brücke zwischen laufenden Transaktionen der Anwendungslogik
//! (z. B. Agenten-Workflows in Ring 2/3) und der Persistenzebene ([`contextra_ports::StorageEngine`]).
//!
//! ## Hauptkomponenten
//! - [`PinGuard`]: Schützt gepinnte MVCC-Sequenznummern vor versehentlichem Löschen durch den LSM-Compactor.
//! - [`CheckpointGuard`]: Kapselt Transaktionen eines Agenten-Schritts. Erzwingt explizites `commit()` oder `rollback()`.
//!
//! ## Invariante: Fail-Closed und Non-Blocking Drop (ADR-011, ADR-053)
//! Wenn ein Guard panickt oder vorzeitig fallen gelassen (`drop`) wird, darf der synchrone Drop-Handler
//! keine blockierenden Disk-I/O- oder Netzwerk-Operationen im Tokio-Worker-Thread ausführen.
//! Stattdessen wird der betroffene Zustand synchron in der [`InstanceOrphanRegistry`] vorgemerkt,
//! sodass spätere Recovery-Durchläufe die Ressourcen gefahrlos freigeben können.

use crate::meta::StateCheckpoint;
use crate::orphan::{clock_timestamp_ms, InstanceOrphanRegistry, PinnedSeqNoOrphan};
use contextra_ports::SystemClock;
use contextra_types::{ContextraError, Result, TxId};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

// ANCHOR[contextra-checkpoint:GRD-001]
/// RAII-Guard für gepinnte Checkpoint-Sequenznummern (gemäß ADR-015).
///
/// # Zweck
/// Garantiert, dass eine gepinnte Sequenznummer bei einem Fehler oder Panic während des Schreibens
/// automatisch entpinnt oder als verwaist registriert wird, um dauerhafte GC-Blockaden (LSM-Compaction)
/// zu verhindern.
///
/// # Felder
/// - `storage`: Referenz auf die Speicherengine zum Entpinnen.
/// - `seq_no`: Die gepinnte Sequenznummer (wird bei `defuse()` oder `unpin()` geleert).
/// - `orphan_registry`: Instanzgebundene Registry für verwaiste Einträge bei unkontrolliertem Drop.
/// - `clock`: Injizierter Uhrzeit-Port für deterministische Zeitmessung.
#[must_use = "PinGuard must be defused upon successful checkpoint storage"]
pub struct PinGuard<S: contextra_ports::StorageEngine> {
    storage: Arc<S>,
    seq_no: Option<u64>,
    orphan_registry: Arc<InstanceOrphanRegistry>,
    clock: Arc<dyn contextra_ports::Clock>,
}

impl<S: contextra_ports::StorageEngine> PinGuard<S> {
    // ANCHOR[contextra-checkpoint:GRD-002]
    /// Pinnt eine Sequenznummer in der Storage-Engine unter Verwendung der Clock aus der Orphan-Registry.
    ///
    /// # Parameter
    /// - `storage`: Die zugrundeliegende Speicherengine.
    /// - `seq_no`: Zu pinnende MVCC-Sequenznummer.
    /// - `orphan_registry`: Registry für den Drop-Fehlerfall.
    pub async fn pin(
        storage: Arc<S>,
        seq_no: u64,
        orphan_registry: Arc<InstanceOrphanRegistry>,
    ) -> Result<Self> {
        let clock = orphan_registry.clock().clone();
        Self::pin_with_clock(storage, seq_no, orphan_registry, clock).await
    }

    // ANCHOR[contextra-checkpoint:GRD-003]
    /// Pinnt eine Sequenznummer mit explizit übergebenem Clock-Port.
    ///
    /// # Ablauf von `pin_with_clock`:
    /// 1. `storage.pin_checkpoint(seq_no)` asynchron ausführen.
    /// 2. Bei Erfolg PinGuard-Instanz zurückgeben.
    ///
    /// # Fehler
    /// Gibt einen Fehler zurück, falls die Speicher-Engine das Pinnen verweigert (z. B. I/O-Fehler).
    pub async fn pin_with_clock(
        storage: Arc<S>,
        seq_no: u64,
        orphan_registry: Arc<InstanceOrphanRegistry>,
        clock: Arc<dyn contextra_ports::Clock>,
    ) -> Result<Self> {
        // NOTE: Pinnen verhindert das physische Löschen von SSTables durch den LSM-Compactor
        storage.pin_checkpoint(seq_no).await?;
        Ok(Self {
            storage,
            seq_no: Some(seq_no),
            orphan_registry,
            clock,
        })
    }

    /// Liefert eine Referenz auf den injizierten Clock-Port.
    pub fn clock(&self) -> &Arc<dyn contextra_ports::Clock> {
        &self.clock
    }

    /// Entschärft den Guard nach erfolgreicher Persistierung, sodass die Sequenznummer gepinnt bleibt.
    pub fn defuse(mut self) {
        // NOTE: Entnimmt seq_no, damit der Drop-Handler keinen Orphan-Eintrag registriert
        self.seq_no.take();
    }

    // ANCHOR[contextra-checkpoint:GRD-004]
    /// Entpinnt die Sequenznummer explizit und asynchron bei einem abgefangenen Fehler.
    ///
    /// # Ablauf von `unpin`:
    /// 1. `seq_no` entnehmen.
    /// 2. `storage.unpin_checkpoint(seq_no)` ausführen.
    /// 3. Piggyback-Flush der Orphan-Registry anstoßen.
    pub async fn unpin(mut self) -> Result<()> {
        if let Some(seq_no) = self.seq_no.take() {
            self.storage.unpin_checkpoint(seq_no).await?;
        }
        if let Err(err) = self.orphan_registry.flush_orphan_registry().await {
            tracing::warn!(?err, "Failed piggyback flush on PinGuard unpin");
        }
        Ok(())
    }
}

impl<S: contextra_ports::StorageEngine> Drop for PinGuard<S> {
    // ANCHOR[contextra-checkpoint:GRD-005]
    // Ablauf von `PinGuard::drop`:
    // Wenn `seq_no` noch gesetzt ist (Guard wurde nicht defused oder unpinned):
    // 1. Zeitstempel über Clock-Port lesen.
    // 2. Als `PinnedSeqNoOrphan` synchron in der `InstanceOrphanRegistry` vormerken.
    // 3. Warnung loggen.
    fn drop(&mut self) {
        if let Some(seq_no) = self.seq_no.take() {
            let timestamp_ms = clock_timestamp_ms(self.clock.as_ref());
            let orphan = PinnedSeqNoOrphan {
                seq_no,
                timestamp_ms,
            };
            // NOTE: Keine blockierenden Disk-Operationen im Drop, rein speicherbasiert
            self.orphan_registry.register_orphan_sync(orphan);
            tracing::warn!(
                seq = seq_no,
                "PinGuard dropped without explicit unpin — registered as orphan"
            );
        }
    }
}

// ANCHOR[contextra-checkpoint:GRD-006]
/// RAII Guard, der explizit über [`commit`](Self::commit) oder [`rollback`](Self::rollback) finalisiert werden MUSS.
///
/// # RAII-Kontrakt und Betriebshinweise
/// Ein `CheckpointGuard` muss explizit über `commit()` oder `rollback().await` finalisiert werden.
/// Wird der Guard ohne expliziten Commit/Rollback gedroppt (z. B. bei Panik oder Programmierfehler),
/// wird KEIN asynchroner Hintergrund-Rollback gespawnt, um Kollisionen mit späteren Transaktionen zu verhindern.
/// Stattdessen wird der Checkpoint als "orphaned" registriert/persistiert und beim nächsten kontrollierten Recovery-Zyklus verarbeitet.
#[must_use = "CheckpointGuard must be explicitly finalized via .commit() or .rollback().await"]
pub struct CheckpointGuard<S: contextra_ports::StorageEngine> {
    pub(crate) checkpoint: Option<StateCheckpoint>,
    pub(crate) storage: Arc<S>,
    pub(crate) namespace: String,
    pub(crate) orphan_registry: Arc<InstanceOrphanRegistry>,
    pub(crate) skipped_rollbacks: Arc<AtomicU64>,
    pub(crate) clock: Arc<dyn contextra_ports::Clock>,
    pub(crate) metrics_sink: Option<Arc<dyn contextra_ports::MetricsSink>>,
    pub(crate) created_at_nanos: u64,
}

impl<S: contextra_ports::StorageEngine> CheckpointGuard<S> {
    /// Erzeugt einen neuen `CheckpointGuard` mit Standard-SystemClock.
    pub fn new(checkpoint: StateCheckpoint, storage: Arc<S>, namespace: impl Into<String>) -> Self {
        let clock: Arc<dyn contextra_ports::Clock> = Arc::new(SystemClock::new());
        Self::with_clock(checkpoint, storage, namespace, clock)
    }

    /// Erzeugt einen neuen `CheckpointGuard` mit injiziertem Clock-Port.
    pub fn with_clock(
        checkpoint: StateCheckpoint,
        storage: Arc<S>,
        namespace: impl Into<String>,
        clock: Arc<dyn contextra_ports::Clock>,
    ) -> Self {
        let ns = namespace.into();
        let orphan_path = std::path::PathBuf::from(format!("{ns}_orphaned_checkpoints.json"));
        let registry = Arc::new(InstanceOrphanRegistry::new(orphan_path).with_clock(clock.clone()));
        let skipped_rollbacks = Arc::new(AtomicU64::new(0));
        Self::with_registry_counter_and_clock(
            checkpoint,
            storage,
            ns,
            registry,
            skipped_rollbacks,
            clock,
        )
    }

    /// Erzeugt einen neuen `CheckpointGuard` mit vorhandener Orphan-Registry.
    pub fn with_registry(
        checkpoint: StateCheckpoint,
        storage: Arc<S>,
        namespace: impl Into<String>,
        orphan_registry: Arc<InstanceOrphanRegistry>,
    ) -> Self {
        let clock = orphan_registry.clock().clone();
        let skipped_rollbacks = Arc::new(AtomicU64::new(0));
        Self::with_registry_counter_and_clock(
            checkpoint,
            storage,
            namespace,
            orphan_registry,
            skipped_rollbacks,
            clock,
        )
    }

    /// Erzeugt einen neuen `CheckpointGuard` mit vorhandener Orphan-Registry und Zähler für übersprungene Rollbacks.
    pub fn with_registry_and_counter(
        checkpoint: StateCheckpoint,
        storage: Arc<S>,
        namespace: impl Into<String>,
        orphan_registry: Arc<InstanceOrphanRegistry>,
        skipped_rollbacks: Arc<AtomicU64>,
    ) -> Self {
        let clock = orphan_registry.clock().clone();
        Self::with_registry_counter_and_clock(
            checkpoint,
            storage,
            namespace,
            orphan_registry,
            skipped_rollbacks,
            clock,
        )
    }

    /// Vollständiger interner Konstruktor mit allen Parametern.
    pub fn with_registry_counter_and_clock(
        checkpoint: StateCheckpoint,
        storage: Arc<S>,
        namespace: impl Into<String>,
        orphan_registry: Arc<InstanceOrphanRegistry>,
        skipped_rollbacks: Arc<AtomicU64>,
        clock: Arc<dyn contextra_ports::Clock>,
    ) -> Self {
        let created_at_nanos = clock.monotonic_nanos();
        Self {
            checkpoint: Some(checkpoint),
            storage,
            namespace: namespace.into(),
            orphan_registry,
            skipped_rollbacks,
            clock,
            metrics_sink: None,
            created_at_nanos,
        }
    }

    /// Ergänzt den Guard um eine Metrik-Senke zur Erfassung von Ausführungsdauern.
    pub fn with_metrics_sink(mut self, sink: Arc<dyn contextra_ports::MetricsSink>) -> Self {
        self.metrics_sink = Some(sink);
        self
    }

    /// Ergänzt den Guard optional um eine Metrik-Senke.
    pub fn with_metrics_sink_opt(
        mut self,
        sink: Option<Arc<dyn contextra_ports::MetricsSink>>,
    ) -> Self {
        self.metrics_sink = sink;
        self
    }

    /// Liefert den verwendeten Clock-Port.
    pub fn clock(&self) -> &Arc<dyn contextra_ports::Clock> {
        &self.clock
    }

    // ANCHOR[contextra-checkpoint:GRD-007]
    /// Erstellt einen neuen CheckpointGuard für einen Agenten-Schritt mit SystemClock.
    pub async fn for_agent_step(storage: Arc<S>, tx: TxId) -> Result<Self> {
        let clock = Arc::new(SystemClock::new());
        Self::for_agent_step_with_clock(storage, tx, clock).await
    }

    /// Erstellt einen CheckpointGuard für einen Agenten-Schritt mit spezifischer Orphan-Registry.
    pub async fn for_agent_step_with_registry(
        storage: Arc<S>,
        tx: TxId,
        orphan_registry: Arc<InstanceOrphanRegistry>,
    ) -> Result<Self> {
        let wall_ms = clock_timestamp_ms(orphan_registry.clock().as_ref());
        let cp = StateCheckpoint {
            tx_id: tx,
            timestamp_ms: wall_ms,
            namespace: Some("agent_step".to_string()),
        };
        Ok(Self::with_registry(
            cp,
            storage,
            "agent_step",
            orphan_registry,
        ))
    }

    /// Erstellt einen CheckpointGuard für einen Agenten-Schritt mit speziellem Clock-Port.
    pub async fn for_agent_step_with_clock(
        storage: Arc<S>,
        tx: TxId,
        clock: Arc<dyn contextra_ports::Clock>,
    ) -> Result<Self> {
        let ns = "agent_step";
        let orphan_path = std::path::PathBuf::from(format!("{ns}_orphaned_checkpoints.json"));
        let registry = Arc::new(InstanceOrphanRegistry::new(orphan_path).with_clock(clock.clone()));
        let wall_ms = clock_timestamp_ms(clock.as_ref());
        let cp = StateCheckpoint {
            tx_id: tx,
            timestamp_ms: wall_ms,
            namespace: Some(ns.to_string()),
        };
        Ok(Self::with_registry(cp, storage, ns, registry))
    }

    /// Liefert eine Referenz auf den enthaltenen Checkpoint, sofern noch nicht konsumiert.
    pub fn checkpoint(&self) -> Result<&StateCheckpoint> {
        self.checkpoint
            .as_ref()
            .ok_or_else(|| ContextraError::Internal("Checkpoint already consumed".into()))
    }

    // ANCHOR[contextra-checkpoint:GRD-008]
    /// Überführt den Guard in einen dauerhaften Zustand (Commit) und konsumiert ihn.
    ///
    /// # Ablauf von `commit`:
    /// 1. Checkpoint aus Option entnehmen (bei vorherigem Konsum -> Fehler).
    /// 2. Bei vorhandenem Metrics-Sink Dauer erfassen und protokollieren (`checkpoint_duration_seconds`).
    /// 3. Asynchronen Hintergrund-Task für Piggyback-Flush der Orphan-Registry spawnen.
    /// 4. [`StateCheckpoint`] zurückliefern.
    pub fn commit(mut self) -> Result<StateCheckpoint> {
        let cp = self
            .checkpoint
            .take()
            .ok_or_else(|| ContextraError::Internal("Checkpoint already consumed".into()))?;
        if let Some(ref sink) = self.metrics_sink {
            let elapsed_nanos = self
                .clock
                .monotonic_nanos()
                .saturating_sub(self.created_at_nanos);
            let elapsed = elapsed_nanos as f64 / 1_000_000_000.0;
            sink.record_histogram(
                "checkpoint_duration_seconds",
                elapsed,
                &[("status", "commit")],
            );
        }
        let reg = Arc::clone(&self.orphan_registry);
        // NOTE: Piggyback-Flush im Hintergrund persistiert zuvor gemerkte Orphans ohne Transaktionslatenz
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn(async move {
                if let Err(err) = reg.flush_orphan_registry().await {
                    tracing::warn!(?err, "Failed piggyback flush on CheckpointGuard commit");
                }
            });
        }
        Ok(cp)
    }

    // ANCHOR[contextra-checkpoint:GRD-009]
    /// Führt ein manuelles, asynchrones Rollback des Checkpoints aus.
    /// Nach Aufruf von `rollback()` ist der Guard konsumiert, sodass beim Drop kein erneutes Rollback ausgelöst wird.
    ///
    /// # Serialisierungsbarriere
    /// Wenn neuere committete Transaktionen mit `last_tx > target_tx` existieren, schlägt das Rollback mit
    /// einem Fehler fehl, um Datenverlust neuerer Transaktionen zu verhindern.
    ///
    /// # Ablauf von `rollback`:
    /// 1. Checkpoint entnehmen.
    /// 2. Metrik protokollieren (`status: rollback`).
    /// 3. Prüfen, ob `storage.last_tx_id() > cp.tx_id` ist (Serialisierungsbarriere).
    /// 4. `storage.rollback_to_tx(cp.tx_id)` aufrufen.
    /// 5. Piggyback-Flush der Orphan-Registry anstoßen.
    pub async fn rollback(mut self) -> Result<()> {
        if let Some(cp) = self.checkpoint.take() {
            if let Some(ref sink) = self.metrics_sink {
                let elapsed_nanos = self
                    .clock
                    .monotonic_nanos()
                    .saturating_sub(self.created_at_nanos);
                let elapsed = elapsed_nanos as f64 / 1_000_000_000.0;
                sink.record_histogram(
                    "checkpoint_duration_seconds",
                    elapsed,
                    &[("status", "rollback")],
                );
            }
            let last_tx = self.storage.last_tx_id().await?;
            // NOTE: Verhindert versehentliches Überschreiben bereits persistierter neuerer Transaktionen
            if last_tx > cp.tx_id {
                return Err(ContextraError::Transaction(format!(
                    "Serialization barrier violation: Cannot rollback to TxId {} because newer committed transaction TxId {} exists in storage",
                    cp.tx_id.inner(),
                    last_tx.inner()
                ).into()));
            }
            let res = self.storage.rollback_to_tx(cp.tx_id).await;
            if let Err(err) = self.orphan_registry.flush_orphan_registry().await {
                tracing::warn!(?err, "Failed piggyback flush on CheckpointGuard rollback");
            }
            res
        } else {
            Err(ContextraError::Internal(
                "Checkpoint already consumed".into(),
            ))
        }
    }

    // ANCHOR[contextra-checkpoint:GRD-010]
    /// Führt ein synchrones, blockierendes Rollback des Checkpoints aus.
    ///
    /// # Einschränkung
    /// Diese Methode darf **nicht** aus einem laufenden asynchronen Tokio-Kontext heraus aufgerufen werden.
    /// In asynchronem Kontext führt ein Aufruf von `rollback_blocking` zu einem Fehler
    /// [`ContextraError::Internal`], um Deadlocks und Tokio-Panics zu verhindern. Verwende in async-Kontexten
    /// stattdessen [`rollback`](Self::rollback).
    pub fn rollback_blocking(mut self) -> Result<()> {
        // NOTE: Schutz vor Deadlocks durch block_on innerhalb laufender Tokio-Runtime
        if tokio::runtime::Handle::try_current().is_ok() {
            return Err(ContextraError::Internal(
                "Cannot call rollback_blocking from within an active async Tokio runtime context; use rollback().await instead"
                    .to_string().into(),
            ));
        }

        let cp = self
            .checkpoint
            .take()
            .ok_or_else(|| ContextraError::Internal("Checkpoint already consumed".into()))?;

        if let Some(ref sink) = self.metrics_sink {
            let elapsed_nanos = self
                .clock
                .monotonic_nanos()
                .saturating_sub(self.created_at_nanos);
            let elapsed = elapsed_nanos as f64 / 1_000_000_000.0;
            sink.record_histogram(
                "checkpoint_duration_seconds",
                elapsed,
                &[("status", "rollback")],
            );
        }

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| {
                ContextraError::Internal(
                    format!("Failed to create Tokio runtime for rollback_blocking: {e}").into(),
                )
            })?;

        rt.block_on(async {
            let last_tx = self.storage.last_tx_id().await?;
            if last_tx > cp.tx_id {
                return Err(ContextraError::Transaction(format!(
                    "Serialization barrier violation: Cannot rollback to TxId {} because newer committed transaction TxId {} exists in storage",
                    cp.tx_id.inner(),
                    last_tx.inner()
                ).into()));
            }
            self.storage.rollback_to_tx(cp.tx_id).await
        })
    }
}

impl<S: contextra_ports::StorageEngine> Drop for CheckpointGuard<S> {
    // ANCHOR[contextra-checkpoint:GRD-011]
    // Ablauf von `CheckpointGuard::drop`:
    // Wenn `checkpoint` noch vorhanden ist (kein explizites commit() oder rollback()):
    // 1. Rollback-Dauermetrik protokollieren.
    // 2. Namespace im Checkpoint setzen.
    // 3. Atomaren Zähler `skipped_rollbacks` inkrementieren.
    // 4. Fehler loggen.
    // 5. In der `InstanceOrphanRegistry` synchron ohne Disk-I/O registrieren.
    fn drop(&mut self) {
        if let Some(mut cp) = self.checkpoint.take() {
            if let Some(ref sink) = self.metrics_sink {
                let elapsed_nanos = self
                    .clock
                    .monotonic_nanos()
                    .saturating_sub(self.created_at_nanos);
                let elapsed = elapsed_nanos as f64 / 1_000_000_000.0;
                sink.record_histogram(
                    "checkpoint_duration_seconds",
                    elapsed,
                    &[("status", "rollback")],
                );
            }
            cp.namespace = Some(self.namespace.clone());
            self.skipped_rollbacks.fetch_add(1, Ordering::SeqCst);
            tracing::error!(
                tx_id = ?cp.tx_id,
                "CheckpointGuard dropped without explicit commit or rollback — \
                 checkpoint registered in instance-scoped orphan registry for controlled recovery (ADR-053)."
            );
            // NOTE: Reines In-Memory-Vormerken; der eigentliche Rollback erfolgt kontrolliert beim Recovery
            self.orphan_registry.register_checkpoint_sync(cp);
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::disallowed_types,
    clippy::disallowed_methods
)]
mod tests {
    use super::*;
    use contextra_ports::{BoxFuture, StorageEngine, StorageStats};
    use parking_lot::Mutex;
    use std::collections::{HashMap, HashSet};

    struct MockStorage {
        data: Mutex<HashMap<Vec<u8>, Vec<u8>>>,
        pinned: Mutex<HashSet<u64>>,
        rolled_back_tx: Mutex<Vec<TxId>>,
    }

    impl MockStorage {
        fn new() -> Self {
            Self {
                data: Mutex::new(HashMap::new()),
                pinned: Mutex::new(HashSet::new()),
                rolled_back_tx: Mutex::new(Vec::new()),
            }
        }
    }

    impl StorageEngine for MockStorage {
        fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
            Box::pin(async move { Ok(self.data.lock().get(key).cloned().map(bytes::Bytes::from)) })
        }
        fn get_at_seq<'a>(
            &'a self,
            key: &'a [u8],
            _seq: u64,
        ) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
            Box::pin(async move { self.get(key).await })
        }
        fn put<'a>(
            &'a self,
            _tx_id: TxId,
            key: &'a [u8],
            value: &'a [u8],
        ) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move {
                self.data.lock().insert(key.to_vec(), value.to_vec());
                Ok(())
            })
        }
        fn delete<'a>(&'a self, _tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move {
                self.data.lock().remove(key);
                Ok(())
            })
        }
        fn commit<'a>(&'a self, _tx_id: TxId) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move { Ok(()) })
        }
        fn rollback<'a>(&'a self, _tx_id: TxId) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move { Ok(()) })
        }
        fn rollback_to_tx<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move {
                self.rolled_back_tx.lock().push(tx_id);
                Ok(())
            })
        }
        fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>> {
            Box::pin(async move { Ok(0) })
        }
        fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>> {
            Box::pin(async move { Ok(TxId::new(0)) })
        }
        fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move { Ok(()) })
        }
        fn stats<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>> {
            Box::pin(async move {
                Ok(StorageStats {
                    num_segments: 0,
                    total_size_bytes: 0,
                    memtable_size_bytes: 0,
                })
            })
        }
        fn pin_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move {
                self.pinned.lock().insert(seq_no);
                Ok(())
            })
        }
        fn unpin_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move {
                self.pinned.lock().remove(&seq_no);
                Ok(())
            })
        }
        fn scan_prefix<'a>(
            &'a self,
            prefix: &'a [u8],
        ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
            Box::pin(async move {
                let data = self.data.lock();
                Ok(data
                    .iter()
                    .filter(|(k, _)| k.starts_with(prefix))
                    .map(|(k, v)| {
                        (
                            bytes::Bytes::copy_from_slice(k),
                            bytes::Bytes::copy_from_slice(v),
                        )
                    })
                    .collect())
            })
        }
        fn scan<'a>(
            &'a self,
            _s: std::ops::Bound<&'a [u8]>,
            _e: std::ops::Bound<&'a [u8]>,
            _: Option<usize>,
        ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
            Box::pin(async move { Ok(Vec::new()) })
        }
    }

    // Prüft, dass ein PinGuard beim Droppen ohne unpin/defuse automatisch als verwaist in der Registry registriert wird.
    #[test]
    fn test_orphan_registry_persists_across_drop() {
        let registry = Arc::new(InstanceOrphanRegistry::new(""));
        let storage = Arc::new(MockStorage::new());
        let seq_no = 12345;

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("Failed to build Tokio runtime for test");

        let guard = rt.block_on(async {
            PinGuard::pin(storage.clone(), seq_no, registry.clone())
                .await
                .unwrap()
        });

        // Drop guard without runtime or explicit unpin/defuse
        drop(guard);

        // Verify orphan ID appears in registry
        let orphans = registry.get_orphan_pins();
        assert_eq!(
            orphans.len(),
            1,
            "Orphan sequence number 12345 must appear in registry upon PinGuard drop"
        );
        assert_eq!(orphans[0].seq_no, seq_no);
    }

    // Prüft die synchrone Ausführung von rollback_blocking in einem synchronen Thread-Kontext.
    #[test]
    fn test_rollback_blocking_in_sync_context() {
        let storage = Arc::new(MockStorage::new());
        let cp = StateCheckpoint {
            tx_id: TxId::new(909),
            timestamp_ms: 1000,
            namespace: Some("test".to_string()),
        };
        let guard = CheckpointGuard::new(cp, storage.clone(), "test");
        let res = guard.rollback_blocking();
        assert!(
            res.is_ok(),
            "rollback_blocking must succeed in sync context"
        );

        let rolled_back = storage.rolled_back_tx.lock().clone();
        assert_eq!(rolled_back, vec![TxId::new(909)]);
    }

    // Prüft, dass rollback_blocking innerhalb einer aktiven Tokio-Runtime sofort mit einem Fehler abbricht, um Deadlocks zu verhindern.
    #[tokio::test]
    async fn test_rollback_blocking_in_async_context_returns_error() {
        let storage = Arc::new(MockStorage::new());
        let cp = StateCheckpoint {
            tx_id: TxId::new(1010),
            timestamp_ms: 1000,
            namespace: Some("test".to_string()),
        };
        let guard = CheckpointGuard::new(cp, storage, "test");

        // Timeout safety net to guarantee no hanging/deadlock
        let res = tokio::time::timeout(std::time::Duration::from_secs(2), async move {
            guard.rollback_blocking()
        })
        .await
        .expect("rollback_blocking in async context timed out - possible deadlock!");

        assert!(
            res.is_err(),
            "rollback_blocking called from async context must return error immediately to prevent deadlock"
        );
        if let Err(ContextraError::Internal(msg)) = res {
            assert!(msg.contains("active async Tokio runtime context"));
            assert!(msg.contains("rollback().await"));
        } else {
            panic!(
                "Expected ContextraError::Internal error message instructing to use rollback().await"
            );
        }
    }

    // Prüft das Erstellen und Committen eines CheckpointGuards für einen Agenten-Schritt.
    #[tokio::test]
    async fn test_checkpoint_guard_for_agent_step() {
        let storage = Arc::new(MockStorage::new());
        let guard = CheckpointGuard::for_agent_step(storage.clone(), TxId::new(55))
            .await
            .unwrap();

        let cp = guard.checkpoint().unwrap();
        assert_eq!(cp.tx_id, TxId::new(55));
        assert!(cp.timestamp_ms > 0);

        let committed = guard.commit().unwrap();
        assert_eq!(committed.tx_id, TxId::new(55));
    }

    // Prüft, dass ein uncommitteter Guard seinen Zustand behält und Zugriff auf den Checkpoint gewährt.
    #[allow(non_snake_case)]
    #[tokio::test]
    async fn checkpoint_guard_CASE_uncommitted_guard_holds_state() {
        let storage = Arc::new(MockStorage::new());
        let cp = StateCheckpoint {
            tx_id: TxId::new(500),
            timestamp_ms: 1000,
            namespace: Some("test".to_string()),
        };
        let guard = CheckpointGuard::new(cp, storage, "test");
        let cp_ref = guard.checkpoint().expect("// expect #[cfg(test)]").clone();
        assert_eq!(cp_ref.tx_id, TxId::new(500));

        // Commit takes ownership of self and consumes the state checkpoint
        let committed_cp = guard.commit().expect("// expect #[cfg(test)]");
        assert_eq!(committed_cp.tx_id, TxId::new(500));
    }

    // Prüft, dass commit() das Eigentum am Checkpoint übernimmt und den internen Zustand konsumiert.
    #[allow(non_snake_case)]
    #[tokio::test]
    async fn checkpoint_guard_CASE_commit_moves_ownership() {
        let storage = Arc::new(MockStorage::new());
        let guard = CheckpointGuard::new(
            StateCheckpoint {
                tx_id: TxId::new(777),
                timestamp_ms: 12345,
                namespace: Some("test".to_string()),
            },
            storage,
            "test",
        );

        assert!(guard.checkpoint().is_ok());

        let cp = guard.commit().expect("// expect #[cfg(test)]");
        assert_eq!(cp.tx_id, TxId::new(777));
        assert_eq!(cp.timestamp_ms, 12345);
    }

    // Prüft, dass Aufrufe von checkpoint(), commit() oder rollback() auf einem bereits konsumierten Guard abgewiesen werden.
    #[allow(non_snake_case)]
    #[tokio::test]
    async fn checkpoint_guard_CASE_rollback_consumed_returns_err() {
        let clock: Arc<dyn contextra_ports::Clock> = Arc::new(SystemClock::new());
        let dummy_storage = Arc::new(MockStorage::new());
        let consumed_guard = CheckpointGuard::<MockStorage> {
            checkpoint: None,
            storage: dummy_storage,
            namespace: "test".to_string(),
            orphan_registry: Arc::new(InstanceOrphanRegistry::new("")),
            skipped_rollbacks: Arc::new(AtomicU64::new(0)),
            clock: clock.clone(),
            metrics_sink: None,
            created_at_nanos: clock.monotonic_nanos(),
        };
        assert!(matches!(
            consumed_guard.checkpoint(),
            Err(ContextraError::Internal(_))
        ));

        let consumed_guard2 = CheckpointGuard::<MockStorage> {
            checkpoint: None,
            storage: Arc::new(MockStorage::new()),
            namespace: "test".to_string(),
            orphan_registry: Arc::new(InstanceOrphanRegistry::new("")),
            skipped_rollbacks: Arc::new(AtomicU64::new(0)),
            clock: clock.clone(),
            metrics_sink: None,
            created_at_nanos: clock.monotonic_nanos(),
        };
        assert!(matches!(
            consumed_guard2.commit(),
            Err(ContextraError::Internal(_))
        ));

        let consumed_guard3 = CheckpointGuard::<MockStorage> {
            checkpoint: None,
            storage: Arc::new(MockStorage::new()),
            namespace: "test".to_string(),
            orphan_registry: Arc::new(InstanceOrphanRegistry::new("")),
            skipped_rollbacks: Arc::new(AtomicU64::new(0)),
            clock: clock.clone(),
            metrics_sink: None,
            created_at_nanos: clock.monotonic_nanos(),
        };
        let res = consumed_guard3.rollback().await;
        assert!(matches!(res, Err(ContextraError::Internal(_))));
    }

    // Prüft die Erfassung von Dauer-Histogrammmetriken beim erfolgreichen Commit eines Guards.
    #[tokio::test]
    async fn test_checkpoint_metrics_commit_duration() {
        use contextra_testkit::{MetricEvent, TestMetricsSink};

        let storage = Arc::new(MockStorage::new());
        let metrics = Arc::new(TestMetricsSink::new());

        let cp = StateCheckpoint {
            tx_id: TxId::new(100),
            timestamp_ms: 1000,
            namespace: Some("test".to_string()),
        };
        let guard = CheckpointGuard::new(cp, storage, "test")
            .with_metrics_sink(metrics.clone() as Arc<dyn contextra_ports::MetricsSink>);

        let committed = guard.commit().unwrap();
        assert_eq!(committed.tx_id, TxId::new(100));

        let events = metrics.events();
        assert_eq!(events.len(), 1);
        if let MetricEvent::Histogram {
            name,
            value,
            labels,
        } = &events[0]
        {
            assert_eq!(name, "checkpoint_duration_seconds");
            assert!(*value >= 0.0);
            assert_eq!(labels, &vec![("status".to_string(), "commit".to_string())]);
        } else {
            panic!("Expected Histogram metric event");
        }
    }

    // Prüft die Erfassung von Rollback-Metriken, wenn ein Guard ohne Commit gedroppt wird.
    #[tokio::test]
    async fn test_checkpoint_metrics_drop_rollback_duration() {
        use contextra_testkit::{MetricEvent, TestMetricsSink};

        let storage = Arc::new(MockStorage::new());
        let metrics = Arc::new(TestMetricsSink::new());

        let cp = StateCheckpoint {
            tx_id: TxId::new(101),
            timestamp_ms: 1000,
            namespace: Some("test".to_string()),
        };
        let guard = CheckpointGuard::new(cp, storage, "test")
            .with_metrics_sink(metrics.clone() as Arc<dyn contextra_ports::MetricsSink>);

        // Drop guard without calling commit
        drop(guard);

        let events = metrics.events();
        assert_eq!(events.len(), 1);
        if let MetricEvent::Histogram {
            name,
            value,
            labels,
        } = &events[0]
        {
            assert_eq!(name, "checkpoint_duration_seconds");
            assert!(*value >= 0.0);
            assert_eq!(
                labels,
                &vec![("status".to_string(), "rollback".to_string())]
            );
        } else {
            panic!("Expected Histogram metric event");
        }
    }
}
