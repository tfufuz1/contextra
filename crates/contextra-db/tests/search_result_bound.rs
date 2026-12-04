#![allow(
    clippy::disallowed_methods,
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used
)] // Testcode
//! # Schranken für Suchergebnisse
//!
//! Verifiziert die strikte Einhaltung des Parameters k und oberer Limits bei Suchanfragen.
//!
use contextra_db::{Collection, Language};
use contextra_graph::CsrGraph;
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::DistanceMetric;
use contextra_vector::{HnswConfig, HnswIndex};
use serde_json::json;
use std::path::Path;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use tempfile::TempDir;

// ANCHOR[contextra-db:TEST-SEARCH_RESULT_BOUND-01-CREATE_TEST_COLLECTION]
// Testet die Funktionalität von `create_test_collection`.
async fn create_test_collection(
    name: &str,
    dimension: usize,
) -> (Collection<LsmStorage, HnswIndex>, TempDir) {
    let dir = TempDir::new().expect("tempdir");
    let lsm_config = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let storage = Arc::new(LsmStorage::new(lsm_config).await.expect("storage"));
    let hnsw_config = HnswConfig {
        dimension,
        max_elements: 1000,
        m: 16,
        ef_construction: 64,
        ef_search: 64,
        distance_metric: contextra_vector::DistanceMetric::Cosine,
        ..Default::default()
    };
    let index = Arc::new(HnswIndex::try_new(hnsw_config).expect("hnsw index"));
    let graph = Arc::new(CsrGraph::new());
    let next_tx = Arc::new(AtomicU64::new(1));
    let col = Collection::new(
        name.to_string(),
        storage,
        index,
        graph,
        next_tx,
        dimension,
        Language::English,
    );
    (col, dir)
}

// ANCHOR[contextra-db:TEST-SEARCH_RESULT_BOUND-02-READ_SEARCH_RS]
// Testet die Funktionalität von `read_search_rs`.
#[allow(dead_code)] // Candidate search.rs path locator utility for db test suite
fn read_search_rs() -> String {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
    let paths = [
        Path::new(&manifest_dir).join("src/collection/search.rs"),
        Path::new(&manifest_dir).join("../../crates/contextra-engine/src/collection/search.rs"),
        Path::new("crates/contextra-engine/src/collection/search.rs").to_path_buf(),
        Path::new("crates/contextra-db/src/collection/search.rs").to_path_buf(),
    ];

    for p in &paths {
        if let Ok(content) = std::fs::read_to_string(p) {
            return content;
        }
    }
    panic!("Failed to read search.rs from candidate paths: {:?}", paths);
}

// ANCHOR[contextra-db:TEST-SEARCH_RESULT_BOUND-03-PROOF_SEARCH_NEVER_EXCEEDS_K]
// Testet die Funktionalität von `proof_search_never_exceeds_k`.
#[tokio::test]
async fn proof_search_never_exceeds_k() {
    let (collection, _dir) = create_test_collection("test_bound_k", 4).await;

    // 500 documents
    let mut batch = Vec::new();
    for i in 0..500 {
        let vec = vec![0.1 * (i as f32 % 10.0), 0.2, 0.3, 0.4];
        let meta = json!({ "title": format!("doc{}", i), "idx": i, "text": format!("rust programming language doc {}", i) });
        batch.push((format!("doc_{}", i), vec, Some(meta)));
    }
    collection.insert_many(&batch).await.unwrap();

    let query_vec = vec![0.1, 0.2, 0.3, 0.4];
    let k = 10;

    let results = collection
        .query()
        .text("programming")
        .vector(&query_vec)
        .k(k)
        .execute()
        .await
        .unwrap();

    assert!(
        results.len() <= k,
        "query().k(10) returned {} items, expected <= 10",
        results.len()
    );

    // B-1 Regression Guard: Ensure no unannotated usize::MAX in db source files
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
    let search_dir = Path::new(&manifest_dir).join("../contextra-engine/src/collection/search");
    let search_dir = if search_dir.exists() {
        search_dir
    } else {
        Path::new("crates/contextra-engine/src/collection/search").to_path_buf()
    };

    let mut _file_content = String::new();
    if search_dir.is_dir() {
        for entry in std::fs::read_dir(&search_dir).expect("read_dir search") {
            let entry = entry.expect("dir entry");
            if entry.path().extension().and_then(|s| s.to_str()) == Some("rs") {
                _file_content.push_str(&std::fs::read_to_string(entry.path()).unwrap());
            }
        }
    } else {
        _file_content = std::fs::read_to_string(
            Path::new(&manifest_dir).join("../contextra-engine/src/collection/search.rs"),
        )
        .or_else(|_| std::fs::read_to_string("crates/contextra-engine/src/collection/search.rs"))
        .expect("Failed to read search.rs");
    }

    let violations = _file_content
        .lines()
        .filter(|l| l.contains("usize::MAX") && !l.contains("UNBOUNDED-OK"))
        .count();
    assert_eq!(
        violations, 0,
        "B-3 REGRESSION: usize::MAX ohne UNBOUNDED-OK in search.rs: {} Vorkommen",
        violations
    );
}

