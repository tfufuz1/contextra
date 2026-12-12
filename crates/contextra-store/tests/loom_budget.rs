//! Loom-Modell des Schreibbudgets (`SB-32`): Umbuchen beim Apply darf nie Platz vortäuschen.
//!
//!   RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-store --release --test loom_budget

#![cfg(contextra_loom)]

use contextra_store::budget::BudgetLedger;
use loom::thread;
use std::sync::Arc;

#[test]
fn loom_settle_never_opens_a_gap_for_over_admission() {
    loom::model(|| {
        let ledger = Arc::new(BudgetLedger::with_write_limit(1000, 100));
        let first = ledger.try_reserve_write(60, 1).expect("passt");

        let applier = thread::spawn(move || first.settle_to_memtable(60));
        let other = Arc::clone(&ledger);
        let writer = thread::spawn(move || other.try_reserve_write(60, 1).is_ok());

        applier.join().expect("applier");
        assert!(
            !writer.join().expect("writer"),
            "über den Schreibanteil zugelassen"
        );
        assert_eq!(ledger.write_used(), 60);
    });
}
