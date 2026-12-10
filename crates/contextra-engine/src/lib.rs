//! # Modul: lib.rs
//!
//! **Zweck:** Zentrale Engine-Fassade (Ring 3, Klasse C).
//!
//! Implementiert den Zielpfad gemäß MSA v5.0 (`SPEC §4–§8`):
//! - `commit/`: Dokumentoperationen über genau ein `submit_commit` (`AP-2`)
//! - `apply/`: `EngineApplier` mit lock-freier `VisTable` und RAM-Sichten (`AP-3`)
//! - `search/`: `QueryScope`, parallele Signale (`rayon::join`), `fuse_weighted`,
//!   einmalige Hydration (`hydrate_once`), `SUPERSEDES` (`AP-5`…`AP-7`)
//! - `packer/`: deterministischer Kontext-Packer `recall` (`AP-12`)
//! - `erasure/`: G1-Gate `ErasureGate` und `EraseTarget` (`AP-13`)

#![forbid(unsafe_code)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::unreachable,
        clippy::indexing_slicing
    )
)]

pub mod apply;
pub mod collection;
pub mod commit;
pub mod engine;
pub mod erasure;
pub mod filter;
pub mod metrics_names;
pub mod packer;
pub mod search;

pub use collection::{
    BulkOutcome, CollectionHandle, ExplainResponse, LoadedDocument, SearchQuery, SearchResponse,
};
pub use commit::{DocumentWrite, ExpectedVersion, IngestChunk, WriteOutcome};
pub use contextra_store::lsm::DurabilityMode;
pub use contextra_store::record::{
    ChunkRecord, DocumentManifest, ManifestSource, MetadataScalar, RecordFlags,
};
pub use engine::{Engine, EngineConfig};
pub use erasure::{EraseOutcome, EraseStage, EraseTarget, ErasureConfig, ErasureGate};
pub use packer::{PackCandidate, PackOrder, RecallContext, RecallEvidence, RecallOptions};
pub use search::{
    DegradePolicy, FusedHit, HydratedHit, Principal, QueryScope, ScopeOpts, SignalHit,
};