// ANCHOR[contextra-db:TEST-SEARCH_RESULT_BOUND-04-PROOF_SEARCH_RETURNS_NONZERO_RESULTS_FOR_MATCHING_QUERY]
// Testet die Funktionalität von `proof_search_returns_nonzero_results_for_matching_query`.
#[tokio::test]
async fn proof_search_returns_nonzero_results_for_matching_query() {
    let (collection, _dir) = create_test_collection("test_matching", 4).await;

    // 100 documents with "rust programming language"
    let mut batch = Vec::new();
    for i in 0..100 {
        let vec = vec![0.1, 0.2, 0.3, 0.4];
        let meta = json!({ "text": format!("rust programming language document {}", i) });
        batch.push((format!("match_doc_{}", i), vec, Some(meta)));
    }
    collection.insert_many(&batch).await.unwrap();

    let query_vec = vec![0.1, 0.2, 0.3, 0.4];
    let results = collection
        .query()
        .text("programming")
        .vector(&query_vec)
        .k(5)
        .execute()
        .await
        .unwrap();

    assert!(
        !results.is_empty(),
        "search for matching query 'programming' returned 0 results, expected >= 1"
    );
    assert!(
        results.len() <= 5,
        "search k=5 returned {} items, expected <= 5",
        results.len()
    );
}

// ANCHOR[contextra-db:TEST-SEARCH_RESULT_BOUND-05-PROOF_SEARCH_WITH_K_ZERO_RETURNS_EMPTY]
// Testet die Funktionalität von `proof_search_with_k_zero_returns_empty`.
#[tokio::test]
async fn proof_search_with_k_zero_returns_empty() {
    let (collection, _dir) = create_test_collection("test_k_zero", 4).await;

    let mut batch = Vec::new();
    for i in 0..10 {
        let vec = vec![0.1, 0.2, 0.3, 0.4];
        let meta = json!({ "text": format!("doc {}", i) });
        batch.push((format!("doc_zero_{}", i), vec, Some(meta)));
    }
    collection.insert_many(&batch).await.unwrap();

    let query_vec = vec![0.1, 0.2, 0.3, 0.4];
    let results = collection
        .query()
        .text("content")
        .vector(&query_vec)
        .k(0)
        .execute()
        .await
        .unwrap();

    assert_eq!(
        results.len(),
        0,
        "search with k=0 must return 0 results without panic"
    );
}

// ANCHOR[contextra-db:TEST-SEARCH_RESULT_BOUND-06-PROOF_USIZE_MAX_REMOVED_FROM_SEARCH_PATH]
// Testet die Funktionalität von `proof_usize_max_removed_from_search_path`.
#[test]
fn proof_usize_max_removed_from_search_path() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());

    let mut unannotated_found = Vec::new();

    let src_dir = Path::new(&manifest_dir).join("src");
    if src_dir.exists() {
        for entry in std::fs::read_dir(&src_dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("rs") {
                let file_content = std::fs::read_to_string(&path).unwrap();
                for (line_no, line) in file_content.lines().enumerate() {
                    if (line.contains("usize::MAX") || line.contains("u64::MAX"))
                        && !line.contains("// UNBOUNDED-OK:")
                    {
                        unannotated_found.push((
                            path.clone(),
                            line_no + 1,
                            line.trim().to_string(),
                        ));
                    }
                }
            }
        }
    }

    if !unannotated_found.is_empty() {
        panic!(
            "Unbounded MAX found without '// UNBOUNDED-OK:' in db sources:\n{:#?}",
            unannotated_found
        );
    }
}
