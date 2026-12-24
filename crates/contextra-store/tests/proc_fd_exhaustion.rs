// Testcode: gleicher Lint-Satz wie `src/lib.rs` unter `cfg_attr(test, …)`;
// Produktionscode bleibt durch die Workspace-Lints (`R-1`) panikfrei.
#![cfg(not(contextra_loom))]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

#[path = "support/manifest_v3.rs"]
#[allow(dead_code)] // Gemeinsame Hilfe, hier nur zum Teil gebraucht.
mod manifest_v3;

use bytes::Bytes;
use contextra_ports::{DurableBatch, StorageEngine, WalOp};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::sstable::SstableBuilder;
use contextra_store::wal::mfw5::{encode_frame, FrameSite, Mfw5Header, MFW5_FORMAT_VERSION};
use contextra_types::CommitSeq;
use manifest_v3::ManifestFile;
use tempfile::TempDir;

#[tokio::test]
async fn test_recovery_fd_exhaustion_regression() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().to_path_buf();

    tokio::fs::write(db_path.join("SALT"), &[0u8; 32])
        .await
        .unwrap();

    // 30 SSTables mit kleineren Sequenzen (`1..=30`) vor den aktiven WAL-Segmenten anlegen.
    let sst_count = 30u64;
    LsmStorage::open(LsmConfig {
        path: db_path.clone(),
        ..Default::default()
    })
    .await
    .unwrap()
    .close()
    .await
    .unwrap();
    let mut manifest = ManifestFile::read(&db_path);
    for i in 1..=sst_count {
        let path = db_path.join(manifest_v3::sst_name(manifest.next_sst_id()));
        let mut builder = SstableBuilder::create(&path).await.unwrap();
        let (key, value) = (format!("sst_key{i:05}"), format!("sst_value{i:05}"));
        builder
            .add(key.as_bytes(), value.as_bytes(), i, i)
            .await
            .unwrap();
        builder.finish().await.unwrap();
        manifest.add_sst(&std::fs::read(&path).unwrap());
    }
    manifest.write(&db_path);

    // Erzeuge 100 kleine MFW5-WAL-Segmente mit strikt monotonen CommitSeqs oberhalb der SSTables (`I-WAL-1`).
    let wal_count = 100u64;
    for i in 1..=wal_count {
        let seq = sst_count + i;
        let wal_path = db_path.join(format!("wal_{:06}.wal", i));
        let hdr = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: 0,
            first_seq: CommitSeq::from_wire(seq),
            seg_id: i as u32,
        }
        .encode();
        let batch = DurableBatch {
            commit_seq: CommitSeq::from_wire(seq),
            commit_unix_ms: 1_700_000_000_000 + seq,
            ops: vec![WalOp::KvPut {
                key: Bytes::from(format!("wal_key{:05}", i)),
                value: Bytes::from(format!("wal_value{:05}", i)),
            }],
            applied_bytes: 26,
        };
        let (frame, _) = encode_frame(
            &batch,
            FrameSite::after_confirmed(i as u32, hdr.len() as u64, &[0u8; 16]),
            &[0u8; 8],
            i as u32,
            None,
        )
        .unwrap();
        let mut content = Vec::with_capacity(hdr.len() + frame.len());
        content.extend_from_slice(&hdr);
        content.extend_from_slice(&frame);
        tokio::fs::write(&wal_path, content).await.unwrap();
    }

    // Dateideskriptor-Limit auf 64 absenken, um EMFILE-Resilienz beim Recovery zu prüfen.
    assert!(
        contextra_sys::set_fd_limit(64),
        "Failed to set RLIMIT_NOFILE"
    );

    let config = LsmConfig {
        path: db_path,
        ..Default::default()
    };

    let storage = LsmStorage::new(config)
        .await
        .expect("Recovery must succeed without EMFILE (too many open files)");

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
