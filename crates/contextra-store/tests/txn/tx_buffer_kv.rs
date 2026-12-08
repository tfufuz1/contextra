//! KV-Staging: `stage_kv`-Atomarität, `reap_orphans_kv`, Byte-Budget (WP-02).

#![allow(clippy::unwrap_used)]

use bytes::Bytes;
use contextra_store::txn::buffer::TxBufferConfig;
use contextra_store::txn::types::{DocId, TxId};
use contextra_store::txn::{IndexOp, TxBuffer};
use proptest::prelude::*;
use std::time::Duration;

#[test]
fn reap_removes_key_tracking() {
    let buffer = TxBuffer::<(Vec<u8>, Vec<u8>)>::new_with_config_ext(
        2,
        Duration::ZERO,
        TxBufferConfig {
            tx_timeout: Duration::ZERO,
            ..Default::default()
        },
    );
    let tx = TxId::new(1);
    buffer.begin_at(tx, 0);
    buffer
        .stage_kv(
            tx,
            IndexOp::Insert {
                doc_id: DocId::from(1u64),
                data: (b"k".to_vec(), b"v".to_vec()),
            },
        )
        .unwrap();
    assert_eq!(buffer.reap_orphans_kv_at(u64::MAX), vec![tx]);
    assert_eq!(buffer.staged_status(b"k"), None);
}

fn kv(key: &[u8], value_len: usize) -> IndexOp<(Bytes, Bytes)> {
    IndexOp::Insert {
        doc_id: DocId::from(1u64),
        data: (
            Bytes::copy_from_slice(key),
            Bytes::from(vec![0u8; value_len]),
        ),
    }
}

#[test]
fn budget_rejection_leaves_no_key_tracking() {
    let config = TxBufferConfig {
        max_tx_staged_bytes: 64,
        ..TxBufferConfig::default()
    };
    let buffer =
        TxBuffer::<(Bytes, Bytes)>::new_with_config_ext(2, Duration::from_secs(30), config);
    let tx = TxId::new(1);
    assert!(buffer.stage_kv(tx, kv(b"big", 1024)).is_err());
    assert_eq!(buffer.staged_status(b"big"), None);
    assert_eq!(buffer.staged_bytes(), 0);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    // Fehler, drain, discard und reap lassen weder Byte-Zähler noch Key-Staging driften.
    #[test]
    fn no_budget_or_key_drift(steps in proptest::collection::vec((0u8..4, 1u64..4, 0u8..4, 0usize..200), 1..60)) {
        let config = TxBufferConfig {
            max_ops_per_tx: 4,
            max_tx_staged_bytes: 256,
            max_total_staged_bytes: 512,
            ..TxBufferConfig::default()
        };
        let buffer =
            TxBuffer::<(Bytes, Bytes)>::new_with_config_ext(2, Duration::ZERO, config);
        for (action, tx, key, len) in steps {
            let tx = TxId::new(tx);
            match action {
                0 => drop(buffer.stage_kv(tx, kv(&[key], len))),
                1 => drop(buffer.drain_kv(tx)),
                2 => buffer.discard_kv(tx),
                _ => drop(buffer.reap_orphans_kv_at(u64::MAX)),
            }
        }
        for tx in 1u64..4 {
            buffer.discard_kv(TxId::new(tx));
        }
        prop_assert_eq!(buffer.staged_bytes(), 0);
        for key in 0u8..4 {
            prop_assert_eq!(buffer.staged_status(&[key]), None);
        }
    }
}
