//! # Zugriffsschutz & Guards (Ring 1)
//!
//! Verwaltet RAII-Guards fuer Lese- und Schreibtransaktionen.

use crate::memtable::MemTable;
use std::sync::Arc;

/// Proof that `commit_mutex` is currently held by the calling task.
/// Can only be constructed while holding the mutex guard.
pub struct CommitGuard<'a> {
    pub(super) _lock: &'a crate::lsm::lock_order::Ranked<tokio::sync::MutexGuard<'a, ()>>,
}

pub struct LsmState {
    pub(crate) memtable: Arc<MemTable>,
    pub(crate) immutable_memtables: Vec<Arc<MemTable>>,
}
