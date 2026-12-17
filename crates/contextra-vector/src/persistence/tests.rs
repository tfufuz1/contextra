#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// FILE-CONTEXT
// ZWECK: Unit-Tests für HNSW Persistenz-Schicht.

use super::*;
use crate::error::Result;
use crate::error::VectorError;

#[test]
fn test_hnsw_header_roundtrip_and_errors() -> Result<()> {
    let header = HnswHeader::v2(HnswHeaderFields {
        dimension: 128,
        m: 16,
        metric: 1,
        quantized: 0,
        q_min: -1.0,
        q_max: 1.0,
        node_count: 100,
        entry_point: 5,
        nodes_offset: 84,
        connections_offset: 256,
        last_tx_id: 42,
        ..Default::default()
    });

    let bytes = header.to_bytes();
    assert_eq!(bytes.len(), HnswHeader::SIZE);
    let parsed = HnswHeader::try_from_bytes(&bytes)?;
    assert_eq!(header, parsed);

    let small_bytes = vec![0u8; 10];
    let err_small = HnswHeader::try_from_bytes(&small_bytes);
    assert!(matches!(
        err_small,
        Err(VectorError::Corrupt {
            kind: crate::error::CorruptKind::Truncated,
            ..
        })
    ));

    let mut bad_magic_bytes = bytes;
    bad_magic_bytes[0..4].copy_from_slice(&0xDEADBEEFu32.to_le_bytes());
    let err_magic = HnswHeader::try_from_bytes(&bad_magic_bytes);
    assert!(matches!(
        err_magic,
        Err(VectorError::Format(crate::error::FormatError::BadMagic))
    ));

    Ok(())
}

#[test]
fn test_node_record_roundtrip_and_errors() -> Result<()> {
    let record = NodeRecord {
        doc_id: 12345,
        max_layer: 3,
        vector_offset: 500,
        connections_offset: 1500,
    };

    let bytes = record.to_bytes();
    assert_eq!(bytes.len(), NodeRecord::SIZE);
    let parsed = NodeRecord::from_bytes(&bytes)?;
    assert_eq!(record.doc_id, parsed.doc_id);
    assert_eq!(record.max_layer, parsed.max_layer);
    assert_eq!(record.vector_offset, parsed.vector_offset);
    assert_eq!(record.connections_offset, parsed.connections_offset);

    let small_bytes = vec![0u8; 10];
    let err = NodeRecord::from_bytes(&small_bytes);
    assert!(matches!(err, Err(VectorError::Io(_))));

    Ok(())
}

#[test]
fn test_mmap_index_boundary_checks() -> crate::error::Result<()> {
    use crate::hnsw::{HnswConfig, HnswIndex};
    use crate::types::ChunkSlot;
    use crate::types::DistanceMetric;

    let temp_dir = tempfile::tempdir().map_err(|e| VectorError::Io(e.to_string()))?;
    let path = temp_dir.path().join("bounds_test.hnsw");

    let config = HnswConfig {
        dimension: 4,
        m: 16,
        distance_metric: DistanceMetric::Euclidean,
        ..Default::default()
    };
    let index = HnswIndex::try_new(config.clone())?;
    index.insert_sync(ChunkSlot(1), &[1.0, 2.0, 3.0, 4.0])?;
    index.save(&path)?;

    let mmap_index = MmapIndex::open(&path)?;

    assert!(mmap_index.get_node_record(99999).is_err());

    let rec = mmap_index.get_node_record(0)?;
    let connections = mmap_index.get_connections(&rec, 100)?;
    assert!(connections.is_empty());

    let vec_bytes = mmap_index.get_vector(&rec)?;
    assert_eq!(vec_bytes.len(), 4 * 4);

    Ok(())
}

