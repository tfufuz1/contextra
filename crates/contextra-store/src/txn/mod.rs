#![deny(dead_code)]
#![warn(missing_docs)]
//! # Transaktionsschicht — Snapshot-Pins und Staging-Puffer (`SPEC §6.9`, `D-77`, `D-79`, `D-83`).
//!
//! Enthaelt [`SnapshotRegistry`] / [`SnapshotGuard`] fuer atomares `pin_current` / `gc_horizon`
//! sowie [`TxBuffer`] als shard-partitionierten Staging-Puffer. SSI (`ssi`, `seq_log`, `committed`)
//! wurde nach `D-83` durch First-Committer-Wins auf dem Dokument-Manifest ersetzt.

pub use contextra_types::{
    error::{self, ContextraError, Result},
    tombstone::{SeqBitTombstone, TombstoneSemanticsCheck},
    types::{self, DocId, TenantId, TxId, TOMBSTONE_BIT},
};

pub mod buffer;
pub mod pins;

pub use buffer::{IndexOp, StagedKey, StagedOpSize, TxBuffer};
pub use pins::{
    Blocker, ReapPolicy, Reaped, RegistrationId, RegistrationKind, RevokeReport, SnapshotGuard,
    SnapshotRegistry, SnapshotRegistryConfig,
};
