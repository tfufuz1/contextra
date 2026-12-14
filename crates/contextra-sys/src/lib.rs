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
//!   - `contextra-engine` (Transaktions- und Datenbankverwaltung)
//!   - `contextra-engine` (Such- und Indexierungs-Engine)
//!   - `contextra-store` (LSM-Speicher und WAL = Write-Ahead-Log)
//!   - `contextra-vector` (Vektorindex)
//!
//! ## Kernkomponenten
//! 1. [`acl_win32`]: Plattformspezifische Zugriffsbeschränkungen (DACL unter Windows, chmod `0600` und UID-Prüfung unter Unix).
//! 2. [`durability`]: Haltbare Dateisystem-Synchronisation (WAL/LSM fsync, fdatasync, F_FULLFSYNC, FlushFileBuffers, Handle-Poisoning).
//! 3. [`error`]: Strukturiertes Fehlermodell (`thiserror`, `#[non_exhaustive]`) mit maschinenlesbarem OS-Errno.
//! 4. [`mmap`]: Sichere Nur-Lese-Speicherabbildung (`mmap_readonly`, `SealedFile`, `SealedMap`) für Vektordaten und SSTables.
//! 5. [`posix`]: POSIX-Ressourcenlimits (`rlimit` für Dateideskriptoren) und Deskriptorumleitungen (`dup2`).

pub mod acl_win32;
pub mod dir;
pub mod dirlock;
pub mod durability;
pub mod durable;
pub mod error;
pub mod fsclass;
pub mod memory;
pub mod mmap;
pub mod posix;
mod probe;

/// Baukasten-Zielmodul `fsmeta`: Plattformspezifische Datei-ACLs und Eigentümerprüfungen.
pub mod fsmeta {
    pub use crate::acl_win32::{set_restrictive_file_acl, verify_file_acl_owner_only};
}

/// Baukasten-Zielmodul `map`: Sichere Speicherabbildung (INV-IO-1 / INV-ENCRYPT-REST-2).
pub mod map {
    pub use crate::mmap::{
        mmap_readonly, ReadOnlyMap, SealedFile, SealedMap, SealedReadOnly, Unsealed,
    };
}

// ANCHOR[contextra-sys:LIB-REEXPORT-001]
// Öffentliche Re-Exports für ergonomischen Direktzugriff durch übergeordnete Ringe (z. B. contextra-store, contextra-vector).
pub use acl_win32::{set_restrictive_file_acl, verify_file_acl_owner_only};
pub use dir::{sync_dir, DirSyncStatus, SyncDirError};
pub use dirlock::{DirLock, DIR_LOCK_FILE};
pub use durability::{
    atomic_rename_durable, durable_flush_file, write_all_durable, write_atomic, DurableFile,
};
pub use error::{Error, Result};
pub use fsclass::{classify_filesystem, SysFsClass};
pub use memory::physical_memory_bytes;
pub use mmap::{mmap_readonly, ReadOnlyMap, SealedFile, SealedMap, SealedReadOnly, Unsealed};
pub use posix::{available_space, ensure_fd_limit, reopen_and_dup2, set_fd_limit};
