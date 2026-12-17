//! Adaptive Module (SPEC 1.2). Jedes Modul liegt hinter einem Feature, das
//! standardmäßig aus ist. Aktive Wirkung auf Produktivpfade setzt die
//! Schattenpflicht `INV-ROB-8` voraus: erst Schattenlauf, dann Umschaltung.
//! Das Crate enthält nur reine Berechnungen, keine Uhr, kein I/O, keine Persistenz.
#![forbid(unsafe_code)]

#[cfg(feature = "pid")]
pub mod pid;

#[cfg(feature = "lyapunov")]
pub mod lyapunov;

#[cfg(feature = "rie-greedy")]
pub mod rie_greedy;

#[cfg(feature = "shadow-mode")]
pub mod shadow_mode;

#[cfg(feature = "drift")]
pub mod drift;

#[cfg(feature = "bandit")]
pub mod bandit;
#[cfg(feature = "flow-thompson")]
pub mod flow_thompson;

#[cfg(feature = "offpolicy")]
pub mod offpolicy;
