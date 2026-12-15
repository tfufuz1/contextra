//! B-43b (`D-184`): Blockweiser Präfix-Scan (`scan_prefix_blocks`) mit Blockgröße 2.048
//! und einem einzigen Lesestand.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]

use bytes::Bytes;
use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::{RealFs, StoreIo};
use contextra_types::{ContextraError, TxId};
use std::path::Path;
use std::sync::Arc;
use tempfile::TempDir;

fn config(dir: &Path) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        env: contextra_store::StoreEnv::with_io(StoreIo::new(Arc::new(RealFs))),
        ..Default::default()
    }
}

#[tokio::test]
async fn scan_prefix_blocks_liefert_gleiches_ergebnis_in_2048er_bloecken() {
    let dir = TempDir::new().expect("temp dir");
    let storage = LsmStorage::open(config(dir.path())).await.expect("open");

    let tx = TxId::new(1);
    for i in 0..4_500u32 {
        let k = format!("blk:{i:05}");
        let v = format!("val-{i}");
        storage
            .put(tx, k.as_bytes(), v.as_bytes())
            .await
            .expect("put");
    }
    for i in 0..50u32 {
        let k = format!("other:{i:05}");
        storage.put(tx, k.as_bytes(), b"x").await.expect("put");
    }
    storage.commit(tx).await.expect("commit");

    let expected = storage
        .scan_prefix_tracked(TxId::new(0), b"blk:")
        .await
        .expect("scan_prefix_tracked");
    assert_eq!(expected.len(), 4_500);

    let mut block_sizes = Vec::new();
    let mut collected: Vec<(Bytes, Bytes)> = Vec::new();
    storage
        .scan_prefix_blocks(b"blk:", |block| {
            assert!(
                block.len() <= 2_048,
                "Blockgröße darf 2.048 nicht überschreiten: {}",
                block.len()
            );
            block_sizes.push(block.len());
            collected.extend_from_slice(block);
            Ok(())
        })
        .await
        .expect("scan_prefix_blocks");

    assert_eq!(block_sizes, vec![2_048, 2_048, 404]);
    assert_eq!(collected, expected);
}

#[tokio::test]
async fn scan_prefix_blocks_bricht_bei_callback_fehler_ab() {
    let dir = TempDir::new().expect("temp dir");
    let storage = LsmStorage::open(config(dir.path())).await.expect("open");

    let tx = TxId::new(1);
    for i in 0..3_000u32 {
        let k = format!("err:{i:05}");
        storage.put(tx, k.as_bytes(), b"v").await.expect("put");
    }
    storage.commit(tx).await.expect("commit");

    let mut calls = 0usize;
    let err = storage
        .scan_prefix_blocks(b"err:", |_block| {
            calls += 1;
            Err(ContextraError::InvalidInput("abbruch".into()))
        })
        .await
        .expect_err("Callback-Fehler muss Scan abbrechen");

    assert!(matches!(err, ContextraError::InvalidInput(_)));
    assert_eq!(calls, 1, "Nach Fehler im ersten Block kein weiterer Block");
}

#[tokio::test]
async fn scan_prefix_blocks_leeres_praefix_ruft_callback_nicht_auf() {
    let dir = TempDir::new().expect("temp dir");
    let storage = LsmStorage::open(config(dir.path())).await.expect("open");

    let mut calls = 0usize;
    storage
        .scan_prefix_blocks(b"leer:", |_| {
            calls += 1;
            Ok(())
        })
        .await
        .expect("empty scan");
    assert_eq!(calls, 0);
}
