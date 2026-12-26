//! Zählende Allokator-Wrapper für deterministische Speichertests (`B-904`, `D-208`).
//!
//! Gezählt werden logisch angeforderte Heap-Bytes (nicht RSS), daher unabhängig von Arena- und
//! Cache-Retention des Systemallokators und auch unter ASan gültig.
//!
//! - [`CountingAlloc`] zählt **prozessweit** (lebende Bytes, Spitze, Allokationen). Tests, die ihn
//!   nutzen, brauchen ein eigenes Test-Binary ohne parallel allokierende Threads.
//! - [`ThreadCountingAlloc`] zählt **je Thread** (Allokationen, Freigaben, angeforderte Bytes) und
//!   eignet sich für Budgets in Binaries mit parallel laufenden Tests.

use std::alloc::{GlobalAlloc, Layout};
use std::cell::Cell;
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

/// Zählerstände des aufrufenden Threads, siehe [`thread_snapshot`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreadAllocSnapshot {
    /// Erfolgreiche Anforderungen (`alloc`, `alloc_zeroed`, `realloc`).
    pub allocs: u64,
    /// Freigaben (`dealloc` und die bei `realloc` abgelöste Anforderung).
    pub deallocs: u64,
    /// Summe der angeforderten Bytes; `realloc` zählt mit der vollen neuen Größe.
    pub bytes: u64,
}

impl ThreadAllocSnapshot {
    /// Zuwachs seit `earlier` (Momentaufnahme desselben Threads).
    pub const fn since(self, earlier: Self) -> Self {
        Self {
            allocs: self.allocs.wrapping_sub(earlier.allocs),
            deallocs: self.deallocs.wrapping_sub(earlier.deallocs),
            bytes: self.bytes.wrapping_sub(earlier.bytes),
        }
    }
}

// `const`-Initialisierung eines Typs ohne Destruktor: Der Zugriff aus dem Allokator allokiert
// selbst nicht und registriert nichts für den Thread-Abbau.
thread_local! {
    static THREAD_COUNTS: Cell<ThreadAllocSnapshot> = const {
        Cell::new(ThreadAllocSnapshot { allocs: 0, deallocs: 0, bytes: 0 })
    };
}

/// Zählerstände des aufrufenden Threads. Sie steigen nur, wenn ein [`ThreadCountingAlloc`] als
/// `#[global_allocator]` eingetragen ist (oder direkt aufgerufen wird), und gelten gemeinsam für
/// alle Instanzen. Während des Thread-Abbaus liefert die Funktion Nullstände.
pub fn thread_snapshot() -> ThreadAllocSnapshot {
    THREAD_COUNTS
        .try_with(Cell::get)
        .unwrap_or(ThreadAllocSnapshot {
            allocs: 0,
            deallocs: 0,
            bytes: 0,
        })
}

fn count_thread(allocs: u64, deallocs: u64, bytes: u64) {
    THREAD_COUNTS
        .try_with(|counts| {
            let old = counts.get();
            counts.set(ThreadAllocSnapshot {
                allocs: old.allocs.wrapping_add(allocs),
                deallocs: old.deallocs.wrapping_add(deallocs),
                bytes: old.bytes.wrapping_add(bytes),
            });
        })
        // `AccessError` gibt es nur beim Thread-Abbau; dann wird bewusst nicht gezählt, denn ein
        // Allokator darf weder panicken noch selbst einen Fehler melden.
        .unwrap_or(());
}

/// `GlobalAlloc`-Wrapper um `A`, der je Thread zählt; Abfrage über [`thread_snapshot`].
#[derive(Debug)]
pub struct ThreadCountingAlloc<A: GlobalAlloc> {
    inner: A,
}

impl<A: GlobalAlloc> ThreadCountingAlloc<A> {
    /// Neuer Zähler um `inner` (`const`, damit als `#[global_allocator]` nutzbar).
    pub const fn new(inner: A) -> Self {
        Self { inner }
    }
}

