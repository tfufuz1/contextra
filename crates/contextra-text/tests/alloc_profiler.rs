//! Zählender Allokator für das Integrations-Binary.
//!
//! Gezählt wird je Thread, damit parallel laufende Tests sich nicht verfälschen.

use std::alloc::System;

use contextra_sys::counting_alloc::{thread_snapshot, ThreadCountingAlloc};

#[global_allocator]
static A: ThreadCountingAlloc<System> = ThreadCountingAlloc::new(System);

/// Bisher auf diesem Thread angeforderte Bytes.
pub(crate) fn allocated_bytes() -> u64 {
    thread_snapshot().bytes
}
