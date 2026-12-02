// Testcode: gleicher Lint-Satz wie `src/lib.rs` unter `cfg_attr(test, …)`;
// Produktionscode bleibt durch die Workspace-Lints (`R-1`) panikfrei.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::sstable::SstableBuilder;
use contextra_store::wal::{Wal, WalOp};
use contextra_types::TxId;
use tempfile::TempDir;

#[tokio::test]
async fn test_recovery_fd_exhaustion_regression() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().to_path_buf();

    // Write SALT so directory is valid for opening pre-populated WAL/SSTable files
    tokio::fs::write(db_path.join("SALT"), &[0u8; 32])
        .await
        .unwrap();

    // Create 100 small WAL segment files with dense, strictly monotonic sequence numbers (INV-SEQ-1).
    let wal_count = 100u64;
    let mut next_seq = 1u64;
    for i in 1..=wal_count {
        let wal_path = db_path.join(format!("wal-{:020}.log", i));
        let wal = Wal::open_with_key_manager(&wal_path, None).await.unwrap();
        let put_seq = next_seq;
        next_seq += 1;
        let end_seq = next_seq;
        next_seq += 1;
        let (batch, _hmac) = wal
            .prepare_batch(vec![
                (
                    WalOp::Put {
                        key: format!("wal_key{:05}", i).into_bytes(),
                        value: format!("wal_value{:05}", i).into_bytes(),
                        tx_id: TxId::new(i),
                    },
                    put_seq,
                ),
                (
                    WalOp::TxEnd {
                        tx_id: TxId::new(i),
                        committed: true,
                    },
                    end_seq,
                ),
            ])
            .await
            .unwrap();
        wal.append_batch(batch).await.unwrap();
    }

    // Create 30 SSTable files.
    let sst_count = 30u64;
    for i in 1..=sst_count {
        let sst_path = db_path.join(format!("sst-{:020}-{:06}.sst", i, 0));
        let mut builder = SstableBuilder::create_with_key_manager(&sst_path, None)
            .await
            .unwrap();
        let key = format!("sst_key{:05}", i).into_bytes();
        let val = format!("sst_value{:05}", i).into_bytes();
        let seq = next_seq;
        next_seq += 1;
        builder.add(&key, &val, seq, wal_count + i).await.unwrap();
        builder.finish().await.unwrap();
    }

    tokio::time::sleep(std::time::Duration::from_millis(100)).await;

    // Artificially lower FD limit to 64 to test recovery under tight file descriptor limits.
    assert!(
        contextra_sys::set_fd_limit(64),
        "Failed to set RLIMIT_NOFILE"
    );

    let config = LsmConfig {
        path: db_path.clone(),
        ..Default::default()
    };

    let storage = LsmStorage::new(config.clone())
        .await
        .expect("Recovery must succeed without EMFILE (too many open files)");

    // Verify recovery loaded entries correctly from both SSTables and WAL segments
    for i in 1..=wal_count {
        let key = format!("wal_key{:05}", i).into_bytes();
        let val = storage
            .get(&key)
            .await
            .unwrap()
            .expect("Replayed WAL key should exist");
        assert_eq!(val, format!("wal_value{:05}", i).as_bytes());
    }

    for i in 1..=sst_count {
        let key = format!("sst_key{:05}", i).into_bytes();
        let val = storage
            .get(&key)
            .await
            .unwrap()
            .expect("SSTable key should exist");
        assert_eq!(val, format!("sst_value{:05}", i).as_bytes());
    }

    drop(storage);
}
