//! # Persistente Checkpoint-Verwaltung und In-Memory-Index
//!
//! Dieses Modul stellt den zentralen Speicher für benannte Checkpoints ([`PersistentCheckpointStore`]) bereit.
//!
//! ## Ring & Rolle
//! Gehört zu **Ring 1 (Persistenz)**. Verwaltet Metadaten und MVCC-Sequenznummern konsistent über Neustarts hinweg
//! und synchronisiert diese mit der physischen Speicher-Engine ([`contextra_ports::StorageEngine`]).
//!
//! ## Hauptkomponenten
//! - [`CheckpointRegistry`]: Trait für erweiterte Checkpoint-Operationen (Save, Load, Orphan-Recovery).
//! - [`PersistentCheckpointStore`]: Thread-sicherer Checkpoint-Speicher mit In-Memory Caching (`parking_lot::RwLock`)
//!   und automatischer TxId-Monotonie.
//! - [`CheckpointIndex`]: Interne konsolidierte Map für O(1) Suchen nach Name und Sequenznummer (P-23).
//!
//! ## Nebenläufigkeit & Locks (P-23 Lock-Konsolidierung)
//! - `write_lock`: Ein Tokio-Mutex serialisiert schreibende Modifikationen auf der Storage-Engine.
//! - `index`: Schützt die Sequenz- und Namens-Mappings atomar unter einem einzigen `parking_lot::RwLock`,
//!   um Deadlocks durch invertierte Sperr-Reihenfolgen auszuschließen.
//! - `hwm_lock`: Schützt das Nachführen des High-Water-Marks für transaktionale Zähler.

use crate::guard::{CheckpointGuard, PinGuard};
use crate::hardlink_cloner::SnapshotPinner;
use crate::hardlink_cloner::{
    CheckpointHardlinkCloner, DefaultHardlinkCloner, HardlinkCloneResult,
};
use crate::manifest::CheckpointManifest;
use crate::meta::{validate_identifier, CheckpointMeta, StateCheckpoint};
use crate::orphan::{
    clock_timestamp_ms, InstanceOrphanRegistry, PinId, PinnedSeqNoOrphan, RecoveryReport,
};
use contextra_ports::BoxFuture;
use contextra_types::{ContextraError, Result, TxId, WorkflowState};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

// ANCHOR[contextra-checkpoint:STO-001]
/// Trait für die erweiterte Checkpoint-Verwaltung inklusive Orphan-Recovery.
///
/// Definiert die Schnittstelle zum Speichern, Laden und Bereinigen von Checkpoints.
pub trait CheckpointRegistry: contextra_ports::Checkpoint + Send + Sync {
    /// Speichert die Metadaten eines Checkpoints asynchron ab.
    fn save_checkpoint<'a>(&'a self, meta: CheckpointMeta) -> BoxFuture<'a, Result<()>>;
    /// Lädt die Metadaten eines Checkpoints anhand der Sequenznummer.
    fn load_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<Option<CheckpointMeta>>>;
    /// Listet alle im Store registrierten Checkpoints auf.
    fn list_checkpoints<'a>(&'a self) -> BoxFuture<'a, Result<Vec<CheckpointMeta>>>;

    /// Liefert eine Referenz auf die zugeordnete Orphan-Registry, falls vorhanden.
    fn orphan_registry(&self) -> Option<&Arc<InstanceOrphanRegistry>> {
        None
    }

    /// Stellt verwaiste Pins wieder her und unpinnt sie in der Speicherengine.
    fn recover_orphaned_pins<'a>(&'a self) -> BoxFuture<'a, Result<Vec<PinId>>> {
        Box::pin(async move { Ok(Vec::new()) })
    }

    /// Führt für alle verwaisten Checkpoints ein kontrolliertes Rollback aus.
    fn recover_orphaned_checkpoints<'a>(&'a self) -> BoxFuture<'a, Result<Vec<TxId>>> {
        Box::pin(async move { Ok(Vec::new()) })
    }

    /// Schreibt ungespeicherte Orphan-Einträge auf die Festplatte.
    fn flush_orphan_registry<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }
}

/// P-23 LOCK-KONSOLIDIERUNG: Konsolidierter Checkpoint Index
///
/// Schützt sowohl die Sequenz-zu-Metadata Map (`by_seq`) als auch die Name-zu-Sequenz Map (`by_name`)
/// atomar innerhalb einer einzigen Datenstruktur unter einem gemeinsamen `parking_lot::RwLock`.
///
/// **Architektur- und Sicherheitsvorteil (P-23):**
/// Durch die Vereinigung zweier ehemals separater Maps/Locks in ein einziges `CheckpointIndex`-RwLock
/// werden potenzielle Deadlock-Fenster durch unterschiedliche Lock-Erwerbsreihenfolgen (Name-First vs. Seq-First)
/// vollständig ausgeschlossen. Säufige Mutationen (`insert`, `remove_by_name`, `remove_by_seq`, `clear`)
/// erfolgen strikt atomar.
#[derive(Debug, Default)]
struct CheckpointIndex {
    by_seq: BTreeMap<u64, CheckpointMeta>,
    by_name: BTreeMap<String, u64>,
}

impl CheckpointIndex {
    fn insert(&mut self, meta: CheckpointMeta) {
        if let Some(old_seq) = self.by_name.insert(meta.name.clone(), meta.seq_no) {
            if old_seq != meta.seq_no {
                self.by_seq.remove(&old_seq);
            }
        }
        self.by_seq.insert(meta.seq_no, meta);
    }

