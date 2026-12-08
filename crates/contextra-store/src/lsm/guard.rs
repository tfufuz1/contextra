//! # Zugriffsschutz & Guards (Ring 1)

use crate::memtable::MemTable;
use std::sync::Arc;

pub struct LsmState {
    pub(crate) memtable: Arc<MemTable>,
    pub(crate) immutable_memtables: Vec<Arc<MemTable>>,
}
