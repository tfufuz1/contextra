//! Modell der Sync-Fassade selbst: nur unter `RUSTFLAGS="--cfg contextra_loom"` (`D-128`).
#![cfg(contextra_loom)]

use contextra_store::sync::{thread, Arc, Mutex};

#[test]
fn loom_mutex_verliert_kein_inkrement() {
    loom::model(|| {
        let m = Arc::new(Mutex::new(0u32));
        let other = Arc::clone(&m);
        let handle = thread::spawn(move || *other.lock() += 1);
        *m.lock() += 1;
        assert!(handle.join().is_ok());
        assert_eq!(*m.lock(), 2);
    });
}
