// Integration tests for store manifest and compaction audit findings.

use contextra_ports::{ResourceBudget, ResourceTracker};
use contextra_store::compaction::{CompactionConfig, CompactionEngine};
use contextra_store::sstable::{BlockCache, SstableBuilder, SstableReader};
use contextra_store::txn::SnapshotRegistry;
use contextra_types::TOMBSTONE_BIT;
use std::sync::Arc;
use tempfile::tempdir;

#[tokio::test]
async fn test_compaction_retention_exact_min_snapshot_seq() {
    let dir = tempdir().unwrap();
    let cache = Arc::new(BlockCache::new(1024 * 1024));
    let snapshot_reg = Arc::new(SnapshotRegistry::new());
    let budget = Arc::new(ResourceTracker::new(ResourceBudget::default()));

    // Create SSTable with key "k1" at seq 100 and seq 50
    let sst1_path = dir.path().join("sst-1.sst");
    let mut b1 = SstableBuilder::create(&sst1_path).await.unwrap();
    b1.add(b"k1", b"v100", 100, 1).await.unwrap();
    b1.add(b"k1", b"v50", 50, 1).await.unwrap();
    b1.finish().await.unwrap();

    let r1 = Arc::new(
        SstableReader::open(&sst1_path, Arc::clone(&cache))
            .await
            .unwrap(),
    );

    let config = CompactionConfig::default();
    let engine =
        CompactionEngine::new(config, snapshot_reg, Arc::clone(&cache), None, budget, None);

    let output_path = dir.path().join("sst-out.sst");

    // Set min_snapshot_seq = 100.
    // Key "k1" at seq 100 is the highest version <= min_snapshot_seq (100).
    // Therefore, seq 100 is the floor version for min_snapshot_seq = 100.
    // Seq 50 is strictly older than min_snapshot_seq and older than the floor version, so it MUST be discarded.
    engine
        .merge_sstables(&[r1], &output_path, 100, true)
        .await
        .unwrap();

    let out_reader = Arc::new(
        SstableReader::open(&output_path, Arc::clone(&cache))
            .await
            .unwrap(),
    );
    let mut stream = out_reader.stream().await.unwrap();

    let mut entries = Vec::new();
    while let Some((k, v, seq, _tx)) = stream.next_entry().await.unwrap() {
        entries.push((k, v, seq & !TOMBSTONE_BIT));
    }

    assert_eq!(
        entries.len(),
        1,
        "Only floor version (seq 100) should be retained for min_snapshot_seq = 100, but got entries: {:?}",
        entries
    );
    assert_eq!(entries[0].2, 100);
}
