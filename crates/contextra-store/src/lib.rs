//! # contextra-store (Ring 1)
//!
//! Die Crate `contextra-store` implementiert das persistente LSM-Tree-Speichertriebwerk
//! (Log-Structured Merge-tree) für die Contextra-Plattform. Sie stellt die primäre
//! Datenspeicherebene bereit und bietet atomare Schreibvorgänge, Konsistenz
//! über Snapshots sowie Ausfallsicherheit durch Write-Ahead-Logging (WAL).
//!
//! ## Architektur & Datenpfad
//! - **Client / Transaktion:** Sendet atomare Schreiboperationen (Put, Delete) über Transaktionspuffer.
//! - **WAL (Write-Ahead-Log):** Persistiert alle Mutationen sequentiell auf Festplatte inklusive
//!   CRC-32 (IEEE) und HMAC-SHA256-Integritätsprüfung, bevor sie im RAM bestätigt werden.
//! - **MemTable:** Haltebereich im Arbeitsspeicher (geschardete BTreeMap), der schnelle
//!   Suchen und Einfügungen bei geordneten Sequenznummern ermöglicht.
//! - **Flush & SSTable:** Bei Erreichen von Größenschwellen wird die aktive MemTable eingefroren
//!   und asynchron als unveränderliche SSTable (Sorted String Table, Format V4 Standard) auf Platte geschrieben.
//! - **Compaction:** Hintergrundprozess, der SSTables hierarchisch (Leveled / Adaptive) zusammenführt,
//!   Tombstones bereinigt und Lese- sowie Speicherverstärkung minimiert.
//!
//! ## Sicherheitsinvariante
//! Die gesamte Crate erzwingt `#![forbid(unsafe_code)]` in Produktion. Es existieren keinerlei
//! `unsafe`-Blöcke im Produktionscode.
//!
//! ## Ring-Hierarchie & Abhängigkeiten
//! - **Ring 1 / Klasse B:** Kernkomponente des Storage-Bundles (`types`, `ports`, `mvcc`, `crypto`, `sys`, `store`).
//! - **Eingehende Abhängigkeiten:** Wird genutzt von `contextra-engine`, `contextra-db`,
//!   `contextra-checkpoint` und der übergeordneten Fassade `contextra`.
//! - **Ausgehende Abhängigkeiten:** Nutzt `contextra-types`, `contextra-ports`, `contextra-crypto`,
//!   `contextra-sys`, `contextra-mvcc`.

#![forbid(unsafe_code)]
#![deny(dead_code)]
// Loom-Profil: manifest/lsm/compaction sind ausgeblendet, ihre Nutzer damit toter Code.
// Nur unter cfg(loom); die Produktionsbuilds bleiben bei deny(dead_code).
#![cfg_attr(loom, allow(dead_code))]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable,
    clippy::indexing_slicing
)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )
)]

#[cfg(not(loom))]
pub mod compaction;
pub mod engine;
#[cfg(not(loom))]
pub mod erasure;
pub mod fsync;
#[cfg(not(loom))]
pub mod io_budget;
pub mod key_source;
#[cfg(not(loom))]
pub mod lsm;
#[cfg(not(loom))]
pub mod manifest;
#[cfg(not(loom))]
pub mod memtable;
#[cfg(not(loom))]
pub mod sstable;
pub(crate) mod sync;
#[cfg(not(loom))]
pub mod system_pressure;
#[cfg(not(loom))]
pub mod tenant_codec;
pub mod util;

/// Loom-Modell des Erasure-Gates: bindet nur `erasure/gate.rs` ein (ohne Kernel, der tokio braucht).
#[cfg(loom)]
#[path = "erasure/gate.rs"]
mod gate_model;

/// Oberfläche für die Loom-Tests in `tests/loom_*.rs` (nur `cfg(loom)`, INV-V1).
#[cfg(loom)]
pub mod loom_api;
pub mod wal;

pub use util::{RecordAuthenticator, RecordSealer, SealedEnvelope};

#[cfg(not(loom))]
pub use compaction::{
    adaptive::{
        AdaptiveCompactionPlan, AdaptiveCompactionPlanner, CompactionStrategy,
        CostBasedAdaptivePlanner, WorkloadMetrics, WorkloadMetricsSnapshot,
    },
    CompactionConfig, CompactionEngine, MergeOperator, TtlMetadata,
};
#[cfg(not(loom))]
pub use key_source::{KeyMaterialSource, OsKeyMaterialSource, StaticKeyMaterialSource};
#[cfg(not(loom))]
pub use lsm::{
    CommittedBatch, LsmConfig, LsmStorage, ObserverRegistry, RecoveryPolicy, WalEntryRef,
    WalObserver, WriteOrigin, DEFAULT_MAX_OBSERVER_LATENCY,
};
#[cfg(not(loom))]
pub use manifest::{Manifest, ManifestEntry};
#[cfg(not(loom))]
pub use system_pressure::{PressureLevel, SystemPressure, SystemPressureMonitor};
#[cfg(not(loom))]
pub use tenant_codec::{TenantKeyCodec, TenantScopedStorage};

pub mod io_seam;
#[cfg(not(loom))]
pub use erasure::{BootReport, StoreErasureConfig, StoreErasureKernel};
pub use io_seam::{RealFs, RealFsFile, StoreIo};
