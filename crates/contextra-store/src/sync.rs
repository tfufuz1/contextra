//! Synchronisations-Primitive des Stores (WP-S14).
//!
//! Produktionscode bezieht Atomics und Lock-Typen ausschliesslich von hier. Unter
//! `cfg(loom)` liefert dieses Modul die Loom-Varianten, sodass Loom-Modelle
//! **echte** Produktionstypen durchlaufen (INV-V1). Ohne `loom` bleibt das
//! Verhalten identisch zu `std::sync::atomic` und `parking_lot::RwLock`.

#[cfg(not(loom))]
pub(crate) mod atomic {
    pub(crate) use std::sync::atomic::*;
}

#[cfg(loom)]
pub(crate) mod atomic {
    pub(crate) use loom::sync::atomic::*;
}

#[cfg(not(loom))]
pub(crate) use parking_lot::RwLock;

/// Loom-Adapter mit der `parking_lot`-API (Guards ohne `Result`).
#[cfg(loom)]
pub(crate) struct RwLock<T>(loom::sync::RwLock<T>);

#[cfg(loom)]
impl<T> RwLock<T> {
    pub(crate) fn new(value: T) -> Self {
        Self(loom::sync::RwLock::new(value))
    }

    pub(crate) fn read(&self) -> loom::sync::RwLockReadGuard<'_, T> {
        self.0.read().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn write(&self) -> loom::sync::RwLockWriteGuard<'_, T> {
        self.0.write().unwrap_or_else(|e| e.into_inner())
    }
}