    fn remove_by_name(&mut self, name: &str) -> Option<CheckpointMeta> {
        if let Some(seq_no) = self.by_name.remove(name) {
            self.by_seq.remove(&seq_no)
        } else {
            None
        }
    }

    fn remove_by_seq(&mut self, seq_no: u64) -> Option<CheckpointMeta> {
        if let Some(meta) = self.by_seq.remove(&seq_no) {
            if self.by_name.get(&meta.name) == Some(&seq_no) {
                self.by_name.remove(&meta.name);
            }
            Some(meta)
        } else {
            None
        }
    }

    fn get_by_name(&self, name: &str) -> Option<&CheckpointMeta> {
        self.by_name
            .get(name)
            .and_then(|seq_no| self.by_seq.get(seq_no))
    }

    fn get_by_seq(&self, seq_no: u64) -> Option<&CheckpointMeta> {
        self.by_seq.get(&seq_no)
    }

    fn clear(&mut self) {
        self.by_seq.clear();
        self.by_name.clear();
    }
}

/// Metadaten für den Transaktionszähler zur Sicherstellung monotoner TxIds über Neustarts hinweg.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct TxCounterMeta {
    pub high_water_mark: u64,
}

const TX_BATCH_SIZE: u64 = 100;

/// Ermittelt beim Öffnen des Stores die Grenzen für den internen TxId-Zähler.
async fn determine_tx_counter_bounds<S: contextra_ports::StorageEngine>(
    storage: &Arc<S>,
    namespace: &str,
) -> Result<(u64, u64)> {
    let prefix = format!("{namespace}:checkpoint:");
    let entries = storage.scan_prefix(prefix.as_bytes()).await?;
    let mut scanned_max_raw: Option<u64> = None;

    for (_key, value_bytes) in entries {
        let meta_tx =
            if let Ok(manifest) = serde_json::from_slice::<CheckpointManifest>(&value_bytes) {
                Some(manifest.meta.tx_id)
            } else if let Ok(meta) = serde_json::from_slice::<CheckpointMeta>(&value_bytes) {
                Some(meta.tx_id)
            } else {
                None
            };

        if let Some(tx) = meta_tx {
            if tx.inner() >= TxId::INTERNAL_BASE {
                let raw = tx.inner() - TxId::INTERNAL_BASE;
                scanned_max_raw = Some(scanned_max_raw.map_or(raw, |m| m.max(raw)));
            }
        }
    }

    if let Ok(last_tx) = storage.last_tx_id().await {
        if last_tx.inner() >= TxId::INTERNAL_BASE {
            let raw = last_tx.inner() - TxId::INTERNAL_BASE;
            scanned_max_raw = Some(scanned_max_raw.map_or(raw, |m| m.max(raw)));
        }
    }

    let counter_key = format!("{namespace}:checkpoint:__sys_tx_counter__");
    // Ein unlesbarer oder korrupter Zähler darf nicht als „kein Zähler" gelten:
    // sonst könnte die Vergabe unter eine bereits vergebene TxId zurückfallen.
    let persisted_val: Option<u64> = match storage.get(counter_key.as_bytes()).await? {
        Some(bytes) => Some(
            serde_json::from_slice::<TxCounterMeta>(&bytes)
                .map_err(|e| {
                    ContextraError::Serialization(
                        format!("corrupt checkpoint tx counter in namespace '{namespace}': {e}")
                            .into(),
                    )
                })?
                .high_water_mark,
        ),
        None => None,
    };

    if let (Some(persisted), Some(scanned)) = (persisted_val, scanned_max_raw) {
        if persisted < scanned {
            return Err(ContextraError::Internal(format!(
                "TxId collision / regression detected in namespace '{namespace}': \
                 persisted tx_counter HWM ({persisted}) is strictly less than highest tx_id found in store ({scanned})"
            ).into()));
        }
    }

    let start_raw = match (persisted_val, scanned_max_raw) {
        (Some(p), _) => p
            .checked_add(1)
            .ok_or_else(|| ContextraError::Internal("checkpoint tx counter exhausted".into()))?,
        (None, Some(s)) => s
            .checked_add(1)
            .ok_or_else(|| ContextraError::Internal("checkpoint tx counter exhausted".into()))?,
        (None, None) => 0,
    };
    let initial_hwm = persisted_val.unwrap_or_else(|| scanned_max_raw.unwrap_or(0));
    Ok((start_raw, initial_hwm))
}

/// Persistiert den neuen High-Water-Mark des TxId-Zählers synchron in der Storage-Engine.
async fn persist_hwm_internal<S: contextra_ports::StorageEngine>(
    storage: &Arc<S>,
    namespace: &str,
    hwm: u64,
) -> Result<()> {
    let meta = TxCounterMeta {
        high_water_mark: hwm,
    };
    let bytes = serde_json::to_vec(&meta)
        .map_err(|e| ContextraError::Serialization(e.to_string().into()))?;
    let key = format!("{namespace}:checkpoint:__sys_tx_counter__");
    let tx = TxId::new(TxId::INTERNAL_BASE + hwm);
    storage.put(tx, key.as_bytes(), &bytes).await?;
    storage.commit(tx).await?;
    storage.flush().await?;
    Ok(())
}

