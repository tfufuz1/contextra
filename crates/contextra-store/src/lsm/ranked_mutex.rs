//! # Sperren mit Rang als Typparameter (`INV-LOCK-1`, `SPEC §4 R-5`, `B-533`)
//!
//! Wer eine Sperre nimmt, legt einen [`LockScope`] vor. Er trägt den höchsten gehaltenen Rang,
//! und `const { assert!(RANK > HELD) }` lässt eine falsche Reihenfolge nicht übersetzen. Die
//! Prüfung feuert erst bei der Codeerzeugung, `cargo check` allein genügt nicht.
//!
//! Solange ein Guard lebt, ist der vorgelegte Scope ausgeliehen; weiter geht es nur über den
//! Scope des Guards. Dafür sorgt das leere `Drop` von [`Held`]: Ohne es endete die Ausleihe mit
//! der letzten Nutzung, und unter dem noch gesperrten Guard ließe sich ein kleinerer Rang nehmen.
//!
//! Aufsteigende Ränge übersetzen:
//!
//! ```
//! use contextra_store::lsm::ranked_mutex::{LockScope, RankedMutex};
//! let low = RankedMutex::<u32, 20>::new(0);
//! let high = RankedMutex::<u32, 30>::new(0);
//! LockScope::with_root(|root| {
//!     let mut a = low.lock(root);
//!     let _b = high.lock(a.scope_mut());
//! })
//! .unwrap();
//! ```
//!
//! Kleinerer Rang unter größerem nicht:
//!
//! ```compile_fail
//! use contextra_store::lsm::ranked_mutex::{LockScope, RankedMutex};
//! let low = RankedMutex::<u32, 20>::new(0);
//! let high = RankedMutex::<u32, 30>::new(0);
//! LockScope::with_root(|root| {
//!     let mut a = high.lock(root);
//!     let _b = low.lock(a.scope_mut());
//! })
//! .unwrap();
//! ```
//!
//! Gleicher Rang nicht:
//!
//! ```compile_fail
//! use contextra_store::lsm::ranked_mutex::{LockScope, RankedMutex};
//! let one = RankedMutex::<u32, 30>::new(0);
//! let two = RankedMutex::<u32, 30>::new(0);
//! LockScope::with_root(|root| {
//!     let mut a = one.lock(root);
//!     let _b = two.lock(a.scope_mut());
//! })
//! .unwrap();
//! ```
//!
//! Am Guard vorbei über den äußeren Scope nicht, auch wenn der Guard nicht mehr benutzt wird:
//!
//! ```compile_fail
//! use contextra_store::lsm::ranked_mutex::{LockScope, RankedMutex};
//! let low = RankedMutex::<u32, 20>::new(0);
//! let high = RankedMutex::<u32, 30>::new(0);
//! LockScope::with_root(|root| {
//!     let _a = high.lock(root);
//!     let _b = low.lock(root);
//! })
//! .unwrap();
//! ```
//!
//! Nach der Freigabe ist der Scope wieder frei:
//!
//! ```
//! use contextra_store::lsm::ranked_mutex::{LockScope, RankedMutex};
//! let low = RankedMutex::<u32, 20>::new(0);
//! let high = RankedMutex::<u32, 30>::new(0);
//! LockScope::with_root(|root| {
//!     let a = high.lock(root);
//!     drop(a);
//!     let _b = low.lock(root);
//! })
//! .unwrap();
//! ```

use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::time::Duration;

use contextra_types::{ContextraError, Result};