#[test]
fn test_mmap_save_load_search() -> crate::error::Result<()> {
    use crate::hnsw::{HnswConfig, HnswIndex};
    use crate::types::ChunkSlot;
    use crate::types::DistanceMetric;

    let temp_dir = tempfile::tempdir().map_err(|e| VectorError::Io(e.to_string()))?;
    let path = temp_dir.path().join("test_save_load.hnsw");

    let config = HnswConfig {
        dimension: 4,
        m: 16,
        ef_construction: 200,
        ef_search: 64,
        distance_metric: DistanceMetric::Euclidean,
        ..Default::default()
    };
    let index = HnswIndex::try_new(config.clone())?;

    let mut vectors = Vec::with_capacity(100);
    for i in 1..=100u64 {
        let vec = vec![i as f32, (i * 2) as f32, (i * 3) as f32, (i * 4) as f32];
        index.insert_sync(ChunkSlot(i as u32), &vec)?;
        vectors.push((ChunkSlot(i as u32), vec));
    }

    index.save(&path)?;

    let mmap_index = HnswIndex::try_new(config)?;
    mmap_index.load_mmap(&path)?;

    let query = vec![50.1, 100.2, 150.3, 200.4];
    let search_results = mmap_index.search_for_test(&query, 5)?;
    assert_eq!(search_results.len(), 5);

    let mut brute_force: Vec<(ChunkSlot, f32)> = vectors
        .iter()
        .map(|(doc_id, v)| {
            let dist: f32 = v
                .iter()
                .zip(query.iter())
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f32>()
                .sqrt();
            (*doc_id, dist)
        })
        .collect();
    brute_force.sort_by(|a, b| a.1.total_cmp(&b.1));

    let expected_doc_ids: Vec<ChunkSlot> = brute_force.iter().take(5).map(|(id, _)| *id).collect();
    let returned_doc_ids: Vec<ChunkSlot> = search_results.iter().map(|r| r.0).collect();

    assert_eq!(returned_doc_ids, expected_doc_ids);
    Ok(())
}

#[test]
fn test_mmap_index_error_paths() {
    let res = MmapIndex::open("non_existent_path_contextra_test.hnsw");
    assert!(res.is_err());

    let short_bytes = vec![0u8; 10];
    assert!(HnswHeader::try_from_bytes(&short_bytes).is_err());

    let invalid_magic = vec![0u8; HnswHeader::SIZE];
    assert!(HnswHeader::try_from_bytes(&invalid_magic).is_err());

    let short_node = vec![0u8; 10];
    assert!(NodeRecord::from_bytes(&short_node).is_err());
}

#[test]
fn test_open_rejects_invalid_magic() -> Result<()> {
    let temp_dir = tempfile::tempdir().map_err(|e| VectorError::Io(e.to_string()))?;
    let path = temp_dir.path().join("invalid_magic.hnsw");
    let header = HnswHeader::v2(HnswHeaderFields {
        dimension: 128,
        m: 16,
        metric: 1,
        quantized: 0,
        q_min: -1.0,
        q_max: 1.0,
        node_count: 0,
        entry_point: -1,
        nodes_offset: 64,
        connections_offset: 64,
        last_tx_id: 1,
        ..Default::default()
    });
    let mut bytes = header.to_bytes().to_vec();
    bytes[0..4].copy_from_slice(&0xDEADBEEFu32.to_le_bytes());
    std::fs::write(&path, &bytes).map_err(|e| VectorError::Io(e.to_string()))?;

    let res = MmapIndex::open(&path);
    assert!(res.is_err(), "Expected error for invalid magic");
    assert!(matches!(
        res,
        Err(VectorError::Format(crate::error::FormatError::BadMagic))
    ));
    Ok(())
}

