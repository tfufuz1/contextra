#![cfg(feature = "ports-compat")]
// Integration test: unwrap/expect/indexing permitted
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    deprecated
)]
// FILE-CONTEXT
// ZWECK: Persistenz Mutationsmatrix-Test (Header- und Offset-Beschädigung).

use contextra_ports::VectorIndex;
use contextra_types::{DocId, TxId};
use contextra_vector::hnsw::{HnswConfig, HnswIndex};
use contextra_vector::persistence::durable::write_atomic_bytes;
use contextra_vector::persistence::{HnswHeader, MmapIndex};
use tempfile::tempdir;

#[test]
fn test_persistence_header_mutation_matrix() {
    let dir = tempdir().unwrap();
    let file_path = dir.path().join("test_mut.hnsw");

    let header =
        HnswHeader::new_v2_with_bias(128, 16, 0, 1, 0.0, 1.0, 10, 0, 100, 500, 1, 0, 0, 0.0, 0.0);
    let bytes = header.to_bytes();

    // 1. Bit-Mutation an Magic-Bytes -> Rejection
    for offset in 0..4 {
        let mut corrupted = bytes;
        corrupted[offset] ^= 0xFF;
        assert!(HnswHeader::try_from_bytes(&corrupted).is_err());
    }

    // 2. Ungültige Version (z.B. 99) -> Rejection
    let mut bad_ver = bytes;
    bad_ver[4] = 99;
    bad_ver[5] = 0;
    assert!(HnswHeader::try_from_bytes(&bad_ver).is_err());

    // 3. Truncated Header (< 64 Bytes) -> Rejection
    assert!(HnswHeader::try_from_bytes(&bytes[0..30]).is_err());

    // 4. write_atomic_bytes Roundtrip
    write_atomic_bytes(&file_path, &bytes).unwrap();
    let loaded = std::fs::read(&file_path).unwrap();
    assert_eq!(loaded, bytes);

    let parsed = HnswHeader::try_from_bytes(&loaded).unwrap();
    assert_eq!(parsed.dimension(), 128);
    assert_eq!(parsed.m(), 16);
}

#[tokio::test]
async fn test_persistence_section_mutation_matrix() {
    let dir = tempdir().unwrap();
    let base_path = dir.path().join("base.hnsw");

    let config = HnswConfig {
        dimension: 4,
        quantize: true,
        ..Default::default()
    };
    let index = HnswIndex::try_new(config).unwrap();
    let tx = TxId::new(1);
    for i in 1..=60u64 {
        let f = i as f32;
        index
            .insert(tx, DocId::from(i), &[f, f * 0.5, f * 0.25, 1.0])
            .await
            .unwrap();
    }
    index.commit(tx).await.unwrap();
    index.save(&base_path).unwrap();

    let raw = std::fs::read(&base_path).unwrap();
    let header = HnswHeader::try_from_bytes(&raw).unwrap();
    assert_eq!(header.node_count(), 60);
    assert!(header.quant_calibration_len() > 0);
    assert!(raw.len() > HnswHeader::SIZE + 48);

    let header_end = HnswHeader::SIZE;
    let nodes_off = usize::try_from(header.nodes_offset()).unwrap();
    let conns_off = usize::try_from(header.connections_offset()).unwrap();
    let quant_off = usize::try_from(header.quant_calibration_offset()).unwrap();
    let trailer_off = raw.len() - 48;

    let sections = [
        ("header_magic", 0usize),
        ("header_field", header_end - 4),
        ("nodes", nodes_off),
        ("connections", conns_off),
        ("quantizer_calibration", quant_off),
        ("trailer_tag", trailer_off),
        ("trailer_end", raw.len() - 1),
    ];

    for (name, offset) in sections {
        let mut mutated = raw.clone();
        mutated[offset] ^= 0x5A;
        let path = dir.path().join(format!("mut_{name}.hnsw"));
        std::fs::write(&path, &mutated).unwrap();
        let res = MmapIndex::open(&path);
        assert!(
            res.is_err(),
            "Mutating section '{name}' at offset {offset} must return Err"
        );
    }

    let truncations = [
        ("trunc_header", 16usize),
        ("trunc_nodes", nodes_off + 4),
        ("trunc_connections", conns_off + 4),
        ("trunc_quant", quant_off + 4),
        ("trunc_trailer", trailer_off + 12),
    ];

    for (name, len) in truncations {
        let path = dir.path().join(format!("{name}.hnsw"));
        std::fs::write(&path, &raw[..len]).unwrap();
        let res = MmapIndex::open(&path);
        assert!(
            res.is_err(),
            "Truncating at '{name}' (len={len}) must return Err"
        );
    }
}
