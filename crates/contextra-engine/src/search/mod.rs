//! # Modul: search
//!
//! **Zweck:** Lesepfad der Engine: `QueryScope`, parallele Signale (`VectorSignal`,
//! `TextSignal`), gewichtete RRF-Fusion (`fuse_weighted`), einmalige Hydration
//! (`hydrate_once`).

#[cfg(feature = "calibration")]
pub mod calibration;
pub(crate) mod deadline;
#[cfg(feature = "dibud")]
pub mod dibud;
pub mod fusion;
pub mod hydrate;
pub(crate) mod rescore;
pub mod scope;
pub mod signals;

pub use fusion::{
    fuse, fuse_weighted, FusedHit, SignalHit, WeightedSignal, DEFAULT_TERTIARY_WEIGHT,
    DEFAULT_TEXT_WEIGHT, DEFAULT_VECTOR_WEIGHT, RRF_K,
};
pub use hydrate::{hydrate_once, HydratedHit};
pub use scope::{Principal, QueryScope, ScopeOpts};
pub use signals::{
    run_signals_parallel, run_text_signal_stoppable, run_vector_signal, DegradePolicy, SignalOutput,
};
