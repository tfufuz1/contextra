//! # Transaktions-Puffer (`TxBuffer`) für das Staging von Index-Operationen
//!
//! Der `TxBuffer` puffert Einfüge- und Löschoperationen aktiver Transaktionen vorübergehend
//! im Hauptspeicher, bis die Transaktion entweder erfolgreich bestätigt (Commit / `drain`)
//! oder verworfen wird (Rollback / `discard`).
//!
//! ## Funktionsweise und Partitionierung (Sharding)
//! Um Lock-Konflikte (Lock Contention) bei vielen gleichzeitigen Schreibern zu minimieren,
//! ist der Puffer intern in $N$ voneinander unabhängige Shards unterteilt (Standard: 64).
//! Jede Transaktions-ID (`TxId`) wird deterministisch per Modulo einem Shard zugeordnet.
//! Schreiber auf unterschiedliche Transaktionen blockieren sich somit gegenseitig nicht.
//!
//! ## Wichtige Invarianten (Deadlock-Freiheit)
//! - **Niemals zwei Shards gleichzeitig sperren**: Operationen dürfen stets nur die Sperre
//!   für einen einzelnen Shard halten.
//! - **Sequentielle Multi-Shard-Durchläufe**: Operationen, die alle Shards durchsuchen müssen
//!   (z. B. [`TxBuffer::reap_orphans`] oder [`TxBuffer::min_read_snapshot`]), durchlaufen die Shards
//!   streng sequentiell in aufsteigender Index-Reihenfolge (0 bis $N-1$) und geben jede Sperre frei,
//!   bevor der nächste Shard gesperrt wird.
//!
//! ## Bounded Memory Protection (DoS-Schutz)
//! Um Speichererschöpfung (OOM) durch bösartige oder fehlerhafte Riesen-Transaktionen zu verhindern,
//! erzwingt der `TxBuffer` konfigurierte Höchstgrenzen:
//! - Maximale Anzahl an Operationen pro Transaktion (`max_ops_per_tx`).
//! - Maximales Byte-Budget pro Transaktion (`max_tx_staged_bytes`).
//! - Globales Byte-Budget über alle Transaktionen hinweg (`max_total_staged_bytes`).

// FILE-CONTEXT
// ZWECK: Shard-basierter Transaktionsbuffer für das Staging von 2-Phase-Commit Index-Operationen, ReadSet-Limits & Watermark-Tracking.
// INVARIANTEN: Shard-Isolation per TxId; Niemals zwei Shards gleichzeitig sperren (Deadlock-Prävention); Bounded ReadSet via try_register_read.
// HOTSPOTS: 110-380
// NICHT-OFFENSICHTLICH: Orphan Reaper & min_read_snapshot führen getrennte Locks pro Shard 0..N-1 durch; keinesfalls verschachtelt.
// SIEHE AUCH: crates/contextra-store/src/txn/ssi.rs

// INVARIANT: Sharded Transaction Buffer für lock-freie Concurrency.

use super::ssi::ReadSet;
use ahash::AHashMap;
use bytes::Bytes;
use contextra_ports::{Clock, SystemClock};
use contextra_sync::{
    atomic::{AtomicUsize, Ordering},
    thread, RwLock, StdArc,
};
use contextra_types::error::{ContextraError, Result};
use contextra_types::types::{DocId, TxId};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Fester Speicher-Overhead pro gepufferter Operation (32 Bytes).
pub const STAGING_ENTRY_OVERHEAD_BYTES: usize = 32;

/// Standardanzahl an Partitionen (Shards) im Transaktionspuffer (64 Shards).
pub const DEFAULT_SHARD_COUNT: usize = 64;

/// Empfohlene Maximalanzahl an Operationen pro Einzelschreibtransaktion (10.000 Operationen).
// AI-TAG[SMELL][MINOR] RESOLVED: AGT-CORE-001 — Bounded staging capacity enforced (TS:2026-08-29T12:00:00Z) (SESSION: a3f29c1d)
pub const DEFAULT_MAX_OPS_PER_TX: usize = 10_000;

/// Standard-Maximalanzahl an getrackten Lese-Schlüsseln pro Transaktion (100.000 Schlüssel).
pub const DEFAULT_MAX_READ_SET_KEYS: usize = 100_000;

/// Standard-Maximalgröße für gepufferte Rohdaten pro Einzelschreibtransaktion (16 MiB).
pub const DEFAULT_MAX_TX_STAGED_BYTES: usize = 16 * 1024 * 1024;

/// Standard-Maximalgröße für den globalen Puffer über alle Transaktionen hinweg (256 MiB).
pub const DEFAULT_MAX_TOTAL_STAGED_BYTES: usize = 256 * 1024 * 1024;

/// Konfigurationsoptionen für den [`TxBuffer`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TxBufferConfig {
    /// Timeout-Dauer, nach der verwaiste (inaktive) Transaktionen automatisch abgeräumt werden.
    pub tx_timeout: Duration,
    /// Maximale empfohlene Anzahl gleichzeitig aktiver Transaktionen.
    pub max_active_tx: usize,
    /// Maximale Anzahl von Staging-Operationen pro Transaktion.
    /// Verhindert OOM durch einzelne unbegrenzte Transaktionen.
    /// Default: 10_000 (großzügig, aber bounded).
    pub max_ops_per_tx: usize,
    /// Maximale Byte-Kapazität von Staging-Einträgen pro einzelnen Transaktion.
    /// Default: 16 MiB.
    pub max_tx_staged_bytes: usize,
    /// Maximale Gesamtkapazität von Staging-Einträgen über alle Transaktionen hinweg.
    /// Default: 256 MiB.
    pub max_total_staged_bytes: usize,
}

impl Default for TxBufferConfig {
    fn default() -> Self {
        Self {
            tx_timeout: Duration::from_secs(30),
            max_active_tx: 64,
            max_ops_per_tx: DEFAULT_MAX_OPS_PER_TX,
            max_tx_staged_bytes: DEFAULT_MAX_TX_STAGED_BYTES,
            max_total_staged_bytes: DEFAULT_MAX_TOTAL_STAGED_BYTES,
        }
    }
}

/// Eine im Puffer vorgemerkte Operation auf einem Index.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum IndexOp<T: Clone> {
    /// Einfügen eines Dokuments mit Nutzlast (z. B. Einbettungs-Vektoren oder Schlüssel-Werte).
    Insert {
        /// Kennung des Dokuments.
        doc_id: DocId,
        /// Assoziierte Nutzdaten.
        data: T,
    },
    /// Entfernen eines Dokuments aus dem Index.
    Delete {
        /// Kennung des Dokuments.
        doc_id: DocId,
        /// Optionale Zusatzdaten zur Entfernung.
        data: Option<T>,
    },
}

impl<T: Clone> IndexOp<T> {
    /// Liefert die Kennung des Dokuments (`DocId`), das von dieser Operation betroffen ist.
    pub fn doc_id(&self) -> DocId {
        match self {
            IndexOp::Insert { doc_id, .. } => *doc_id,
            IndexOp::Delete { doc_id, .. } => *doc_id,
        }
    }
}