#[test]
fn test_open_rejects_unsupported_version() -> Result<()> {
    let temp_dir = tempfile::tempdir().map_err(|e| VectorError::Io(e.to_string()))?;
    let path = temp_dir.path().join("unsupported_version.hnsw");
    let header = HnswHeader::v2(HnswHeaderFields {
        dimension: 128,
        m: 16,
        metric: 1,
        quantized: 0,
        q_min: -1.0,
        q_max: 1.0,
        node_count: 0,
        entry_point: -1,
        nodes_offset: 64,
        connections_offset: 64,
        last_tx_id: 1,
        ..Default::default()
    });
    let mut bytes = header.to_bytes().to_vec();
    let unsupported_version = 99u16;
    bytes[4..6].copy_from_slice(&unsupported_version.to_le_bytes());
    std::fs::write(&path, &bytes).map_err(|e| VectorError::Io(e.to_string()))?;

    let res = MmapIndex::open(&path);
    assert!(res.is_err(), "Expected error for unsupported version");
    assert!(matches!(
        res,
        Err(VectorError::Format(
            crate::error::FormatError::UnsupportedVersion
        ))
    ));
    Ok(())
}

#[test]
fn test_v1_legacy_migration_load_degraded_fallback() -> Result<()> {
    use crate::hnsw::{HnswConfig, HnswIndex};

    let temp_dir = tempfile::tempdir().map_err(|e| VectorError::Io(e.to_string()))?;
    let path = temp_dir.path().join("legacy_v1.hnsw");

    let v1_header_bytes = [
        0x57, 0x53, 0x4E, 0x48, // magic "HNSW"
        0x01, 0x00, // version 1
        0x02, 0x00, 0x00, 0x00, // dimension 2
        0x10, 0x00, 0x00, 0x00, // m 16
        0x01, // metric Euclidean
        0x01, // quantized = 1
        0x00, 0x00, 0x00, 0x00, // q_min = 0.0
        0x00, 0x00, 0x80, 0x3F, // q_max = 1.0
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // node_count = 1
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // entry_point = 0
        64, 0, 0, 0, 0, 0, 0, 0, // nodes_offset = 64
        89, 0, 0, 0, 0, 0, 0, 0, // connections_offset = 89
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // last_tx_id = 1
    ];

    let mut file_bytes = v1_header_bytes.to_vec();
    let record = NodeRecord {
        doc_id: 1,
        max_layer: 0,
        vector_offset: 89 + 1 + 4 + 4,
        connections_offset: 89,
    };
    file_bytes.extend_from_slice(&record.to_bytes());
    file_bytes.push(1);
    file_bytes.extend_from_slice(&1u32.to_le_bytes());
    file_bytes.extend_from_slice(&0u32.to_le_bytes());
    file_bytes.push(127);
    file_bytes.push(127);

    std::fs::write(&path, &file_bytes).map_err(|e| VectorError::Io(e.to_string()))?;

    let config = HnswConfig {
        dimension: 2,
        quantize: true,
        ..Default::default()
    };
    let index = HnswIndex::try_new(config)?;
    index.load_mmap(&path)?;

    let q = index
        .quantizer()
        .expect("Quantizer must be populated on mmap load");
    assert_eq!(q.mins(), &[0.0, 0.0]);
    assert_eq!(q.maxes(), &[1.0, 1.0]);

    Ok(())
}

