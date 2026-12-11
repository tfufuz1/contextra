//! Atomarer Veröffentlichungspunkt für unveränderliche Snapshots (`I-VEC-6`, `PLAN` §5.3).
//!
//! Ein [`PublishCell`] hält genau einen `Arc<T>`. Leser klonen den `Arc` unter einem kurzen
//! Lese-Lock und arbeiten danach ohne Lock auf ihrem Snapshot; der Schreiber tauscht den
//! `Arc` unter einem kurzen Schreib-Lock aus. Ein Leser sieht damit entweder den alten oder
//! den neuen Stand, nie eine Mischung. Unter dem Lock passiert nichts außer dem Zeigertausch,
//! deshalb gibt es weder Rekursion noch einen weiteren Lock darunter.
//!
//! Unter `cfg(contextra_loom)` laufen `Arc` und `RwLock` über Loom (Test `loom_publish`).

#[cfg(contextra_loom)]
use loom::sync::{Arc, RwLock};
#[cfg(not(contextra_loom))]
use parking_lot::RwLock;
#[cfg(not(contextra_loom))]
use std::sync::Arc;

/// Teilbare Zelle mit dem jeweils veröffentlichten Snapshot.
#[derive(Debug)]
pub struct PublishCell<T> {
    current: Arc<RwLock<Arc<T>>>,
}

impl<T> Clone for PublishCell<T> {
    fn clone(&self) -> Self {
        Self {
            current: Arc::clone(&self.current),
        }
    }
}

impl<T> PublishCell<T> {
    /// Erzeugt eine Zelle mit dem Anfangsstand `initial`.
    pub fn new(initial: T) -> Self {
        Self {
            current: Arc::new(RwLock::new(Arc::new(initial))),
        }
    }

    /// Liefert den aktuell veröffentlichten Snapshot. Der Lock endet vor der Rückgabe.
    pub fn load(&self) -> Arc<T> {
        Arc::clone(&self.read_guard())
    }

    /// Ersetzt den veröffentlichten Snapshot atomar durch `next`.
    ///
    /// Der alte Snapshot wird erst nach dem Lock freigegeben, damit ein teurer `Drop`
    /// keine Leser blockiert.
    pub fn store(&self, next: T) {
        let next = Arc::new(next);
        let old = std::mem::replace(&mut *self.write_guard(), next);
        drop(old);
    }

    #[cfg(not(contextra_loom))]
    fn read_guard(&self) -> parking_lot::RwLockReadGuard<'_, Arc<T>> {
        self.current.read()
    }

    #[cfg(not(contextra_loom))]
    fn write_guard(&self) -> parking_lot::RwLockWriteGuard<'_, Arc<T>> {
        self.current.write()
    }

    // Unter Loom liefert `RwLock` ein `LockResult`. Unter dem Lock läuft nur ein Zeigertausch,
    // der nicht paniken kann; ein vergifteter Lock enthält daher stets einen gültigen Zeiger.
    #[cfg(contextra_loom)]
    fn read_guard(&self) -> loom::sync::RwLockReadGuard<'_, Arc<T>> {
        self.current
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    #[cfg(contextra_loom)]
    fn write_guard(&self) -> loom::sync::RwLockWriteGuard<'_, Arc<T>> {
        self.current
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
