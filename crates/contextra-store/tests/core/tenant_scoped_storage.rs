//! Integration and isolation tests for `TenantScopedStorage`.

use contextra_ports::StorageEngine;
use contextra_store::{tenant_codec::TenantScopedStorage, LsmConfig, LsmStorage};
use contextra_types::{TenantId, TxId};
use proptest::prelude::*;
use std::sync::Arc;
use tempfile::TempDir;

async fn setup_test_lsm() -> (TempDir, Arc<LsmStorage>) {
    let dir = TempDir::new().expect("Failed to create tempdir");
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        memtable_size_limit: 1024 * 1024,
        ..Default::default()
    };
    let lsm = LsmStorage::new(config)
        .await
        .expect("Failed to open LsmStorage");
    (dir, Arc::new(lsm))
}

#[tokio::test]
async fn test_tenant_a_cannot_read_tenant_b() {
    let (_dir, lsm) = setup_test_lsm().await;
    let tenant1 = TenantId::try_new(101).unwrap();
    let tenant2 = TenantId::try_new(102).unwrap();

    let store_a = TenantScopedStorage::new(lsm.clone(), tenant1);
    let store_b = TenantScopedStorage::new(lsm, tenant2);

    let tx1 = TxId(1);
    let tx2 = TxId(2);

    // Put under Tenant A
    store_a.put(tx1, b"key1", b"val_a").await.expect("put key1");
    store_a.commit(tx1).await.expect("commit tx1");

    // Tenant B should not read key1
    let res_b = store_b.get(b"key1").await.expect("get key1");
    assert_eq!(res_b, None, "Tenant B must not read Tenant A key");

    // Tenant A reads key1
    let res_a = store_a.get(b"key1").await.expect("get key1");
    assert_eq!(res_a.as_deref(), Some(&b"val_a"[..]));

    // Put under Tenant B
    store_b.put(tx2, b"key1", b"val_b").await.expect("put key1");
    store_b.commit(tx2).await.expect("commit tx2");

    // Each gets their own value
    let res_a = store_a.get(b"key1").await.expect("get key1");
    let res_b = store_b.get(b"key1").await.expect("get key1");
    assert_eq!(res_a.as_deref(), Some(&b"val_a"[..]));
    assert_eq!(res_b.as_deref(), Some(&b"val_b"[..]));

    // Scan prefix test
    let scan_a = store_a.scan_prefix(b"key").await.expect("scan_a");
    let scan_b = store_b.scan_prefix(b"key").await.expect("scan_b");
    assert_eq!(scan_a, vec![("key1".into(), "val_a".into())]);
    assert_eq!(scan_b, vec![("key1".into(), "val_b".into())]);

    // Delete prefix under Tenant A
    let tx3 = TxId(3);
    let deleted = store_a
        .delete_prefix(tx3, b"key")
        .await
        .expect("delete_prefix");
    assert_eq!(deleted, 1);
    store_a.commit(tx3).await.expect("commit tx3");

    // Tenant A is deleted, Tenant B remains
    assert_eq!(store_a.get(b"key1").await.expect("get"), None);
    assert_eq!(
        store_b.get(b"key1").await.expect("get").as_deref(),
        Some(&b"val_b"[..])
    );
}

#[tokio::test]
async fn test_snapshot_reads() {
    let (_dir, lsm) = setup_test_lsm().await;
    let tenant1 = TenantId::try_new(201).unwrap();
    let store = TenantScopedStorage::new(lsm, tenant1);

    let tx1 = TxId(10);
    store.put(tx1, b"snap_key", b"v1").await.unwrap();
    store.commit(tx1).await.unwrap();

    let seq1 = store.last_seq_no().await.unwrap();

    let tx2 = TxId(11);
    store.put(tx2, b"snap_key", b"v2").await.unwrap();
    store.commit(tx2).await.unwrap();

    let val_at_seq1 = store.get_at_seq(b"snap_key", seq1).await.unwrap();
    assert_eq!(val_at_seq1.as_deref(), Some(&b"v1"[..]));

    let scan_at_seq1 = store.scan_prefix_at(b"snap", seq1).await.unwrap();
    assert_eq!(scan_at_seq1, vec![("snap_key".into(), "v1".into())]);
}