use crate::sync::{Condvar, Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// Rang des leeren Scopes; keine Sperre darf ihn tragen.
pub const RANK_ROOT: u8 = 0;
/// Schreibreihenfolge der Pending-Delete-Liste; wird über Datei-I/O gehalten.
pub const RANK_PENDING_IO: u8 = 38;
/// Einträge der Pending-Delete-Liste, nie über I/O.
pub const RANK_PENDING_DEL: u8 = 40;
/// Weck- und Stoppsignal des Aufräum-Arbeiters.
pub const RANK_PENDING_SIGNAL: u8 = 41;

#[cfg(not(contextra_loom))]
std::thread_local! {
    static ROOT_ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// Loom-Threads teilen sich einen OS-Thread.
#[cfg(contextra_loom)]
loom::thread_local! {
    static ROOT_ACTIVE: std::cell::Cell<bool> = std::cell::Cell::new(false);
}

/// Zeuge ohne Inhalt für den höchsten gehaltenen Rang (`!Send`, `!Sync`).
pub struct LockScope<const HELD: u8> {
    _not_send: PhantomData<*mut ()>,
}

impl<const HELD: u8> LockScope<HELD> {
    fn token() -> Self {
        Self {
            _not_send: PhantomData,
        }
    }
}

struct RootReset;

impl Drop for RootReset {
    fn drop(&mut self) {
        ROOT_ACTIVE.with(|active| active.set(false));
    }
}

impl LockScope<RANK_ROOT> {
    /// Einstieg je Thread. Ein zweiter, verschachtelter Scope umginge die Prüfung.
    ///
    /// # Fehler
    /// [`ContextraError::Internal`], wenn auf diesem Thread schon ein Scope offen ist.
    pub fn with_root<R>(f: impl FnOnce(&mut Self) -> R) -> Result<R> {
        if ROOT_ACTIVE.with(|active| active.replace(true)) {
            return Err(ContextraError::Internal(
                "INV-LOCK-1: verschachteltes LockScope::with_root".into(),
            ));
        }
        let _reset = RootReset;
        Ok(f(&mut Self::token()))
    }
}

/// Bindet die Ausleihe des äußeren Scopes an die Lebenszeit des Guards.
struct Held<'s, const RANK: u8> {
    scope: LockScope<RANK>,
    _parent: PhantomData<&'s mut ()>,
}

impl<const RANK: u8> Held<'_, RANK> {
    fn new() -> Self {
        Self {
            scope: LockScope::token(),
            _parent: PhantomData,
        }
    }
}

// Absichtlich leer, siehe Modulkopf. Nicht entfernen.
impl<const RANK: u8> Drop for Held<'_, RANK> {
    fn drop(&mut self) {}
}

/// Mutex mit festem Rang.
#[derive(Debug)]
pub struct RankedMutex<T, const RANK: u8> {
    inner: Mutex<T>,
}

impl<T, const RANK: u8> RankedMutex<T, RANK> {
    /// Neue Sperre.
    pub fn new(value: T) -> Self {
        const { assert!(RANK > RANK_ROOT, "INV-LOCK-1: Rang 0 ist reserviert") };
        Self {
            inner: Mutex::new(value),
        }
    }

    /// Sperrt. Übersetzt nur bei `RANK > HELD`.
    pub fn lock<'m, 's, const HELD: u8>(
        &'m self,
        _scope: &'s mut LockScope<HELD>,
    ) -> RankedMutexGuard<'m, 's, T, RANK> {
        const { assert!(RANK > HELD, "INV-LOCK-1: Rang muss strikt steigen") };
        RankedMutexGuard {
            guard: self.inner.lock(),
            held: Held::new(),
        }
    }
}

/// Guard von [`RankedMutex`].
pub struct RankedMutexGuard<'m, 's, T, const RANK: u8> {
    guard: MutexGuard<'m, T>,
    held: Held<'s, RANK>,
}

impl<T, const RANK: u8> RankedMutexGuard<'_, '_, T, RANK> {
    /// Daten und Scope zugleich, für das Nehmen höherer Sperren.
    pub fn split_mut(&mut self) -> (&mut T, &mut LockScope<RANK>) {
        (&mut self.guard, &mut self.held.scope)
    }

    /// Scope für das Nehmen höherer Sperren.
    pub fn scope_mut(&mut self) -> &mut LockScope<RANK> {
        &mut self.held.scope
    }

    /// Wartet auf `cv`; der Rang bleibt belegt.
    #[must_use]
    pub fn wait(self, cv: &Condvar) -> Self {
        let Self { guard, held } = self;
        Self {
            guard: cv.wait(guard),
            held,
        }
    }

