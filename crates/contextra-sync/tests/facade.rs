//! API-Vertrag der Fassade im Normalbau.
#![cfg(not(contextra_loom))]

use contextra_sync::{thread, Arc, Mutex, RwLock};

#[test]
fn mutex_serialisiert_zwei_schreiber() {
    let m = Arc::new(Mutex::new(0u32));
    let other = Arc::clone(&m);
    let handle = thread::spawn(move || *other.lock() += 1);
    *m.lock() += 1;
    assert!(handle.join().is_ok());
    assert_eq!(*m.lock(), 2);
}

#[test]
fn try_lock_scheitert_bei_gehaltenem_guard() {
    let m = Mutex::new(());
    let held = m.lock();
    assert!(m.try_lock().is_none());
    drop(held);
    assert!(m.try_lock().is_some());
}

#[test]
fn rwlock_liest_geschriebenen_wert() {
    let l = RwLock::new(1u32);
    *l.write() = 7;
    assert_eq!(*l.read(), 7);
}
