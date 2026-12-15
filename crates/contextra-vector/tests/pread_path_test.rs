//! B-13 (`D-174`): `pread` mit Block-Cache ist der Standard-Lesepfad.
// Integrationstest: unwrap/indexing erlaubt
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use contextra_vector::error::VectorError;
use contextra_vector::persistence::{
    HnswHeader, HnswHeaderFields, MmapIndex, NodeRecord, OpenMode, BLOCK_SIZE, ENTRY_OVERHEAD,
};

/// V2-Datei (ohne Trailer) mit `nodes` Knoten à 4 Dimensionen und ohne Nachbarn.
fn write_index(path: &std::path::Path, nodes: u64) {
    let nodes_offset = 84u64;
    let vectors_offset = nodes_offset + nodes * NodeRecord::SIZE as u64;
    let connections_offset = vectors_offset + nodes * 16;
    let header = HnswHeader::v2(HnswHeaderFields {
        dimension: 4,
        m: 16,
        node_count: nodes,
        nodes_offset,
        connections_offset,
        ..Default::default()
    });
    let mut bytes = header.to_bytes()[..84].to_vec();
    for i in 0..nodes {
        let record = NodeRecord {
            doc_id: i,
            max_layer: 0,
            vector_offset: vectors_offset + i * 16,
            connections_offset: connections_offset + i * 5,
        };
        bytes.extend_from_slice(&record.to_bytes());
    }
    for i in 0..nodes * 4 {
        bytes.extend_from_slice(&(i as f32).to_le_bytes());
    }
    for _ in 0..nodes {
        bytes.extend_from_slice(&[1, 0, 0, 0, 0]);
    }
    std::fs::write(path, bytes).unwrap();
}

fn read_all(index: &MmapIndex, nodes: usize) -> Result<(), VectorError> {
    for i in 0..nodes {
        let record = index.get_node_record(i)?;
        index.get_connections(&record, 0)?;
    }
    Ok(())
}

#[cfg_attr(
    feature = "mmap",
    ignore = "mit Feature mmap ist die Abbildung der Standard"
)]
#[test]
fn standard_open_liest_per_pread_im_budget() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("std.hnsw");
    write_index(&path, 1_000);
    let index = MmapIndex::open(&path).unwrap();
    read_all(&index, 1_000).unwrap();
    let stats = index
        .cache_stats()
        .expect("Standardpfad muss gecacht lesen");
    assert!(stats.blocks > 0 && stats.hits > 0);
    assert!(stats.charged_bytes <= stats.budget_bytes);
}

#[test]
fn kleines_budget_wird_eingehalten() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("klein.hnsw");
    write_index(&path, 2_000);
    let budget = 3 * (BLOCK_SIZE + ENTRY_OVERHEAD);
    let index = MmapIndex::open_paged(&path, OpenMode::Fast, budget).unwrap();
    read_all(&index, 2_000).unwrap();
    let stats = index.cache_stats().unwrap();
    assert!(stats.charged_bytes <= budget, "{stats:?}");
    assert!(stats.evictions > 0, "{stats:?}");
}

#[test]
fn trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kurz.hnsw");
    write_index(&path, 2_000);
    let index = MmapIndex::open_paged(&path, OpenMode::Fast, 0).unwrap();
    std::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .unwrap()
        .set_len(100)
        .unwrap();
    assert!(matches!(read_all(&index, 2_000), Err(VectorError::Io(_))));
}

#[test]
fn entfernte_datei_bleibt_ueber_den_deskriptor_lesbar() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("weg.hnsw");
    write_index(&path, 100);
    let index = MmapIndex::open_paged(&path, OpenMode::Fast, 0).unwrap();
    std::fs::remove_file(&path).expect("Löschen trotz offenem Leser");
    read_all(&index, 100).unwrap();
}
