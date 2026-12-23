//! Loom-Modell des Stoppsignals (`B-556`): nur unter `RUSTFLAGS="--cfg contextra_loom"`.
//!
//! Ginge ein Stopp verloren, hinge der Arbeiter und Loom meldete die Verklemmung.
#![cfg(contextra_loom)]

use contextra_store::pending_signal::PendingSignal;
use contextra_store::sync::{thread, Arc};

#[test]
fn loom_stopp_vor_oder_waehrend_des_wartens_geht_nicht_verloren() {
    loom::model(|| {
        let signal = Arc::new(PendingSignal::new());
        let other = Arc::clone(&signal);
        let worker = thread::spawn(move || while matches!(other.wait_for_work(), Ok(true)) {});
        assert!(signal.wake().is_ok());
        assert!(signal.stop().is_ok());
        assert!(worker.join().is_ok());
    });
}

/// Loom kennt keine Zeit: `sleep` kehrt nur durch den Stopp zurück.
#[test]
fn loom_stopp_beendet_den_backoff() {
    loom::model(|| {
        let signal = Arc::new(PendingSignal::new());
        let other = Arc::clone(&signal);
        let worker = thread::spawn(move || matches!(other.sleep(Default::default()), Ok(false)));
        assert!(signal.stop().is_ok());
        assert!(matches!(worker.join(), Ok(true)));
    });
}
