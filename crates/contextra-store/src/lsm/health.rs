//! Ursachen hinter `LsmStorage::health` (`SB-34`).
//!
//! Jede Quelle führt ihr eigenes Bit, damit der Erfolg einer Quelle nie den Fehler einer
//! anderen verdeckt. Vergiftetes WAL und `ReadOnlyDegraded` führt die Pipeline selbst.

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Default)]
pub(crate) struct HealthState {
    /// Erasure-Journal vergiftet; wird nie zurückgesetzt.
    journal_poisoned: AtomicBool,
    flush_failing: AtomicBool,
    merge_failing: AtomicBool,
    /// Abgeleitete `CSG2`-Segmente beim Öffnen fehlend/defekt; Neuaufbau aus KV nötig (S-01).
    derived_rebuild_needed: AtomicBool,
}

impl HealthState {
    pub(crate) fn poison_journal(&self) {
        self.journal_poisoned.store(true, Ordering::Release);
    }

    pub(crate) fn set_flush_failing(&self, failing: bool) {
        self.flush_failing.store(failing, Ordering::Release);
    }

    pub(crate) fn set_merge_failing(&self, failing: bool) {
        self.merge_failing.store(failing, Ordering::Release);
    }

    pub(crate) fn set_derived_rebuild_needed(&self, needed: bool) {
        self.derived_rebuild_needed.store(needed, Ordering::Release);
    }

    pub(crate) fn is_journal_poisoned(&self) -> bool {
        self.journal_poisoned.load(Ordering::Acquire)
    }

    pub(crate) fn is_background_failing(&self) -> bool {
        self.flush_failing.load(Ordering::Acquire) || self.merge_failing.load(Ordering::Acquire)
    }

    pub(crate) fn is_derived_rebuild_needed(&self) -> bool {
        self.derived_rebuild_needed.load(Ordering::Acquire)
    }
}
