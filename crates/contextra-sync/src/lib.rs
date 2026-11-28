//! Einheitliche Sync-Primitive (D-02, Plan WP-A).
//!
//! Im Normalbau Re-Exports aus `parking_lot` und `std` ohne Laufzeitkosten.
//! Unter `cfg(loom)` die Loom-Typen hinter derselben, an `parking_lot`
//! angelehnten Schnittstelle (kein Poisoning).
//!
//! Bewusst nicht enthalten:
//! - `Condvar`: die `wait`-Signaturen von `parking_lot` und Loom sind unvereinbar.
//! - `ArcSwap`: `arc-swap` ist keine Workspace-Abhängigkeit (D-15); Ergänzung
//!   erst mit dem ersten Verbraucher und ADR-Eintrag.
//! - `UnsafeCell`: noch kein Verbraucher.
#![forbid(unsafe_code)]

#[cfg(not(loom))]
mod imp {
    pub use parking_lot::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
    pub use std::sync::{atomic, Arc};
    pub use std::thread;
}

#[cfg(loom)]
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
    }

    impl<T: Default> Default for RwLock<T> {
        fn default() -> Self {
            Self::new(T::default())
        }
    }
}

pub use imp::*;
