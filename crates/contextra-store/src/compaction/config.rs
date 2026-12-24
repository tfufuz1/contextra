//! # Kompaktierungskonfiguration (Ring 1)
//!
//! Parameter fuer Ebenengroessen, Multiplikatoren und Tombstone-Grenzwerte.

// FILE-CONTEXT
// STAND: 2026-09-11T10:21:34Z (SESSION: 31ada253)
// ZWECK: Size-Tiered Compaction Strategy (STCS) für SSTables
// INVARIANTEN: Compaction bereinigt nur Tombstones, die von keinem gepinnten Snapshot mehr benötigt werden
// NICHT-OFFENSICHTLICH: Multi-Version-Merging behält die höchste Sequence Number
// SIEHE AUCH: lsm.rs, sstable.rs, DECISIONS.md

// Background compaction engine for the LSM-Tree.
//
// Implements a Size-Tiered Compaction Strategy (STCS):
// Groups SSTables by size class and merges groups that exceed a threshold.
// Tombstones are garbage-collected during merge when no active snapshot
// references them.

// INVARIANT: Background Compaction (STCS — Size-Tiered Compaction Strategy).
// ALGORITHMUS: Gruppiere SSTables nach Größenklasse → Merge wenn >= min_sstables_per_tier.
// TOMBSTONE-GC: Tombstones werden NUR bereinigt wenn seq < min_active_seqno (MVCC-SAFE).
// ATOMARER SWAP: Merge unter read-lock, SSTable-Liste swap unter write-lock.
// INVARIANTE-COMP-1: Merge-Iterator liest alle Kandidaten-SSTables vollständig. Kein Key-Value-Paar geht verloren.
// INVARIANTE-COMP-2: Tombstone-GC bereinigt Tombstones nur wenn seq < min_active_snapshot.
// INVARIANTE-COMP-3: Atomarer SSTable-Swap: Alte SSTables bleiben lesbar (über Arc) bis swap, neue Datei ist vollständig fsynced.
// LIFECYCLE: run_loop() -> maybe_compact() -> select_candidates() -> merge_sstables()
//
// Implements a Size-Tiered Compaction Strategy (STCS):
// Groups SSTables by size class and merges groups that exceed a threshold.
// Tombstones are garbage-collected during merge when no active snapshot
// references them.

// FILE-CONTEXT
// STAND: 2026-08-30T21:49:55Z (SESSION: 283abf0f)
// ZWECK:       STCS-Compaction-Engine (Size-Tiered Compaction Strategy)
// INVARIANTEN: Compaction must not block concurrent reads, tombstone GC safe with active snapshot min_seqno, atomic SSTable swap
// HOTSPOTS:    compact_sstables(), merge_sorted_iters()
// SIEHE AUCH:  crates/contextra-store/AGENTS.md

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Configuration for the compaction engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CompactionConfig {
    /// Minimum number of SSTables in a size tier to trigger compaction.
    pub min_sstables_per_tier: usize,
    /// Number of SSTables in L0 that trigger compaction.
    pub l0_compaction_trigger: usize,
    /// Size multiplier between adjacent levels (e.g., 10.0 for leveled compaction).
    pub level_size_multiplier: f64,
    /// Size ratio between adjacent tiers (e.g., 4.0 means each tier is ~4x the previous).
    pub size_ratio: f64,
    /// Interval between compaction checks.
    pub check_interval: Duration,
    /// Yield execution after this many entries during merge.
    pub yield_threshold: usize,
    /// Maximum memory (in bytes) to use for in-memory buffering during merge.
    pub max_memory_bytes: Option<u64>,
    /// Harte Obergrenze (in Bytes) für die VORAB-Schätzung des Merge-Peaks.
    /// `None` = unbegrenzt.
    pub max_peak_memory_bytes: Option<u64>,
    /// Maximale Wartezeit für die Laufzeit-Backpressure, bevor abgebrochen wird.
    pub max_backpressure_wait: Duration,
    /// I/O-Rate-Limit für Compaction-Merge-Writes (Token-Bucket, plattformneutral).
    /// `None` = unbegrenzt (Standard).
    /// Bei Aktivierung: Token-Bucket-Delay nach jedem Merge-Block AUSSERHALB
    /// aller MVCC-Write-Locks. Max. 100 ms Delay pro Iteration.
    /// Verhindert NVMe-Queue-Depth-Sättigung die P95-Lese-Latenz von hybrid_search() erhöht.
    pub max_io_bytes_per_second: Option<u64>,
    /// Maximale Fuel-Menge (CPU-Budget) für WASM MergeOperator Ausführung (Default: 10.000.000).
    pub merge_max_fuel: u64,
    /// Wall-Clock-Timeout für die Gesamtausführung eines Merge-Aufrufs (Default: 5s).
    pub merge_wall_clock_timeout: Duration,
    /// Spätestens so lange nach ihrer Entstehung verschwinden Grabsteine und abgelöste Fassungen
    /// (`INV-DELETE-5`): 7 Tage. Das Profil `Regulated` verkürzt auf 24 Stunden. Ein älterer
    /// Lese-Snapshot schiebt das auf.
    pub tombstone_deadline: Duration,
}

impl Default for CompactionConfig {
    fn default() -> Self {
        Self {
            min_sstables_per_tier: 6,
            l0_compaction_trigger: 6,
            level_size_multiplier: 10.0,
            size_ratio: 4.0,
            check_interval: Duration::from_secs(30),
            yield_threshold: 1000,
            max_memory_bytes: Some(128 * 1024 * 1024), // 128MB budget by default
            max_peak_memory_bytes: Some(256 * 1024 * 1024), // 256MB peak memory limit by default
            max_backpressure_wait: Duration::from_secs(30),
            max_io_bytes_per_second: None,
            merge_max_fuel: 10_000_000,
            merge_wall_clock_timeout: Duration::from_millis(5_000),
            tombstone_deadline: Duration::from_secs(
                contextra_types::PURGE_DEADLINE_HOURS_BASE as u64 * 3600,
            ),
        }
    }
}
