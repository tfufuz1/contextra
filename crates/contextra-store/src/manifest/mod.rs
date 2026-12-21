//! SSTable Manifest for append-only tracking of active SSTable sets.
// FILE-CONTEXT
// STAND: 2026-09-11
// ZWECK: Append-Only Manifest-Protokolldatei zur Verfolgung gültiger SSTables für Crash-Safety.
// INVARIANTEN: fsync NACH jedem Manifest-Eintrag; Add erst nach fsync der SSTable-Datei.

// WP-S6: Längen- und Offsetfelder im Format nie mit `as` abschneiden (`try_from` nutzen).
#![deny(clippy::cast_possible_truncation)]

mod core;
mod entry;
mod recovery;
mod rollover;
mod state;

#[cfg(test)]
mod tests;

pub use core::Manifest;
pub(crate) use core::StoreOpenKind;
pub use entry::{FusedFlushArtifacts, ManifestEntry, SegmentRef};
pub(crate) use state::wire_seq_to_commit;
#[cfg(any(test, feature = "test-hooks"))]
pub(crate) use state::ManifestState;

/// Maximum allowed payload size for a single manifest entry (1 MB).
pub const MAX_MANIFEST_ENTRY_SIZE: u32 = 1024 * 1024;

/// Default file size threshold (64 KB) to trigger MANIFEST rollover.
pub const DEFAULT_ROLLOVER_THRESHOLD_BYTES: u64 = 64 * 1024;
