//! # Sperrenregister & Rangbasierte Lock-Hierarchie (Ring 1)
//!
//! Verbindliche Rangordnung nach `docs/SPEC.md` §4 `R-5` (`INV-LOCK-ORDER-1`). Sperren
//! dürfen nur in **strikt aufsteigendem** Rang erworben werden. Gleicher Rang ist nur für
//! Shard-Sperren und für mehrere WAL-Segmente erlaubt (siehe [`allows_same_rank`]).
//!
//! | Rang | Konstante | Instanz |
//! |---|---|---|
//! | 40 | [`RANK_COMPACTION_GATE`] | `CompactionEngine::single_flight` |
//! | 50 | [`RANK_REWRITE_GATE`] | `LsmStorage::rewrite_gate` |
//! | 100 | [`RANK_FLUSH_MUTEX`] | `LsmStorage::flush_mutex` |
//! | 150 | [`RANK_ERASURE_KERNEL`] | `StoreErasureKernel::state` |
//! | 250 | [`RANK_KEY_REGISTRY`] | `LsmStorage::key_registry` |
//! | 350 | [`RANK_CATALOG_MUTEX`] | `LsmStorage::catalog_mutex` |
//! | 400 | [`RANK_STATE_RWLOCK`] | `LsmStorage::state` |
//! | 600 | [`RANK_SSTABLES_RWLOCK`] | `LsmStorage::sstables` |
//! | 700 | [`RANK_MEMTABLE_SHARDS`] | `MemTable::shards` |
//! | 800 | [`RANK_MANIFEST_MUTEX`] | `Manifest::store` |
//! | 950 | [`RANK_BLOCK_CACHE`] | `S3FifoCacheBackend::state` |
//! | 955 | [`RANK_HOLD_COORD`] | `HoldCoordinator::state` |
//! | 960 | [`RANK_ERASURE_GATE`] | `StoreGate::snap` |
//! | 970 | [`RANK_SNAPSHOT_REGISTRY`] | `SnapshotRegistry::active` |
//!
//! Mit `debug_assertions` prüfen [`OrderedMutex`], [`OrderedRwLock`] und [`enter`] die
//! Ordnung je Speicheroperation ([`operation`]), außerhalb davon je Task (ohne Task: je
//! Thread). Damit zählen nebenläufige Operationen desselben Tasks (`join!`) getrennt.
//! **Grenze:** Ein Guard, der in einen anderen Task wandert, zählt weiter beim
//! erwerbenden Eigentümer; dort entgeht eine Verletzung der
//! Prüfung. Synchrone Guards dürfen nie über `.await` gehalten werden.

use std::ops::{Deref, DerefMut};
use std::sync::Arc;

pub const RANK_COMPACTION_GATE: u32 = 40;
pub const RANK_REWRITE_GATE: u32 = 50;
pub const RANK_FLUSH_MUTEX: u32 = 100;
pub const RANK_ERASURE_KERNEL: u32 = 150;
pub const RANK_KEY_REGISTRY: u32 = 250;
pub const RANK_CATALOG_MUTEX: u32 = 350;
pub const RANK_STATE_RWLOCK: u32 = 400;
pub const RANK_SSTABLES_RWLOCK: u32 = 600;
pub const RANK_MEMTABLE_SHARDS: u32 = 700;
pub const RANK_MANIFEST_MUTEX: u32 = 800;
pub const RANK_BLOCK_CACHE: u32 = 950;
pub const RANK_HOLD_COORD: u32 = 955;
pub const RANK_ERASURE_GATE: u32 = 960;
pub const RANK_SNAPSHOT_REGISTRY: u32 = 970;

/// Alle Ränge in aufsteigender Reihenfolge.
pub const ALL_RANKS: [u32; 14] = [
    RANK_COMPACTION_GATE,
    RANK_REWRITE_GATE,
    RANK_FLUSH_MUTEX,
    RANK_ERASURE_KERNEL,
    RANK_KEY_REGISTRY,
    RANK_CATALOG_MUTEX,
    RANK_STATE_RWLOCK,
    RANK_SSTABLES_RWLOCK,
    RANK_MEMTABLE_SHARDS,
    RANK_MANIFEST_MUTEX,
    RANK_BLOCK_CACHE,
    RANK_HOLD_COORD,
    RANK_ERASURE_GATE,
    RANK_SNAPSHOT_REGISTRY,
];

/// Eintrag im verbindlichen Lock-Inventar von `contextra-store` (S-07).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LockInventoryEntry {
    /// Eindeutiger Name der Sperre.
    pub name: &'static str,
    /// Rang aus [`ALL_RANKS`].
    pub rank: u32,
    /// `true` für `tokio::sync::*`, `false` für `parking_lot`/`std`.
    pub is_async: bool,
    /// Ob der Guard über `.await`-Grenzen gehalten wird.
    pub held_across_await: bool,
    /// Ob unter diesem Lock Datei-I/O stattfindet.
    pub file_io_under_lock: bool,
    /// Begründung / Haltedauer.
    pub notes: &'static str,
}