    /// Wie [`Self::wait`] mit Obergrenze; `true`, wenn die Frist ablief.
    #[must_use]
    pub fn wait_timeout(self, cv: &Condvar, timeout: Duration) -> (Self, bool) {
        let Self { guard, held } = self;
        let (guard, timed_out) = cv.wait_timeout(guard, timeout);
        (Self { guard, held }, timed_out)
    }
}

impl<T, const RANK: u8> Deref for RankedMutexGuard<'_, '_, T, RANK> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.guard
    }
}

impl<T, const RANK: u8> DerefMut for RankedMutexGuard<'_, '_, T, RANK> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.guard
    }
}

/// `RwLock` mit festem Rang.
#[derive(Debug)]
pub struct RankedRwLock<T, const RANK: u8> {
    inner: RwLock<T>,
}

impl<T, const RANK: u8> RankedRwLock<T, RANK> {
    /// Neue Sperre.
    pub fn new(value: T) -> Self {
        const { assert!(RANK > RANK_ROOT, "INV-LOCK-1: Rang 0 ist reserviert") };
        Self {
            inner: RwLock::new(value),
        }
    }

    /// Lesesperre. Übersetzt nur bei `RANK > HELD`.
    pub fn read<'m, 's, const HELD: u8>(
        &'m self,
        _scope: &'s mut LockScope<HELD>,
    ) -> RankedRwLockReadGuard<'m, 's, T, RANK> {
        const { assert!(RANK > HELD, "INV-LOCK-1: Rang muss strikt steigen") };
        RankedRwLockReadGuard {
            guard: self.inner.read(),
            held: Held::new(),
        }
    }

    /// Schreibsperre. Übersetzt nur bei `RANK > HELD`.
    pub fn write<'m, 's, const HELD: u8>(
        &'m self,
        _scope: &'s mut LockScope<HELD>,
    ) -> RankedRwLockWriteGuard<'m, 's, T, RANK> {
        const { assert!(RANK > HELD, "INV-LOCK-1: Rang muss strikt steigen") };
        RankedRwLockWriteGuard {
            guard: self.inner.write(),
            held: Held::new(),
        }
    }
}

/// Lese-Guard von [`RankedRwLock`].
pub struct RankedRwLockReadGuard<'m, 's, T, const RANK: u8> {
    guard: RwLockReadGuard<'m, T>,
    held: Held<'s, RANK>,
}

impl<T, const RANK: u8> RankedRwLockReadGuard<'_, '_, T, RANK> {
    /// Daten und Scope zugleich.
    pub fn split(&mut self) -> (&T, &mut LockScope<RANK>) {
        (&self.guard, &mut self.held.scope)
    }
}

impl<T, const RANK: u8> Deref for RankedRwLockReadGuard<'_, '_, T, RANK> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.guard
    }
}

/// Schreib-Guard von [`RankedRwLock`].
pub struct RankedRwLockWriteGuard<'m, 's, T, const RANK: u8> {
    guard: RwLockWriteGuard<'m, T>,
    held: Held<'s, RANK>,
}

impl<T, const RANK: u8> RankedRwLockWriteGuard<'_, '_, T, RANK> {
    /// Daten und Scope zugleich.
    pub fn split_mut(&mut self) -> (&mut T, &mut LockScope<RANK>) {
        (&mut self.guard, &mut self.held.scope)
    }
}

impl<T, const RANK: u8> Deref for RankedRwLockWriteGuard<'_, '_, T, RANK> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.guard
    }
}

impl<T, const RANK: u8> DerefMut for RankedRwLockWriteGuard<'_, '_, T, RANK> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.guard
    }
}

/// Eintrag des [`LOCK_INVENTORY`].
#[derive(Debug, Clone, Copy)]
pub struct LockEntry {
    /// Sperre als `Typ::feld`.
    pub name: &'static str,
    /// Rang aus der heutigen Schachtelung.
    pub rank: u8,
    /// Ob unter der Sperre Datei-I/O läuft.
    pub io_under_lock: bool,
}

const fn entry(name: &'static str, rank: u8, io_under_lock: bool) -> LockEntry {
    LockEntry {
        name,
        rank,
        io_under_lock,
    }
}

