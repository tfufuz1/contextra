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
    // Erster Durchlauf füllt den BlockCache (O_DIRECT nutzt je Block einen ausgerichteten Puffer).
    let mut count = 0usize;
    while scan.advance_lens().expect("advance").is_some() {
        count += 1;
    }
    assert_eq!(count, N);

    // Zweiter Durchlauf auf warmem BlockCache: 0 Heap-Allokationen über 10.000 Einträge.
    scan.seek(b"p/").expect("seek start");
    let warm_before = ALLOC.snapshot();
    let mut warm_count = 0usize;
    while scan.advance_lens().expect("advance").is_some() {
        warm_count += 1;
    }
    let warm_after = ALLOC.snapshot();
    assert_eq!(warm_count, N);
    let warm_allocs = warm_after.allocs - warm_before.allocs;
    assert_eq!(warm_allocs, 0, "warmer 10k-Scan allokierte {warm_allocs}x");
}

/// `B-549`: Differenztest zwischen `BorrowingScan` und `scan_range` / `scan_prefix` über
/// deterministisch erzeugte Put-, Overwrite-, Delete- und Flush-Zyklen sowie `advance_stoppable`.
#[tokio::test(flavor = "current_thread")]
async fn borrowing_scan_differenztest_gegen_scan_range() {
    use contextra_store::SCAN_STOP_CHECK_STRIDE;
    use contextra_types::ContextraError;
    use std::ops::Bound;

    let dir = tempfile::tempdir().expect("tmp");
    let storage = LsmStorage::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    })
    .await
    .expect("open");

    // Deterministischer LCG (kein externer Zufall).
    let mut state: u64 = 0x549_BEEF_CAFE_1234;
    let mut next_u64 = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        state
    };

    for step in 1..=1_500u64 {
        let tx = TxId::new(step);
        let id = next_u64() % 400;
        let prefix = if (next_u64() & 1) == 0 { "a" } else { "b" };
        let key = format!("{prefix}/{id:04}");
        if (next_u64() % 5) == 0 {
            storage.delete(tx, key.as_bytes()).await.expect("delete");
        } else {
            let val = format!("v-{step}-{}", next_u64() % 97);
            storage
                .put(tx, key.as_bytes(), val.as_bytes())
                .await
                .expect("put");
        }
        storage.commit(tx).await.expect("commit");
        if step % 300 == 0 {
            storage.force_flush().await.expect("flush");
        }
    }

    // 1. Vollständiger Range-Scan: identische Folge zu `scan_prefix(b"")`.
    let expected = storage.scan_prefix(b"").await.expect("scan_prefix all");
    let mut cur = storage
        .open_range_cursor(Bound::Unbounded, Bound::Unbounded, u64::MAX)
        .await
        .expect("open_range_cursor");
    let mut got = Vec::new();
    while let Some((k, v)) = cur.advance().expect("advance") {
        got.push((
            bytes::Bytes::copy_from_slice(k),
            bytes::Bytes::copy_from_slice(v),
        ));
    }
    assert_eq!(got, expected);

    // 2. Präfix-Scan "a/" inklusive `seek`.
    let expected_a = storage.scan_prefix(b"a/").await.expect("scan_prefix");
    let mut cur_a = storage
        .open_prefix_cursor(b"a/", u64::MAX)
        .await
        .expect("open_prefix_cursor");
    let mut got_a = Vec::new();
    while let Some((k, v)) = cur_a.advance().expect("advance") {
        got_a.push((
            bytes::Bytes::copy_from_slice(k),
            bytes::Bytes::copy_from_slice(v),
        ));
    }
    assert_eq!(got_a, expected_a);

    cur_a.seek(b"a/0200").expect("seek");
    let expected_tail: Vec<_> = expected_a
        .into_iter()
        .filter(|(k, _)| k.as_ref() >= &b"a/0200"[..])
        .collect();
    let mut got_tail = Vec::new();
    while let Some((k, v)) = cur_a.advance().expect("advance") {
        got_tail.push((
            bytes::Bytes::copy_from_slice(k),
            bytes::Bytes::copy_from_slice(v),
        ));
    }
    assert_eq!(got_tail, expected_tail);

    // 3. Kooperativer Abbruch über `advance_stoppable` (Stride 64).
    let mut cur_stop = storage
        .open_range_cursor(Bound::Unbounded, Bound::Unbounded, u64::MAX)
        .await
        .expect("open_range_cursor stop");
    let mut steps = 0usize;
    let res = loop {
        match cur_stop.advance_stoppable(&|| true) {
            Ok(Some(_)) => steps += 1,
            Ok(None) => break Ok(steps),
            Err(e) => break Err(e),
        }
    };
    assert!(matches!(res, Err(ContextraError::Timeout(_))));
    assert!(
        steps < SCAN_STOP_CHECK_STRIDE,
        "Abbruch erst nach {steps} Schritten statt < {SCAN_STOP_CHECK_STRIDE}"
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