#[test]
fn test_v2_save_load_roundtrip_preserves_per_dim_calibration() -> Result<()> {
    use crate::hnsw::{HnswConfig, HnswIndex};
    use crate::types::ChunkSlot;

    let temp_dir = tempfile::tempdir().map_err(|e| VectorError::Io(e.to_string()))?;
    let path = temp_dir.path().join("v2_roundtrip.hnsw");

    let config = HnswConfig {
        dimension: 2,
        quantize: true,
        ..Default::default()
    };
    let index = HnswIndex::try_new(config.clone())?;

    let mut vectors: Vec<[f32; 2]> = (0..60u32)
        .map(|i| [(i as f32) / 59.0, (i as f32) * 1000.0 / 59.0])
        .collect();
    // Cosine lehnt den Nullvektor ab; die Spanne min 0 / max 1 bleibt erhalten.
    vectors[0] = [0.0, 0.001];
    let samples: Vec<&[f32]> = vectors.iter().map(|v| v.as_slice()).collect();
    index.install_quantizer_for_test(&samples);
    for (i, v) in vectors.iter().enumerate() {
        index.insert_sync(ChunkSlot(i as u32 + 1), v)?;
    }

    index.save(&path)?;

    let loaded_index = HnswIndex::try_new(config)?;
    loaded_index.load_mmap(&path)?;

    let q = loaded_index
        .quantizer()
        .expect("Quantizer must be restored");
    assert!(
        (q.mins()[0] - 0.0).abs() < 1e-2,
        "mins[0] was {}",
        q.mins()[0]
    );
    assert!(
        (q.mins()[1] - 0.0).abs() < 1e-2,
        "mins[1] was {}",
        q.mins()[1]
    );
    assert!(
        (q.maxes()[0] - 1.0).abs() < 1e-2,
        "maxes[0] was {}",
        q.maxes()[0]
    );
    assert!(
        (q.maxes()[1] - 1000.0).abs() < 10.0,
        "maxes[1] was {}",
        q.maxes()[1]
    );

    Ok(())
}

#[test]
fn test_open_rejects_truncated_header() -> Result<()> {
    let temp_dir = tempfile::tempdir().map_err(|e| VectorError::Io(e.to_string()))?;
    let path = temp_dir.path().join("truncated_header.hnsw");
    let header = HnswHeader::v2(HnswHeaderFields {
        dimension: 128,
        m: 16,
        metric: 1,
        quantized: 0,
        q_min: -1.0,
        q_max: 1.0,
        node_count: 0,
        entry_point: -1,
        nodes_offset: 64,
        connections_offset: 64,
        last_tx_id: 1,
        ..Default::default()
    });
    let bytes = header.to_bytes();
    std::fs::write(&path, &bytes[..20]).map_err(|e| VectorError::Io(e.to_string()))?;

    let res = MmapIndex::open(&path);
    assert!(res.is_err(), "Expected error for truncated header");
    if let Err(VectorError::Io(msg)) = res {
        assert!(
            msg.contains("too small"),
            "Unexpected error message: {}",
            msg
        );
    } else {
        panic!("Expected Storage error");
    }
    Ok(())
}

#[test]
fn test_get_connections_rejects_out_of_bounds_offset() -> Result<()> {
    let temp_dir = tempfile::tempdir().map_err(|e| VectorError::Io(e.to_string()))?;
    let path = temp_dir.path().join("oob_connections.hnsw");
    let conn_offset = HnswHeader::SIZE + NodeRecord::SIZE;
    let header = HnswHeader::v2(HnswHeaderFields {
        dimension: 128,
        m: 16,
        metric: 1,
        quantized: 0,
        q_min: -1.0,
        q_max: 1.0,
        node_count: 1,
        entry_point: 0,
        nodes_offset: HnswHeader::SIZE as u64,
        connections_offset: conn_offset as u64,
        last_tx_id: 1,
        ..Default::default()
    });
    let mut file_bytes = header.to_bytes().to_vec();
    let record = NodeRecord {
        doc_id: 1,
        max_layer: 1,
        vector_offset: conn_offset as u64,
        connections_offset: 9999,
    };
    file_bytes.extend_from_slice(&record.to_bytes());
    std::fs::write(&path, &file_bytes).map_err(|e| VectorError::Io(e.to_string()))?;

    let mmap_index = MmapIndex::open(&path)?;
    let res = mmap_index.get_connections(&record, 0);
    assert!(
        res.is_err(),
        "Expected error for out-of-bounds connections_offset"
    );
    if let Err(VectorError::Io(msg)) = res {
        assert!(
            msg.contains("out of bounds"),
            "Unexpected error message: {}",
            msg
        );
    } else {
        panic!("Expected Storage error");
    }
    Ok(())
}