/// Alle Sperren des Stores (ohne Testcode), aufsteigend nach Rang.
///
/// Die Ränge folgen den am Code erhobenen Schachtelungen ([`NESTINGS`]); Blattsperren haben
/// eigene Ränge, damit keine zwei unbemerkt verschachtelbar gelten. Bis alle auf
/// [`RankedMutex`]/[`RankedRwLock`] umgestellt sind, prüft `lock_order` die alten Ränge zur
/// Laufzeit.
pub const LOCK_INVENTORY: &[LockEntry] = &[
    entry("CompactionEngine::single_flight", 7, true),
    entry("LsmPins::counts", 8, true),
    entry("LsmStorage::rewrite_gate", 9, true),
    entry("LsmStorage::flush_mutex", 10, true),
    entry("StoreErasureKernel::state", 14, true),
    entry("LsmStorage::catalog_mutex", 20, true),
    entry("LsmStorage::state", 24, false),
    entry("LsmStorage::sstables", 26, false),
    entry("LsmStorage::sealed_wal_paths", 30, true),
    entry("Manifest::store", 32, true),
    entry("Manifest::state", 34, false),
    entry("PendingDelete::io_lock", RANK_PENDING_IO, true),
    entry("PendingDelete::state", RANK_PENDING_DEL, false),
    entry("PendingSignal::state", RANK_PENDING_SIGNAL, false),
    entry("FileLeaseRegistry::active", 42, false),
    entry("StoreIo::ledger", 44, true),
    entry("FileLedger::inner", 46, false),
    entry("MemTable::shards", 50, false),
    entry("S3FifoCacheBackend::state", 52, false),
    entry("StoreGate::snap", 54, false),
    entry("SnapshotRegistry::active", 56, false),
    entry("SnapshotRegistry::config", 58, false),
    entry("Pipeline::time_index", 60, false),
    entry("StoreErasureKernel::status_cache", 62, false),
    entry("StoreErasureKernel::open_views_cache", 64, false),
    entry("StoreErasureKernel::sealed_flags_cache", 66, false),
    entry("StoreErasureKernel::global_collapse", 68, false),
    entry("Clock-Zellen (clock)", 70, false),
    entry("Journal::file", 72, true),
    entry("LsmStorage::staged_ssts", 74, false),
    entry("LsmStorage::wal_anchor", 76, false),
    entry("StoreErasureKernel::quarantine_first_seen", 78, true),
    entry("Reserve::lock", 80, true),
    entry("TokenBucket::state", 82, false),
    entry("MetricsSink-Zellen (metrics_sink)", 84, false),
    entry("StaticKeyMaterialSource::key_stream", 86, false),
    entry("TxBuffer::shards", 88, false),
    entry("TxBuffer::key_shards", 89, false),
    entry("StoreLifetime::dir_lock", 90, false),
    entry("MemoryStore::staged", 91, false),
    entry("MemoryStore::data", 92, false),
    entry("MemoryStore::last_tx", 93, false),
    entry("wal::fault::rules", 94, false),
    entry("wal::fault::sync", 95, false),
    entry("wal::fault::torn", 96, false),
    entry("wal::fault::sync_block", 97, false),
    entry("wal::fault::drop_after_sync_id", 98, false),
];