// ANCHOR[contextra-checkpoint:STO-002]
/// Registry für gespeicherte Checkpoints mit Thread-sicherem Zustand.
///
/// # Zweck
/// Verwaltet Checkpoint-Metadaten, koordiniert MVCC-Sequenznummern und stellt sicher,
/// dass keine Ressourcenlecks oder TxId-Kollisionen auftreten.
///
/// # Invarianten
/// - Alle Methoden sind durch `RwLock` thread-sicher
/// - `StorageEngine`-Zugriffe nutzen atomare Transaktionen via `TxId`
/// - Keine Panics (Zero-Panic Doctrine)
pub struct PersistentCheckpointStore<S: contextra_ports::StorageEngine> {
    storage: Arc<S>,
    /// Registrierter Checkpoint-Index im Arbeitsspeicher — geschützt durch ein konsolidiertes RwLock (P-23)
    index: RwLock<CheckpointIndex>,
    /// Namespace-Präfix für Storage-Keys
    namespace: String,
    /// Lock für sequentielle Schreiboperationen auf den Storage (HIGH-002)
    write_lock: tokio::sync::Mutex<()>,
    /// Atomarer Zähler für interne TxIds (vermeidet Kollisionen)
    tx_counter: AtomicU64,
    /// Reservierter High-Water-Mark Wert in persistentem Storage
    allocated_hwm: AtomicU64,
    /// Lock für HWM-Reservierung und Persistierung
    hwm_lock: tokio::sync::Mutex<()>,
    /// Instanz-spezifischer Orphan Registry
    orphan_registry: Arc<InstanceOrphanRegistry>,
    /// Instanz-spezifischer Checkpoint Counter für monotone Zeitstempel
    checkpoint_counter: Arc<AtomicU64>,
    /// Instanz-spezifischer Zähler für verpasste Rollbacks
    skipped_rollbacks: Arc<AtomicU64>,
    /// Injizierbarer Zeitgeber (P28)
    clock: Arc<dyn contextra_ports::Clock>,
    /// Injected metrics sink for operational monitoring
    metrics_sink: Option<Arc<dyn contextra_ports::MetricsSink>>,
    /// Optional read gate used to prevent restores from resurrecting erased data.
    gate: Option<Arc<dyn contextra_ports::ReadGate>>,
}

impl<S: contextra_ports::StorageEngine> PersistentCheckpointStore<S> {
    // ANCHOR[contextra-checkpoint:STO-003]
    /// Öffnet einen PersistentCheckpointStore und führt eine vollständige Orphan-Recovery für Pins und Checkpoints durch.
    ///
    /// # Ablauf von `open_and_recover`:
    /// 1. Pfad zur instanzspezifischen Orphan-Registry ableiten.
    /// 2. Registry laden und Store initialisieren.
    /// 3. `recover_orphaned_pins()` ausführen (entpinnt verwaiste Sequenzen).
    /// 4. `recover_orphaned_checkpoints()` ausführen (Rollback offener Transaktionen).
    /// 5. Store-Instanz zusammen mit dem [`RecoveryReport`] zurückgeben.
    pub async fn open_and_recover(
        storage: Arc<S>,
        namespace: impl Into<String>,
    ) -> Result<(Self, RecoveryReport)> {
        let ns = namespace.into();
        let orphan_path = std::path::PathBuf::from(format!("{ns}_orphaned_checkpoints.json"));
        let orphan_registry = Arc::new(InstanceOrphanRegistry::new(&orphan_path));
        Self::open_and_recover_with_orphan_registry(storage, ns, orphan_registry).await
    }

    /// Öffnet einen PersistentCheckpointStore mit einer spezifischen instanzgebundenen Orphan Registry und führt Orphan-Recovery durch.
    pub async fn open_and_recover_with_orphan_registry(
        storage: Arc<S>,
        namespace: impl Into<String>,
        orphan_registry: Arc<InstanceOrphanRegistry>,
    ) -> Result<(Self, RecoveryReport)> {
        let store = Self::open_with_orphan_registry(storage, namespace, orphan_registry).await?;
        let recovered_pins = store.recover_orphaned_pins().await?;
        let recovered_checkpoints = store.recover_orphaned_checkpoints().await?;
        let report = RecoveryReport {
            recovered_pins,
            recovered_checkpoints,
        };
        Ok((store, report))
    }

    /// Öffnet einen PersistentCheckpointStore asynchron mit Rekonstruktion und Monotonie-Garantie.
    pub async fn open(storage: Arc<S>, namespace: impl Into<String>) -> Result<Self> {
        let ns = namespace.into();
        let orphan_path = std::path::PathBuf::from(format!("{ns}_orphaned_checkpoints.json"));
        let orphan_registry = Arc::new(InstanceOrphanRegistry::new(&orphan_path));
        Self::open_with_orphan_registry(storage, ns, orphan_registry).await
    }

    /// Öffnet einen PersistentCheckpointStore mit einer spezifischen instanzgebundenen Orphan Registry.
    pub async fn open_with_orphan_registry(
        storage: Arc<S>,
        namespace: impl Into<String>,
        orphan_registry: Arc<InstanceOrphanRegistry>,
    ) -> Result<Self> {
        let namespace = namespace.into();
        let (start_raw, initial_hwm) = determine_tx_counter_bounds(&storage, &namespace).await?;

        let checkpoint_counter = Arc::new(AtomicU64::new(0));
        let skipped_rollbacks = Arc::new(AtomicU64::new(0));
        let clock = orphan_registry.clock().clone();

        Ok(Self {
            storage,
            index: RwLock::new(CheckpointIndex::default()),
            namespace,
            write_lock: tokio::sync::Mutex::new(()),
            tx_counter: AtomicU64::new(start_raw),
            allocated_hwm: AtomicU64::new(initial_hwm),
            hwm_lock: tokio::sync::Mutex::new(()),
            orphan_registry,
            checkpoint_counter,
            skipped_rollbacks,
            clock,
            metrics_sink: None,
            gate: None,
        })
    }

