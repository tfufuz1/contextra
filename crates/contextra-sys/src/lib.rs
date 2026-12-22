#![allow(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]
#![cfg_attr(
    test,
    allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)
)]
#![warn(missing_docs)]
#![doc = "Contextra Unsafe System Abstraction Crate (Ring 0 - Unsafe-Insel)"]

//! # Contextra-Sys: Low-Level-Systemabstraktionen und Unsafe-Insel (Ring 0)
//!
//! Dieses Modul bildet die hardware- und betriebssystemnahe Basis (Ring 0) für das Contextra-System.
//! Es kapselt alle systemweiten Zugriffe, die betriebssystemspezifische FFI-Aufrufe (Foreign Function Interface,
//! Schnittstelle zu betriebssystemeigenem C-Code) oder `unsafe`-Code erfordern, in sicheren, typisierten Rust-Schnittstellen.
//!
//! ## Ring-Zugehörigkeit und Architektur
//! - **Ring 0 (Kern / Unsafe-Insel):** Darf von höheren Ringen eingebunden werden, hängt selbst von keinen anderen
//!   Contextra-Crates ab.
//! - **Abhängigkeiten (ausgehend):** Keine internen Workspace-Abhängigkeiten. Externe Crates: `libc` (POSIX),
//!   `windows-sys` (Win32), `memmap2`, `thiserror`, `tracing`.
//! - **Eingehende Abhängigkeiten (wer nutzt contextra-sys):**
//!   - `contextra-store` (LSM-Speicher und WAL = Write-Ahead-Log)
//!   - `contextra-vector` (Vektorindex)
//!   - `contextra-engine` (erlaubte Kante)
//!   - `contextra-bench` (Messwerkzeug)
//!
//! ## Kernkomponenten
//! 1. Modul [`durable`]: die einzige Folge für atomares und dauerhaftes Schreiben.
//! 2. [`durability`]: `fsync`-Primitiv (`fdatasync`, `F_FULLFSYNC`, `FlushFileBuffers`) und
//!    Append-Handle mit Vergiftung (Sperre nach Fehler).
//! 3. [`mod@dir`] und [`dirlock`]: Verzeichnis-Sync und Verzeichnissperre.
//! 4. Modul [`mmap`]: Nur-Lese-Speicherabbildung.
//! 5. [`acl_win32`]: Eigentümer-Rechte (Unix `0600`, Windows-DACL).
//! 6. [`fsclass`], [`memory`], [`posix`]: Dateisystemklasse, RAM, FD-Limit, freier Platz.
//! 7. [`error`]: typisiertes Fehlermodell mit OS-Fehlernummer.
//! 8. [`vault`]: gesperrter, beim Freigeben genullter Speicher für Schlüsselmaterial.
//! 9. [`capabilities`]: gemessene Fähigkeiten von Kernel und Dateisystem.
//! 10. [`hardware_diag`]: nur lesende Diagnose der Speicherumgebung für `contextra doctor`.

pub mod acl_win32;
pub mod boot;
pub mod capabilities;
pub mod counting_alloc;
pub mod dir;
pub mod direct_io;
pub mod dirlock;
pub mod durability;
pub mod durable;
pub mod error;
pub mod fsclass;
pub mod hardware_diag;
pub mod memory;
pub mod mmap;
mod mounts;
pub mod posix;
mod probe;
pub mod vault;

// ANCHOR[contextra-sys:LIB-REEXPORT-001]
// Öffentliche Re-Exports für ergonomischen Direktzugriff durch übergeordnete Ringe (z. B. contextra-store, contextra-vector).
pub use acl_win32::{set_restrictive_file_acl, verify_file_acl_owner_only};
pub use boot::{boot_id, boot_sample, boottime_nanos, parse_boot_id_uuid, read_boot_id_from_path};
pub use capabilities::{KernelCapabilities, ProbeOutcome};
pub use dir::{sync_dir, DirSyncStatus, SyncDirError};
pub use direct_io::{
    fadvise_dontneed, fadvise_random, fallocate_reserve, fallocate_write_zeroes,
    open_direct_readonly, pread_aligned, pread_aligned_slice, pwritev2_dontcache, pwritev2_dsync,
    AlignedBuffer, IO_ALIGN,
};
pub use dirlock::{DirLock, DIR_LOCK_FILE};
pub use durability::{
    atomic_rename_durable, durable_flush_file, write_all_buffered_nosync, write_all_durable,
    write_atomic, DurableFile,
};
pub use error::{Error, Result};
pub use fsclass::{classify_filesystem, SysFsClass};
pub use hardware_diag::{diagnose_storage_env, StorageEnvReport, StorageHint};
pub use memory::physical_memory_bytes;
pub use mmap::{mmap_readonly, ReadOnlyMap, SealedFile, SealedMap, SealedReadOnly};
pub use posix::{available_space, ensure_fd_limit, set_fd_limit};
pub use vault::{
    LockedRegion, SysVaultError, VaultLockStatus, VaultPinPolicy, MAX_LOCKED_VAULT_BYTES,
};
