//! Eigenständiges Beispiel zur isolierten Verwendung von `contextra_store::txn` (`V3`, ohne SSI).
//!
//! Zeigt:
//! 1. Atomare Snapshot-Pin-Registrierung (`SnapshotRegistry::pin_current` / `gc_horizon`)
//! 2. Sharded Transaktionspufferung (`TxBuffer`)

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use contextra_store::txn::{IndexOp, SnapshotRegistry, TxBuffer};
use contextra_types::types::{DocId, TxId};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Contextra MVCC V3 Standalone-Beispiel ===");

    let registry = Arc::new(SnapshotRegistry::new());
    let visible = Arc::new(AtomicU64::new(10));
    let tx_buffer = TxBuffer::<String>::new();

    let tx1 = TxId::new(101);
    let guard1 = registry.pin_current(&visible);
    println!(
        "Tx1 pinned bei visible_seq={}, gc_horizon={}",
        guard1.seq_no(),
        registry.gc_horizon(&visible)
    );

    tx_buffer.begin(tx1);
    tx_buffer.stage(
        tx1,
        IndexOp::Insert {
            doc_id: DocId::from(1u64),
            data: "balance:90".to_string(),
        },
    )?;

    visible.store(15, Ordering::Release);
    println!(
        "Während guard1 aktiv ist bleibt gc_horizon={}",
        registry.gc_horizon(&visible)
    );

    let ops = tx_buffer.drain(tx1);
    println!("Tx1 ge-draint: {} op(s)", ops.len());

    drop(guard1);
    println!(
        "Nach Drop des Guards steigt gc_horizon={}",
        registry.gc_horizon(&visible)
    );

    println!("=== Beispiel erfolgreich beendet ===");
    Ok(())
}