    /// Synchroner Konstruktor für Umgebungen ohne asynchronen Tokio-Einstiegspunkt.
    pub fn new(storage: Arc<S>, namespace: impl Into<String>) -> Result<Self> {
        let ns = namespace.into();
        let orphan_path = std::path::PathBuf::from(format!("{ns}_orphaned_checkpoints.json"));
        let orphan_registry = Arc::new(InstanceOrphanRegistry::new(&orphan_path));
        Self::new_with_orphan_registry(storage, ns, orphan_registry)
    }

    /// Synchroner Konstruktor mit injizierter Orphan Registry.
    pub fn new_with_orphan_registry(
        storage: Arc<S>,
        namespace: impl Into<String>,
        orphan_registry: Arc<InstanceOrphanRegistry>,
    ) -> Result<Self> {
        let ns = namespace.into();
        let storage_clone = storage.clone();
        let ns_clone = ns.clone();
        let orphan_reg_clone = orphan_registry.clone();

        let res = if let Ok(handle) = tokio::runtime::Handle::try_current() {
            if handle.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread {
                tokio::task::block_in_place(|| {
                    handle.block_on(Self::open_with_orphan_registry(
                        storage_clone,
                        ns_clone,
                        orphan_reg_clone,
                    ))
                })
            } else {
                std::thread::spawn(move || {
                    let rt = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .map_err(|e| ContextraError::Internal(e.to_string().into()))?;
                    rt.block_on(Self::open_with_orphan_registry(
                        storage_clone,
                        ns_clone,
                        orphan_reg_clone,
                    ))
                })
                .join()
                .map_err(|_| {
                    ContextraError::Internal(
                        "Thread panic during PersistentCheckpointStore initialization".into(),
                    )
                })
                .and_then(|r| r)
            }
        } else {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|e| {
                    ContextraError::Internal(format!("Failed to create Tokio runtime: {e}").into())
                })?;
            rt.block_on(Self::open_with_orphan_registry(
                storage_clone,
                ns_clone,
                orphan_reg_clone,
            ))
        };

