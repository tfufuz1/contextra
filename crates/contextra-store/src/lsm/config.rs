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
    /// Passphrase für `keys.hdr` (WPS-09, `D-63`); weder serialisiert noch deserialisiert
    /// (`DEC-14`). `SecretString` überschreibt den Inhalt beim Freigeben (SPEC R-2).
    #[serde(skip)]
    pub encryption_passphrase: Option<std::sync::Arc<contextra_crypto::SecretString>>,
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
    /// Dateisystem, Uhr und Zufall des Stores (ST-15); Default [`StoreEnv::system`].
    ///
    /// [`StoreEnv::system`]: crate::io_seam::StoreEnv::system
    #[serde(skip)]
    pub env: crate::io_seam::StoreEnv,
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
    /// Größe der Neuschreib-Reserve `RESERVE` (`D-98`, `D-176`, `D-201`); `0` (Default) schaltet sie ab.
    ///
    /// Mit Reserve führt `ENOSPC` beim WAL-Anhang zu `ReadOnlyDegraded` statt zu `Poisoned`.
    /// Empfohlen: [`DEFAULT_ERASE_RESERVE_BYTES`](crate::segments::DEFAULT_ERASE_RESERVE_BYTES).
    pub erase_reserve_bytes: u64,
    /// Lehnt Copy-on-Write-Dateisysteme (`btrfs`, `ZFS`) beim Öffnen fail-closed ab
    /// (`INV-ENOSPC-1`, `D-201`). Pflicht in `Micro`, `Edge` und `Regulated`.
    pub reject_cow_fs: bool,
    /// Erlaubt `tmpfs`/`ramfs` als Datenverzeichnis (nur Tests, Entwicklung; `B-55c`).
    ///
    /// Vorgabe `false`: `fsync` ist dort wirkungslos, der Store wäre nicht dauerhaft.
    pub allow_volatile_fs: bool,
    /// Commit-Bytes seit dem letzten Checkpoint, ab denen der Wartungspfad einen
    /// Hintergrund-Flush anstößt (`B-547`, `B-584`). `0` schaltet diese Auslösung ab.
    pub wal_checkpoint_max_bytes: u64,
    /// Optionales Einsatzprofil für profilabhängige Vorgaben (`RESERVE`-Fallback, `INV-ENOSPC-1`).
    /// `None` behält den bisherigen Standardwert ([`DEFAULT_ERASE_RESERVE_BYTES`]) bei.
    ///
    /// [`DEFAULT_ERASE_RESERVE_BYTES`]: crate::segments::DEFAULT_ERASE_RESERVE_BYTES
    #[serde(skip)]
    pub profile: Option<contextra_types::DeploymentProfile>,
    /// Internes Flag (`D-229` Teilschritt 5): aktiviert die Dokument-DEK-Versiegelung auf
    /// Schreibpfaden. Standard `false`; erst `AP3-8` schaltet die Versiegelung produktiv ein.
    #[serde(skip)]
    pub seal_documents_internal: bool,
}

/// Umgang mit `.sst`-Dateien, deren Namen der Store nicht vergeben hat.
///
/// Eigene, im `MANIFEST` nicht genannte SSTables entfernt das Öffnen immer: Sie sind Reste einer
/// nicht veröffentlichten Änderung, ihr Inhalt steht noch im WAL oder in den Eingaben. Übernommen
/// wird keine Datei, denn ins `MANIFEST` führt nur ein selbst geschriebener Beleg (`INV-PUB-1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RecoveryPolicy {
    /// Move unknown SSTables into a durable quarantine directory.
    #[default]
    Quarantine,
    /// Abort startup and preserve the unknown files in place.
    Fail,
}

impl LsmConfig {
    /// Ermittelt den Standard-Speicherbudget-Anteil (25 % des physischen RAM, mindestens 256 MiB, `SPEC §9.1`, `D-55`).
    pub fn default_max_ram_mb() -> u64 {
        contextra_sys::physical_memory_bytes()
            .map(|bytes| (bytes / (1024 * 1024) / 4).max(256))
            .unwrap_or(256)
    }
}

impl Default for LsmConfig {
    fn default() -> Self {
        Self {
            path: PathBuf::from("contextra_data"),
            memtable_size_limit: 64 * 1024 * 1024,
            max_ram_mb: Self::default_max_ram_mb(),
            tx_timeout: Duration::from_secs(60),
            compaction: CompactionConfig::default(),
            encryption_passphrase: None,
            wal_flusher_window_micros: Some(0),
            block_cache_shards: 64,
            durability_mode: DurabilityMode::default(),
            env: crate::io_seam::StoreEnv::system(),
            dir_lock_wait: Duration::from_secs(2),
            wal_tail_policy: crate::wal::mfw5::WalTailPolicy::Quarantine,
            quarantine_retention: Duration::from_secs(7 * 24 * 3600),
            erase_reserve_bytes: 0,
            reject_cow_fs: false,
            allow_volatile_fs: false,
            wal_checkpoint_max_bytes: crate::wal::mfw5::wal_checkpoint_max_bytes(
                contextra_types::DeploymentProfile::default(),
            ),
            profile: None,
            seal_documents_internal: false,
        }
    }
}