/// Vollständiges Lock-Inventar aller geordneten Sperren in `contextra-store` (S-07).
pub const LOCK_INVENTORY: &[LockInventoryEntry] = &[
    LockInventoryEntry {
        name: "CompactionEngine::single_flight",
        rank: RANK_COMPACTION_GATE,
        is_async: true,
        held_across_await: true,
        file_io_under_lock: true,
        notes: "Höchstens eine Verdichtung, bis ihre Eingaben entfernt sind (`L-4`)",
    },
    LockInventoryEntry {
        name: "LsmStorage::rewrite_gate",
        rank: RANK_REWRITE_GATE,
        is_async: true,
        held_across_await: true,
        file_io_under_lock: true,
        notes: "Verdichtung und Segment-Merge lesen, das Siegel schreibt (`B-595`)",
    },
    LockInventoryEntry {
        name: "LsmStorage::flush_mutex",
        rank: RANK_FLUSH_MUTEX,
        is_async: true,
        held_across_await: true,
        file_io_under_lock: true,
        notes: "Serialisiert Flush-Commit, Segment-Merge-Publikation und Erase-Umschaltung",
    },
    LockInventoryEntry {
        name: "StoreErasureKernel::state",
        rank: RANK_ERASURE_KERNEL,
        is_async: true,
        held_across_await: true,
        file_io_under_lock: true,
        notes: "Serialisiert Erasure-Phasen und Journal-Fortschreibung",
    },
    LockInventoryEntry {
        name: "LsmStorage::key_registry",
        rank: RANK_KEY_REGISTRY,
        is_async: true,
        held_across_await: true,
        file_io_under_lock: true,
        notes: "Serialisiert Subject-DEK-/Hold-DEK-Operationen auf keys/subjects.kdb",
    },
    LockInventoryEntry {
        name: "LsmStorage::catalog_mutex",
        rank: RANK_CATALOG_MUTEX,
        is_async: true,
        held_across_await: true,
        file_io_under_lock: true,
        notes: "Schützt Manifest-Batch-Publikation gegen gleichzeitige Katalog-Umschaltungen",
    },
    LockInventoryEntry {
        name: "LsmStorage::state",
        rank: RANK_STATE_RWLOCK,
        is_async: true,
        held_across_await: true,
        file_io_under_lock: false,
        notes: "Schützt aktive/immutable MemTables im RAM; kurze Haltedauer ohne Datei-I/O",
    },
    LockInventoryEntry {
        name: "LsmStorage::sstables",
        rank: RANK_SSTABLES_RWLOCK,
        is_async: true,
        held_across_await: true,
        file_io_under_lock: false,
        notes: "Schützt die aktuelle SSTable-Liste im RAM; Leser klonen nur Arc-Handles",
    },
    LockInventoryEntry {
        name: "MemTable::shards",
        rank: RANK_MEMTABLE_SHARDS,
        is_async: false,
        held_across_await: false,
        file_io_under_lock: false,
        notes: "Synchrones Shard-Lock (parking_lot), nie über .await",
    },
    LockInventoryEntry {
        name: "Manifest::store",
        rank: RANK_MANIFEST_MUTEX,
        is_async: true,
        held_across_await: true,
        file_io_under_lock: true,
        notes: "Serialisiert Manifest-Appends und Rollover inkl. durablem fsync",
    },
    LockInventoryEntry {
        name: "S3FifoCacheBackend::state",
        rank: RANK_BLOCK_CACHE,
        is_async: false,
        held_across_await: false,
        file_io_under_lock: false,
        notes: "Synchrones Cache-Lock (parking_lot), nie über .await",
    },
    LockInventoryEntry {
        name: "HoldCoordinator::state",
        rank: RANK_HOLD_COORD,
        is_async: false,
        held_across_await: false,
        file_io_under_lock: false,
        notes: "Synchrones Hold-Koordinator-Lock (strikt vor StoreGate::snap, nie über .await)",
    },
    LockInventoryEntry {
        name: "StoreGate::snap",
        rank: RANK_ERASURE_GATE,
        is_async: false,
        held_across_await: false,
        file_io_under_lock: false,
        notes: "Synchrones ReadGate-Snapshot-Lock, nie über .await",
    },
    LockInventoryEntry {
        name: "SnapshotRegistry::active",
        rank: RANK_SNAPSHOT_REGISTRY,
        is_async: false,
        held_across_await: false,
        file_io_under_lock: false,
        notes: "Synchrones Pin-/Snapshot-Register, nie über .await",
    },
];

