//! WP-2, INV-SEQ-1: WAL-Seqs sind streng monoton steigend, Lücken sind erlaubt.
//!
//! Fehlgeschlagene Batches verbrauchen Seqs, die nie zurückgegeben werden.
//! Replay darf deshalb keine Dichte verlangen.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::{Wal, WalOp};
use contextra_types::TxId;
use tempfile::TempDir;

fn put(tx: u64, key: &[u8]) -> WalOp {
    WalOp::Put {
        tx_id: TxId::new(tx),
        key: key.to_vec(),
        value: b"v".to_vec(),
    }
}

fn tx_end(tx: u64) -> WalOp {
    WalOp::TxEnd {
        tx_id: TxId::new(tx),
        committed: true,
    }
}

#[tokio::test]
#[ignore = "Alternative (a) verworfen durch WP-2B Lösung (b): IntegrityVerifier erzwingt weiterhin dichte WAL-Seqs (test_sequence_number_gap_rejected); Store erzeugt keine Lücken (failed_commit_seq_gap_restart)"]
async fn replay_accepts_seq_gaps() {
    let dir = TempDir::new().unwrap();
    let wal_path = dir.path().join("wal-00000000000000000000.log");
    {
        let wal = Wal::open(&wal_path).await.expect("open wal");
        // Zwei getrennte Batches mit Lücke 3..=8 (wie nach einem verworfenen Batch).
        for ops in [
            vec![(put(1, b"before_gap"), 1), (tx_end(1), 2)],
            vec![(put(2, b"after_gap"), 9), (tx_end(2), 10)],
        ] {
            let (batch, _) = wal.prepare_batch(ops).await.expect("prepare");
            wal.append_batch(batch).await.expect("append");
        }
        let seqs: Vec<u64> = wal
            .replay()
            .await
            .expect("replay must accept seq gaps")
            .iter()
            .map(|(seq, _, _)| *seq)
            .collect();
        assert_eq!(seqs, vec![1, 2, 9, 10]);
    }

    let storage = LsmStorage::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    })
    .await
    .expect("recovery must accept seq gaps");
    for key in [b"before_gap".as_slice(), b"after_gap".as_slice()] {
        assert_eq!(
            storage.get(key).await.expect("get").as_deref(),
            Some(b"v".as_slice()),
            "committed key lost across seq gap"
        );
    }
    storage.close().await.expect("close");
}
