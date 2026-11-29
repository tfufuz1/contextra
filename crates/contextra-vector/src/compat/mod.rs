//! Kompatibilitätsschicht zu den Workspace-Crates (Feature `ports-compat`).
//!
//! Der Kern von `contextra-vector` kennt `contextra-types`, `contextra-ports` und
//! `contextra-mvcc` nicht (INV-VEC-AUTARK-1). Sämtliche Abbildungen zwischen Kern- und
//! Workspace-Typen, Fehlern und Port-Traits liegen ausschließlich in diesem Modul.
//! Ein Grep-Gate prüft, dass außerhalb von `compat/` kein `contextra_` mehr vorkommt.

pub mod candidate_stream;
pub mod erasure;
mod error;
mod ids;
pub mod purge;
pub mod scanner;
mod vector_index;
#[cfg(feature = "experimental-diskann")]
mod diskann_vector_index;
