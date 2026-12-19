//! Zählender Allokator-Wrapper für deterministische Speichertests (`B-904`, `D-208`).
//!
//! Zählt logisch angeforderte Heap-Bytes (nicht RSS), daher unabhängig von Arena- und
//! Cache-Retention des Systemallokators und auch unter ASan gültig. Die Zähler sind
//! prozessweit: Tests, die ihn nutzen, brauchen ein eigenes Test-Binary.

use std::alloc::{GlobalAlloc, Layout};
use std::sync::atomic::{AtomicU64, Ordering};

/// Momentaufnahme der Zähler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllocSnapshot {
    /// Aktuell lebende Bytes.
    pub live: u64,
    /// Höchststand der lebenden Bytes seit Start bzw. `reset_peak`.
    pub peak: u64,
    /// Anzahl aller Allokationen (inkl. `realloc`).
    pub allocs: u64,
}

/// `GlobalAlloc`-Wrapper um `A`, der lebende Bytes, Spitze und Allokationszahl zählt.
#[derive(Debug)]
pub struct CountingAlloc<A: GlobalAlloc> {
    inner: A,
    live: AtomicU64,
    peak: AtomicU64,
    allocs: AtomicU64,
}

impl<A: GlobalAlloc> CountingAlloc<A> {
    /// Neuer Zähler um `inner` (`const`, damit als `#[global_allocator]` nutzbar).
    pub const fn new(inner: A) -> Self {
        Self {
            inner,
            live: AtomicU64::new(0),
            peak: AtomicU64::new(0),
            allocs: AtomicU64::new(0),
        }
    }

    /// Aktuelle Zählerstände.
    pub fn snapshot(&self) -> AllocSnapshot {
        AllocSnapshot {
            live: self.live.load(Ordering::Relaxed),
            peak: self.peak.load(Ordering::Relaxed),
            allocs: self.allocs.load(Ordering::Relaxed),
        }
    }

    /// Setzt die Spitze auf den aktuellen Stand der lebenden Bytes.
    pub fn reset_peak(&self) {
        self.peak
            .store(self.live.load(Ordering::Relaxed), Ordering::Relaxed);
    }

    fn add(&self, bytes: u64) {
        let now = self
            .live
            .fetch_add(bytes, Ordering::Relaxed)
            .saturating_add(bytes);
        self.peak.fetch_max(now, Ordering::Relaxed);
    }

    fn sub(&self, bytes: u64) {
        self.live.fetch_sub(bytes, Ordering::Relaxed);
    }
}

fn len(layout: Layout) -> u64 {
    u64::try_from(layout.size()).unwrap_or(u64::MAX)
}

// SAFETY: Jede Methode delegiert unverändert mit denselben Argumenten an `inner`; die
// Verträge von `GlobalAlloc` (Layout, Zeigerherkunft) gehen daher unverändert auf den Aufrufer
// über. Die Zähler sind atomar, rufen nie den Allokator auf und können nicht panicken.
unsafe impl<A: GlobalAlloc> GlobalAlloc for CountingAlloc<A> {
    // SAFETY: Der Vertrag von `GlobalAlloc::alloc` gilt unverändert und wird an `inner` delegiert.
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: `layout` stammt vom Aufrufer und erfüllt dessen Vertrag; unverändert weitergereicht.
        let ptr = unsafe { self.inner.alloc(layout) };
        if !ptr.is_null() {
            self.allocs.fetch_add(1, Ordering::Relaxed);
            self.add(len(layout));
        }
        ptr
    }

    // SAFETY: Der Vertrag von `GlobalAlloc::alloc_zeroed` gilt unverändert und wird an `inner` delegiert.
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: wie `alloc`.
        let ptr = unsafe { self.inner.alloc_zeroed(layout) };
        if !ptr.is_null() {
            self.allocs.fetch_add(1, Ordering::Relaxed);
            self.add(len(layout));
        }
        ptr
    }

    // SAFETY: Der Vertrag von `GlobalAlloc::dealloc` gilt unverändert und wird an `inner` delegiert.
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr`/`layout` stammen laut Vertrag aus einem früheren `alloc` dieses
        // Allokators und werden unverändert an `inner` gereicht.
        unsafe { self.inner.dealloc(ptr, layout) };
        self.sub(len(layout));
    }

    // SAFETY: Der Vertrag von `GlobalAlloc::realloc` gilt unverändert und wird an `inner` delegiert.
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: Vertrag von `realloc` (Zeiger aus diesem Allokator, gültiges Layout,
        // `new_size` > 0) liegt beim Aufrufer; unverändert weitergereicht.
        let new = unsafe { self.inner.realloc(ptr, layout, new_size) };
        if !new.is_null() {
            self.allocs.fetch_add(1, Ordering::Relaxed);
            let old = len(layout);
            let new_len = u64::try_from(new_size).unwrap_or(u64::MAX);
            if new_len >= old {
                self.add(new_len - old);
            } else {
                self.sub(old - new_len);
            }
        }
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::alloc::System;

    #[test]
    fn zaehlt_live_peak_und_realloc() {
        let a = CountingAlloc::new(System);
        let l = Layout::from_size_align(1024, 8).unwrap_or_else(|_| Layout::new::<u8>());
        // SAFETY: gültiges Layout; Zeiger wird unten mit demselben Allokator freigegeben.
        let p = unsafe { a.alloc(l) };
        assert_eq!(a.snapshot().live, 1024);
        // SAFETY: `p` stammt aus `a.alloc(l)`, neue Größe > 0.
        let p = unsafe { a.realloc(p, l, 4096) };
        assert_eq!(a.snapshot().live, 4096);
        let l2 = Layout::from_size_align(4096, 8).unwrap_or_else(|_| Layout::new::<u8>());
        // SAFETY: `p` stammt aus `a.realloc` mit Layout `l2`.
        unsafe { a.dealloc(p, l2) };
        let s = a.snapshot();
        assert_eq!((s.live, s.peak, s.allocs), (0, 4096, 2));
        a.reset_peak();
        assert_eq!(a.snapshot().peak, 0);
    }
}
