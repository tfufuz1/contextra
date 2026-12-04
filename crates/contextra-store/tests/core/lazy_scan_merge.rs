//! WP-R2: fauler k-Way-Merge — Gleichheit mit einem Referenzmodell, Paginierung,
//! Cursor-Grenzen, Akkumulator-Limit und Phantomschutz.

use contextra_ports::{StorageEngine, MAX_SCAN_MERGE_ACCUMULATOR};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::{ContextraError, TxId};
use std::collections::BTreeMap;
use std::ops::Bound;
use tempfile::TempDir;

async fn open(dir: &TempDir) -> LsmStorage {
    LsmStorage::new(LsmConfig {
        path: dir.path().to_path_buf(),
        memtable_size_limit: 64 * 1024 * 1024,
        ..Default::default()
    })
    .await
    .expect("open")
}

fn key(i: usize) -> Vec<u8> {
    format!("k:{i:06}").into_bytes()
}

fn flat(pairs: Vec<contextra_ports::KvPair>) -> Vec<(Vec<u8>, Vec<u8>)> {
    pairs
        .into_iter()
        .map(|(k, v)| (k.to_vec(), v.to_vec()))
        .collect()
}

/// Drei SSTable-Generationen plus MemTable mit Überschreibungen und Tombstones.
/// Mehr als ein MemTable-Teilabschnitt (256) liegt in der aktiven MemTable.
async fn layered(storage: &LsmStorage) -> BTreeMap<Vec<u8>, Vec<u8>> {
    let mut model = BTreeMap::new();
    let mut tx = 0u64;
    for (round, step) in [1usize, 3, 7, 2].into_iter().enumerate() {
        tx += 1;
        let t = TxId::new(tx);
        for i in (0..2_000).step_by(step) {
            let value = format!("r{round}-{i}").into_bytes();
            storage.put(t, &key(i), &value).await.expect("put");
            model.insert(key(i), value);
        }
        storage.commit(t).await.expect("commit");
        tx += 1;
        let t = TxId::new(tx);
        for i in (round..2_000).step_by(11) {
            storage.delete(t, &key(i)).await.expect("delete");
            model.remove(&key(i));
        }
        storage.commit(t).await.expect("commit");
        if round < 3 {
            storage.force_flush().await.expect("flush");
        }
    }
    model
}

#[tokio::test]
async fn merge_matches_reference_model_with_limits_and_pages() {
    let dir = TempDir::new().expect("tempdir");
    let storage = open(&dir).await;
    let model = layered(&storage).await;
    let all: Vec<_> = model.clone().into_iter().collect();

    let full = storage
        .scan(Bound::Unbounded, Bound::Unbounded, None)
        .await
        .expect("scan");
    assert_eq!(flat(full), all);

    let (start, end) = (key(500), key(900));
    let expected: Vec<_> = model
        .range(start.clone()..end.clone())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    for limit in [None, Some(1), Some(5), Some(10_000)] {
        let got = storage
            .scan(Bound::Included(&start), Bound::Excluded(&end), limit)
            .await
            .expect("scan");
        let n = limit.unwrap_or(usize::MAX).min(expected.len());
        assert_eq!(flat(got), expected[..n], "limit {limit:?}");
    }

    let mut paged = Vec::new();
    let mut cursor = None;
    loop {
        let (batch, next) = storage
            .scan_prefix_bounded(b"k:", 97, cursor.as_deref())
            .await
            .expect("page");
        paged.extend(flat(batch));
        match next {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }
    assert_eq!(paged, all);

    // Ein Cursor vor `start` darf den Bereich nicht nach vorn öffnen.
    let (batch, _) = storage
        .scan_bounded(
            Bound::Included(&start),
            Bound::Excluded(&end),
            3,
            Some(key(0).as_slice()),
        )
        .await
        .expect("bounded");
    assert_eq!(flat(batch), expected[..3]);
}

#[tokio::test]
async fn unbounded_scan_over_accumulator_limit_fails_but_pages_succeed() {
    let dir = TempDir::new().expect("tempdir");
    let storage = open(&dir).await;
    let total = MAX_SCAN_MERGE_ACCUMULATOR + 1;
    for (n, chunk) in (0..total).collect::<Vec<_>>().chunks(5_000).enumerate() {
        let tx = TxId::new(1 + n as u64);
        let batch: Vec<contextra_ports::KvPair> =
            chunk.iter().map(|&i| (key(i).into(), "v".into())).collect();
        storage.put_batch(tx, &batch).await.expect("put_batch");
        storage.commit(tx).await.expect("commit");
    }

    let err = storage.scan_prefix(b"k:").await.expect_err("limit");
    assert!(
        matches!(err, ContextraError::LimitExceeded { .. }),
        "{err:?}"
    );
    let (page, next) = storage
        .scan_prefix_bounded(b"k:", 10, None)
        .await
        .expect("page");
    assert_eq!(page.len(), 10);
    assert!(next.is_some());
}

#[tokio::test]
async fn tracked_prefix_scan_detects_phantom_insert() {
    let dir = TempDir::new().expect("tempdir");
    let storage = open(&dir).await;

    let reader = TxId::new(1);
    let seen = storage
        .scan_prefix_tracked(reader, b"acct:")
        .await
        .expect("tracked");
    assert!(seen.is_empty());

    let writer = TxId::new(2);
    storage.put(writer, b"acct:new", b"1").await.expect("put");
    storage.commit(writer).await.expect("commit");

    storage.put(reader, b"summary", b"0").await.expect("put");
    let outcome = storage.commit(reader).await;
    assert!(outcome.is_err(), "phantom insert must conflict");
}
