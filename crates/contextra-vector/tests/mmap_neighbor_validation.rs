#![cfg(feature = "ports-compat")]
// FILE-CONTEXT
// ZWECK: Beschädigte Nachbar-IDs im mmap-Reader dürfen nie als gültige Knoten erscheinen.
// Invariante: INV-VEC-NOPANIC-1 (Nachbar-ID < node_count).
// Integration test: unwrap permitted
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    clippy::indexing_slicing
)]

use contextra_ports::VectorIndex;
use contextra_types::{DocId, TxId};
use contextra_vector::hnsw::{HnswConfig, HnswIndex};
use contextra_vector::persistence::MmapIndex;

#[tokio::test]
async fn corrupt_neighbor_id_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("n.hnsw");
    let index = HnswIndex::try_new(HnswConfig {
        dimension: 4,
        ..Default::default()
    })
    .unwrap();
    for i in 1..=12u64 {
        let tx = TxId::new(i);
        let f = i as f32;
        index
            .insert(tx, DocId::from(i), &[f, 1.0, 0.5, 0.25])
            .await
            .unwrap();
        index.commit(tx).await.unwrap();
    }
    index.save(&path).unwrap();

    let clean = MmapIndex::open(&path).unwrap();
    let rec = clean.get_node_record(0).unwrap();
    let conns = clean.get_connections(&rec, 0).unwrap();
    assert!(!conns.is_empty(), "node 0 must have layer-0 neighbors");
    let node_count = clean.header().node_count();

    // Erste Nachbar-ID auf u32::MAX setzen: connections_offset + 1 (num_layers) + 4 (len).
    let mut bytes = std::fs::read(&path).unwrap();
    let pos = rec.connections_offset as usize + 1 + 4;
    bytes[pos..pos + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    let bad = dir.path().join("bad.hnsw");
    std::fs::write(&bad, &bytes).unwrap();

    let corrupt = MmapIndex::open(&bad).unwrap();
    let got = corrupt.get_connections(&rec, 0).unwrap();
    assert_eq!(
        got.len(),
        conns.len() - 1,
        "corrupt neighbor must be skipped"
    );
    assert!(got.iter().all(|n| u64::from(*n) < node_count));
}