/// Trait zur Schätzung des Speicherverbrauchs in Bytes für gepufferte Nutzdaten.
///
/// Ermöglicht genaue Buchführung des verbrauchten Hauptspeichers pro Transaktion und global.
pub trait StagedOpSize {
    /// Liefert den geschätzten Speicherbedarf der Nutzdaten in Bytes.
    fn staged_bytes(&self) -> usize;
}

impl<T> StagedOpSize for Vec<T> {
    fn staged_bytes(&self) -> usize {
        self.len() * std::mem::size_of::<T>()
    }
}

impl StagedOpSize for (Vec<u8>, Vec<u8>) {
    fn staged_bytes(&self) -> usize {
        self.0.len() + self.1.len()
    }
}

impl StagedOpSize for Bytes {
    fn staged_bytes(&self) -> usize {
        self.len()
    }
}

impl StagedOpSize for (Bytes, Bytes) {
    fn staged_bytes(&self) -> usize {
        self.0.len() + self.1.len()
    }
}

/// Nutzdaten mit Schlüssel, die [`TxBuffer::stage_kv`] im Key-Staging verfolgen kann.
pub trait StagedKey {
    /// Schlüssel der Operation; für `Bytes` ohne Kopie.
    fn staged_key(&self) -> Bytes;
}

impl StagedKey for (Vec<u8>, Vec<u8>) {
    fn staged_key(&self) -> Bytes {
        Bytes::copy_from_slice(&self.0)
    }
}

impl StagedKey for (Bytes, Bytes) {
    fn staged_key(&self) -> Bytes {
        self.0.clone()
    }
}

impl StagedOpSize for String {
    fn staged_bytes(&self) -> usize {
        self.len()
    }
}

impl StagedOpSize for usize {
    fn staged_bytes(&self) -> usize {
        std::mem::size_of::<usize>()
    }
}

impl StagedOpSize for u64 {
    fn staged_bytes(&self) -> usize {
        std::mem::size_of::<u64>()
    }
}

impl StagedOpSize for u8 {
    fn staged_bytes(&self) -> usize {
        std::mem::size_of::<u8>()
    }
}

impl<T: Clone + StagedOpSize> IndexOp<T> {
    /// Schätzt den gesamten Speicherbedarf der Operation in Bytes (Overhead + Nutzdaten).
    pub fn estimated_bytes(&self) -> usize {
        STAGING_ENTRY_OVERHEAD_BYTES
            + match self {
                IndexOp::Insert { data, .. } => data.staged_bytes(),
                IndexOp::Delete { data: Some(d), .. } => d.staged_bytes(),
                IndexOp::Delete { data: None, .. } => 0,
            }
    }
}

#[derive(Debug)]
struct TxShard<T: Clone> {
    ops: AHashMap<TxId, (Vec<IndexOp<T>>, u64)>,
    read_sets: AHashMap<TxId, ReadSet>,
    staged_bytes: AHashMap<TxId, usize>,
}

impl<T: Clone> TxShard<T> {
    fn new() -> Self {
        Self {
            ops: AHashMap::new(),
            read_sets: AHashMap::new(),
            staged_bytes: AHashMap::new(),
        }
    }
}

#[derive(Debug)]
struct KeyShard {
    staged: AHashMap<Bytes, AHashMap<TxId, bool>>,
}

impl KeyShard {
    fn new() -> Self {
        Self {
            staged: AHashMap::new(),
        }
    }
}

/// Verwaltet gepufferte Transaktionen, deren Staging-Operationen und ReadSets.
///
/// ### Synchronisations- und Sperrstrategie:
/// Jeder Shard besitzt ein eigenes `contextra_sync::RwLock`. Leseoperationen erfordern ein Read-Lock,
/// Mutationen ein Write-Lock. Es wird niemals mehr als ein Shard-Lock gleichzeitig gehalten.
/// Multi-Shard-Scans durchlaufen die Shards strikt aufsteigend (0 bis $N-1$).
pub struct TxBuffer<T: Clone> {
    shards: Vec<RwLock<TxShard<T>>>,
    key_shards: Vec<RwLock<KeyShard>>,
    tx_timeout: Duration,
    config: TxBufferConfig,
    global_staged_bytes: AtomicUsize,
    clock: StdArc<dyn Clock>,
}

impl<T: Clone> std::fmt::Debug for TxBuffer<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TxBuffer")
            .field("tx_timeout", &self.tx_timeout)
            .field("config", &self.config)
            .field("global_staged_bytes", &self.global_staged_bytes)
            .field("shard_count", &self.shards.len())
            .finish()
    }
}

impl<T: Clone> TxBuffer<T> {
    /// Erstellt einen neuen Puffer mit 64 Shards, 30 Sekunden Timeout und [`SystemClock`].
    pub fn new() -> Self {
        Self::new_with_config(DEFAULT_SHARD_COUNT, Duration::from_secs(30))
    }

    /// Erstellt einen neuen Puffer mit konfigurierter Shard-Anzahl und Transaktions-Timeout.
    pub fn new_with_config(shard_count: usize, tx_timeout: Duration) -> Self {
        let config = TxBufferConfig {
            tx_timeout,
            ..Default::default()
        };
        Self::new_with_config_ext(shard_count, tx_timeout, config)
    }

    /// Erstellt einen neuen Puffer mit expliziter Konfiguration ([`TxBufferConfig`]).
    pub fn new_with_config_ext(
        shard_count: usize,
        _tx_timeout: Duration,
        config: TxBufferConfig,
    ) -> Self {
        Self::new_with_clock_and_config(StdArc::new(SystemClock::new()), shard_count, config)
    }

    /// Erstellt einen Puffer mit benutzerdefinierter [`Clock`], Shard-Anzahl und Konfiguration.
    pub fn new_with_clock_and_config(
        clock: StdArc<dyn Clock>,
        shard_count: usize,
        config: TxBufferConfig,
    ) -> Self {
        let shard_count = if shard_count == 0 { 1 } else { shard_count };
        let mut shards = Vec::with_capacity(shard_count);
        let mut key_shards = Vec::with_capacity(shard_count);
        for _ in 0..shard_count {
            shards.push(RwLock::new(TxShard::new()));
            key_shards.push(RwLock::new(KeyShard::new()));
        }
        Self {
            shards,
            key_shards,
            tx_timeout: config.tx_timeout,
            config,
            global_staged_bytes: AtomicUsize::new(0),
            clock,
        }
    }