        res.map_err(|e| {
            ContextraError::Internal(
                format!("Failed to initialize PersistentCheckpointStore for namespace '{ns}': {e}")
                    .into(),
            )
        })
    }

    // INVARIANT: Checkpoint TxIds use INTERNAL_BASE+n range to avoid
    // collision with Collection-sequenced TxIds [1, ~10^12].
    // See: DECISIONS.md AGT-GRAPH-001, TxId::INTERNAL_BASE
    // ANCHOR[contextra-checkpoint:STO-004]
    /// Reserviert eine neue Transaktions-ID aus dem reservierten internen Bereich (`INTERNAL_BASE`).
    ///
    /// # Ablauf von `allocate_tx`:
    /// 1. Atomaren Zähler `tx_counter` inkrementieren.
    /// 2. Bei Überschreitung von 1.000.000 Fehler ausgeben (Überlaufschutz).
    /// 3. Falls Zähler den HWM erreicht, unter `hwm_lock` neuen Batch im Storage persistieren.
    /// 4. Neue `TxId(INTERNAL_BASE + raw)` zurückgeben.
    pub async fn allocate_tx(&self) -> Result<TxId> {
        let raw = self.tx_counter.fetch_add(1, Ordering::SeqCst);
        if raw >= 1_000_000 {
            return Err(ContextraError::Internal(
                "Checkpoint TxId counter overflow".to_string().into(),
            ));
        }

        let current_hwm = self.allocated_hwm.load(Ordering::SeqCst);
        if raw >= current_hwm {
            let _guard = self.hwm_lock.lock().await;
            let active_hwm = self.allocated_hwm.load(Ordering::SeqCst);
            if raw >= active_hwm {
                let new_hwm = raw + TX_BATCH_SIZE - 1;
                persist_hwm_internal(&self.storage, &self.namespace, new_hwm).await?;
                self.allocated_hwm.store(new_hwm, Ordering::SeqCst);
            }
        }

        Ok(TxId::new(TxId::INTERNAL_BASE + raw))
    }

    /// Liefert die Anzahl übersprungener Rollbacks.
    pub fn skipped_rollback_count(&self) -> u64 {
        self.skipped_rollbacks.load(Ordering::Relaxed)
    }

    /// Alias für `skipped_rollback_count`.
    pub fn checkpoint_guard_skipped_rollback_count(&self) -> u64 {
        self.skipped_rollback_count()
    }

    /// Liefert den Zählerstand für Checkpoint-Zeitstempel.
    pub fn checkpoint_counter(&self) -> u64 {
        self.checkpoint_counter.load(Ordering::Relaxed)
    }

    /// Setzt den Zeitgeber für den `PersistentCheckpointStore`.
    ///
    /// # Composition Root
    /// Der Composition Root setzt per `with_clock` eine injizierte Uhr (Default ist `SystemClock`).
    pub fn with_clock(mut self, clock: Arc<dyn contextra_ports::Clock>) -> Self {
        if let Some(reg) = Arc::get_mut(&mut self.orphan_registry) {
            reg.set_clock(clock.clone());
        }
        self.clock = clock;
        self
    }

    /// Installs the engine read gate for checkpoint restore protection.
    pub fn with_gate(mut self, gate: Arc<dyn contextra_ports::ReadGate>) -> Self {
        self.gate = Some(gate);
        self
    }

    /// Liefert den aktuellen Clock-Port.
    pub fn clock(&self) -> &Arc<dyn contextra_ports::Clock> {
        &self.clock
    }

    /// Setzt die Metrik-Senke.
    pub fn set_metrics_sink(&mut self, sink: Arc<dyn contextra_ports::MetricsSink>) {
        self.metrics_sink = Some(sink);
    }

    /// Konfiguriert den Store mit einer Metrik-Senke.
    pub fn with_metrics_sink(mut self, sink: Arc<dyn contextra_ports::MetricsSink>) -> Self {
        self.metrics_sink = Some(sink);
        self
    }

    /// Liefert einen monoton steigenden Zeitstempel in Millisekunden.
    pub fn monotonic_timestamp_ms(&self) -> u64 {
        let wall_ms = clock_timestamp_ms(self.clock.as_ref());
        self.checkpoint_counter
            .fetch_max(wall_ms, Ordering::SeqCst)
            .max(wall_ms)
    }

    // ANCHOR[contextra-checkpoint:STO-005]
    /// Creates an ephemeral transactional checkpoint RAII guard.
    /// If the returned guard is dropped without calling `.commit()`, the underlying storage
    /// is automatically rolled back to `tx_id`.
    pub fn create_guard(&self, tx_id: TxId) -> Result<CheckpointGuard<S>> {
        let timestamp_ms = self.monotonic_timestamp_ms();
        let cp = StateCheckpoint {
            tx_id,
            timestamp_ms,
            namespace: Some(self.namespace.clone()),
        };
        Ok(CheckpointGuard::with_registry_and_counter(
            cp,
            Arc::clone(&self.storage),
            &self.namespace,
            Arc::clone(&self.orphan_registry),
            Arc::clone(&self.skipped_rollbacks),
        )
        .with_metrics_sink_opt(self.metrics_sink.clone()))
    }

    // ANCHOR[contextra-checkpoint:STO-006]
    /// Creates a new persistent checkpoint.
    ///
    /// # Ablauf von `create_checkpoint`:
    /// 1. Bezeichner `name` und `collection_id` validieren.
    /// 2. `write_lock` akquirieren für exklusive Schreibmutationen.
    /// 3. Vorhandenen Checkpoint mit gleichem Namen prüfen.
    /// 4. Mit [`PinGuard`] absichern und Metadaten über [`CheckpointManifest`] im Storage speichern.
    /// 5. Vorherigen Checkpoint gleicher Benennung entpinnen (falls alte Sequenznummer abweicht).
    /// 6. In-Memory Index aktualisieren und Dauer-Metrik protokollieren.
    pub async fn create_checkpoint(
        &self,
        name: &str,
        collection_id: &str,
        seq_no: u64,
        tx_id: TxId,
        metadata: serde_json::Value,
    ) -> Result<CheckpointMeta> {
        let start_nanos = self.clock.monotonic_nanos();
        validate_identifier("Checkpoint name", name)?;
        validate_identifier("Collection ID", collection_id)?;

        let meta = CheckpointMeta {
            name: name.to_string(),
            collection_id: collection_id.to_string(),
            seq_no,
            tx_id,
            metadata,
            created_at: self.monotonic_timestamp_ms(),
        };

        let _guard = self.write_lock.lock().await;

        let old_checkpoint = self.get_checkpoint_internal(name).await?;

        self.save_checkpoint_with_pin_guard(&meta, seq_no, start_nanos)
            .await?;

        if let Some(old) = old_checkpoint {
            if old.seq_no != seq_no {
                if let Err(e) = self.storage.unpin_checkpoint(old.seq_no).await {
                    tracing::warn!(
                        old_seq = old.seq_no,
                        "Konnte alten Checkpoint nicht entpinnen: {e}"
                    );
                }
                self.index.write().remove_by_seq(old.seq_no);
            }
        }

        self.index.write().insert(meta.clone());
        self.record_duration_metric(start_nanos, "commit");

        Ok(meta)
    }

    fn record_duration_metric(&self, start_nanos: u64, status: &'static str) {
        if let Some(ref sink) = self.metrics_sink {
            let elapsed_nanos = self.clock.monotonic_nanos().saturating_sub(start_nanos);
            let elapsed = elapsed_nanos as f64 / 1_000_000_000.0;
            sink.record_histogram(
                "checkpoint_duration_seconds",
                elapsed,
                &[("status", status)],
            );
        }
    }

    async fn save_checkpoint_with_pin_guard(
        &self,
        meta: &CheckpointMeta,
        seq_no: u64,
        start_nanos: u64,
    ) -> Result<()> {
        let pin_guard = PinGuard::pin(
            Arc::clone(&self.storage),
            seq_no,
            Arc::clone(&self.orphan_registry),
        )
        .await?;

        if let Err(e) = self.save_checkpoint_internal(meta.clone()).await {
            if let Err(unpin_err) = pin_guard.unpin().await {
                tracing::warn!(
                    seq = seq_no,
                    "Failed to unpin new checkpoint after save failure: {unpin_err}"
                );
            }
            self.record_duration_metric(start_nanos, "rollback");
            return Err(e);
        }

        pin_guard.defuse();
        Ok(())
    }

    // ANCHOR[contextra-checkpoint:STO-007]
    /// Deletes a persistent checkpoint by name.
    ///
    /// # Ablauf von `drop_checkpoint`:
    /// 1. Bezeichner validieren und `write_lock` holen.
    /// 2. Checkpoint laden.
    /// 3. Eindeutige interne TxId allozieren und Key aus Storage löschen.
    /// 4. Transaktion committen (bei Fehlern Rollback).
    /// 5. Sequenznummer im Storage entpinnen.
    /// 6. Eintrag aus dem In-Memory-Index entfernen.
    pub async fn drop_checkpoint(&self, name: &str) -> Result<()> {
        validate_identifier("Checkpoint name", name)?;
        let _guard = self.write_lock.lock().await;

        if let Some(checkpoint) = self.get_checkpoint_internal(name).await? {
            // 1. Zuerst aus Storage löschen (mit eindeutiger TxId)
            let key = format!("{}:checkpoint:{}", self.namespace, name);

            // FIX CHK-002: Generiere eine eindeutige TxId statt INTERNAL_BASE
            let unique_tx = self.allocate_tx().await?;

            if let Err(e) = self.storage.delete(unique_tx, key.as_bytes()).await {
                if let Err(rb_err) = self.storage.rollback(unique_tx).await {
                    tracing::warn!(tx = ?unique_tx, error = %rb_err, "Storage rollback failed during drop_checkpoint delete");
                }
                return Err(e);
            }
            if let Err(e) = self.storage.commit(unique_tx).await {
                if let Err(rb_err) = self.storage.rollback(unique_tx).await {
                    tracing::warn!(tx = ?unique_tx, error = %rb_err, "Storage rollback failed during drop_checkpoint commit");
                }
                return Err(e);
            }

            // 2. Erst nach erfolgreichem Storage-Delete entpinnen
            self.storage.unpin_checkpoint(checkpoint.seq_no).await?;

            // 3. Cache bereinigen
            self.index.write().remove_by_name(&checkpoint.name);
        }
        Ok(())
    }

    /// Helper for internal saving logic. Uses name as key for uniqueness.
    async fn save_checkpoint_internal(&self, meta: CheckpointMeta) -> Result<()> {
        let key = format!("{}:checkpoint:{}", self.namespace, meta.name);
        let manifest = CheckpointManifest::new(meta.clone(), vec!["storage".to_string()])?;
        let value = serde_json::to_vec(&manifest)
            .map_err(|e| ContextraError::Serialization(e.to_string().into()))?;

        let tx = self.allocate_tx().await?;
        if let Err(e) = self.storage.put(tx, key.as_bytes(), &value).await {
            if let Err(rb_err) = self.storage.rollback(tx).await {
                tracing::warn!(tx = ?tx, error = %rb_err, "Storage rollback failed during save_checkpoint_internal put");
            }
            return Err(e);
        }
        if let Err(e) = self.storage.commit(tx).await {
            if let Err(rb_err) = self.storage.rollback(tx).await {
                tracing::warn!(tx = ?tx, error = %rb_err, "Storage rollback failed during save_checkpoint_internal commit");
            }
            return Err(e);
        }

        // In-Memory Cache aktualisieren
        self.index.write().insert(meta);
        Ok(())
    }

    /// Internal helper to get checkpoint by name without extra locking.
    async fn get_checkpoint_internal(&self, name: &str) -> Result<Option<CheckpointMeta>> {
        // Erst O(1) In-Memory Name-Index prüfen (unter EINEM Read-Lock)
        if let Some(cp) = self.index.read().get_by_name(name) {
            return Ok(Some(cp.clone()));
        }

        // Storage direkt fragen
        let key = format!("{}:checkpoint:{}", self.namespace, name);
        match self.storage.get(key.as_bytes()).await? {
            Some(bytes) => {
                let meta =
                    if let Ok(manifest) = serde_json::from_slice::<CheckpointManifest>(&bytes) {
                        manifest.verify()?;
                        manifest.meta
                    } else {
                        serde_json::from_slice::<CheckpointMeta>(&bytes)
                            .map_err(|e| ContextraError::Serialization(e.to_string().into()))?
                    };
                self.index.write().insert(meta.clone());
                Ok(Some(meta))
            }
            None => Ok(None),
        }
    }

    // ANCHOR[contextra-checkpoint:STO-008]
    /// Listet alle persistent gespeicherten Checkpoints im konfigurierten Namespace auf.
    ///
    /// # Ablauf von `list_checkpoints`:
    /// 1. Präfix-Scan auf der Storage-Engine für `{namespace}:checkpoint:` ausführen.
    /// 2. System-Zähler-Schlüssel (`__sys_tx_counter__`) überspringen.
    /// 3. Manifeste verifizieren und Metadaten deserialisieren.
    /// 4. In-Memory Index mit den Ergebnissen synchronisieren.
    /// 5. Aufsteigend nach Sequenznummer sortiert zurückgeben.
    pub async fn list_checkpoints(&self) -> Result<Vec<CheckpointMeta>> {
        let prefix = format!("{}:checkpoint:", self.namespace);
        let entries: Vec<contextra_ports::KvPair> =
            self.storage.scan_prefix(prefix.as_bytes()).await?;

        let mut result = Vec::with_capacity(entries.len());
        for (key_bytes, value_bytes) in entries {
            if key_bytes.ends_with(b":__sys_tx_counter__") {
                continue;
            }
            let meta =
                if let Ok(manifest) = serde_json::from_slice::<CheckpointManifest>(&value_bytes) {
                    manifest.verify()?;
                    manifest.meta
                } else {
                    serde_json::from_slice::<CheckpointMeta>(&value_bytes)
                        .map_err(|e| ContextraError::Serialization(e.to_string().into()))?
                };
            result.push(meta);
        }

        // Cache synchronisieren
        {
            let mut idx = self.index.write();
            idx.clear();
            for meta in &result {
                idx.insert(meta.clone());
            }
        }

        result.sort_by_key(|m| m.seq_no);
        Ok(result)
    }

    /// Ruft einen Checkpoint nach Namen ab.
    pub async fn get_checkpoint(&self, name: &str) -> Result<Option<CheckpointMeta>> {
        validate_identifier("Checkpoint name", name)?;
        self.get_checkpoint_internal(name).await
    }

    // ANCHOR[contextra-checkpoint:STO-009]
    /// Restores the system to a specific checkpoint by name.
    /// This will rollback the underlying storage to the transaction ID of the checkpoint.
    ///
    /// # Serialisierungsbarriere
    /// Wenn neuere committete Transaktionen (`last_tx > meta.tx_id`) existieren, schlägt die Wiederherstellung
    /// mit einem Fehler fehl.
    pub async fn restore_checkpoint(&self, name: &str) -> Result<CheckpointMeta> {
        validate_identifier("Checkpoint name", name)?;
        let _guard = self.write_lock.lock().await;

        let gate_epoch = self.gate.as_ref().map(|gate| gate.epoch());
        let meta = self
            .get_checkpoint_internal(name)
            .await?
            .ok_or(ContextraError::CheckpointNotFound)?;

        self.ensure_restore_allowed(name, &meta)?;

        let last_tx = self.storage.last_tx_id().await?;
        if last_tx > meta.tx_id {
            return Err(ContextraError::Transaction(format!(
                "Serialization barrier violation: Cannot restore checkpoint '{}' at TxId {} because newer committed transaction TxId {} exists in storage",
                name,
                meta.tx_id.inner(),
                last_tx.inner()
            ).into()));
        }

        // The gate is memory-resident and may change while checkpoint metadata is loaded.
        // Recheck after async preparation, before the irreversible store rollback.
        if let (Some(gate), Some(epoch)) = (self.gate.as_ref(), gate_epoch) {
            if gate.epoch() != epoch {
                self.ensure_restore_allowed(name, &meta)?;
            }
        }

        // 1. Rollback storage state
        self.storage.rollback_to_tx(meta.tx_id).await?;

        // 2. Synchronize cache
        self.list_checkpoints().await?;

        Ok(meta)
    }

    fn ensure_restore_allowed(&self, name: &str, meta: &CheckpointMeta) -> Result<()> {
        if let Some(gate) = self.gate.as_ref().filter(|gate| gate.is_active()) {
            let key = format!("{}:checkpoint:{name}", self.namespace);
            if gate
                .check_version(key.as_bytes(), contextra_types::Seq(meta.seq_no))
                .is_blocked()
            {
                return Err(ContextraError::Erased);
            }
        }
        Ok(())
    }

    /// Liefert eine Referenz auf die Orphan-Registry.
    pub fn orphan_registry(&self) -> &Arc<InstanceOrphanRegistry> {
        &self.orphan_registry
    }

    /// Flusht die Orphan-Registry asynchron auf Platte.
    pub async fn flush_orphan_registry(&self) -> Result<()> {
        self.orphan_registry
            .flush_orphan_registry()
            .await
            .map_err(|e| {
                ContextraError::Internal(format!("Failed to flush orphan registry: {e}").into())
            })
    }

    /// Führt einen expliziten Flush der Orphan-Registry beim Herunterfahren durch.
    pub async fn shutdown(&self) -> Result<()> {
        self.flush_orphan_registry().await
    }

    /// Alias für `shutdown()`. Führt einen kontrollierten Flush beim Schließen aus.
    pub async fn close(&self) -> Result<()> {
        self.shutdown().await
    }

    /// Registriert einen verwaisten Sequenz-Pin.
    pub fn register_pinned_seq_no_orphan(&self, orphan: PinnedSeqNoOrphan) {
        self.orphan_registry.register_orphan_sync(orphan);
    }

    /// Registriert einen verwaisten Checkpoint.
    pub fn register_orphaned_checkpoint(&self, cp: StateCheckpoint) {
        self.orphan_registry.register_checkpoint_sync(cp);
    }

    /// Liefert alle verwaisten Checkpoints.
    pub fn get_orphaned_checkpoints(&self) -> Vec<StateCheckpoint> {
        self.orphan_registry.get_orphaned_checkpoints()
    }

    /// Löscht einen verwaisten Checkpoint anhand seiner Transaktions-ID.
    pub fn clear_orphaned_checkpoint(&self, tx_id: TxId) {
        self.orphan_registry.clear_orphaned_checkpoint(tx_id);
    }

    /// Löscht alle verwaisten Checkpoints.
    pub fn clear_all_orphaned_checkpoints(&self) {
        self.orphan_registry.clear_all();
    }

    // ANCHOR[contextra-checkpoint:STO-010]
    /// Recovers all registered/persisted orphaned sequence pins (ADR-052).
    ///
    /// # Ablauf von `recover_orphaned_pins`:
    /// 1. Liste verwaister Pins aus der Orphan-Registry abrufen.
    /// 2. Für jeden Pin `storage.unpin_checkpoint` aufrufen.
    /// 3. Bei Erfolg aus der Registry entfernen.
    /// 4. Liste der entpinnten Sequenznummern zurückliefern.
    pub async fn recover_orphaned_pins(&self) -> Result<Vec<PinId>> {
        let orphans = self.orphan_registry.get_orphan_pins();
        let mut recovered = Vec::new();
        for orphan in orphans {
            if let Err(e) = self.storage.unpin_checkpoint(orphan.seq_no).await {
                tracing::warn!(pin_id = orphan.seq_no, error = %e, "Failed to unpin orphaned pin during recovery");
            } else {
                recovered.push(orphan.seq_no);
                self.orphan_registry.clear_orphan_pin(orphan.seq_no);
            }
        }
        Ok(recovered)
    }

    // ANCHOR[contextra-checkpoint:STO-011]
    /// Recovers all registered/persisted orphaned checkpoints during controlled startup or recovery.
    /// Checks the serialization barrier (`last_tx <= cp.tx_id`) before executing rollback.
    ///
    /// # Ablauf von `recover_orphaned_checkpoints`:
    /// 1. `write_lock` akquirieren.
    /// 2. Verwaiste Checkpoints abfragen.
    /// 3. Für jeden Checkpoint prüfen: `last_tx <= cp.tx_id`.
    /// 4. Wenn zulässig, `storage.rollback_to_tx(cp.tx_id)` ausführen.
    /// 5. Aus der Registry löschen.
    pub async fn recover_orphaned_checkpoints(&self) -> Result<Vec<TxId>> {
        let _guard = self.write_lock.lock().await;
        let orphans = self.get_orphaned_checkpoints();

        let mut recovered = Vec::new();
        let last_tx = self.storage.last_tx_id().await?;

        for cp in orphans {
            if last_tx <= cp.tx_id {
                if let Err(e) = self.storage.rollback_to_tx(cp.tx_id).await {
                    tracing::error!(tx_id = ?cp.tx_id, "Failed to recover orphaned checkpoint: {e}");
                } else {
                    recovered.push(cp.tx_id);
                    self.clear_orphaned_checkpoint(cp.tx_id);
                }
            } else {
                tracing::warn!(
                    tx_id = ?cp.tx_id,
                    last_tx = ?last_tx,
                    "Orphaned checkpoint skipped during recovery due to serialization barrier (newer transaction committed)"
                );
                self.clear_orphaned_checkpoint(cp.tx_id);
            }
        }

        Ok(recovered)
    }

    /// Creates a physical hardlink clone of all SSTable files visible for `seq_no` into `target_dir`.
    ///
    /// Delegates to [`DefaultHardlinkCloner`] while holding a snapshot pin in `snapshot_registry`.
    pub async fn create_hardlink_clone(
        &self,
        seq_no: u64,
        source_dir: &Path,
        target_dir: &Path,
        snapshot_pinner: &(dyn SnapshotPinner + '_),
    ) -> Result<HardlinkCloneResult> {
        let cloner = DefaultHardlinkCloner::new();
        cloner
            .clone_sstable_hardlinks(seq_no, source_dir, target_dir, snapshot_pinner)
            .await
    }
}

