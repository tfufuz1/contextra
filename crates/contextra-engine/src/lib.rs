//! # Modul: lib.rs
//!
//! **Zweck:** Zentrale Engine-Fassade (Ring 3, Klasse C).
//!
//! Implementiert den Zielpfad gemäß `docs/SPEC.md`:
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

#[cfg(feature = "test-utils")]
pub mod apply;
#[cfg(not(feature = "test-utils"))]
pub(crate) mod apply;
pub(crate) mod collection;
pub(crate) mod commit;
pub mod compute_pool;
pub(crate) mod engine;
pub(crate) mod erasure;
#[cfg(feature = "decay-controller")]
pub mod maintenance;
pub(crate) mod packer;
pub mod relations;
pub(crate) mod sealed;
pub mod search;

#[cfg(contextra_engine_loom)]
pub use apply::vis_table::VisTable;
#[cfg(contextra_engine_loom)]
pub mod loom_cutover {
    pub use crate::apply::view_slot::{
        acquire_consistent_snapshot_with, ConsistentSnapshot, CutoverView, SnapshotPin, ViewSlot,
        ViewSlotCell, MAX_CUTOVER_RETRIES,
    };
    pub use crate::apply::views::CollectionView;
}
#[cfg(feature = "test-utils")]
pub use apply::EngineApplier;

pub use collection::{
    open_for_scan, BulkOutcome, CollectionHandle, ErasureMarks, ExplainResponse, LoadedDocument,
    RetiredBacklog, SearchQuery, SearchResponse, MAX_BATCH_DOCS, MAX_ERASE_BATCH_DOCS,
};
pub use commit::{DocumentWrite, ExpectedVersion, IngestChunk, WriteOutcome};
pub use contextra_crypto::{
    compute_witness_merkle_root, CallbackKeyProvider, CredentialFileProvider, DeletionProofInput,
    DeletionProofV4, KeyProvider, KeyResolveContext, PassphraseProvider, ProofException,
    SameDevicePolicy, SecretString, WitnessLeaf, DELETION_PROOF_VERSION, GUARANTEE_CRYPTO_ERASED,
    GUARANTEE_GATED, GUARANTEE_HW_ROOT_BACKED, GUARANTEE_PURGED, GUARANTEE_RESTRICTED_LEGAL_HOLD,
};
pub use contextra_store::lsm::DurabilityMode;
pub use contextra_store::record::{
    ChunkRecord, DocumentManifest, ManifestSource, MetadataScalar, RecordFlags,
};
pub use contextra_store::segments::DEFAULT_ERASE_RESERVE_BYTES;
pub use contextra_types::{DegradedSignal, FusionMode, KeyVersion, SearchBudget};
pub use engine::{Engine, EngineConfig, EngineHealth, QuiesceReport};
pub use erasure::{
    BatchEraseItem, DerivedPolicy, DiskFinding, EraseOptions, EraseOutcome, ErasePreview,
    EraseStage, EraseTarget, ErasureBacklog, ErasureConfig, ErasureEvidence, ErasureGate,
    ErasureReceipt, PurgeBasis,
};
pub use packer::{PackCandidate, PackOrder, RecallContext, RecallEvidence, RecallOptions};
pub use relations::{
    CascadeOutcome, ChunkRelations, PathQuery, Relation, RelationHit, RelationPath, RelationScope,
    TimeScope, RELATIONS_KEY,
};
pub use search::{
    DegradePolicy, FusedHit, HydratedHit, Principal, QueryScope, ScopeOpts, SignalHit,
};