#[tokio::test]
async fn test_tenant_deletion_all() {
    let (_dir, lsm) = setup_test_lsm().await;
    let tenant1 = TenantId::try_new(301).unwrap();
    let tenant2 = TenantId::try_new(302).unwrap();

    let store1 = TenantScopedStorage::new(lsm.clone(), tenant1);
    let store2 = TenantScopedStorage::new(lsm, tenant2);

    let tx1 = TxId(1);
    store1.put(tx1, b"a", b"1").await.unwrap();
    store1.put(tx1, b"b", b"2").await.unwrap();
    store2.put(tx1, b"a", b"3").await.unwrap();
    store1.commit(tx1).await.unwrap();

    let tx2 = TxId(2);
    // Delete all keys for tenant 1 using empty prefix
    let deleted = store1.delete_prefix(tx2, b"").await.unwrap();
    assert_eq!(deleted, 2);
    store1.commit(tx2).await.unwrap();

    assert!(store1.scan_prefix(b"").await.unwrap().is_empty());
    assert_eq!(store2.get(b"a").await.unwrap().as_deref(), Some(&b"3"[..]));
}

proptest! {
    #[test]
    fn scan_prefix_never_crosses_tenant_boundary(
        key_suffix in prop::collection::vec(any::<u8>(), 0..64),
        val_bytes in prop::collection::vec(any::<u8>(), 0..64),
    ) {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        rt.block_on(async move {
            let (_dir, lsm) = setup_test_lsm().await;
            let tenant1 = TenantId::try_new(501).unwrap();
            let tenant2 = TenantId::try_new(502).unwrap();

            let store1 = TenantScopedStorage::new(lsm.clone(), tenant1);
            let store2 = TenantScopedStorage::new(lsm, tenant2);

            let tx1 = TxId(100);
            store1.put(tx1, &key_suffix, &val_bytes).await.unwrap();
            store1.commit(tx1).await.unwrap();

            // Tenant 2 scanning empty prefix or key prefix must never retrieve tenant 1 key
            let scan2_all = store2.scan_prefix(b"").await.unwrap();
            assert!(scan2_all.is_empty());

            let scan2_suffix = store2.scan_prefix(&key_suffix).await.unwrap();
            assert!(scan2_suffix.is_empty());

            let get2 = store2.get(&key_suffix).await.unwrap();
            assert_eq!(get2, None);
        });
    }
}

// Randfälle mit Mandanten, deren Kennungen Ziffernpräfixe voneinander sind (1, 10, 11):
// hier entscheidet allein der Trenner `:` über die Isolation.

const KEYS: &[&[u8]] = &[
    b"\x00",
    b"0",
    b"0:a",
    b":",
    b"a",
    b"a\x00",
    b"ab",
    b"b",
    b"\xff",
    b"\xff\xff",
];

fn value_for(tenant: u64, key: &[u8]) -> Vec<u8> {
    [tenant.to_string().as_bytes(), b"=", key].concat()
}

async fn setup_adjacent_tenants() -> (TempDir, Vec<(u64, TenantScopedStorage<Arc<LsmStorage>>)>) {
    let (dir, lsm) = setup_test_lsm().await;
    let stores: Vec<_> = [1u64, 10, 11]
        .into_iter()
        .map(|t| {
            let id = TenantId::try_new(t).unwrap();
            (t, TenantScopedStorage::new(lsm.clone(), id))
        })
        .collect();
    let tx = TxId(1);
    for (t, store) in &stores {
        for key in KEYS {
            store.put(tx, key, &value_for(*t, key)).await.unwrap();
        }
    }
    stores[0].1.commit(tx).await.unwrap();
    (dir, stores)
}

fn pairs(tenant: u64, keys: &[&[u8]]) -> Vec<(bytes::Bytes, bytes::Bytes)> {
    keys.iter()
        .map(|k| (k.to_vec().into(), value_for(tenant, k).into()))
        .collect()
}

#[tokio::test]
async fn scan_entspricht_dem_modell_fuer_alle_grenzkombinationen() {
    use std::ops::Bound;
    let (_dir, stores) = setup_adjacent_tenants().await;
    let mut bounds: Vec<Bound<&[u8]>> = vec![Bound::Unbounded];
    for k in KEYS {
        bounds.push(Bound::Included(*k));
        bounds.push(Bound::Excluded(*k));
    }
    for (t, store) in &stores {
        for start in &bounds {
            for end in &bounds {
                let expected: Vec<&[u8]> = KEYS
                    .iter()
                    .copied()
                    .filter(|k| {
                        let lo = match *start {
                            Bound::Included(s) => *k >= s,
                            Bound::Excluded(s) => *k > s,
                            Bound::Unbounded => true,
                        };
                        let hi = match *end {
                            Bound::Included(e) => *k <= e,
                            Bound::Excluded(e) => *k < e,
                            Bound::Unbounded => true,
                        };
                        lo && hi
                    })
                    .collect();
                let inverted = match (start, end) {
                    (Bound::Included(s), Bound::Included(e)) => s > e,
                    (
                        Bound::Included(s) | Bound::Excluded(s),
                        Bound::Included(e) | Bound::Excluded(e),
                    ) => s >= e,
                    _ => false,
                };
                match store.scan(*start, *end, None).await {
                    Ok(got) => assert_eq!(got, pairs(*t, &expected), "t={t} {start:?}..{end:?}"),
                    Err(e) => assert!(inverted, "t={t} {start:?}..{end:?}: {e}"),
                }
            }
        }
    }
}

