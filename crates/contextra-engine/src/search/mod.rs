//! # Modul: search
//!
//! **Zweck:** Lesepfad der Engine: `QueryScope`, parallele Signale (`VectorSignal`,
//! `TextSignal`), gewichtete RRF-Fusion (`fuse_weighted`), einmalige Hydration
//! (`hydrate_once`) und `SUPERSEDES`-Ausschluss (`E-53`).

pub mod fusion;
pub mod hydrate;
pub mod scope;
pub mod signals;
pub mod supersede;

pub use fusion::{
    fuse_weighted, FusedHit, SignalHit, WeightedSignal, DEFAULT_TERTIARY_WEIGHT,
    DEFAULT_TEXT_WEIGHT, DEFAULT_VECTOR_WEIGHT, RRF_K,
};
pub use hydrate::{hydrate_once, HydratedHit};
pub use scope::{Principal, QueryScope, ScopeOpts};
pub use signals::{
    run_signals_parallel, run_text_signal, run_vector_signal, DegradePolicy, SignalOutput,
};