impl<S: contextra_ports::StorageEngine> CheckpointRegistry for PersistentCheckpointStore<S> {
    fn save_checkpoint<'a>(&'a self, meta: CheckpointMeta) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let _guard = self.write_lock.lock().await;
            self.save_checkpoint_internal(meta).await
        })
    }

    fn load_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<Option<CheckpointMeta>>> {
        Box::pin(async move {
            if let Some(meta) = self.index.read().get_by_seq(seq_no) {
                return Ok(Some(meta.clone()));
            }

            let all = self.list_checkpoints().await?;
            Ok(all.into_iter().find(|c| c.seq_no == seq_no))
        })
    }

    fn list_checkpoints<'a>(&'a self) -> BoxFuture<'a, Result<Vec<CheckpointMeta>>> {
        Box::pin(async move { self.list_checkpoints().await })
    }

    fn orphan_registry(&self) -> Option<&Arc<InstanceOrphanRegistry>> {
        Some(&self.orphan_registry)
    }

    fn recover_orphaned_pins<'a>(&'a self) -> BoxFuture<'a, Result<Vec<PinId>>> {
        Box::pin(async move { self.recover_orphaned_pins().await })
    }

    fn recover_orphaned_checkpoints<'a>(&'a self) -> BoxFuture<'a, Result<Vec<TxId>>> {
        Box::pin(async move { self.recover_orphaned_checkpoints().await })
    }

    fn flush_orphan_registry<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.flush_orphan_registry().await })
    }
}

