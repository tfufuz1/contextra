#![forbid(unsafe_code)]

pub mod adapters;
#[cfg(feature = "external-benchmarks")]
pub mod ann_benchmarks;
#[cfg(feature = "external-benchmarks")]
pub mod beir_eval;
pub mod block_io;
pub mod block_io_anteile;
pub mod block_io_geraet;
pub mod compare;
pub mod engine_harness;
pub mod matrix;
pub mod metrics;
pub mod r1;
pub mod recovery;
pub mod regression_gate;
pub mod retrieval;
pub mod write_counters;
