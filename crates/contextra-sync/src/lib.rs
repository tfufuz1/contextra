//! Einheitliche Sync-Primitive (D-02, Plan WP-A).
//!
//! Im Normalbau Re-Exports aus `parking_lot` und `std` ohne Laufzeitkosten.
//! Unter `cfg(contextra_loom)` die Loom-Typen hinter derselben, an `parking_lot`
//! angelehnten Schnittstelle (kein Poisoning).
//!
//! Bewusst nicht enthalten:
//! - `Condvar`: die `wait`-Signaturen von `parking_lot` und Loom sind unvereinbar.
//! - `ArcSwap`: `arc-swap` ist keine Workspace-Abhängigkeit (D-15); Ergänzung
//!   erst mit dem ersten Verbraucher und ADR-Eintrag.
//! - `UnsafeCell`: noch kein Verbraucher.
#![forbid(unsafe_code)]

#[cfg(not(contextra_loom))]
mod imp {
    pub use parking_lot::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
    pub use std::sync::{atomic, Arc};
    pub use std::thread;
}

#[cfg(contextra_loom)]
mod imp {
    pub use loom::sync::{atomic, Arc, MutexGuard, RwLockReadGuard, RwLockWriteGuard};
    pub use loom::thread;
    use std::sync::PoisonError;

    /// `parking_lot`-kompatibler Mutex über `loom::sync::Mutex`.
    #[derive(Debug)]
    pub struct Mutex<T>(loom::sync::Mutex<T>);

    impl<T> Mutex<T> {
        /// Neuer Mutex (unter Loom nicht `const`).
        pub fn new(value: T) -> Self {
            Self(loom::sync::Mutex::new(value))
        }

        /// Sperrt den Mutex; Poisoning wird wie bei `parking_lot` ignoriert.
        pub fn lock(&self) -> MutexGuard<'_, T> {
            self.0.lock().unwrap_or_else(PoisonError::into_inner)
        }

        /// Sperrt ohne zu blockieren.
        pub fn try_lock(&self) -> Option<MutexGuard<'_, T>> {
            self.0.try_lock().ok()
        }
    }

    impl<T: Default> Default for Mutex<T> {
        fn default() -> Self {
            Self::new(T::default())
        }
    }

    /// `parking_lot`-kompatibler RwLock über `loom::sync::RwLock`.
    #[derive(Debug)]
    pub struct RwLock<T>(loom::sync::RwLock<T>);

    impl<T> RwLock<T> {
        /// Neuer RwLock (unter Loom nicht `const`).
        pub fn new(value: T) -> Self {
            Self(loom::sync::RwLock::new(value))
        }

        /// Lesesperre.
        pub fn read(&self) -> RwLockReadGuard<'_, T> {
            self.0.read().unwrap_or_else(PoisonError::into_inner)
        }

        /// Schreibsperre.
        pub fn write(&self) -> RwLockWriteGuard<'_, T> {
            self.0.write().unwrap_or_else(PoisonError::into_inner)
        }

        /// Lesesperre ohne Blockieren.
        pub fn try_read(&self) -> Option<RwLockReadGuard<'_, T>> {
            self.0.try_read().ok()
        }

        /// Schreibsperre ohne Blockieren.
        pub fn try_write(&self) -> Option<RwLockWriteGuard<'_, T>> {
            self.0.try_write().ok()
        }
    }

    impl<T: Default> Default for RwLock<T> {
        fn default() -> Self {
            Self::new(T::default())
        }
    }
}

pub use imp::*;

/// `std::sync::Arc`, auch unter `cfg(contextra_loom)`.
///
/// Für Werte, die Crate-Grenzen überqueren (von nicht-instrumentierten Crates
/// gebaut) oder `?Sized` sind (`Arc<dyn Port>`): Looms `Arc` kann beides nicht.
/// Intern geteilter Zustand nutzt dagegen [`Arc`].
pub use std::sync::Arc as StdArc;

/// `parking_lot::RwLock`, auch unter `cfg(contextra_loom)`: für Zellen, die
/// eine nicht-instrumentierte Crate erzeugt und hereinreicht (Grenztyp wie [`StdArc`]).
pub use parking_lot::RwLock as StdRwLock;