#[test]
fn test_get_vector_rejects_out_of_bounds_offset() -> Result<()> {
    let temp_dir = tempfile::tempdir().map_err(|e| VectorError::Io(e.to_string()))?;
    let path = temp_dir.path().join("oob_vector.hnsw");
    let header = HnswHeader::v2(HnswHeaderFields {
        dimension: 128,
        m: 16,
        metric: 1,
        quantized: 0,
        q_min: -1.0,
        q_max: 1.0,
        node_count: 1,
        entry_point: 0,
        nodes_offset: HnswHeader::SIZE as u64,
        connections_offset: (HnswHeader::SIZE + NodeRecord::SIZE) as u64,
        last_tx_id: 1,
        ..Default::default()
    });
    let mut file_bytes = header.to_bytes().to_vec();
    let record = NodeRecord {
        doc_id: 1,
        max_layer: 1,
        vector_offset: (HnswHeader::SIZE + NodeRecord::SIZE) as u64,
        connections_offset: (HnswHeader::SIZE + NodeRecord::SIZE) as u64,
    };
    file_bytes.extend_from_slice(&record.to_bytes());
    std::fs::write(&path, &file_bytes).map_err(|e| VectorError::Io(e.to_string()))?;

    let mmap_index = MmapIndex::open(&path)?;
    let mut bad_record = record;
    bad_record.vector_offset = 9999;
    let res = mmap_index.get_vector(&bad_record);
    assert!(
        res.is_err(),
        "Expected error for out-of-bounds vector_offset"
    );
    if let Err(VectorError::Io(msg)) = res {
        assert!(
            msg.contains("out of bounds"),
            "Unexpected error message: {}",
            msg
        );
    } else {
        panic!("Expected Storage error");
    }
    Ok(())
}

#[test]
fn test_get_connections_rejects_absurd_length_field() -> Result<()> {
    let temp_dir = tempfile::tempdir().map_err(|e| VectorError::Io(e.to_string()))?;
    let path = temp_dir.path().join("absurd_length.hnsw");
    let conn_offset = HnswHeader::SIZE + NodeRecord::SIZE;
    let header = HnswHeader::v2(HnswHeaderFields {
        dimension: 4,
        m: 16,
        metric: 1,
        quantized: 0,
        q_min: -1.0,
        q_max: 1.0,
        node_count: 1,
        entry_point: 0,
        nodes_offset: HnswHeader::SIZE as u64,
        connections_offset: conn_offset as u64,
        last_tx_id: 1,
        ..Default::default()
    });
    let mut file_bytes = header.to_bytes().to_vec();
    let record = NodeRecord {
        doc_id: 1,
        max_layer: 1,
        vector_offset: conn_offset as u64,
        connections_offset: conn_offset as u64,
    };
    file_bytes.extend_from_slice(&record.to_bytes());
    file_bytes.push(1);
    file_bytes.extend_from_slice(&u32::MAX.to_le_bytes());
    std::fs::write(&path, &file_bytes).map_err(|e| VectorError::Io(e.to_string()))?;

    let mmap_index = MmapIndex::open(&path)?;
    let res = mmap_index.get_connections(&record, 0);
    assert!(res.is_err(), "Expected error for absurd length field");
    if let Err(VectorError::Io(msg)) = res {
        assert!(
            msg.contains("overflow") || msg.contains("out of bounds"),
            "Unexpected error message: {}",
            msg
        );
    } else {
        panic!("Expected Storage error");
    }
    Ok(())
}

