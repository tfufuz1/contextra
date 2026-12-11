//! # `contextra-checkpoint` (Ring 1)
//!
//! Sicherung und Wiederherstellung eines Stores (Zielbild: `PLAN.md` §5, SPEC §6.7).
//!
//! Übergangsstand nach PLAN-Schritt 3: Das logische Zurückrollen (`rollback_to_tx`),
//! `CheckpointGuard`/`PinGuard` und die Orphan-Registry sind entfernt (Befunde CK-1, CK-2,
//! CK-3, CK-6; Produktentscheidung RF-5 „behalten, umbauen“). Auf dem append-only
//! `MFW5`-WAL konnte ein Zurückrollen unter die aktuelle `CommitSeq` nie gelingen.
//!
//! Verbleibend bis Schritt 5: [`CheckpointManifest`]/[`CheckpointMeta`] und der
//! Hardlink-Klon (CK-4), die dort durch `backup`/`restore` über einen `BackupSource`-Port
//! und `contextra-sys` ersetzt werden.
#![deny(dead_code)]
#![forbid(unsafe_code)]

mod hardlink_cloner;
mod manifest;
mod meta;

pub use hardlink_cloner::{
    CheckpointHardlinkCloner, DefaultHardlinkCloner, HardlinkCloneResult, SnapshotPinner,
};
pub use manifest::CheckpointManifest;
pub use meta::CheckpointMeta;