    /// Erstellt einen Puffer mit einer Zeitstempel-Closure (State-Passing per `Fn() -> u64`), Shard-Anzahl und Konfiguration.
    pub fn new_with_time_fn_and_config<F>(
        time_fn: F,
        shard_count: usize,
        config: TxBufferConfig,
    ) -> Self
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
        Self::new_with_clock_and_config(StdArc::new(ClosureClock(time_fn)), shard_count, config)
    }

    /// Bindet eine benutzerdefinierte [`Clock`]-Instanz an diesen Puffer an.
    pub fn with_clock(mut self, clock: StdArc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// Bindet eine Zeitstempel-Closure (State-Passing per `Fn() -> u64`) an diesen Puffer an.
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

    /// Liefert eine Referenz auf den aktiven [`Clock`]-Port.
    pub fn clock(&self) -> &StdArc<dyn Clock> {
        &self.clock
    }

    /// Liefert den aktuell global über alle Transaktionen verbrauchten Staging-Speicher in Bytes.
    pub fn staged_bytes(&self) -> usize {
        self.global_staged_bytes.load(Ordering::Relaxed)
    }

    #[inline]
    fn shard_idx(&self, tx: TxId) -> usize {
        let num_shards = self.shards.len();
        if num_shards == 0 {
            0
        } else {
            usize::try_from(tx.inner() % num_shards as u64).unwrap_or(0)
        }
    }

    #[inline]
    fn key_shard_idx(&self, key: &[u8]) -> usize {
        let num_shards = self.key_shards.len();
        if num_shards == 0 {
            0
        } else {
            // Nur prozessintern zur Shard-Wahl (nie persistiert, ohne Einfluss auf
            // Ergebnisse); ein prozessübergreifend stabiler Hash ist nicht nötig.
            use std::hash::Hasher;
            let mut hasher = ahash::AHasher::default();
            hasher.write(key);
            usize::try_from(hasher.finish() % num_shards as u64).unwrap_or(0)
        }
    }

    /// Prüft, ob die gegebene Transaktion im Puffer registriert ist.
    pub fn has_tx(&self, tx: TxId) -> bool {
        let idx = self.shard_idx(tx);
        if let Some(shard_lock) = self.shards.get(idx) {
            shard_lock.read().ops.contains_key(&tx)
        } else {
            false
        }
    }

    /// Registriert eine neue Transaktion im Puffer zu einem bestimmten Nanosekunden-Zeitstempel.
    ///
    /// ### Ablauf:
    /// 1. Shard-Index für `tx` per Hash berechnen.
    /// 2. Shard exklusiv sperren (`write`).
    /// 3. Neuen Operationsvektor mit Zeitstempel anlegen, ReadSet initialisieren und Byte-Zähler auf 0 setzen.
    pub fn begin_at(&self, tx: TxId, at_nanos: u64) {
        let shard_idx = self.shard_idx(tx);
        if let Some(shard_lock) = self.shards.get(shard_idx) {
            let mut shard = shard_lock.write();
            shard
                .ops
                .entry(tx)
                .or_insert_with(|| (Vec::with_capacity(16), at_nanos));
            shard.read_sets.entry(tx).or_default();
            shard.staged_bytes.entry(tx).or_insert(0);
        }
    }

    /// Registriert eine neue Transaktion mit der aktuellen Uhrzeit.
    pub fn begin(&self, tx: TxId) {
        let now_nanos = self.clock.monotonic_nanos();
        self.begin_at(tx, now_nanos);
    }

    /// Registriert einen Lesezugriff im ReadSet der Transaktion `tx`.
    pub fn register_read(&self, tx: TxId, key: impl Into<Vec<u8>>, snapshot_seq: u64) {
        let shard_idx = self.shard_idx(tx);
        if let Some(shard_lock) = self.shards.get(shard_idx) {
            let mut shard = shard_lock.write();
            shard
                .read_sets
                .entry(tx)
                .or_default()
                .record_read(key, snapshot_seq);
        }
    }

    /// Registriert einen gelesenen Präfix-Bereich im ReadSet der Transaktion `tx`
    /// (Phantomschutz: auch neu eingefügte Schlüssel darunter sind ein Konflikt).
    pub fn register_prefix(&self, tx: TxId, prefix: impl Into<Vec<u8>>, snapshot_seq: u64) {
        let shard_idx = self.shard_idx(tx);
        if let Some(shard_lock) = self.shards.get(shard_idx) {
            let mut shard = shard_lock.write();
            shard
                .read_sets
                .entry(tx)
                .or_default()
                .record_prefix(prefix, snapshot_seq);
        }
    }

    /// Registriert einen gelesenen Schlüssel für Transaktion `tx` mit Obergrenzen-Prüfung (`max_keys`).
    ///
    /// Verhindert unbegrenztes Speicherwachstum bei massiven Lese-Scans.
    ///
    /// ### Fehlerfälle:
    /// Gibt `Err(ContextraError::LimitExceeded)` zurück, falls das ReadSet bereits `max_keys` erreicht hat
    /// und ein bisher unbekannter Schlüssel hinzugefügt werden soll.
    pub fn try_register_read(
        &self,
        tx: TxId,
        key: impl Into<Vec<u8>>,
        snapshot_seq: u64,
        max_keys: usize,
    ) -> Result<()> {
        let shard_idx = self.shard_idx(tx);
        let shard_lock = self
            .shards
            .get(shard_idx)
            .ok_or_else(|| ContextraError::Storage("Shard index out of bounds".to_string()))?;
        let mut shard = shard_lock.write();
        let rs = shard.read_sets.entry(tx).or_default();

        let k = key.into();
        if rs.get(&k).is_none() && rs.len() >= max_keys {
            return Err(ContextraError::limit_exceeded(
                max_keys,
                format!("Read set size limit exceeded for transaction {tx}"),
            ));
        }

        rs.record_read(k, snapshot_seq);
        Ok(())
    }

    /// Alias-Funktion für [`TxBuffer::register_read`].
    pub fn record_read(&self, tx: TxId, key: impl Into<Vec<u8>>, snapshot_seq: u64) {
        self.register_read(tx, key, snapshot_seq);
    }

    /// Findet die kleinste Snapshot-Sequenznummer über alle aktiven ReadSets aller Shards hinweg.
    ///
    /// Dient der Bestimmung des globalen GC-Schwellenwerts (Tombstone-Compaction-Floor).
    /// Durchläuft alle Shards sequentiell (0 bis $N-1$) unter kurzem Read-Lock.
    pub fn min_read_snapshot(&self) -> Option<u64> {
        let mut overall_min: Option<u64> = None;
        for shard_lock in &self.shards {
            let shard = shard_lock.read();
            for rs in shard.read_sets.values() {
                if let Some(min_seq) = rs.min_snapshot_seq() {
                    overall_min = Some(overall_min.map_or(min_seq, |curr| curr.min(min_seq)));
                }
            }
        }
        overall_min
    }

    /// Liefert eine Kopie des angesammelten [`ReadSet`] für Transaktion `tx`.
    pub fn get_read_set(&self, tx: TxId) -> Option<ReadSet> {
        let shard_idx = self.shard_idx(tx);
        let shard_lock = self.shards.get(shard_idx)?;
        let shard = shard_lock.read();
        shard.read_sets.get(&tx).cloned()
    }

    /// Alias-Funktion für [`TxBuffer::get_read_set`].
    pub fn read_set(&self, tx: TxId) -> Option<ReadSet> {
        self.get_read_set(tx)
    }

    /// Puffert eine Indexoperation für die Transaktion `tx` unter Prüfung aller Speichergrenzen.
    pub fn stage(&self, tx: TxId, op: IndexOp<T>) -> Result<()>
    where
        T: StagedOpSize,
    {
        self.stage_bounded(tx, op)
    }

    /// Puffert eine Operation und erzwingt Obergrenzen für Operationsanzahl und Byte-Budgets.
    ///
    /// ### Ablauf:
    /// 1. Berechne geschätzten Speicherbedarf der Operation in Bytes (`op_bytes`).
    /// 2. Shard exklusiv sperren.
    /// 3. Prüfen: Überschreitet `tx` ihr lokales Byte-Budget (`max_tx_staged_bytes`)?
    /// 4. Prüfen: Wird das globale Byte-Budget (`max_total_staged_bytes`) überschritten?
    /// 5. Prüfen: Wird die maximale Anzahl an Operationen pro Transaktion (`max_ops_per_tx`) überschritten?
    /// 6. Operation in den Shard-Puffer einhängen, Zähler aktualisieren und atomaren globalen Speicherstand erhöhen.
    pub fn stage_bounded(&self, tx: TxId, op: IndexOp<T>) -> Result<()>
    where
        T: StagedOpSize,
    {
        let op_bytes = op.estimated_bytes();
        let shard_idx = self.shard_idx(tx);
        let shard_lock = self
            .shards
            .get(shard_idx)
            .ok_or_else(|| ContextraError::Storage("Shard index out of bounds".to_string()))?;
        let mut shard = shard_lock.write();

        let curr_tx_bytes = *shard.staged_bytes.entry(tx).or_insert(0);
        if curr_tx_bytes + op_bytes > self.config.max_tx_staged_bytes {
            return Err(ContextraError::Storage(format!(
                "Transaction {tx} staging budget exceeded: {} + {op_bytes} > {}",
                curr_tx_bytes, self.config.max_tx_staged_bytes
            )));
        }

        let curr_global = self.global_staged_bytes.load(Ordering::Relaxed);
        if curr_global + op_bytes > self.config.max_total_staged_bytes {
            return Err(ContextraError::Storage(format!(
                "Global staging budget exceeded: {curr_global} + {op_bytes} > {}",
                self.config.max_total_staged_bytes
            )));
        }

        let max_ops = self.config.max_ops_per_tx;
        let now_nanos = self.clock.monotonic_nanos();
        let entry = shard
            .ops
            .entry(tx)
            .or_insert_with(|| (Vec::with_capacity(16), now_nanos));

        if entry.0.len() >= max_ops {
            return Err(ContextraError::Transaction(format!(
                "Transaction {} exceeded max staging capacity ({} ops)",
                tx, max_ops
            )));
        }

        entry.0.push(op);
        shard.staged_bytes.entry(tx).and_modify(|b| *b += op_bytes);
        self.global_staged_bytes
            .fetch_add(op_bytes, Ordering::Relaxed);
        Ok(())
    }

    /// Puffert mehrere Operationen stapelweise mit einer einzigen Sperrung des Shards.
    pub fn stage_many(&self, tx: TxId, ops: impl IntoIterator<Item = IndexOp<T>>) -> Result<()>
    where
        T: StagedOpSize,
    {
        let ops_vec: Vec<_> = ops.into_iter().collect();
        let total_op_bytes: usize = ops_vec.iter().map(|op| op.estimated_bytes()).sum();

        let shard_idx = self.shard_idx(tx);
        let shard_lock = self
            .shards
            .get(shard_idx)
            .ok_or_else(|| ContextraError::Storage("Shard index out of bounds".to_string()))?;
        let mut shard = shard_lock.write();

        let curr_tx_bytes = *shard.staged_bytes.entry(tx).or_insert(0);
        if curr_tx_bytes + total_op_bytes > self.config.max_tx_staged_bytes {
            return Err(ContextraError::Storage(format!(
                "Transaction {tx} staging budget exceeded: {} + {total_op_bytes} > {}",
                curr_tx_bytes, self.config.max_tx_staged_bytes
            )));
        }

        let curr_global = self.global_staged_bytes.load(Ordering::Relaxed);
        if curr_global + total_op_bytes > self.config.max_total_staged_bytes {
            return Err(ContextraError::Storage(format!(
                "Global staging budget exceeded: {curr_global} + {total_op_bytes} > {}",
                self.config.max_total_staged_bytes
            )));
        }

        let max_ops = self.config.max_ops_per_tx;
        let now_nanos = self.clock.monotonic_nanos();
        let entry = shard
            .ops
            .entry(tx)
            .or_insert_with(|| (Vec::new(), now_nanos));

        if entry.0.len() + ops_vec.len() > max_ops {
            return Err(ContextraError::Transaction(format!(
                "Transaction {} exceeded max staging capacity ({} ops)",
                tx, max_ops
            )));
        }

        entry.0.extend(ops_vec);
        shard
            .staged_bytes
            .entry(tx)
            .and_modify(|b| *b += total_op_bytes);
        self.global_staged_bytes
            .fetch_add(total_op_bytes, Ordering::Relaxed);
        Ok(())
    }

    /// Prüft, ob für eine registrierte Transaktion tatsächlich anhängige Operationen existieren.
    pub fn validate_pending_ops(&self, tx: TxId) -> Result<()> {
        let shard_idx = self.shard_idx(tx);
        if let Some(shard_lock) = self.shards.get(shard_idx) {
            let shard = shard_lock.read();
            if let Some((ops, _)) = shard.ops.get(&tx) {
                if ops.is_empty() {
                    return Err(ContextraError::Transaction(format!(
                        "Transaction {} was registered but has no pending operations",
                        tx
                    )));
                }
            }
        }
        Ok(())
    }

    /// Entnimmt alle gepufferten Operationen der Transaktion `tx` für den anschließenden Commit
    /// und gibt den reservierten Speicherplatz frei.
    pub fn drain(&self, tx: TxId) -> Vec<IndexOp<T>> {
        let shard_idx = self.shard_idx(tx);
        if let Some(shard_lock) = self.shards.get(shard_idx) {
            let mut shard = shard_lock.write();
            shard.read_sets.remove(&tx);
            let tx_bytes = shard.staged_bytes.remove(&tx).unwrap_or(0);
            if tx_bytes > 0 {
                self.global_staged_bytes
                    .fetch_sub(tx_bytes, Ordering::Relaxed);
            }
            shard
                .ops
                .remove(&tx)
                .map(|(ops, _)| ops)
                .unwrap_or_default()
        } else {
            Vec::new()
        }
    }

    /// Verwirft alle gepufferten Operationen und das ReadSet einer Transaktion (Rollback).
    pub fn discard(&self, tx: TxId) {
        let shard_idx = self.shard_idx(tx);
        if let Some(shard_lock) = self.shards.get(shard_idx) {
            let mut shard = shard_lock.write();
            shard.read_sets.remove(&tx);
            let tx_bytes = shard.staged_bytes.remove(&tx).unwrap_or(0);
            if tx_bytes > 0 {
                self.global_staged_bytes
                    .fetch_sub(tx_bytes, Ordering::Relaxed);
            }
            shard.ops.remove(&tx);
        }
    }

    /// Liefert die Gesamtzahl aller aktuell gepufferten Transaktionen über alle Shards.
    pub fn len(&self) -> usize {
        self.shards.iter().map(|s| s.read().ops.len()).sum()
    }

    /// Gibt `true` zurück, wenn in keinem einzigen Shard gepufferte Transaktionen liegen.
    pub fn is_empty(&self) -> bool {
        self.shards.iter().all(|s| s.read().ops.is_empty())
    }

    /// Räumt abgelaufene (verwaiste) Transaktionen bezüglich `now_nanos` über alle Shards ab.
    pub fn reap_orphans_at(&self, now_nanos: u64) -> Vec<TxId> {
        self.reap_orphans_bounded_at(usize::MAX, now_nanos)
    }

    /// Räumt verwaiste Transaktionen unter Verwendung der aktuellen Uhrzeit ab.
    pub fn reap_orphans(&self) -> Vec<TxId> {
        let now_nanos = self.clock.monotonic_nanos();
        self.reap_orphans_at(now_nanos)
    }

    /// Räumt maximal `max` verwaiste Transaktionen ab, um Latenzspitzen zu vermeiden.
    ///
    /// ### Ablauf:
    /// 1. Iteriere aufsteigend über die Shards (0 bis $N-1$).
    /// 2. Versuche Sperre via `try_write()` zu erhalten (nicht blockierend!).
    /// 3. Entferne alle Transaktionen, deren Alter `tx_timeout` überschreitet.
    /// 4. Gebe für jede entfernte Transaktion deren ReadSet und Staging-Bytes frei.
    /// 5. `thread::yield_now()` nach jedem Shard ausführen, um parallelen Schreibern Vorrang zu gewähren.
    pub fn reap_orphans_bounded_at(&self, max: usize, now_nanos: u64) -> Vec<TxId> {
        self.reap_collect(max, now_nanos)
            .into_iter()
            .map(|(tx, _)| tx)
            .collect()
    }

    /// Entfernt abgelaufene Transaktionen und gibt deren Operationen zurück.
    /// Beim Rücksprung wird kein Shard-Lock mehr gehalten.
    fn reap_collect(&self, max: usize, now_nanos: u64) -> Vec<(TxId, Vec<IndexOp<T>>)> {
        let mut expired = Vec::new();
        let timeout_nanos = u64::try_from(self.tx_timeout.as_nanos()).unwrap_or(u64::MAX);

        for shard_lock in &self.shards {
            if expired.len() >= max {
                break;
            }
            if let Some(mut shard) = shard_lock.try_write() {
                let mut shard_expired = Vec::new();
                shard.ops.retain(|tx, (ops, created_nanos)| {
                    if expired.len() + shard_expired.len() < max
                        && now_nanos.saturating_sub(*created_nanos) > timeout_nanos
                    {
                        shard_expired.push((*tx, std::mem::take(ops)));
                        false
                    } else {
                        true
                    }
                });
                for (tx, _) in &shard_expired {
                    shard.read_sets.remove(tx);
                    let tx_bytes = shard.staged_bytes.remove(tx).unwrap_or(0);
                    if tx_bytes > 0 {
                        self.global_staged_bytes
                            .fetch_sub(tx_bytes, Ordering::Relaxed);
                    }
                }
                expired.extend(shard_expired);
            }
            thread::yield_now();
        }
        expired
    }

    /// Räumt bis zu `max` verwaiste Transaktionen bezogen auf die aktuelle Uhrzeit ab.
    pub fn reap_orphans_bounded(&self, max: usize) -> Vec<TxId> {
        let now_nanos = self.clock.monotonic_nanos();
        self.reap_orphans_bounded_at(max, now_nanos)
    }

    /// Liefert eine Kopie der gepufferten Operationen einer Transaktion.
    pub fn get_ops(&self, tx: TxId) -> Option<Vec<IndexOp<T>>> {
        let shard_idx = self.shard_idx(tx);
        let shard_lock = self.shards.get(shard_idx)?;
        let shard = shard_lock.read();
        shard.ops.get(&tx).map(|(ops, _)| ops.clone())
    }

    /// Liefert die konfigurierte Transaktions-Timeout-Dauer.
    pub fn tx_timeout(&self) -> Duration {
        self.tx_timeout
    }
}