#[test]
fn test_verify_v3_trailer_rejects_corrupt_inputs() {
    use super::header::{append_v3_trailer, verify_v3_trailer};

    assert!(matches!(
        verify_v3_trailer(&[0u8; 4]),
        Err(VectorError::Corrupt {
            section: crate::error::Section::Trailer,
            kind: crate::error::CorruptKind::Truncated,
            ..
        })
    ));

    let valid = append_v3_trailer(vec![1, 2, 3, 4]);
    assert!(verify_v3_trailer(&valid).is_ok());

    let mut bad_magic = valid.clone();
    bad_magic[4] ^= 0xFF;
    assert!(matches!(
        verify_v3_trailer(&bad_magic),
        Err(VectorError::Corrupt {
            section: crate::error::Section::Trailer,
            kind: crate::error::CorruptKind::Checksum,
            ..
        })
    ));

    let mut bad_len = valid.clone();
    let len_offset = 4 + 8;
    bad_len[len_offset] ^= 0x01;
    assert!(matches!(
        verify_v3_trailer(&bad_len),
        Err(VectorError::Corrupt {
            section: crate::error::Section::Trailer,
            kind: crate::error::CorruptKind::OutOfBounds,
            ..
        })
    ));
}

/// Vergleichsstand eines Index: alle Rohbytes, Nachbarlisten und Suchergebnisse (bitgenau).
type Fingerprint = (Vec<(u64, Vec<u8>, Vec<Vec<u32>>)>, Vec<Vec<(u32, u32)>>);

fn fingerprint(
    reader: MmapIndex,
    config: crate::hnsw::HnswConfig,
    queries: &[Vec<f32>],
) -> crate::error::Result<Fingerprint> {
    let mut nodes = Vec::new();
    for i in 0..crate::casting::u64_to_usize(reader.header().node_count())? {
        let rec = reader.get_node_record(i)?;
        let mut layers = Vec::new();
        for layer in 0..=usize::from(rec.max_layer) {
            layers.push(reader.get_connections(&rec, layer)?);
        }
        nodes.push((rec.doc_id, reader.get_vector(&rec)?.to_vec(), layers));
    }
    let index = crate::hnsw::HnswIndex::try_new(config)?;
    index.load_mmap_from_instance(reader)?;
    let mut results = Vec::new();
    for query in queries {
        let hits = index.search_for_test(query, 10)?;
        results.push(hits.iter().map(|(s, d)| (s.0, d.to_bits())).collect());
    }
    Ok((nodes, results))
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(12))]

    /// B-13: Standardpfad (bzw. mmap mit Feature `mmap`) und `pread` mit jedem Cache-Budget
    /// liefern bitgleiche Bytes und Suchergebnisse.
    #[test]
    fn lesepfade_sind_bitgleich(
        vectors in proptest::collection::vec(
            proptest::collection::vec(-10.0f32..10.0, 700),
            20..60,
        ),
        quantize in proptest::bool::ANY,
    ) {
        use crate::hnsw::{HnswConfig, HnswIndex};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("gleich.hnsw");
        // 700 Dimensionen: f32-Vektoren (2800 B) laufen regelmäßig über Blockgrenzen.
        let config = HnswConfig {
            dimension: 700,
            quantize,
            distance_metric: crate::types::DistanceMetric::Euclidean,
            ..Default::default()
        };
        let index = HnswIndex::try_new(config.clone()).unwrap();
        for (i, v) in vectors.iter().enumerate() {
            index.insert_sync(crate::types::ChunkSlot(i as u32), v).unwrap();
        }
        index.save(&path).unwrap();

        let queries = &vectors[..5];
        let reference = fingerprint(MmapIndex::open(&path).unwrap(), config.clone(), queries).unwrap();
        for budget in [0, 3 * (BLOCK_SIZE + ENTRY_OVERHEAD), DEFAULT_BLOCK_CACHE_BYTES] {
            let paged = MmapIndex::open_paged(&path, OpenMode::Full, budget).unwrap();
            let got = fingerprint(paged, config.clone(), queries).unwrap();
            proptest::prop_assert_eq!(&got, &reference, "Budget {}", budget);
        }
    }
}