// SAFETY: Jede Methode delegiert unverändert mit denselben Argumenten an `inner`; die Verträge von
// `GlobalAlloc` gehen daher unverändert auf den Aufrufer über. Die Zählung nutzt eine
// thread-lokale `Cell` ohne Destruktor, ruft nie den Allokator auf und kann nicht panicken.
unsafe impl<A: GlobalAlloc> GlobalAlloc for ThreadCountingAlloc<A> {
    // SAFETY: Der Vertrag von `GlobalAlloc::alloc` gilt unverändert und wird an `inner` delegiert.
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: `layout` stammt vom Aufrufer und erfüllt dessen Vertrag; unverändert weitergereicht.
        let ptr = unsafe { self.inner.alloc(layout) };
        if !ptr.is_null() {
            count_thread(1, 0, len(layout));
        }
        ptr
    }

    // SAFETY: Der Vertrag von `GlobalAlloc::alloc_zeroed` gilt unverändert und wird an `inner` delegiert.
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: wie `alloc`.
        let ptr = unsafe { self.inner.alloc_zeroed(layout) };
        if !ptr.is_null() {
            count_thread(1, 0, len(layout));
        }
        ptr
    }

    // SAFETY: Der Vertrag von `GlobalAlloc::dealloc` gilt unverändert und wird an `inner` delegiert.
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr`/`layout` stammen laut Vertrag aus einem früheren `alloc` dieses
        // Allokators und werden unverändert an `inner` gereicht.
        unsafe { self.inner.dealloc(ptr, layout) };
        count_thread(0, 1, 0);
    }

    // SAFETY: Der Vertrag von `GlobalAlloc::realloc` gilt unverändert und wird an `inner` delegiert.
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: Vertrag von `realloc` (Zeiger aus diesem Allokator, gültiges Layout,
        // `new_size` > 0) liegt beim Aufrufer; unverändert weitergereicht.
        let new = unsafe { self.inner.realloc(ptr, layout, new_size) };
        if !new.is_null() {
            count_thread(1, 1, u64::try_from(new_size).unwrap_or(u64::MAX));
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

    /// Lehnt jede Anforderung ab.
    struct Voll;

    // SAFETY: Liefert nur Nullzeiger, was `GlobalAlloc` als Ablehnung vorsieht; `dealloc` wird
    // deshalb nie mit einem eigenen Zeiger aufgerufen und tut nichts.
    unsafe impl GlobalAlloc for Voll {
        // SAFETY: Ohne Vorbedingungen.
        unsafe fn alloc(&self, _: Layout) -> *mut u8 {
            std::ptr::null_mut()
        }
        // SAFETY: Ohne Vorbedingungen.
        unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
    }

    #[test]
    fn abgelehnte_anforderungen_zaehlen_nicht() {
        let a = CountingAlloc::new(Voll);
        let t = ThreadCountingAlloc::new(Voll);
        let l = Layout::new::<u64>();
        let vorher = thread_snapshot();
        // SAFETY: Layout mit Größe > 0; `Voll` liefert null, es gibt nichts freizugeben.
        unsafe {
            assert!(a.alloc(l).is_null() && a.alloc_zeroed(l).is_null());
            assert!(t.alloc(l).is_null() && t.alloc_zeroed(l).is_null());
        }
        let s = a.snapshot();
        assert_eq!((s.live, s.peak, s.allocs), (0, 0, 0));
        assert_eq!(thread_snapshot(), vorher);
    }

    #[test]
    fn verkleinern_senkt_die_lebenden_bytes() {
        let a = CountingAlloc::new(System);
        let gross = Layout::new::<[u64; 64]>();
        let klein = Layout::new::<[u64; 8]>();
        // SAFETY: Layout mit Größe > 0; der Zeiger geht unten an denselben Allokator.
        let p = unsafe { a.alloc_zeroed(gross) };
        assert!(!p.is_null());
        // SAFETY: `p` stammt aus `a` mit Layout `gross`, neue Größe > 0.
        let p = unsafe { a.realloc(p, gross, klein.size()) };
        assert!(!p.is_null());
        let s = a.snapshot();
        assert_eq!((s.live, s.peak, s.allocs), (64, 512, 2));
        // SAFETY: `p` stammt aus `a.realloc` und hat jetzt das Layout `klein`.
        unsafe { a.dealloc(p, klein) };
        assert_eq!(a.snapshot().live, 0);
    }

    #[test]
    fn zaehlt_je_thread_anforderungen_freigaben_und_bytes() {
        let a = ThreadCountingAlloc::new(System);
        let l = Layout::new::<[u64; 16]>();
        let l2 = Layout::new::<[u64; 64]>();
        let before = thread_snapshot();
        // SAFETY: Layout mit Größe > 0; der Zeiger geht unten an denselben Allokator.
        let p = unsafe { a.alloc_zeroed(l) };
        assert!(!p.is_null());
        // SAFETY: `p` stammt aus `a` mit Layout `l`, neue Größe > 0.
        let p = unsafe { a.realloc(p, l, l2.size()) };
        assert!(!p.is_null());
        // SAFETY: `p` stammt aus `a.realloc` und hat jetzt das Layout `l2`.
        unsafe { a.dealloc(p, l2) };
        assert_eq!(
            thread_snapshot().since(before),
            ThreadAllocSnapshot {
                allocs: 2,
                deallocs: 2,
                bytes: 128 + 512
            }
        );
    }

    #[test]
    fn fremder_thread_veraendert_die_eigenen_zaehler_nicht() {
        let a = ThreadCountingAlloc::new(System);
        let before = thread_snapshot();
        let foreign = std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    let start = thread_snapshot();
                    let l = Layout::new::<[u8; 4096]>();
                    // SAFETY: Layout mit Größe > 0; Freigabe direkt darunter mit demselben Layout.
                    let p = unsafe { a.alloc(l) };
                    assert!(!p.is_null());
                    // SAFETY: `p` stammt aus `a.alloc(l)`.
                    unsafe { a.dealloc(p, l) };
                    thread_snapshot().since(start)
                })
                .join()
        });
        let expected = ThreadAllocSnapshot {
            allocs: 1,
            deallocs: 1,
            bytes: 4096,
        };
        assert!(matches!(foreign, Ok(delta) if delta == expected));
        assert_eq!(thread_snapshot(), before);
    }
}