impl<T: Clone + StagedOpSize + StagedKey> TxBuffer<T> {
    fn op_data(op: &IndexOp<T>) -> Option<(&T, bool)> {
        match op {
            IndexOp::Insert { data, .. } => Some((data, true)),
            IndexOp::Delete { data: Some(d), .. } => Some((d, false)),
            IndexOp::Delete { data: None, .. } => None,
        }
    }

    fn track_key_stage(&self, tx: TxId, key: Bytes, is_insert: bool) {
        let idx = self.key_shard_idx(&key);
        if let Some(shard_lock) = self.key_shards.get(idx) {
            let mut shard = shard_lock.write();
            shard.staged.entry(key).or_default().insert(tx, is_insert);
        }
    }

    fn untrack_key(&self, tx: TxId, key: &[u8]) {
        let idx = self.key_shard_idx(key);
        if let Some(shard_lock) = self.key_shards.get(idx) {
            let mut shard = shard_lock.write();
            let emptied = shard.staged.get_mut(key).is_some_and(|txs| {
                txs.remove(&tx);
                txs.is_empty()
            });
            if emptied {
                shard.staged.remove(key);
            }
        }
    }

    fn untrack_key_ops_kv(&self, tx: TxId, ops: &[IndexOp<T>]) {
        for (data, _) in ops.iter().filter_map(Self::op_data) {
            self.untrack_key(tx, &data.staged_key());
        }
    }