#[tokio::test]
async fn seitenweise_scans_liefern_jeden_schluessel_genau_einmal() {
    use std::ops::Bound;
    let (_dir, stores) = setup_adjacent_tenants().await;
    for (t, store) in &stores {
        for limit in [1usize, 2, 3, KEYS.len(), KEYS.len() + 1] {
            for by_prefix in [true, false] {
                let mut all = Vec::new();
                let mut cursor: Option<bytes::Bytes> = None;
                let mut pages = 0;
                loop {
                    let (batch, next) = if by_prefix {
                        store
                            .scan_prefix_bounded(b"", limit, cursor.as_deref())
                            .await
                            .unwrap()
                    } else {
                        store
                            .scan_bounded(
                                Bound::Unbounded,
                                Bound::Unbounded,
                                limit,
                                cursor.as_deref(),
                            )
                            .await
                            .unwrap()
                    };
                    assert!(batch.len() <= limit);
                    all.extend(batch);
                    pages += 1;
                    assert!(pages <= KEYS.len() + 2, "Cursor macht keinen Fortschritt");
                    match next {
                        Some(c) => cursor = Some(c),
                        None => break,
                    }
                }
                assert_eq!(
                    all,
                    pairs(*t, KEYS),
                    "t={t} limit={limit} prefix={by_prefix}"
                );
            }
        }
    }
}

#[tokio::test]
async fn scan_limit_zaehlt_nur_eigene_schluessel() {
    use std::ops::Bound;
    let (_dir, stores) = setup_adjacent_tenants().await;
    for (t, store) in &stores {
        let got = store
            .scan(Bound::Unbounded, Bound::Unbounded, Some(3))
            .await
            .unwrap();
        assert_eq!(got, pairs(*t, &KEYS[..3]));
    }
}

#[tokio::test]
async fn delete_und_delete_many_treffen_nur_den_eigenen_mandanten() {
    let (_dir, stores) = setup_adjacent_tenants().await;
    let first = &stores[0].1;
    let tx = TxId(2);
    first.delete(tx, b"a").await.unwrap();
    first
        .delete_many(tx, vec![b"b".to_vec(), b"ab".to_vec()])
        .await
        .unwrap();
    first.commit(tx).await.unwrap();

    for (t, store) in &stores {
        for key in KEYS {
            let removed = *t == 1 && [&b"a"[..], b"b", b"ab"].contains(key);
            let expected = (!removed).then(|| value_for(*t, key));
            assert_eq!(
                store.get(key).await.unwrap().map(|v| v.to_vec()),
                expected,
                "t={t} key={key:?}"
            );
        }
    }
}

#[tokio::test]
async fn put_if_absent_und_put_batch_sind_je_mandant() {
    let (_dir, lsm) = setup_test_lsm().await;
    let a = TenantScopedStorage::new(lsm.clone(), TenantId::try_new(1).unwrap());
    let b = TenantScopedStorage::new(lsm, TenantId::try_new(10).unwrap());

    assert!(a.put_if_absent(TxId(1), b"k", b"a1").await.unwrap());
    a.commit(TxId(1)).await.unwrap();
    assert!(!a.put_if_absent(TxId(2), b"k", b"a2").await.unwrap());
    a.rollback(TxId(2)).await.unwrap();
    assert!(b.put_if_absent(TxId(3), b"k", b"b1").await.unwrap());
    b.commit(TxId(3)).await.unwrap();

    b.put_batch(
        TxId(4),
        &[("x".into(), "bx".into()), ("y".into(), "by".into())],
    )
    .await
    .unwrap();
    b.commit(TxId(4)).await.unwrap();

    assert_eq!(
        a.scan_prefix(b"").await.unwrap(),
        vec![("k".into(), "a1".into())]
    );
    assert_eq!(
        b.scan_prefix(b"").await.unwrap(),
        vec![
            ("k".into(), "b1".into()),
            ("x".into(), "bx".into()),
            ("y".into(), "by".into())
        ]
    );
}

