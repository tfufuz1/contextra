//! Einheitliche Sync-Primitive (`D-02`, `D-128`, verschmolzen aus `contextra-sync`).
//!
//! Im Normalbau Re-Exports aus `parking_lot` und `std` ohne Laufzeitkosten.
//! Unter `cfg(contextra_loom)` die Loom-Typen hinter derselben, an `parking_lot`
//! angelehnten Schnittstelle (kein Poisoning). [`Condvar`] nimmt den Guard als Wert und gibt
//! ihn zurück, weil Loom (wie `std`) es nicht anders kann.
//!
//! `cfg(contextra_shuttle)` ist reserviert, aber noch ohne Abhängigkeit (`B-553`).

#[cfg(all(contextra_loom, contextra_shuttle))]
compile_error!("contextra_loom und contextra_shuttle dürfen nicht gleichzeitig aktiv sein");

#[cfg(all(contextra_shuttle, not(contextra_loom)))]
compile_error!("contextra_shuttle ist noch nicht eingebunden (B-553)");

#[cfg(not(contextra_loom))]
mod imp {
    pub use parking_lot::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
    pub use std::sync::{atomic, Arc};
    pub use std::thread;
    use std::time::Duration;

    /// `parking_lot::Condvar` mit der Schnittstelle der Modellprüfer.
    #[derive(Debug, Default)]
    pub struct Condvar(parking_lot::Condvar);

    impl Condvar {
        /// Neue Bedingungsvariable.
        #[must_use]
        pub const fn new() -> Self {
            Self(parking_lot::Condvar::new())
        }

        /// Gibt die Sperre frei, wartet auf ein Signal und sperrt wieder.
        pub fn wait<'a, T>(&self, mut guard: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
            self.0.wait(&mut guard);
            guard
        }

        /// Wie [`Self::wait`] mit Obergrenze; `true`, wenn die Frist ablief.
        pub fn wait_timeout<'a, T>(
            &self,
            mut guard: MutexGuard<'a, T>,
            timeout: Duration,
        ) -> (MutexGuard<'a, T>, bool) {
            let timed_out = self.0.wait_for(&mut guard, timeout).timed_out();
            (guard, timed_out)
        }

        /// Weckt einen Wartenden.
        pub fn notify_one(&self) {
            self.0.notify_one();
        }

        /// Weckt alle Wartenden.
        pub fn notify_all(&self) {
            self.0.notify_all();
        }
    }
}

#[cfg(contextra_loom)]
mod imp {
    pub use loom::sync::{atomic, Arc, MutexGuard, RwLockReadGuard, RwLockWriteGuard};
    pub use loom::thread;
    use std::sync::PoisonError;
    use std::time::Duration;

    /// `loom::sync::Condvar` ohne Poisoning.
    #[derive(Debug)]
    pub struct Condvar(loom::sync::Condvar);

    impl Condvar {
        /// Neue Bedingungsvariable (unter Loom nicht `const`).
        #[must_use]
        pub fn new() -> Self {
            Self(loom::sync::Condvar::new())
        }

        /// Gibt die Sperre frei, wartet auf ein Signal und sperrt wieder.
        pub fn wait<'a, T>(&self, guard: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
            self.0.wait(guard).unwrap_or_else(PoisonError::into_inner)
        }

        /// Wie [`Self::wait`]; Loom kennt keine Zeit, die Frist läuft dort nie ab.
        pub fn wait_timeout<'a, T>(
            &self,
            guard: MutexGuard<'a, T>,
            timeout: Duration,
        ) -> (MutexGuard<'a, T>, bool) {
            let (guard, result) = self
                .0
                .wait_timeout(guard, timeout)
                .unwrap_or_else(PoisonError::into_inner);
            (guard, result.timed_out())
        }

        /// Weckt einen Wartenden.
        pub fn notify_one(&self) {
            self.0.notify_one();
        }

        /// Weckt alle Wartenden.
        pub fn notify_all(&self) {
            self.0.notify_all();
        }
    }

    impl Default for Condvar {
        fn default() -> Self {
            Self::new()
        }
    }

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