impl<S: contextra_ports::StorageEngine> contextra_ports::CheckpointCoordinator
    for PersistentCheckpointStore<S>
{
    type Meta = CheckpointMeta;

    async fn create_named_checkpoint(
        &self,
        name: &str,
        collection_id: &str,
        seq_no: u64,
        tx_id: TxId,
        metadata: serde_json::Value,
    ) -> Result<Self::Meta> {
        self.create_checkpoint(name, collection_id, seq_no, tx_id, metadata)
            .await
    }

    async fn restore_named_checkpoint(&self, name: &str) -> Result<Self::Meta> {
        self.restore_checkpoint(name).await
    }

    async fn drop_named_checkpoint(&self, name: &str) -> Result<()> {
        self.drop_checkpoint(name).await
    }

    async fn list_named_checkpoints(&self) -> Result<Vec<Self::Meta>> {
        self.list_checkpoints().await
    }
}

impl<S: contextra_ports::StorageEngine> contextra_ports::Checkpoint
    for PersistentCheckpointStore<S>
{
    fn take_snapshot<'a>(&'a self, tx: TxId) -> BoxFuture<'a, Result<WorkflowState>> {
        Box::pin(async move {
            let seq_no = self.storage.last_seq_no().await?;
            Ok(WorkflowState {
                tx,
                graph_hash: *blake3::hash(format!("seq-{}", seq_no).as_bytes()).as_bytes(),
            })
        })
    }

    fn restore<'a>(&'a self, state: &'a WorkflowState) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            self.storage.rollback_to_tx(state.tx).await?;
            self.list_checkpoints().await?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests;
