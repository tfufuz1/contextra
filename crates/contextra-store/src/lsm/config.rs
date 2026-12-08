//! # LSM-Konfiguration (Ring 1)
//!
//! Konfiguriert Schwellenwerte fuer MemTable-Groesse, Flush-Intervalle und WAL-Pfade.

use crate::compaction::CompactionConfig;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

pub use contextra_types::DurabilityMode;

/// LSM storage configuration.
// SEC-001 — Erweitere LsmConfig um `encryption_passphrase` und AES-256.
// TEST: cargo test -p contextra-store test_encrypted_db_unreadable_without_key
// DONE: LsmConfig akzeptiert Passphrase, AES-256 wird für Disk-I/O verwendet.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
/// Configuration for the LSM storage engine.
pub struct LsmConfig {
    /// Path to the data directory.
    pub path: PathBuf,
    /// Maximum size of the memtable before flushing to disk.
    pub memtable_size_limit: usize,
    /// Maximum RAM usage for the storage engine in MB.
    pub max_ram_mb: u64,
    /// Timeout for transactions in the buffer.
    pub tx_timeout: Duration,
    /// Configuration for background compaction.
    pub compaction: CompactionConfig,
    /// Wird nie serialisiert (`DEC-14`).
    #[serde(skip_serializing)]
    pub encryption_passphrase: Option<String>,
    /// Obere Schranke (Mikrosekunden), die ein Group-Commit-Leader auf zusteigende
    /// Commits wartet (WP-S10, INV-W1). Der Leader wartet nur, solange weitere Commits
    /// gleichzeitig laufen, und bricht ab, sobald alle zugestiegen sind; ein Commit ohne
    /// nebenlaeufiges Gegenueber wartet auf **keinen** Timer.
    /// Effektive Mindestaufloesung des Timers: ca. 1 ms (tokio).
    /// `0` schaltet Gruppenbildung ab (`single_commit_path`, volle Serialisierung).
    pub group_commit_window_micros: u64,
    /// Sammelfenster des WAL-Flushers im LSM-Pfad in Mikrosekunden (WP-S10).
    /// `Some(0)` (Default): kein Warten auf leeren Kanal, nur `try_recv`-Drain.
    /// `None`: Default von `WalFlusherConfig` (100 us).
    pub wal_flusher_window_micros: Option<u64>,
    /// Number of shards for the block cache.
    /// Default is 64 (increased from 16 to reduce lock contention during concurrent BM25 range scans).
    pub block_cache_shards: usize,
    /// Wann ein bestätigter Commit dauerhaft ist.
    ///
    /// - `Synced` (Default): `fsync` je Batch.
    /// - `Buffered`: kein `fsync` je Commit; erst `flush()`/`close()` machen Daten
    ///   stromausfallsicher. Nach einem Stromausfall kann die Gap-Regel (`D-56`) ein
    ///   unvollständig geschriebenes Segment als Korruption melden.
    /// - `MemoryOnly`: keine Persistenz von Commits.
    pub durability_mode: DurabilityMode,
    /// Maximum capacity of committed write keys tracked in SSI validator before pruning or rejecting.
    /// Default is 1,000,000 keys.
    pub ssi_max_tracked_keys: usize,
    /// Optional Vfs instance for file operations.
    #[serde(skip)]
    pub vfs: Option<crate::io_seam::StoreIo>,
    /// Obere Schranke, wie lange `open()` auf eine belegte Verzeichnissperre wartet (WP-L1).
    ///
    /// Deckt den Fall „vorherige Instanz gedroppt, Hintergrund-Tasks beenden sich noch“ ab.
    /// Hält eine lebende Instanz die Sperre, schlägt `open()` nach dieser Frist mit
    /// „Datenverzeichnis bereits in Benutzung“ fehl. `Duration::ZERO`: genau ein Versuch.
    pub dir_lock_wait: Duration,
    /// Politik für ein mehrdeutiges WAL-Ende (`D-81`, `D-91`, `D-96`).
    #[serde(skip)]
    pub wal_tail_policy: crate::wal::mfw5::WalTailPolicy,
    /// Maximales Alter von Quarantäne-Dateien bevor `erase` weiterläuft (`D-91`, Default 7 Tage).
    pub quarantine_retention: Duration,
}

/// Startup handling for SSTables that are absent from an otherwise valid manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RecoveryPolicy {
    /// Move unknown SSTables into a durable quarantine directory.
    #[default]
    Quarantine,
    /// Abort startup and preserve the unknown files in place.
    Fail,
    /// Validate unknown SSTables with the reader and add them to the manifest.
    Adopt,
}

impl Default for LsmConfig {
    fn default() -> Self {
        Self {
            path: PathBuf::from("contextra_data"),
            memtable_size_limit: 64 * 1024 * 1024,
            max_ram_mb: 2048,
            tx_timeout: Duration::from_secs(60),
            compaction: CompactionConfig::default(),
            encryption_passphrase: None,
            group_commit_window_micros: 500,
            wal_flusher_window_micros: Some(0),
            block_cache_shards: 64,
            durability_mode: DurabilityMode::default(),
            ssi_max_tracked_keys: 1_000_000,
            vfs: None,
            dir_lock_wait: Duration::from_secs(2),
            wal_tail_policy: crate::wal::mfw5::WalTailPolicy::Quarantine,
            quarantine_retention: Duration::from_secs(7 * 24 * 3600),
        }
    }
}
