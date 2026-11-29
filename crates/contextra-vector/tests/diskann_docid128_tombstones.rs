#![cfg(feature = "ports-compat")]
#![forbid(unsafe_code)]

#[cfg(feature = "experimental-diskann")]
use contextra_types::Result;
#[cfg(feature = "experimental-diskann")]
use contextra_vector::diskann::{DiskAnnConfig, DiskAnnIndex};
#[cfg(feature = "experimental-diskann")]
use contextra_vector::DocId;
#[cfg(feature = "experimental-diskann")]
use tempfile::tempdir;

#[cfg(feature = "experimental-diskann")]
#[tokio::test]
async fn test_diskann_docid128_ids_are_preserved() -> Result<()> {
    let dir = tempdir().map_err(contextra_types::ContextraError::Io)?;
    let index_path = dir.path().join("docid128_tombstones.idx");

    let config = DiskAnnConfig {
        index_path: index_path.clone(),
        dimension: 4,
        max_degree: 8,
        beam_width: 16,
        ..Default::default()
    };

    let index = DiskAnnIndex::try_new(config)?;

    // Construct two 128-bit IDs that differ strictly in the upper 64 bits
    #[cfg(feature = "docid-128")]
    let id1 = DocId::from(0x1_0000_0000_0000_0000_u128 | 42_u128);
    #[cfg(feature = "docid-128")]
    let id2 = DocId::from(0x2_0000_0000_0000_0000_u128 | 42_u128);

    #[cfg(not(feature = "docid-128"))]
    let id1 = DocId::from(42_u64);
    #[cfg(not(feature = "docid-128"))]
    let id2 = DocId::from(1042_u64);

    let v1 = vec![1.0, 0.0, 0.0, 0.0];
    let v2 = vec![0.0, 1.0, 0.0, 0.0];

    let vectors = [v1, v2];
    index.build(&vectors, &[id1, id2]).await?;

    let hits1 = index.search_internal(&vectors[0], 2).await?;
    let hits2 = index.search_internal(&vectors[1], 2).await?;
    assert!(hits1.iter().any(|hit| hit.doc_id == id1));
    assert!(hits2.iter().any(|hit| hit.doc_id == id2));

    Ok(())
}