/// Ränge, unter denen mehrere Instanzen gleichzeitig gehalten werden dürfen.
pub const fn allows_same_rank(rank: u32) -> bool {
    matches!(rank, RANK_MEMTABLE_SHARDS | RANK_BLOCK_CACHE)
}

#[cfg(debug_assertions)]
mod checker {
    use std::sync::{Mutex, PoisonError};

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Owner {
        Operation(u64),
        Task(tokio::task::Id),
        Thread(std::thread::ThreadId),
    }

    static HELD: Mutex<Vec<(u64, Owner, u32)>> = Mutex::new(Vec::new());
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    /// Zeuge einer registrierten Sperre.
    #[derive(Debug)]
    pub struct Held(u64);

    thread_local! {
        static OPERATION: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
    }

    /// Setzt für die Dauer eines `poll` die Operation und stellt danach den alten Wert her.
    struct Scope(Option<u64>);

    impl Scope {
        fn set(id: u64) -> Self {
            // Verschachtelte Operationen erben die äußere Identität.
            Self(OPERATION.with(|o| o.replace(o.get().or(Some(id)))))
        }
    }

    impl Drop for Scope {
        fn drop(&mut self) {
            OPERATION.with(|o| o.set(self.0));
        }
    }

    pub async fn operation<T>(fut: impl std::future::Future<Output = T>) -> T {
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut fut = Box::pin(fut);
        std::future::poll_fn(move |cx| {
            let _scope = Scope::set(id);
            fut.as_mut().poll(cx)
        })
        .await
    }

    pub fn enter(rank: u32) -> Held {
        let owner = OPERATION.with(std::cell::Cell::get).map_or_else(
            || {
                tokio::task::try_id()
                    .map_or_else(|| Owner::Thread(std::thread::current().id()), Owner::Task)
            },
            Owner::Operation,
        );
        let token = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let highest = {
            let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
            let highest = held
                .iter()
                .filter(|(_, o, _)| *o == owner)
                .map(|(_, _, r)| *r)
                .max();
            held.push((token, owner, rank));
            highest
        };
        let witness = Held(token);
        let ordered =
            highest.is_none_or(|h| h < rank || (h == rank && super::allows_same_rank(rank)));
        debug_assert!(
            ordered,
            "Lock-Rangverletzung: {rank} angefordert, während {highest:?} gehalten wird"
        );
        witness
    }

    impl Drop for Held {
        fn drop(&mut self) {
            HELD.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .retain(|(token, _, _)| *token != self.0);
        }
    }
}

#[cfg(not(debug_assertions))]
mod checker {
    /// Zeuge ohne Inhalt im Release-Build.
    #[derive(Debug)]
    pub struct Held;

    #[inline(always)]
    pub fn enter(_rank: u32) -> Held {
        Held
    }

    #[inline(always)]
    pub async fn operation<T>(fut: impl std::future::Future<Output = T>) -> T {
        fut.await
    }
}

/// Führt `fut` als eigene Speicheroperation mit eigener Rangprüfung aus.
pub use checker::operation;
pub use checker::{enter, Held};

/// Guard samt Rang-Zeuge. Der Zeuge wird nach dem Guard freigegeben.
#[derive(Debug)]
pub struct Ranked<G> {
    guard: G,
    _held: Held,
}

impl<G: Deref> Deref for Ranked<G> {
    type Target = G::Target;
    fn deref(&self) -> &Self::Target {
        &self.guard
    }
}

impl<G: DerefMut> DerefMut for Ranked<G> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.guard
    }
}

/// Erwirbt eine synchrone Sperre unter Rangprüfung; Zeuge und Guard leben gemeinsam.
pub fn ranked<G>(rank: u32, acquire: impl FnOnce() -> G) -> Ranked<G> {
    let held = enter(rank);
    Ranked {
        guard: acquire(),
        _held: held,
    }
}

/// `tokio::sync::Mutex` mit festem Rang.
#[derive(Debug)]
pub struct OrderedMutex<T> {
    rank: u32,
    inner: Arc<tokio::sync::Mutex<T>>,
}

impl<T> OrderedMutex<T> {
    pub fn new(rank: u32, value: T) -> Self {
        Self {
            rank,
            inner: Arc::new(tokio::sync::Mutex::new(value)),
        }
    }

