#![allow(clippy::expect_used)] // Messhilfe: Fehler sind hier Abbruchgründe, kein Produktionspfad
//! # Zählsonde für den Range-Scan (PR 1, Messklasse: belastbar)
//!
//! Befüllt einen `LsmStorage` mit `PREPOPULATE` Schlüsseln, erzwingt einen Flush (Daten liegen
//! dann in SSTables) und führt `scans` Range-Scans über je `WINDOW` Einträge aus.
//! Für `valgrind --tool=dhat` ist die Differenz zweier Läufe (scans=1 gegen scans=101) die
//! Allokationslast je Scan. Aufruf: `scan_path_counts <scans>`.
#![allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use std::ops::Bound;

const PREPOPULATE: usize = 5_000;
const WINDOW: usize = 500;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let scans: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let dir = tempfile::TempDir::new().expect("tempdir");
    let storage = LsmStorage::new(LsmConfig {
        path: dir.path().to_path_buf(),
        memtable_size_limit: 1024 * 1024,
        ..Default::default()
    })
    .await
    .expect("open");
    let val = vec![0xA5u8; 128];
    let mut tx_counter = 1u64;
    for chunk_start in (0..PREPOPULATE).step_by(100) {
        let tx = TxId::new(tx_counter);
        tx_counter += 1;
        for i in chunk_start..(chunk_start + 100).min(PREPOPULATE) {
            let key = format!("key_{i:08}").into_bytes();
            storage.put(tx, &key, &val).await.expect("put");
        }
        storage.commit(tx).await.expect("commit");
    }
    storage.force_flush().await.expect("flush");
    let start_key = format!("key_{:08}", 1_000).into_bytes();
    let end_key = format!("key_{:08}", 1_000 + WINDOW).into_bytes();
    let mut total = 0usize;
    for _ in 0..scans {
        let items = storage
            .scan(
                Bound::Included(start_key.as_slice()),
                Bound::Excluded(end_key.as_slice()),
                None,
            )
            .await
            .expect("scan");
        total += items.len();
    }
    println!("scans={scans} items_total={total}");
    drop(storage);
}
