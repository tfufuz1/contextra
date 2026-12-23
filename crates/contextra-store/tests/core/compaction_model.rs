// ZWECK: Eigenschaftstest (B-584): Größengestufte Verdichtung ändert nie, was lesbar ist.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::StorageEngine;
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use proptest::prelude::*;
use std::collections::BTreeMap;

/// Je Flush eine Liste aus (Schlüssel, Wertlänge); Länge 0 löscht.
fn rounds() -> impl Strategy<Value = Vec<Vec<(u8, usize)>>> {
    let op = (0u8..24, prop_oneof![1 => Just(0usize), 3 => 1usize..600]);
    prop::collection::vec(prop::collection::vec(op, 1..8), 4..24)
}

async fn check(rounds: Vec<Vec<(u8, usize)>>) {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut config = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    config.compaction.min_sstables_per_tier = 3;
    config.compaction.l0_compaction_trigger = 3;
    config.compaction.size_ratio = 2.0;
    let storage = LsmStorage::open(config.clone()).await.expect("open");
    let mut model = BTreeMap::<u8, Vec<u8>>::new();
    let mut tx = 0u64;
    for (round, ops) in rounds.into_iter().enumerate() {
        for (key, len) in ops {
            tx += 1;
            let name = [b'k', key];
            if len == 0 {
                storage.delete(TxId::new(tx), &name).await.expect("delete");
                model.remove(&key);
            } else {
                let value = vec![round as u8; len];
                storage
                    .put(TxId::new(tx), &name, &value)
                    .await
                    .expect("put");
                model.insert(key, value);
            }
            storage.commit(TxId::new(tx)).await.expect("commit");
        }
        storage.flush().await.expect("flush");
        while storage.maybe_compact().await.expect("compact") {}
        for key in 0u8..24 {
            let got = storage.get(&[b'k', key]).await.expect("get");
            assert_eq!(
                got.as_deref(),
                model.get(&key).map(Vec::as_slice),
                "Runde {round}, Schlüssel {key}"
            );
        }
    }
    storage.close().await.expect("close");
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 24, ..ProptestConfig::default() })]

    #[test]
    fn verdichtung_erhaelt_den_lesbaren_stand(rounds in rounds()) {
        tokio::runtime::Runtime::new()
            .expect("runtime")
            .block_on(check(rounds));
    }
}