/// Am Code beobachtete Schachtelungen `(gehalten, darunter genommen)`.
pub const NESTINGS: &[(&str, &str)] = &[
    (
        "CompactionEngine::single_flight",
        "LsmStorage::rewrite_gate",
    ),
    (
        "CompactionEngine::single_flight",
        "LsmStorage::catalog_mutex",
    ),
    ("CompactionEngine::single_flight", "LsmStorage::sstables"),
    ("LsmPins::counts", "SnapshotRegistry::active"),
    ("LsmStorage::rewrite_gate", "LsmStorage::flush_mutex"),
    ("LsmStorage::rewrite_gate", "LsmStorage::catalog_mutex"),
    ("LsmStorage::rewrite_gate", "LsmStorage::sstables"),
    ("LsmStorage::rewrite_gate", "StoreErasureKernel::state"),
    ("LsmStorage::flush_mutex", "LsmStorage::catalog_mutex"),
    ("LsmStorage::flush_mutex", "LsmStorage::state"),
    ("LsmStorage::flush_mutex", "LsmStorage::sstables"),
    ("LsmStorage::flush_mutex", "Manifest::state"),
    ("LsmStorage::flush_mutex", "LsmStorage::staged_ssts"),
    ("LsmStorage::flush_mutex", "LsmStorage::wal_anchor"),
    ("LsmStorage::catalog_mutex", "LsmStorage::wal_anchor"),
    ("StoreErasureKernel::state", "Journal::file"),
    ("StoreErasureKernel::state", "StoreGate::snap"),
    ("StoreErasureKernel::state", "SnapshotRegistry::active"),
    ("StoreErasureKernel::state", "Clock-Zellen (clock)"),
    (
        "StoreErasureKernel::state",
        "StoreErasureKernel::status_cache",
    ),
    (
        "StoreErasureKernel::state",
        "StoreErasureKernel::global_collapse",
    ),
    ("LsmStorage::catalog_mutex", "LsmStorage::state"),
    ("LsmStorage::catalog_mutex", "LsmStorage::sstables"),
    ("LsmStorage::catalog_mutex", "LsmStorage::sealed_wal_paths"),
    ("LsmStorage::catalog_mutex", "Manifest::store"),
    ("LsmStorage::catalog_mutex", "PendingDelete::io_lock"),
    ("LsmStorage::catalog_mutex", "LsmStorage::staged_ssts"),
    ("LsmStorage::state", "LsmStorage::sstables"),
    ("LsmStorage::state", "LsmStorage::sealed_wal_paths"),
    ("LsmStorage::state", "MemTable::shards"),
    ("LsmStorage::sealed_wal_paths", "Manifest::state"),
    ("LsmStorage::sealed_wal_paths", "PendingDelete::io_lock"),
    ("Manifest::store", "Manifest::state"),
    ("Manifest::store", "StoreIo::ledger"),
    ("PendingDelete::io_lock", "PendingDelete::state"),
    ("PendingDelete::io_lock", "PendingSignal::state"),
    ("PendingDelete::io_lock", "FileLeaseRegistry::active"),
    ("PendingDelete::io_lock", "StoreIo::ledger"),
    ("StoreIo::ledger", "FileLedger::inner"),
    (
        "StoreErasureKernel::status_cache",
        "StoreErasureKernel::open_views_cache",
    ),
    (
        "StoreErasureKernel::status_cache",
        "StoreErasureKernel::sealed_flags_cache",
    ),
    (
        "StoreErasureKernel::open_views_cache",
        "StoreErasureKernel::sealed_flags_cache",
    ),
    ("MemoryStore::data", "MemoryStore::last_tx"),
    ("wal::fault::rules", "wal::fault::torn"),
];

#[cfg(all(test, not(contextra_loom)))]
mod tests {
    use super::*;

    fn rank(name: &str) -> Option<u8> {
        LOCK_INVENTORY
            .iter()
            .find(|e| e.name == name)
            .map(|e| e.rank)
    }

    #[test]
    fn inventar_ist_streng_aufsteigend_und_deckt_jede_schachtelung() {
        assert!(LOCK_INVENTORY
            .windows(2)
            .all(|w| matches!(w, [a, b] if a.rank < b.rank)));
        for (outer, inner) in NESTINGS {
            let (o, i) = (rank(outer), rank(inner));
            assert!(o.is_some() && i.is_some(), "{outer} -> {inner}: unbekannt");
            assert!(o < i, "{outer} -> {inner}: Rang fällt");
        }
    }

    #[test]
    fn zweiter_root_scope_wird_abgewiesen_und_danach_wieder_erlaubt() {
        let nested = LockScope::with_root(|_| LockScope::with_root(|_| ()).is_err());
        assert!(matches!(nested, Ok(true)));
        assert!(LockScope::with_root(|_| ()).is_ok());
    }
}