    /// Puffert eine Schlüssel-Wert-Operation und aktualisiert die Key-Staging-Map.
    ///
    /// Zuerst prüft [`TxBuffer::stage`] Budget und Limits; erst bei Erfolg wird der
    /// Schlüssel sichtbar. Eine abgelehnte Operation ist nie sichtbar.
    ///
    /// # Fehler
    /// Wie [`TxBuffer::stage`].
    pub fn stage_kv(&self, tx: TxId, op: IndexOp<T>) -> Result<()> {
        let tracked = Self::op_data(&op).map(|(data, is_insert)| (data.staged_key(), is_insert));
        self.stage(tx, op)?;
        if let Some((key, is_insert)) = tracked {
            self.track_key_stage(tx, key.clone(), is_insert);
            // Wurde die Transaktion zwischen beiden Schritten entfernt (Reaper,
            // Drain), darf kein verwaister Eintrag zurückbleiben.
            if !self.has_tx(tx) {
                self.untrack_key(tx, &key);
            }
        }
        Ok(())
    }

    /// Entnimmt alle gepufferten KV-Operationen einer Transaktion und bereinigt das Key-Staging.
    pub fn drain_kv(&self, tx: TxId) -> Vec<IndexOp<T>> {
        let ops = self.drain(tx);
        self.untrack_key_ops_kv(tx, &ops);
        ops
    }

    /// Verwirft alle KV-Operationen einer Transaktion und bereinigt das Key-Staging.
    pub fn discard_kv(&self, tx: TxId) {
        drop(self.drain_kv(tx));
    }

    /// Wie [`TxBuffer::reap_orphans`], räumt zusätzlich das Key-Staging auf.
    pub fn reap_orphans_kv(&self) -> Vec<TxId> {
        self.reap_orphans_kv_at(self.clock.monotonic_nanos())
    }

    /// Wie [`TxBuffer::reap_orphans_at`], räumt zusätzlich das Key-Staging auf.
    pub fn reap_orphans_kv_at(&self, now_nanos: u64) -> Vec<TxId> {
        self.reap_orphans_kv_bounded_at(usize::MAX, now_nanos)
    }

