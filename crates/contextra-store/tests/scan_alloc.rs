//! `B-549`: `BorrowingScan` liefert 10k Einträge ohne Allokation je Eintrag.
//!
//! Eigenes Test-Binary: `CountingAlloc` zählt prozessweit.

#![allow(clippy::expect_used)]

use contextra_ports::StorageEngine;
use contextra_store::{LsmConfig, LsmStorage};
use contextra_sys::counting_alloc::CountingAlloc;
use contextra_types::TxId;
use std::alloc::System;

#[global_allocator]
static ALLOC: CountingAlloc<System> = CountingAlloc::new(System);

const N: usize = 10_000;

async fn gefuellt(dir: &std::path::Path) -> LsmStorage {
    let storage = LsmStorage::new(LsmConfig {
        path: dir.to_path_buf(),
        ..Default::default()
    })
    .await
    .expect("open");
    for chunk in 0..(N / 1_000) {
        let tx = TxId::new(chunk as u64 + 1);
        for i in 0..1_000 {
            let k = format!("p/{:06}", chunk * 1_000 + i);
            storage
                .put(tx, k.as_bytes(), b"wert-wert-wert")
                .await
                .expect("put");
        }
        storage.commit(tx).await.expect("commit");
    }
    storage.flush().await.expect("flush");
    storage
}

#[tokio::test(flavor = "current_thread")]
async fn scan_10k_ohne_allokation() {
    let dir = tempfile::tempdir().expect("tmp");
    let storage = gefuellt(dir.path()).await;
    let mut scan = storage.borrowing_scan_probe(b"p/").await.expect("scan");
    // Aufwärmen: erster Block wird gelesen und gecacht.
    let before = ALLOC.snapshot();
    let mut count = 0usize;
    while scan.advance_lens().expect("advance").is_some() {
        count += 1;
    }
    let after = ALLOC.snapshot();
    assert_eq!(count, N);
    let allocs = after.allocs - before.allocs;
    // Blocklesen darf allokieren, je Eintrag aber nicht: weit unter einer Allokation je Eintrag.
    assert!(
        allocs < (N as u64) / 20,
        "{allocs} Allokationen für {N} Einträge"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn seek_springt_und_liefert_reihenfolge() {
    let dir = tempfile::tempdir().expect("tmp");
    let storage = gefuellt(dir.path()).await;
    let mut scan = storage.borrowing_scan_probe(b"p/").await.expect("scan");
    scan.seek(b"p/005000").expect("seek");
    assert!(scan.advance_lens().expect("adv").is_some());
    assert_eq!(scan.current_key().as_deref(), Some(&b"p/005000"[..]));
    assert!(scan.advance_lens().expect("adv").is_some());
    assert_eq!(scan.current_key().as_deref(), Some(&b"p/005001"[..]));
}
