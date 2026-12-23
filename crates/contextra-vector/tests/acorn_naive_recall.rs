// Integration test: expect/indexing/cast permitted
#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::unnecessary_cast
)]
use crate::naive_reference::NaiveReferenceIndex;
use contextra_vector::acorn::FilteredIndex;
use contextra_vector::ChunkSlot as LocalDocId;

#[test]
fn test_naive_reference_top_k_with_equality_predicate() {
    let mut index = NaiveReferenceIndex::from_vectors(vec![]);

    // Build small dataset of 20 2D points: (0,0), (1,0), (2,0), ... (19,0)
    for i in 0..20u32 {
        index.insert(LocalDocId(i), vec![i as f32, 0.0]);
    }

    let query = [2.1f32, 0.0f32];
    let target_ids = [2u32, 3, 4, 10].map(LocalDocId);

    // Predicate matching only target_ids
    let predicate = move |id: LocalDocId| target_ids.contains(&id);

    // Search k=3 nearest neighbors among matching predicate points
    let k = 3;
    let gamma = 1;
    let results = index
        .search_knn_acorn(&query, k, &predicate, gamma)
        .expect("search_knn_acorn should succeed");

    assert_eq!(results.len(), 3);

    // Closest to 2.1 among {2, 3, 4, 10} are:
    // 1st: ChunkSlot(2) -> dist = |2.1 - 2.0| = 0.1
    // 2nd: ChunkSlot(3) -> dist = |2.1 - 3.0| = 0.9
    // 3rd: ChunkSlot(4) -> dist = |2.1 - 4.0| = 1.9
    assert_eq!(results[0].0, LocalDocId(2));
    assert!((results[0].1 - 0.1).abs() < 1e-5);

    assert_eq!(results[1].0, LocalDocId(3));
    assert!((results[1].1 - 0.9).abs() < 1e-5);

    assert_eq!(results[2].0, LocalDocId(4));
    assert!((results[2].1 - 1.9).abs() < 1e-5);
}