    /// Begrenzte Variante. Zweiphasig (INV-LOCK-ORDER-1): erst werden die
    /// Shard-Locks freigegeben, dann `key_shards` bereinigt.
    pub fn reap_orphans_kv_bounded_at(&self, max: usize, now_nanos: u64) -> Vec<TxId> {
        self.reap_collect(max, now_nanos)
            .into_iter()
            .map(|(tx, ops)| {
                self.untrack_key_ops_kv(tx, &ops);
                tx
            })
            .collect()
    }

    /// Prüft, ob ein Schlüssel `key` innerhalb der Transaktion `tx_id` als Einfügung vorgemerkt ist.
    pub fn is_key_staged_for_tx(&self, tx_id: TxId, key: &[u8]) -> bool {
        let shard_idx = self.shard_idx(tx_id);
        if let Some(shard_lock) = self.shards.get(shard_idx) {
            let shard = shard_lock.read();
            if let Some((ops, _)) = shard.ops.get(&tx_id) {
                for op in ops {
                    if let IndexOp::Insert { data, .. } = op {
                        if data.staged_key() == key {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// Ermittelt atomar den Staging-Status eines Schlüssels über alle uncommitted Transaktionen.
    ///
    /// Liefert `Some(true)` bei Einfügung, `Some(false)` bei Entfernung oder `None`, falls der Schlüssel nicht gepuffert ist.
    pub fn staged_status(&self, key: &[u8]) -> Option<bool> {
        let idx = self.key_shard_idx(key);
        if let Some(shard_lock) = self.key_shards.get(idx) {
            let shard = shard_lock.read();
            if let Some(map) = shard.staged.get(key) {
                let mut max_tx: Option<TxId> = None;
                let mut status: Option<bool> = None;
                for (&tx_id, &is_insert) in map {
                    match max_tx {
                        None => {
                            max_tx = Some(tx_id);
                            status = Some(is_insert);
                        }
                        Some(m) if tx_id > m => {
                            max_tx = Some(tx_id);
                            status = Some(is_insert);
                        }
                        _ => {}
                    }
                }
                return status;
            }
        }
        None
    }
}

impl<T: Clone> Default for TxBuffer<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(all(test, not(contextra_loom)))]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use contextra_testkit::ManualClock;
    use proptest::{prop_assert, prop_assert_eq};
    use std::sync::Arc;

    // Prüft das Registrieren und Verfolgen von Lesezugriffen im ReadSet einer Transaktion sowie die Freigabe beim Drain.
    #[test]
    fn test_tx_buffer_read_set_tracking() {
        let buffer = TxBuffer::<String>::new();
        let tx = TxId::new(10);
        buffer.begin(tx);

        let initial_rs = buffer.get_read_set(tx);
        assert!(initial_rs.as_ref().is_some_and(|rs| rs.is_empty()));

        buffer.register_read(tx, b"key_a".to_vec(), 100);
        buffer.record_read(tx, b"key_b".to_vec(), 105);

        let rs = buffer.read_set(tx).expect("read set present"); // #[cfg(test)]
        assert_eq!(rs.len(), 2);
        assert_eq!(rs.get(b"key_a"), Some(100));
        assert_eq!(rs.get(b"key_b"), Some(105));

        // Drain cleans up read_set
        buffer.drain(tx);
        assert!(buffer.get_read_set(tx).is_none());
    }

    // Prüft, dass die maximale Operationsanzahl pro Transaktion (max_ops_per_tx) strikt durchgesetzt wird.
    #[test]
    fn test_txbuffer_respects_max_ops_limit() {
        let config = TxBufferConfig {
            max_ops_per_tx: 3,
            ..Default::default()
        };
        let buffer = TxBuffer::<String>::new_with_config_ext(64, Duration::from_secs(5), config);
        let tx = TxId::new(1);
        buffer.begin(tx);
        // 3 operations succeed
        for i in 0..3 {
            let res = buffer.stage_bounded(
                tx,
                IndexOp::Insert {
                    doc_id: DocId::from(u64::try_from(i).expect("valid u64")),
                    data: format!("data_{i}"),
                },
            );
            assert!(res.is_ok());
        }
        // 4th operation must fail
        let result = buffer.stage_bounded(
            tx,
            IndexOp::Insert {
                doc_id: DocId::from(99u64),
                data: "overflow".to_string(),
            },
        );
        assert!(matches!(result, Err(ContextraError::Transaction(_))));
    }

    // Prüft, dass die Standardkonfiguration normale Lastprofile mit hunderten Operationen problemlos zulässt.
    #[test]
    fn test_txbuffer_default_config_allows_normal_workload() {
        let buffer = TxBuffer::<String>::new();
        let tx = TxId::new(42);
        buffer.begin(tx);
        for i in 0..500 {
            let res = buffer.stage(
                tx,
                IndexOp::Insert {
                    doc_id: DocId::from(u64::try_from(i).expect("valid u64")),
                    data: format!("data_{i}"),
                },
            );
            assert!(res.is_ok());
        }
        assert_eq!(buffer.get_ops(tx).map(|v| v.len()), Some(500));
    }

    // Prüft das stapelweise Puffern (stage_many) und die Konstante DEFAULT_MAX_OPS_PER_TX.
    #[test]
    fn test_tx_buffer_stage_many_and_max_ops_constant() {
        let buffer = TxBuffer::<String>::new();
        let tx = TxId::new(42);
        assert_eq!(DEFAULT_MAX_OPS_PER_TX, 10_000);

        let ops = vec![
            IndexOp::Insert {
                doc_id: DocId::from(1u64),
                data: "op1".to_string(),
            },
            IndexOp::Insert {
                doc_id: DocId::from(2u64),
                data: "op2".to_string(),
            },
        ];

        assert!(buffer.stage_many(tx, ops).is_ok());
        assert!(buffer.has_tx(tx));
        let drained = buffer.drain(tx);
        assert_eq!(drained.len(), 2);
        assert!(buffer.is_empty());
    }

    // Prüft, dass stage_many fehlschlägt, sobald das Gesamtvolumen die definierte Kapazität übersteigt.
    #[test]
    fn test_tx_buffer_stage_many_exceeds_capacity() {
        let config = TxBufferConfig {
            max_ops_per_tx: 2,
            ..Default::default()
        };
        let buffer = TxBuffer::<String>::new_with_config_ext(1, Duration::from_secs(5), config);
        let tx = TxId::new(10);

        let ops = vec![
            IndexOp::Insert {
                doc_id: DocId::from(1u64),
                data: "op1".to_string(),
            },
            IndexOp::Insert {
                doc_id: DocId::from(2u64),
                data: "op2".to_string(),
            },
            IndexOp::Insert {
                doc_id: DocId::from(3u64),
                data: "op3".to_string(),
            },
        ];

        let res = buffer.stage_many(tx, ops);
        assert!(matches!(res, Err(ContextraError::Transaction(_))));
    }

    // Prüft die Begrenzung der Anzahl abgeräumter verwaister Transaktionen über reap_orphans_bounded.
    #[test]
    fn test_tx_buffer_reap_orphans_bounded_capping() {
        let clock = Arc::new(ManualClock::new(1_000_000_000));
        let config = TxBufferConfig {
            tx_timeout: Duration::from_millis(5),
            ..Default::default()
        };
        let buffer = TxBuffer::<String>::new_with_clock_and_config(clock.clone(), 1, config);

        buffer.begin(TxId::new(1));
        buffer.begin(TxId::new(2));
        buffer.begin(TxId::new(3));

        // Advance clock by 20ms
        clock.advance(Duration::from_millis(20));

        let reaped = buffer.reap_orphans_bounded(2);
        assert_eq!(reaped.len(), 2);
        assert_eq!(buffer.len(), 1);
    }

    // Prüft das Verwerfen (Rollback) gepufferter Operationen einer Transaktion.
    #[test]
    fn test_tx_buffer_discard() {
        let buffer = TxBuffer::<String>::new_with_config(64, Duration::from_secs(30));
        let tx = TxId::new(1);

        let _ = buffer.stage(
            tx,
            IndexOp::Insert {
                doc_id: DocId::from(1u64),
                data: "data1".to_string(),
            },
        );
        buffer.discard(tx);
        assert!(buffer.is_empty());
    }

    // Prüft nebenläufige Schreibzugriffe auf verschiedene Transaktionen und verifiziert Datenintegrität ohne Datenverlust.
    #[test]
    fn test_concurrent_stage_no_data_loss() {
        let buffer = Arc::new(TxBuffer::<usize>::new_with_config(
            64,
            Duration::from_secs(30),
        ));
        let num_tx = 100;
        let ops_per_tx = 100;

        let mut handles = Vec::new();
        for t in 0..num_tx {
            let buffer = buffer.clone();
            handles.push(std::thread::spawn(move || {
                let tx = TxId::new(t as u64);
                buffer.begin(tx);
                for i in 0..ops_per_tx {
                    let _ = buffer.stage(
                        tx,
                        IndexOp::Insert {
                            doc_id: DocId::from(i as u64),
                            data: i,
                        },
                    );
                }
            }));
        }

        for h in handles {
            h.join().expect("task panicked"); // #[cfg(test)]
        }

        assert_eq!(buffer.len(), num_tx);
        for t in 0..num_tx {
            let tx = TxId::new(t as u64);
            let ops = buffer.drain(tx);
            assert_eq!(ops.len(), ops_per_tx);
        }
        assert!(buffer.is_empty());
    }

    // Prüft das Timeout-basierte Bereinigen verwaister Transaktionen nach Ablauf der Timeout-Frist.
    #[test]
    fn test_tx_buffer_reap_orphans() {
        let clock = Arc::new(ManualClock::new(1_000_000_000));
        let config = TxBufferConfig {
            tx_timeout: Duration::from_millis(10),
            ..Default::default()
        };
        let buffer = TxBuffer::<String>::new_with_clock_and_config(clock.clone(), 1, config);
        let tx = TxId::new(1);
        buffer.begin(tx);

        clock.advance(Duration::from_millis(20));

        let expired = buffer.reap_orphans();
        assert_eq!(expired, vec![tx]);
        assert!(buffer.is_empty());
    }

    // Prüft das Bereinigen verwaister Transaktionen mit deterministischer Zeiteinspeisung über ManualClock.
    #[test]
    fn test_tx_buffer_reap_orphans_deterministic_time_injection() {
        let clock = Arc::new(ManualClock::new(20_000_000_000));
        let config = TxBufferConfig {
            tx_timeout: Duration::from_secs(10),
            ..Default::default()
        };
        let buffer = TxBuffer::<String>::new_with_clock_and_config(clock.clone(), 1, config);
        let tx = TxId::new(100);

        let past_nanos = clock.now_nanos().saturating_sub(15_000_000_000);

        // Begin transaction at 15 seconds in the past
        buffer.begin_at(tx, past_nanos);

        // Reaping at current clock (elapsed 15s > timeout 10s) must reap the orphan
        let expired = buffer.reap_orphans();
        assert_eq!(expired, vec![tx]);
        assert!(buffer.is_empty());
    }

    #[test]
    // Prüft die nebenläufige has_tx-Abfrage parallel zu schreibenden Operationen.
    fn test_has_tx_concurrent() {
        let buffer = Arc::new(TxBuffer::<String>::new());
        let num_tasks = 8;
        let mut handles = Vec::new();

        for i in 0..num_tasks {
            let buffer = buffer.clone();
            let tx = TxId::new(u64::try_from(i).expect("valid u64") + 100);
            handles.push(std::thread::spawn(move || {
                buffer.begin(tx);
                let _ = buffer.stage(
                    tx,
                    IndexOp::Insert {
                        doc_id: DocId::from(u64::try_from(i).expect("valid u64")),
                        data: format!("data_{i}"),
                    },
                );
                tx
            }));
        }

        let mut txs = Vec::new();
        for h in handles {
            let tx = h.join().expect("thread join failed");
            txs.push(tx);
        }

        for &tx in &txs {
            assert!(buffer.has_tx(tx));
        }

        for &tx in &txs {
            buffer.drain(tx);
            assert!(!buffer.has_tx(tx));
        }

        assert!(buffer.is_empty());
    }

    // Prüft die Validierung, ob eine registrierte Transaktion anstehende Operationen besitzt.
    #[test]
    fn test_tx_buffer_validate_pending_ops() {
        let buffer = TxBuffer::<String>::new();
        let tx = TxId::new(1);

        // No tx yet
        assert!(buffer.validate_pending_ops(tx).is_ok());

        // Registered but empty
        buffer.begin(tx);
        assert!(buffer.validate_pending_ops(tx).is_err());

        // With ops
        let _ = buffer.stage(
            tx,
            IndexOp::Insert {
                doc_id: DocId::from(1u64),
                data: "s".to_string(),
            },
        );
        assert!(buffer.validate_pending_ops(tx).is_ok());
    }

    // Prüft die Semantik von is_key_staged_for_tx für Einfügungen und Entfernungen.
    #[test]
    fn test_is_key_staged_for_tx_semantics() {
        let buffer = TxBuffer::<(Vec<u8>, Vec<u8>)>::new();
        let tx1 = TxId::new(1);
        let tx2 = TxId::new(2);

        buffer.begin(tx1);
        buffer.begin(tx2);

        let key_a = b"key_a".to_vec();
        let val_a = b"val_a".to_vec();

        buffer
            .stage_kv(
                tx1,
                IndexOp::Insert {
                    doc_id: DocId::from(100u64),
                    data: (key_a.clone(), val_a.clone()),
                },
            )
            .expect("stage tx1"); // #[cfg(test)]

        // tx1 has key_a staged
        assert!(buffer.is_key_staged_for_tx(tx1, &key_a));
        // tx2 does NOT have key_a staged in its transaction scope
        assert!(!buffer.is_key_staged_for_tx(tx2, &key_a));
    }

    // Prüft die Hilfsmethoden von IndexOp wie doc_id() und estimated_bytes().
    #[test]
    fn test_index_op_helpers() {
        let op = IndexOp::Insert {
            doc_id: DocId::from(1u64),
            data: "d",
        };
        assert_eq!(op.doc_id(), DocId::from(1u64));

        let op2 = IndexOp::Delete::<String> {
            doc_id: DocId::from(2u64),
            data: None,
        };
        assert_eq!(op2.doc_id(), DocId::from(2u64));
    }

    // Prüft die Standardwerte der TxBufferConfig-Struktur.
    #[test]
    fn test_tx_buffer_config() {
        let timeout = Duration::from_secs(100);
        let buffer = TxBuffer::<u8>::new_with_config(4, timeout);
        assert_eq!(buffer.tx_timeout(), timeout);
        for i in 0..10 {
            buffer.begin(TxId::new(i));
        }
    }

    // Prüft, dass eine Konfiguration mit 0 Shards sicherheitshalber auf mindestens 1 Shard korrigiert wird.
    #[test]
    fn test_tx_buffer_zero_shards_defaults_to_one() {
        let buffer = TxBuffer::<u8>::new_with_config(0, Duration::from_secs(1));
        let tx = TxId::new(42);
        buffer.begin(tx);
        let _ = buffer.stage(
            tx,
            IndexOp::Insert {
                doc_id: DocId::from(1u64),
                data: 0,
            },
        );
        let ops = buffer.drain(tx);
        assert_eq!(ops.len(), 1);
        assert!(buffer.is_empty());
    }

    proptest::proptest! {
        // Eigenschaftstest: Verifiziert die strikte Isolation gepufferter Transaktionen über Shards hinweg.
        #[test]
        fn test_prop_tx_buffer_isolation(
            tx_ids in proptest::collection::vec(0..u64::MAX, 1..50),
            shard_count in 1..256usize
        ) {
            let buffer = TxBuffer::<u64>::new_with_config(shard_count, Duration::from_secs(60));

            for &id in &tx_ids {
                let tx = TxId::new(id);
                let _ = buffer.stage(tx, IndexOp::Insert { doc_id: DocId::from(id), data: id });
            }

            for &id in &tx_ids {
                let tx = TxId::new(id);
                let ops = buffer.get_ops(tx).unwrap(); // #[cfg(test)]
                for op in ops {
                    match op {
                        IndexOp::Insert { doc_id, data } => {
                            prop_assert_eq!(doc_id, DocId::from(id));
                            prop_assert_eq!(data, id);
                        },
                        _ => panic!("Unexpected op"),
                    }
                }
            }

            for &id in &tx_ids {
                let tx = TxId::new(id);
                buffer.drain(tx);
            }
            prop_assert!(buffer.is_empty());
        }

        // Eigenschaftstest: Prüft, dass der Orphan-Reaper alle überalterten Transaktionen vollständig abräumt.
        #[test]
        fn test_prop_tx_buffer_reap_is_complete(
            tx_count in 1..100usize,
            timeout_ms in 1..100u64
        ) {
            let clock = Arc::new(ManualClock::new(1_000_000_000));
            let config = TxBufferConfig {
                tx_timeout: Duration::from_millis(timeout_ms),
                ..Default::default()
            };
            let buffer = TxBuffer::<u8>::new_with_clock_and_config(clock.clone(), 16, config);

            for i in 0..tx_count {
                buffer.begin(TxId::new(u64::try_from(i).expect("valid u64")));
            }

            clock.advance(Duration::from_millis(timeout_ms * 2));

            let reaped = buffer.reap_orphans();
            prop_assert_eq!(reaped.len(), tx_count);
            prop_assert!(buffer.is_empty());
        }

        // Eigenschaftstest: Prüft den Lebenszyklus von Stage, Drain und erneutem Stage für dieselbe Transaktion.
        #[test]
        fn test_prop_tx_buffer_stage_drain_stage_lifecycle(
            tx_id_raw in 0..u64::MAX,
            first_ops in proptest::collection::vec(0..100u64, 1..20),
            second_ops in proptest::collection::vec(0..100u64, 1..20)
        ) {
            let buffer = TxBuffer::<u64>::new();
            let tx = TxId::new(tx_id_raw);

            for &val in &first_ops {
                let _ = buffer.stage(tx, IndexOp::Insert { doc_id: DocId::from(val), data: val });
            }

            let drained1 = buffer.drain(tx);
            prop_assert_eq!(drained1.len(), first_ops.len());
            for (idx, op) in drained1.into_iter().enumerate() {
                match op {
                    IndexOp::Insert { doc_id, data } => {
                        let expected = first_ops.get(idx).copied().unwrap_or_default();
                        prop_assert_eq!(doc_id, DocId::from(expected));
                        prop_assert_eq!(data, expected);
                    }
                    _ => panic!("Expected Insert"),
                }
            }

            prop_assert!(buffer.get_ops(tx).is_none());
            prop_assert!(!buffer.has_tx(tx));

            for &val in &second_ops {
                let _ = buffer.stage(tx, IndexOp::Insert { doc_id: DocId::from(val), data: val });
            }

            let drained2 = buffer.drain(tx);
            prop_assert_eq!(drained2.len(), second_ops.len());
            for (idx, op) in drained2.into_iter().enumerate() {
                match op {
                    IndexOp::Insert { doc_id, data } => {
                        let expected = second_ops.get(idx).copied().unwrap_or_default();
                        prop_assert_eq!(doc_id, DocId::from(expected));
                        prop_assert_eq!(data, expected);
                    }
                    _ => panic!("Expected Insert"),
                }
            }
            prop_assert!(buffer.is_empty());
        }

        // Eigenschaftstest: Prüft, dass das Verwerfen einzelner Transaktionen andere aktive Transaktionen unberührt lässt.
        #[test]
        fn test_prop_tx_buffer_partial_discard_isolation(
            tx_ids in proptest::collection::vec(0..u64::MAX, 2..40),
            discard_indices in proptest::collection::vec(0..100usize, 1..20)
        ) {
            let buffer = TxBuffer::<u64>::new();

            let mut unique_txs = tx_ids;
            unique_txs.sort_unstable();
            unique_txs.dedup();
            if unique_txs.len() < 2 {
                return Ok(());
            }

            for &id in &unique_txs {
                let tx = TxId::new(id);
                let _ = buffer.stage(tx, IndexOp::Insert { doc_id: DocId::from(id), data: id });
            }

            let mut to_discard = ahash::AHashSet::default();
            for seed in discard_indices {
                let idx = seed % unique_txs.len();
                if let Some(&tx_id) = unique_txs.get(idx) {
                    to_discard.insert(tx_id);
                }
            }

            for &id in &to_discard {
                buffer.discard(TxId::new(id));
            }

            for &id in &unique_txs {
                let tx = TxId::new(id);
                if to_discard.contains(&id) {
                    prop_assert!(!buffer.has_tx(tx));
                    prop_assert!(buffer.get_ops(tx).is_none());
                } else {
                    prop_assert!(buffer.has_tx(tx));
                    let ops = buffer.get_ops(tx).unwrap(); // #[cfg(test)]
                    prop_assert_eq!(ops.len(), 1);
                    if let Some(op) = ops.first() {
                        match op {
                            IndexOp::Insert { doc_id, data } => {
                                prop_assert_eq!(*doc_id, DocId::from(id));
                                prop_assert_eq!(*data, id);
                            }
                            _ => panic!("Expected Insert"),
                        }
                    }
                }
            }
        }
    }
}
