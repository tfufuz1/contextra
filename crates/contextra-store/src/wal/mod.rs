//! Write-Ahead-Log-Modul (`MFW5`, `SPEC §6.3`, `D-81`, `I-1`, `I-9`..`I-14`).

#[cfg(feature = "fault-injection")]
pub mod fault;
#[cfg(not(contextra_loom))]
pub mod mfw5;

pub use contextra_crypto::crypto::KeyManager;
#[cfg(feature = "fault-injection")]
pub use fault::{Action, FaultGuard, Latch, TxMatch, WalFaults};

/// Maximale Größe eines einzelnen WAL-Frame-Payloads (64 MiB).
pub const MAX_WAL_ENTRY_SIZE: u32 = 64 * 1024 * 1024;
