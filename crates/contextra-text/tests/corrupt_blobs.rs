//! Korrupte Index-Blobs sind Fehler, kein "nicht vorhanden" (F-05, F-10);
//! Tombstone-Präfix bei Namespaces mit Ziffern (K-003).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::alloc_profiler::fast_ram_storage::FastRamStorage;
use contextra_ports::StorageEngine;
use contextra_text::InvertedIndex;
use contextra_types::{DocId, TxId};
use std::sync::Arc;

#[tokio::test]
async fn corrupt_forward_index_fails_delete_without_removing_anything() {
    let storage = Arc::new(FastRamStorage::new());
    let index = InvertedIndex::new(storage.clone(), "default");
    let doc = DocId::new(7);
    index
        .upsert_document(TxId::new(1), doc, "bekassine")
        .await
        .unwrap();
    let fw = format!("__txt:default:fw:{}", doc.inner()).into_bytes();
    let dl = format!("__txt:default:dl:{}", doc.inner()).into_bytes();
    assert!(storage.get(&fw).await.unwrap().is_some());
    storage.put(TxId::new(2), &fw, &[0xff; 3]).await.unwrap();

    assert!(index.delete_document(TxId::new(2), doc).await.is_err());
    assert!(storage.get(&fw).await.unwrap().is_some());
    assert!(storage.get(&dl).await.unwrap().is_some());
}

#[tokio::test]
async fn corrupt_batch_posting_list_fails_search() {
    let storage = Arc::new(FastRamStorage::new());
    let writer = InvertedIndex::new(storage.clone(), "default");
    writer
        .upsert_document(TxId::new(1), DocId::new(1), "bekassine")
        .await
        .unwrap();
    let (key, _) = storage
        .scan_prefix(b"__txt:default:")
        .await
        .unwrap()
        .into_iter()
        .find(|(key, _)| key.windows(4).any(|w| w == b"plb:"))
        .expect("Batch-Posting-Liste vorhanden");
    storage.put(TxId::new(2), &key, &[0xff; 3]).await.unwrap();

    // Frischer Index: kein Cache, der den Blob verdeckt.
    let reader = InvertedIndex::new(storage, "default");
    reader.load_stats().await.unwrap();
    assert!(reader.search_bm25_at("bekassine", 5, None).await.is_err());
}

#[tokio::test]
async fn tombstones_count_in_namespace_containing_zero() {
    let mut scores = Vec::new();
    for namespace in ["tenant", "tenant0x"] {
        let storage = Arc::new(FastRamStorage::new());
        let writer = InvertedIndex::new(storage.clone(), namespace);
        for id in 1..=3 {
            writer
                .upsert_document(TxId::new(id), DocId::new(id), "kiebitz")
                .await
                .unwrap();
        }
        writer
            .delete_document(TxId::new(4), DocId::new(2))
            .await
            .unwrap();
        let reader = InvertedIndex::new(storage, namespace);
        reader.load_stats().await.unwrap();
        scores.push(reader.search_bm25_at("kiebitz", 5, None).await.unwrap());
    }
    assert_eq!(scores.first(), scores.get(1));
}