    pub async fn lock(&self) -> Ranked<tokio::sync::MutexGuard<'_, T>> {
        let guard = self.inner.lock().await;
        // Erst nach dem Erwerb prüfen: Futures desselben Tasks (`join!`), die auf dieselbe
        // Sperre warten, sind keine Verletzung.
        Ranked {
            guard,
            _held: enter(self.rank),
        }
    }

    /// Nicht blockierend, kann also nicht verklemmen: keine Rangprüfung.
    pub fn try_lock(&self) -> Result<tokio::sync::MutexGuard<'_, T>, tokio::sync::TryLockError> {
        self.inner.try_lock()
    }

    pub async fn lock_owned(&self) -> Ranked<tokio::sync::OwnedMutexGuard<T>> {
        let guard = Arc::clone(&self.inner).lock_owned().await;
        Ranked {
            guard,
            _held: enter(self.rank),
        }
    }
}

/// `tokio::sync::RwLock` mit festem Rang.
#[derive(Debug)]
pub struct OrderedRwLock<T> {
    rank: u32,
    inner: Arc<tokio::sync::RwLock<T>>,
}

impl<T> OrderedRwLock<T> {
    pub fn new(rank: u32, value: T) -> Self {
        Self {
            rank,
            inner: Arc::new(tokio::sync::RwLock::new(value)),
        }
    }

    pub async fn read(&self) -> Ranked<tokio::sync::RwLockReadGuard<'_, T>> {
        let guard = self.inner.read().await;
        Ranked {
            guard,
            _held: enter(self.rank),
        }
    }

    /// Nicht blockierend, kann also nicht verklemmen: keine Rangprüfung.
    pub fn try_read(
        &self,
    ) -> Result<tokio::sync::RwLockReadGuard<'_, T>, tokio::sync::TryLockError> {
        self.inner.try_read()
    }

    /// Lese-Guard, der in eine abgetrennte Aufgabe mitwandern kann.
    pub async fn read_owned(&self) -> Ranked<tokio::sync::OwnedRwLockReadGuard<T>> {
        let guard = Arc::clone(&self.inner).read_owned().await;
        Ranked {
            guard,
            _held: enter(self.rank),
        }
    }

    pub async fn write(&self) -> Ranked<tokio::sync::RwLockWriteGuard<'_, T>> {
        let guard = self.inner.write().await;
        Ranked {
            guard,
            _held: enter(self.rank),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_are_strictly_ascending() {
        assert!(ALL_RANKS.windows(2).all(|w| w[0] < w[1]));
    }

    #[tokio::test]
    async fn ascending_acquisition_and_reacquisition_are_accepted() {
        let low = OrderedMutex::new(RANK_FLUSH_MUTEX, ());
        let high = OrderedRwLock::new(RANK_STATE_RWLOCK, ());
        for _ in 0..2 {
            let _a = low.lock().await;
            let _b = high.read().await;
        }
        let _c = enter(RANK_BLOCK_CACHE);
        let _d = enter(RANK_BLOCK_CACHE);
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "Lock-Rangverletzung")]
    fn descending_acquisition_is_rejected() {
        let _high = enter(RANK_STATE_RWLOCK);
        let _low = enter(RANK_FLUSH_MUTEX);
    }

    #[test]
    fn s07_lock_inventory_covers_all_ranks_and_forbids_sync_await() {
        assert_eq!(LOCK_INVENTORY.len(), ALL_RANKS.len());
        for (entry, &expected_rank) in LOCK_INVENTORY.iter().zip(ALL_RANKS.iter()) {
            assert_eq!(
                entry.rank, expected_rank,
                "Rangabweichung bei {}",
                entry.name
            );
            assert!(!entry.name.is_empty());
            assert!(!entry.notes.is_empty());
            if !entry.is_async {
                assert!(
                    !entry.held_across_await,
                    "Synchrones Lock {} darf nie über .await gehalten werden",
                    entry.name
                );
                assert!(
                    !entry.file_io_under_lock,
                    "Synchrones Lock {} darf kein Datei-I/O halten",
                    entry.name
                );
            }
        }
    }
}

#[cfg(all(test, debug_assertions))]
mod operation_tests {
    use super::*;

    /// `join!` läuft in einem Task: jede Operation prüft nur die eigenen Sperren.
    #[tokio::test]
    async fn joined_operations_are_checked_separately() {
        let high = OrderedMutex::new(RANK_CATALOG_MUTEX, ());
        let low = OrderedMutex::new(RANK_FLUSH_MUTEX, ());
        tokio::join!(
            operation(async {
                let _high = high.lock().await;
                tokio::task::yield_now().await;
            }),
            operation(async {
                let _low = low.lock().await;
            }),
        );
    }

    #[tokio::test]
    #[should_panic(expected = "Lock-Rangverletzung")]
    async fn nested_operation_inherits_the_outer_locks() {
        let high = OrderedMutex::new(RANK_CATALOG_MUTEX, ());
        let low = OrderedMutex::new(RANK_FLUSH_MUTEX, ());
        operation(async {
            let _high = high.lock().await;
            operation(async {
                let _low = low.lock().await;
            })
            .await;
        })
        .await;
    }
}
