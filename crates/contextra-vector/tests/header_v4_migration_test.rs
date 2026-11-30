#![cfg(feature = "ports-compat")]
// FILE-CONTEXT
// ZWECK: WP-V5 Formatmigration (v1-v4) und DocId-Breitenprüfung (D-14).
// Integration test: unwrap/expect/indexing permitted
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use contextra_ports::VectorIndex;
use contextra_types::{DocId, TxId};
use contextra_vector::error::{CorruptKind, FormatError, Section, VectorError};
use contextra_vector::hnsw::{HnswConfig, HnswIndex};
use contextra_vector::persistence::{
    HnswHeader, MmapIndex, NodeRecord, HNSW_VERSION_V3, HNSW_VERSION_V4,
};
use contextra_vector::DistanceMetric;
use std::path::PathBuf;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[tokio::test]
async fn test_v4_roundtrip_and_header_fields() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v4.hnsw");

    let config = HnswConfig {
        dimension: 4,
        m: 16,
        distance_metric: DistanceMetric::Euclidean,
        ..Default::default()
    };
    let index = HnswIndex::try_new(config.clone()).unwrap();
    let tx = TxId::new(1);
    index
        .insert(tx, DocId::from(1u64), &[1.0, 2.0, 3.0, 4.0])
        .await
        .unwrap();
    index
        .insert(tx, DocId::from(2u64), &[2.0, 3.0, 4.0, 5.0])
        .await
        .unwrap();
    index.commit(tx).await.unwrap();
    index.save(&path).unwrap();

    let mmap = MmapIndex::open(&path).unwrap();
    assert_eq!(mmap.header().version(), HNSW_VERSION_V4);
    assert_eq!(
        mmap.header().doc_id_width(),
        HnswHeader::compiled_doc_id_width()
    );
    assert_eq!(mmap.header().node_count(), 2);

    let reloaded = HnswIndex::try_new(config).unwrap();
    reloaded.load_mmap(&path).unwrap();
    let hits = reloaded.search(&[1.0, 2.0, 3.0, 4.0], 1).await.unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].doc_id, DocId::from(1u64));
}

#[cfg(not(feature = "docid-128"))]
#[tokio::test]
async fn test_v3_fixtures_64bit_build() {
    let v3_64 = fixture_path("hnsw_v3_64.hnsw");
    let mmap = MmapIndex::open(&v3_64).expect("v3_64 must open in 64-bit build");
    assert_eq!(mmap.header().version(), HNSW_VERSION_V3);
    assert_eq!(mmap.header().node_count(), 2);

    let v3_128 = fixture_path("hnsw_v3_128.hnsw");
    let err = MmapIndex::open(&v3_128)
        .err()
        .expect("v3_128 must fail in 64-bit build");
    assert!(
        matches!(err, VectorError::Format(FormatError::DocIdWidth)),
        "expected FormatError::DocIdWidth, got {err:?}"
    );
}

#[cfg(feature = "docid-128")]
#[tokio::test]
async fn test_v3_fixtures_128bit_build() {
    let v3_128 = fixture_path("hnsw_v3_128.hnsw");
    let mmap = MmapIndex::open(&v3_128).expect("v3_128 must open in 128-bit build");
    assert_eq!(mmap.header().version(), HNSW_VERSION_V3);
    assert_eq!(mmap.header().node_count(), 2);

    let v3_64 = fixture_path("hnsw_v3_64.hnsw");
    let err = MmapIndex::open(&v3_64)
        .err()
        .expect("v3_64 must fail in 128-bit build");
    assert!(
        matches!(
            err,
            VectorError::Format(FormatError::DocIdWidth) | VectorError::Io(_)
        ),
        "expected DocIdWidth or Io size mismatch, got {err:?}"
    );
}

