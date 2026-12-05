//! Persistenter, LSM-basierter invertierter Volltextindex mit MVCC-Snapshot-Isolation.
//!
//! # Ring-Zuordnung
//! Ring 0 (Kern).
//!
//! # Funktionsweise
//! Verwaltet Dokumente, Posting-Listen, Vorwärtsindex und BM25-Statistiken über dem
//! [`contextra_ports::StorageEngine`]-Port. Unterstützt Transaktionen (Staging, Commit, Rollback),
//! physische Bereinigung (Purge) und Verifikations-Scans.

mod index_struct;
pub mod scanner;
mod types;

#[cfg(test)]
pub(crate) mod tests;

pub use index_struct::InvertedIndex;
pub use scanner::{text_scanner, ParsedTextTarget, TextScanner};
pub(crate) use types::RemovedDocStats;
pub use types::{Language, TextIndexMetadata};