#[tokio::test]
async fn rollback_hinterlaesst_nichts() {
    let (_dir, lsm) = setup_test_lsm().await;
    let store = TenantScopedStorage::new(lsm.clone(), TenantId::try_new(7).unwrap());
    store.put(TxId(1), b"k", b"v").await.unwrap();
    store.rollback(TxId(1)).await.unwrap();
    assert_eq!(store.get(b"k").await.unwrap(), None);
    assert!(lsm.scan_prefix(b"t:7:").await.unwrap().is_empty());
}

#[tokio::test]
async fn getrackte_lesevorgaenge_bleiben_im_mandanten() {
    let (_dir, stores) = setup_adjacent_tenants().await;
    for (t, store) in &stores {
        let seq = store.last_seq_no().await.unwrap();
        let tx = TxId(100 + t);
        assert_eq!(
            store
                .get_tracked(tx, b"a")
                .await
                .unwrap()
                .map(|v| v.to_vec()),
            Some(value_for(*t, b"a"))
        );
        assert_eq!(
            store
                .get_at_seq_tracked(tx, b"a", seq)
                .await
                .unwrap()
                .map(|v| v.to_vec()),
            Some(value_for(*t, b"a"))
        );
        assert_eq!(
            store.scan_prefix_tracked(tx, b"").await.unwrap(),
            pairs(*t, KEYS)
        );
        store.rollback(tx).await.unwrap();
    }
}

#[tokio::test]
async fn durchgereichte_methoden_entsprechen_dem_inneren_store() {
    let (_dir, lsm) = setup_test_lsm().await;
    let store = TenantScopedStorage::new(lsm.clone(), TenantId::try_new(7).unwrap());
    assert_eq!(store.tenant_id(), TenantId::try_new(7).unwrap());
    assert_eq!(store.supports_ssi_tracking(), lsm.supports_ssi_tracking());
    store.put(TxId(1), b"k", b"v").await.unwrap();
    store.commit(TxId(1)).await.unwrap();
    assert_eq!(
        store.last_seq_no().await.unwrap(),
        lsm.last_seq_no().await.unwrap()
    );
    assert_eq!(
        store.last_tx_id().await.unwrap(),
        lsm.last_tx_id().await.unwrap()
    );
    store.stats().await.unwrap();
    let seq = store.last_seq_no().await.unwrap();
    store.pin_checkpoint(seq).await.unwrap();
    store.unpin_checkpoint(seq).await.unwrap();
    store.flush().await.unwrap();
    store.rollback_to_tx(TxId(u64::MAX)).await.unwrap();
}

#[tokio::test]
async fn isolation_ueberlebt_flush_und_neustart() {
    let (dir, stores) = setup_adjacent_tenants().await;
    stores[0].1.flush().await.unwrap();
    drop(stores);
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        memtable_size_limit: 1024 * 1024,
        ..Default::default()
    };
    let mut reopened = None;
    // Die Dateisperre wird von Hintergrundaufgaben ggf. verzögert freigegeben.
    for _ in 0..100 {
        match LsmStorage::new(config.clone()).await {
            Ok(lsm) => {
                reopened = Some(Arc::new(lsm));
                break;
            }
            Err(_) => tokio::time::sleep(std::time::Duration::from_millis(20)).await,
        }
    }
    let lsm = reopened.expect("Store muss sich wieder öffnen lassen");
    for t in [1u64, 10, 11] {
        let store = TenantScopedStorage::new(lsm.clone(), TenantId::try_new(t).unwrap());
        assert_eq!(store.scan_prefix(b"").await.unwrap(), pairs(t, KEYS));
    }
}

#[tokio::test]
async fn verschachtelte_huellen_praefigieren_zweifach() {
    let (_dir, lsm) = setup_test_lsm().await;
    let outer = Arc::new(TenantScopedStorage::new(
        lsm.clone(),
        TenantId::try_new(1).unwrap(),
    ));
    let nested = TenantScopedStorage::new(outer, TenantId::try_new(2).unwrap());
    nested.put(TxId(1), b"k", b"v").await.unwrap();
    nested.commit(TxId(1)).await.unwrap();
    assert_eq!(
        lsm.scan_prefix(b"t:").await.unwrap(),
        vec![("t:1:t:2:k".into(), "v".into())]
    );
}