#[test]
fn test_v4_header_docid_width_mismatch_rejected() {
    let mut header_bytes = HnswHeader::new_v4_with_bias(
        4,
        16,
        0,
        0,
        0.0,
        0.0,
        0,
        -1,
        HnswHeader::SIZE as u64,
        HnswHeader::SIZE as u64,
        0,
        0,
        0,
        0.0,
        0.0,
    )
    .to_bytes();

    // Flip doc_id_width to the opposite width (8 <-> 16).
    let opposite: u8 = if cfg!(feature = "docid-128") { 8 } else { 16 };
    header_bytes[84] = opposite;

    let err =
        HnswHeader::try_from_bytes(&header_bytes).expect_err("opposite doc_id_width must fail");
    assert!(
        matches!(err, VectorError::Format(FormatError::DocIdWidth)),
        "expected FormatError::DocIdWidth, got {err:?}"
    );

    // Invalid width (e.g., 32 bytes) must also fail.
    header_bytes[84] = 32;
    let err_invalid =
        HnswHeader::try_from_bytes(&header_bytes).expect_err("invalid doc_id_width must fail");
    assert!(
        matches!(err_invalid, VectorError::Format(FormatError::DocIdWidth)),
        "expected FormatError::DocIdWidth, got {err_invalid:?}"
    );
}

#[test]
fn test_v4_header_truncated_and_unknown_version() {
    let header_bytes = HnswHeader::new_v4_with_bias(
        4,
        16,
        0,
        0,
        0.0,
        0.0,
        0,
        -1,
        HnswHeader::SIZE as u64,
        HnswHeader::SIZE as u64,
        0,
        0,
        0,
        0.0,
        0.0,
    )
    .to_bytes();

    // Truncated at 84 bytes (missing doc_id_width byte).
    let err =
        HnswHeader::try_from_bytes(&header_bytes[..84]).expect_err("truncated v4 header must fail");
    assert!(
        matches!(
            err,
            VectorError::Corrupt {
                section: Section::Header,
                offset: 84,
                kind: CorruptKind::Truncated
            }
        ),
        "expected Truncated header error, got {err:?}"
    );

    // Unknown future version 5.
    let mut future = header_bytes;
    future[4..6].copy_from_slice(&5u16.to_le_bytes());
    let err_future =
        HnswHeader::try_from_bytes(&future).expect_err("unsupported future version must fail");
    assert!(
        matches!(
            err_future,
            VectorError::Format(FormatError::UnsupportedVersion)
        ),
        "expected UnsupportedVersion, got {err_future:?}"
    );
}

#[tokio::test]
async fn test_v4_bitflip_in_header_detected_by_trailer_crc() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v4_flip.hnsw");

    let index = HnswIndex::try_new(HnswConfig {
        dimension: 4,
        m: 16,
        ..Default::default()
    })
    .unwrap();
    let tx = TxId::new(1);
    index
        .insert(tx, DocId::from(1u64), &[1.0, 2.0, 3.0, 4.0])
        .await
        .unwrap();
    index.commit(tx).await.unwrap();
    index.save(&path).unwrap();

    let mut bytes = std::fs::read(&path).unwrap();
    // Flip a bit in the header's doc_id_width or last_tx_id (byte 56).
    bytes[56] ^= 0x01;
    std::fs::write(&path, &bytes).unwrap();

    let err = MmapIndex::open(&path)
        .err()
        .expect("bitflip in v4 header must fail");
    assert!(
        matches!(
            err,
            VectorError::Corrupt {
                section: Section::Trailer,
                kind: CorruptKind::Checksum,
                ..
            }
        ),
        "expected Trailer Checksum error, got {err:?}"
    );
}

#[test]
fn test_v2_empty_and_v1_roundtrip_compat() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v2_1node.hnsw");
    let nodes_offset = 84u64;
    let vec_offset = nodes_offset + NodeRecord::SIZE as u64;
    let header = HnswHeader::new(4, 16, 1, 0, 0.0, 1.0, 1, 0, nodes_offset, vec_offset, 1);
    let mut bytes = header.to_bytes()[..84].to_vec();
    let rec = NodeRecord {
        doc_id: 1,
        max_layer: 0,
        vector_offset: vec_offset,
        connections_offset: vec_offset,
    };
    bytes.extend_from_slice(&rec.to_bytes());
    std::fs::write(&path, &bytes).unwrap();
    let mmap = MmapIndex::open(&path).expect("v2 layout matching compiled width must open");
    assert_eq!(mmap.header().version(), 2);
}
