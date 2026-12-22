//! # Lebensdauer eines `LsmStorage` (WP-L1, `R-4`, `D-27`, `DEC-25`, `DEC-43`)
//!
//! [`StoreLifetime`] bündelt die drei Dinge, deren Reihenfolge beim Herunterfahren zählt:
//!
//! 1. die exklusive Verzeichnissperre (`DirLock`),
//! 2. den [`TaskTracker`] aller Hintergrund-Tasks (Pressure-Monitor, Compaction-Loop),
//! 3. das [`CancellationToken`], mit dem diese Tasks beendet werden.
//!
//! **Invariante (Anti-Pattern „DirLock vor `tracker.wait()` droppen“):** Jeder über
//! [`StoreSpawner::spawn`] gestartete Task hält einen Anteil an der Sperre, bis er fertig ist.
//! Die Sperre fällt daher erst, wenn sowohl der `LsmStorage` als auch der letzte interne Task
//! weg sind. Ein zweiter `open()` auf demselben Verzeichnis kann nie mit einem noch laufenden
//! Compaction-Loop der alten Instanz überlappen.
//!
//! Die Sperrdatei wird beim `Drop` nicht gelöscht (`R-4`).
//!
//! Die Sperre selbst liefert `contextra_sys::DirLock`, siehe [`StoreDirLock`].

use crate::lsm::config::DurabilityMode;
use crate::util::StoreDirLock;
use contextra_ports::Clock;
use contextra_types::{ContextraError, Result};
use parking_lot::Mutex;
use std::future::Future;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

/// Erste Wartezeit zwischen zwei Sperrversuchen; verdoppelt sich bis [`MAX_LOCK_BACKOFF`].
const INITIAL_LOCK_BACKOFF: Duration = Duration::from_millis(1);
/// Obergrenze des Backoffs zwischen zwei Sperrversuchen.
const MAX_LOCK_BACKOFF: Duration = Duration::from_millis(50);

/// Erwirbt die Verzeichnissperre und wartet bei Belegung gebunden bis `wait`.
///
/// Der Fristablauf wird über `clock` gemessen (P28: Zeit nur über den Clock-Port); zwischen
/// den Versuchen wird mit exponentiellem Backoff geschlafen. `wait == 0` heißt: genau ein Versuch.
///
/// Typischer Fall für Warten: Ein vorheriger Halter wurde ohne `close()` gedroppt, seine
/// Hintergrund-Tasks beenden sich gerade und geben die Sperre in Kürze frei.
///
/// # Errors
/// `ContextraError::AlreadyLocked`, wenn die Sperre bis zum Fristablauf belegt bleibt;
/// I/O- bzw. Plattformfehler aus [`StoreDirLock::try_acquire`].
pub(crate) async fn acquire_dir_lock(
    dir: &Path,
    durability_mode: DurabilityMode,
    wait: Duration,
    clock: &dyn Clock,
) -> Result<StoreDirLock> {
    let wait_nanos = u64::try_from(wait.as_nanos()).unwrap_or(u64::MAX);
    let deadline = clock.monotonic_nanos().saturating_add(wait_nanos);
    let mut backoff = INITIAL_LOCK_BACKOFF;
    loop {
        if let Some(lock) = StoreDirLock::try_acquire(dir, durability_mode)? {
            return Ok(lock);
        }
        let now = clock.monotonic_nanos();
        if now >= deadline {
            return Err(ContextraError::AlreadyLocked {
                path: format!(
                    "{} (Sperre nach {} ms nicht frei)",
                    dir.display(),
                    wait.as_millis()
                )
                .into(),
            });
        }
        let remaining = Duration::from_nanos(deadline.saturating_sub(now));
        tokio::time::sleep(backoff.min(remaining)).await;
        backoff = backoff.saturating_mul(2).min(MAX_LOCK_BACKOFF);
    }
}

/// Geteilter Anteil an der Verzeichnissperre; der letzte Drop oder `close()` gibt sie frei.
type DirLockShare = Arc<Mutex<Option<StoreDirLock>>>;

/// Lebensdauer-Bündel eines `LsmStorage`: Sperre, Task-Tracker und Abbruch-Token.
#[derive(Debug)]
pub(crate) struct StoreLifetime {
    /// `None`, sobald `close()` die Sperre freigegeben hat (`PS-F06`).
    dir_lock: DirLockShare,
    tracker: TaskTracker,
    cancel: CancellationToken,
}

impl StoreLifetime {
    /// Übernimmt eine bereits erworbene Sperre.
    pub(crate) fn new(dir_lock: StoreDirLock) -> Self {
        Self {
            dir_lock: Arc::new(Mutex::new(Some(dir_lock))),
            tracker: TaskTracker::new(),
            cancel: CancellationToken::new(),
        }
    }

    /// Spawner für interne Hintergrund-Tasks (halten jeweils einen Sperranteil).
    pub(crate) fn spawner(&self) -> StoreSpawner {
        StoreSpawner {
            dir_lock: Arc::clone(&self.dir_lock),
            tracker: self.tracker.clone(),
            cancel: self.cancel.clone(),
        }
    }

    /// Signalisiert allen Tasks das Beenden (idempotent, synchron; auch aus `Drop`).
    pub(crate) fn cancel(&self) {
        self.cancel.cancel();
    }

    /// Bricht alle Tasks ab und wartet, bis jeder getrackte Task beendet ist.
    pub(crate) async fn shutdown(&self) {
        self.cancel.cancel();
        self.tracker.close();
        self.tracker.wait().await;
    }

    /// Gibt die Verzeichnissperre frei, auch wenn noch Anteile leben. Nur nach
    /// [`Self::shutdown`] aufrufen: Dann läuft kein Task mehr, und der Store nimmt keine
    /// Schreibzugriffe mehr an.
    pub(crate) fn release_lock(&self) {
        drop(self.dir_lock.lock().take());
    }
}

/// Startet interne Hintergrund-Tasks eines Stores; es gibt keinen anderen Weg (WP-L1:
/// 0 untracked `tokio::spawn`, statisch geprüft durch `tests/core/no_untracked_spawn.rs`).
#[derive(Debug, Clone)]
pub(crate) struct StoreSpawner {
    dir_lock: DirLockShare,
    tracker: TaskTracker,
    cancel: CancellationToken,
}

impl StoreSpawner {
    /// Abbruch-Token, auf das der Task reagieren muss.
    pub(crate) fn cancel_token(&self) -> CancellationToken {
        self.cancel.clone()
    }

    /// Führt `future` losgelöst vom Aufrufer zu Ende (WP-T2): Wird der Aufrufer verworfen,
    /// läuft der Task weiter; `close()` wartet auf ihn. Für Abschnitte, die Platte und
    /// Speicher gemeinsam ändern und deshalb nicht halb ausgeführt werden dürfen.
    pub(crate) fn run_to_completion<F>(&self, future: F) -> tokio::task::JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        let lock_share = Arc::clone(&self.dir_lock);
        self.tracker.spawn(async move {
            let output = future.await;
            drop(lock_share);
            output
        })
    }

    /// Startet blockierende Arbeit, deren Ergebnis erst später abgeholt wird. Sie hält die
    /// Verzeichnissperre selbst: Wird der Aufrufer vorher verworfen, schreibt sie nie in ein
    /// Verzeichnis, das schon ein anderer Store geöffnet hat.
    pub(crate) fn spawn_blocking<F, T>(&self, work: F) -> tokio::task::JoinHandle<T>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let lock_share = Arc::clone(&self.dir_lock);
        self.tracker.spawn_blocking(move || {
            let output = work();
            drop(lock_share);
            output
        })
    }

    /// Spawnt `future` im Tracker; der Task hält die Verzeichnissperre bis zu seinem Ende.
    pub(crate) fn spawn<F>(&self, future: F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let lock_share = Arc::clone(&self.dir_lock);
        self.tracker.spawn(async move {
            future.await;
            drop(lock_share);
        });
    }
}
