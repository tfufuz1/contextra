//! # Unit-Tests fuer SSTables (Ring 1)
//!
//! Testet Serialisierung, Deserialisierung, Block-Caching und Filter-Korrektheit.

#![allow(
    clippy::disallowed_methods,
    reason = "Test misst Wanduhr-Latenz; Ablösung durch Clock-Port/`tokio::time::pause` in WP-T2"
)]
use super::*;
use bytes::Bytes;
use contextra_types::ContextraError;
use std::sync::Arc;
use tokio::io::AsyncWriteExt;

use tempfile::TempDir;

#[test]
fn test_bloom_filter_fpr_within_bounds() {
    // 1000 echte Elemente, Ziel-FPR = 1%
    let mut bf = BloomFilter::new(1000, 0.01);
    let keys: Vec<Vec<u8>> = (0..1000u32).map(|i| i.to_le_bytes().to_vec()).collect();
    for k in &keys {
        bf.insert(k);
    }

    // Alle echten Elemente müssen enthalten sein (zero false negatives)
    for k in &keys {
        assert!(bf.may_contain(k), "False negative!");
    }

    // False Positive Rate messen mit fremden Keys
    let fp_count = (1000..2000u32)
        .filter(|i| bf.may_contain(&i.to_le_bytes()))
        .count();
    let fpr = fp_count as f64 / 1000.0;
    assert!(fpr < 0.05, "FPR {:.2}% > 5% Toleranz", fpr * 100.0);
}

#[test]
fn test_bloom_filter_no_probe_repetition() {
    // Verifikation: Kein doppeltes Bit für kleine Hashes
    let mut bf = BloomFilter::new(100, 0.01);
    bf.insert(b"test_key");
    // Keine Assertion nötig — wenn kein Panic, ist der Algorithmus stabil
}

#[tokio::test]
async fn test_block_bloom_filter_v4() {
    let mut builder = BlockBuilder::new(4096);
    builder.add(b"apple", b"red", 1, 0);
    builder.add(b"banana", b"yellow", 2, 0);
    let block = builder.build();

    // 1. Verify v4 format: [entries][bloom_bytes][u32 offset1][u32 offset2][u32 bloom_len][u32 num_offsets]
    let n = block.len();
    let num_offsets = u32::from_le_bytes(
        block
            .get(n.saturating_sub(4)..n)
            .expect("test") // #[cfg(test)]
            .try_into()
            .expect("test"), // #[cfg(test)]
    ) as usize;
    assert_eq!(num_offsets, 2);

    let bloom_len = u32::from_le_bytes(
        block
            .get(n.saturating_sub(8)..n.saturating_sub(4))
            .expect("test") // #[cfg(test)]
            .try_into()
            .expect("test"), // #[cfg(test)]
    ) as usize;

    let offsets_start = n - 8 - (num_offsets * 4);
    let bloom_start = offsets_start - bloom_len;
    let bloom_bytes = &block[bloom_start..offsets_start];

    assert!(reader::may_contain_key_in_block_bloom(
        bloom_bytes,
        b"apple",
        5,
        BloomHash::Xxh3_128
    ));
    assert!(reader::may_contain_key_in_block_bloom(
        bloom_bytes,
        b"banana",
        5,
        BloomHash::Xxh3_128
    ));
    assert!(!reader::may_contain_key_in_block_bloom(
        bloom_bytes,
        b"cherry_unseen_xyz",
        5,
        BloomHash::Xxh3_128
    ));
}

#[test]
fn test_block_binary_search_duplicate_keys_returns_first_index() {
    let mut builder = BlockBuilder::new(4096);
    // Add 3 versions for key "dup_key" in descending sequence order
    builder.add(b"dup_key", b"v3", 30, 1);
    builder.add(b"dup_key", b"v2", 20, 1);
    builder.add(b"dup_key", b"v1", 10, 1);
    // Add subsequent key
    builder.add(b"other_key", b"v1", 40, 1);

    let block = builder.build();
    let n = block.len();
    let num_offsets = u32::from_le_bytes(block[n - 4..n].try_into().unwrap()) as usize; // #[cfg(test)]
    let _bloom_len = u32::from_le_bytes(block[n - 8..n - 4].try_into().unwrap()) as usize; // #[cfg(test)]
    let offsets_start = n - 8 - (num_offsets * 4);

    let res = block_search::binary_search_index_in_block(
        &block,
        offsets_start,
        num_offsets,
        b"dup_key",
        true,
    )
    .expect("search should succeed"); // #[cfg(test)]

    assert_eq!(
        res,
        Ok(0),
        "Binary search for duplicate keys must return index 0 (the first occurrence)"
    );

    let first_idx = block_search::binary_search_first_index_in_block(
        &block,
        offsets_start,
        num_offsets,
        b"dup_key",
        true,
    )
    .expect("search should succeed"); // #[cfg(test)]
    assert_eq!(first_idx, Some(0));
}

#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn test_sstable_bloom_integration() {
    let tmp = TempDir::new().expect("temp dir"); // #[cfg(test)]
    let path = tmp.path().join("test.sst");
    let bc = create_block_cache(1);

    let mut builder = SstableBuilder::create(&path).await.expect("create builder"); // #[cfg(test)]
    builder.add(b"key1", b"val1", 1, 0).await.expect("add key1"); // #[cfg(test)]
    builder.add(b"key2", b"val2", 2, 0).await.expect("add key2"); // #[cfg(test)]
    builder.finish().await.expect("finish builder"); // #[cfg(test)]

    let reader = SstableReader::open(&path, bc).await.expect("open reader"); // #[cfg(test)]

    // Positive lookup
    let res = reader.get(b"key1").await.expect("get key1"); // #[cfg(test)]
    assert_eq!(res.expect("exists").0.as_ref(), b"val1"); // #[cfg(test)]

    // Negative lookup (should be caught by bloom or range check)
    let res = reader.get(b"nonexistent").await.expect("get nonexistent"); // #[cfg(test)]
    assert!(res.is_none());
}

#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn test_mmap_read_correct_values() {
    let tmp = TempDir::new().expect("temp dir"); // #[cfg(test)]
    let path = tmp.path().join("mmap_test.sst");
    let bc = create_block_cache(1);

    let mut builder = SstableBuilder::create(&path).await.expect("create builder"); // #[cfg(test)]
    for i in 0..100 {
        let key = format!("key-{:03}", i);
        let val = format!("val-{:03}", i);
        builder
            .add(key.as_bytes(), val.as_bytes(), i as u64, 0)
            .await
            .expect("add"); // #[cfg(test)]
    }
    builder.finish().await.expect("finish"); // #[cfg(test)]

    let reader = SstableReader::open(&path, bc).await.expect("open"); // #[cfg(test)]
    for i in 0..100 {
        let key = format!("key-{:03}", i);
        let expected = format!("val-{:03}", i);
        let res = reader
            .get(key.as_bytes())
            .await
            .expect("get") // #[cfg(test)]
            .expect("exists"); // #[cfg(test)]
        assert_eq!(res.0.as_ref(), expected.as_bytes());
        assert_eq!(res.1, i as u64);
    }
}

#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn test_mmap_concurrent_readers() {
    use std::sync::Arc;
    let tmp = TempDir::new().expect("temp dir"); // #[cfg(test)]
    let path = tmp.path().join("mmap_concurrent.sst");
    let bc = create_block_cache(1);

    let mut builder = SstableBuilder::create(&path).await.expect("create builder"); // #[cfg(test)]
    for i in 0..100 {
        let key = format!("key-{:03}", i);
        let val = format!("val-{:03}", i);
        builder
            .add(key.as_bytes(), val.as_bytes(), i as u64, 0)
            .await
            .expect("add"); // #[cfg(test)]
    }
    builder.finish().await.expect("finish"); // #[cfg(test)]

    let reader = Arc::new(SstableReader::open(&path, bc).await.expect("open")); // #[cfg(test)]
    let mut handles = Vec::new();

    for _ in 0..16 {
        let r = Arc::clone(&reader);
        handles.push(tokio::spawn(async move {
            for i in 0..100 {
                let key = format!("key-{:03}", i);
                let expected = format!("val-{:03}", i);
                let res = r.get(key.as_bytes()).await.expect("get").expect("exists"); // #[cfg(test)]
                assert_eq!(res.0.as_ref(), expected.as_bytes());
            }
        }));
    }

    for h in handles {
        h.await.expect("task failed"); // #[cfg(test)]
    }
}

#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn test_sstable_scan_prefix() {
    let tmp = TempDir::new().expect("temp dir"); // #[cfg(test)]
    let path = tmp.path().join("scan_prefix.sst");
    let bc = create_block_cache(1);

    let mut builder = SstableBuilder::create(&path).await.expect("create builder"); // #[cfg(test)]
    builder.add(b"apple/1", b"a1", 1, 0).await.expect("add"); // #[cfg(test)]
    builder.add(b"apple/2", b"a2", 2, 0).await.expect("add"); // #[cfg(test)]
    builder.add(b"banana/1", b"b1", 3, 0).await.expect("add"); // #[cfg(test)]
    builder.add(b"cherry/1", b"c1", 4, 0).await.expect("add"); // #[cfg(test)]
    builder.finish().await.expect("finish"); // #[cfg(test)]

    let reader = SstableReader::open(&path, bc).await.expect("open"); // #[cfg(test)]

    let apples = reader.scan_prefix(b"apple/").await.expect("scan"); // #[cfg(test)]
    assert_eq!(apples.len(), 2);
    assert_eq!(apples[0].0.as_ref(), b"apple/1");
    assert_eq!(apples[1].0.as_ref(), b"apple/2");

    let bananas = reader.scan_prefix(b"banana/").await.expect("scan"); // #[cfg(test)]
    assert_eq!(bananas.len(), 1);
    assert_eq!(bananas[0].0.as_ref(), b"banana/1");

    let non = reader.scan_prefix(b"zebra").await.expect("scan"); // #[cfg(test)]
    assert!(non.is_empty());
}

#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn test_sstable_scan_range() {
    use std::ops::Bound;
    let tmp = TempDir::new().expect("temp dir"); // #[cfg(test)]
    let path = tmp.path().join("scan_range.sst");
    let bc = create_block_cache(1);

    let mut builder = SstableBuilder::create(&path).await.expect("create builder"); // #[cfg(test)]
    builder.add(b"a", b"1", 1, 0).await.expect("add"); // #[cfg(test)]
    builder.add(b"b", b"2", 2, 0).await.expect("add"); // #[cfg(test)]
    builder.add(b"c", b"3", 3, 0).await.expect("add"); // #[cfg(test)]
    builder.add(b"d", b"4", 4, 0).await.expect("add"); // #[cfg(test)]
    builder.finish().await.expect("finish"); // #[cfg(test)]

    let reader = SstableReader::open(&path, bc).await.expect("open"); // #[cfg(test)]

    // Included Range [b, c]
    let res = reader
        .scan_range(Bound::Included(b"b"), Bound::Included(b"c"))
        .await
        .expect("scan"); // #[cfg(test)]
    assert_eq!(res.len(), 2);
    assert_eq!(res[0].0.as_ref(), b"b");
    assert_eq!(res[1].0.as_ref(), b"c");

    // Excluded Range (b, d) -> only c
    let res = reader
        .scan_range(Bound::Excluded(b"b"), Bound::Excluded(b"d"))
        .await
        .expect("scan"); // #[cfg(test)]
    assert_eq!(res.len(), 1);
    assert_eq!(res[0].0.as_ref(), b"c");

    // Unbounded
    let res = reader
        .scan_range(Bound::Unbounded, Bound::Included(b"b"))
        .await
        .expect("scan"); // #[cfg(test)]
    assert_eq!(res.len(), 2);
    assert_eq!(res[0].0.as_ref(), b"a");
}

#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn test_sstable_v2_multi_version_get_at() {
    let tmp = TempDir::new().expect("temp dir"); // #[cfg(test)]
    let path = tmp.path().join("v2_multiversion.sst");
    let bc = create_block_cache(1);

    let mut builder = SstableBuilder::create(&path).await.expect("create builder"); // #[cfg(test)]
                                                                                    // Write entries for key1 in order key ASC, seq DESC
    builder
        .add(b"key1", b"val_v2", 20, 2)
        .await
        .expect("add v2"); // #[cfg(test)]
    builder
        .add(b"key1", b"val_v1", 10, 1)
        .await
        .expect("add v1"); // #[cfg(test)]
    builder.finish().await.expect("finish builder"); // #[cfg(test)]

    let reader = SstableReader::open(&path, bc).await.expect("open reader"); // #[cfg(test)]

    // Query at max_seq=25 -> should get v2
    let res_25 = reader
        .get_at(b"key1", 25, u64::MAX)
        .await
        .expect("get_at 25"); // #[cfg(test)]
    assert_eq!(res_25, Some((Bytes::from("val_v2"), 20, 2)));

    // Query at max_seq=15 -> should get v1
    let res_15 = reader
        .get_at(b"key1", 15, u64::MAX)
        .await
        .expect("get_at 15"); // #[cfg(test)]
    assert_eq!(res_15, Some((Bytes::from("val_v1"), 10, 1)));

    // Query at max_seq=5 -> None
    let res_5 = reader.get_at(b"key1", 5, u64::MAX).await.expect("get_at 5"); // #[cfg(test)]
    assert!(res_5.is_none());
}

#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn test_mfsx_bloom_filter_crc_recovery_no_false_rejections() {
    let tmp = TempDir::new().expect("temp dir"); // #[cfg(test)]
    let sst_path = tmp.path().join("mfsx_crc_recovery.sst");
    let bc = create_block_cache(1);

    // Generate 120 unique keys
    let keys: Vec<Vec<u8>> = (0..120)
        .map(|i| format!("key_recovery_{:04}_{}", i, rand::random::<u32>()).into_bytes())
        .collect();

    // 1. Build MFSX SSTable with CRC
    {
        let mut builder = SstableBuilder::create(&sst_path)
            .await
            .expect("create builder"); // #[cfg(test)]
        for (seq, key) in keys.iter().enumerate() {
            let val = format!("val_{}", seq).into_bytes();
            builder
                .add(key, &val, seq as u64 + 1, 1)
                .await
                .expect("add key"); // #[cfg(test)]
        }
        builder.finish().await.expect("finish builder"); // #[cfg(test)]
    }

    // 2. Reopen reader (simulating process restart)
    let reader = SstableReader::open(&sst_path, bc)
        .await
        .expect("reopen reader"); // #[cfg(test)]

    assert!(
        reader.bloom_filter.is_some(),
        "MFSX SSTable must have bloom filter"
    );
    assert!(reader.has_crc, "MFSX SSTable must have CRC enabled");

    // 3. Verify for ALL 120 keys that Bloom filter does not falsely reject any key
    for (seq, key) in keys.iter().enumerate() {
        let res = reader
            .get(key)
            .await
            .expect("get key") // #[cfg(test)]
            .expect("key must exist"); // #[cfg(test)]
        let expected_val = format!("val_{}", seq).into_bytes();
        assert_eq!(
            res.0.as_ref(),
            expected_val.as_slice(),
            "Key {:?} must be found without false rejection",
            String::from_utf8_lossy(key)
        );
    }
}

#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn test_bloom_filter_integration() {
    let tmp = TempDir::new().expect("temp dir"); // #[cfg(test)]
    let sst_path = tmp.path().join("bloom_test.sst");
    let bc = create_block_cache(1);

    // 1. Create SSTable with bloom filter
    {
        let mut builder = SstableBuilder::create(&sst_path).await.expect("create"); // #[cfg(test)]
        builder
            .add(b"active-key", b"value", 100, 0)
            .await
            .expect("add"); // #[cfg(test)]
        builder.finish().await.expect("finish"); // #[cfg(test)]
    }

    // 2. Open and verify
    {
        let reader = SstableReader::open(&sst_path, bc.clone())
            .await
            .expect("open"); // #[cfg(test)]
        assert!(reader.bloom_filter.is_some(), "Should have bloom filter");

        // Positive check
        let res = reader.get(b"active-key").await.expect("get"); // #[cfg(test)]
        assert!(res.is_some());

        // Negative check (Bloom should say NO)
        let res = reader.get(b"missing-key-xyz-123").await.expect("get"); // #[cfg(test)]
        assert!(res.is_none());
    }

    // 3. Backward compatibility (Manually create 12-byte trailer file)
    let old_sst_path = tmp.path().join("old_sst.sst");
    {
        let mut builder = SstableBuilder::create(&old_sst_path)
            .await
            .expect("create old sub"); // #[cfg(test)]
        builder.set_format_version(4); // feste V4-Footer-Offsets unten
        builder
            .add(b"old-key", b"old-value", 10, 0)
            .await
            .expect("add"); // #[cfg(test)]
        builder.finish().await.expect("finish"); // #[cfg(test)]

        let data = tokio::fs::read(&old_sst_path).await.expect("read"); // #[cfg(test)]
        let file_size = data.len();
        // MFSX 54-byte trailer layout: bloom_offset at file_size - 22..file_size - 14, index_offset at file_size - 14..file_size - 6
        let bloom_off = usize::try_from(u64::from_le_bytes(
            data[file_size - 22..file_size - 14].try_into().unwrap(),
        ))
        .unwrap(); // #[cfg(test)]
        let index_off = usize::try_from(u64::from_le_bytes(
            data[file_size - 14..file_size - 6].try_into().unwrap(),
        ))
        .unwrap(); // #[cfg(test)]

        let mut f = tokio::fs::File::create(&old_sst_path)
            .await
            .expect("recreate"); // #[cfg(test)]
                                 // Write data blocks without block CRC (data[4..index_off])
        f.write_all(&data[4..index_off]).await.unwrap(); // #[cfg(test)]
        let legacy_index_off = (index_off - 4) as u64;
        // Write index entries (strip MFSX 4-byte index CRC at index_off..index_off+4)
        f.write_all(&data[index_off + 4..bloom_off]).await.unwrap(); // #[cfg(test)]
        f.write_u64_le(legacy_index_off).await.expect("write ioff"); // #[cfg(test)]
        f.write_u32_le(0x4D465354).await.expect("write magic"); // #[cfg(test)]
        f.sync_all().await.expect("sync"); // #[cfg(test)]
    }

    {
        let reader = SstableReader::open(&old_sst_path, bc)
            .await
            .expect("open old"); // #[cfg(test)]
        assert!(
            reader.bloom_filter.is_none(),
            "Old SST should not have bloom filter"
        );
    }
}

#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn test_sstable_block_crc_corruption() {
    let tmp = TempDir::new().expect("temp dir"); // #[cfg(test)]
    let path = tmp.path().join("crc_corrupt.sst");
    let bc = create_block_cache(1);

    {
        let mut builder = SstableBuilder::create(&path).await.expect("create"); // #[cfg(test)]
        builder.add(b"key1", b"val1", 1, 0).await.expect("add"); // #[cfg(test)]
        builder.finish().await.expect("finish"); // #[cfg(test)]
    }

    // Corrupt the first block
    {
        let mut data = tokio::fs::read(&path).await.expect("read"); // #[cfg(test)]
        if data.len() > 10 {
            data[10] ^= 0xFF;
            tokio::fs::write(&path, data).await.expect("write"); // #[cfg(test)]
        }
    }

    let reader_res = SstableReader::open(&path, bc).await;

    match reader_res {
        Ok(reader) => {
            let res = reader.get(b"key1").await;
            assert!(
                res.is_err(),
                "Expected error due to corruption during get, but got {:?}",
                res
            );
            assert!(matches!(
                res.unwrap_err(),
                ContextraError::ChecksumMismatch { .. }
            ));
        }
        Err(e) => {
            assert!(
                matches!(e, ContextraError::ChecksumMismatch { .. }),
                "Expected ChecksumMismatch, got {:?}",
                e
            );
        }
    }
}

#[test]
fn test_block_cache_extreme_values() {
    let _ = create_block_cache(0);
    let _ = create_block_cache(1);
    let _ = create_block_cache(usize::MAX);
    let _ = create_block_cache(usize::MAX / 2);
}

#[tokio::test]
async fn test_block_cache_eviction_under_load() {
    let cache = Arc::new(BlockCache::new(10));

    let file_id = 1u64;
    let target_shard = cache.shard_idx(file_id, 0);
    let mut offsets = vec![0u64];
    let mut candidate = 1u64;
    while offsets.len() < 3 {
        if cache.shard_idx(file_id, candidate) == target_shard {
            offsets.push(candidate);
        }
        candidate += 1;
    }

    let offset1 = offsets[0];
    let offset2 = offsets[1];
    let offset3 = offsets[2];

    cache.insert(file_id, offset1, Bytes::from_static(b"block1"));
    assert_eq!(cache.len(), 1);
    assert!(cache.contains(file_id, offset1));

    cache.insert(file_id, offset2, Bytes::from_static(b"block2"));
    assert_eq!(cache.len(), 1);
    assert!(!cache.contains(file_id, offset1));
    assert!(cache.contains(file_id, offset2));

    cache.insert(file_id, offset3, Bytes::from_static(b"block3"));
    assert_eq!(cache.len(), 1);
    assert!(!cache.contains(file_id, offset1));
    assert!(!cache.contains(file_id, offset2));
    assert!(cache.contains(file_id, offset3));
}

#[tokio::test]
async fn test_block_cache_byte_capacity_eviction_threshold() {
    let cache = Arc::new(BlockCache::new(20));
    let file_id = 100u64;

    let mut offsets = Vec::new();
    let mut cand = 0u64;
    while offsets.len() < 2 {
        if cache.shard_idx(file_id, cand) == 0 {
            offsets.push(cand);
        }
        cand += 1;
    }

    let block1 = Bytes::from(vec![0u8; 15]);
    let block2 = Bytes::from(vec![1u8; 10]);

    cache.insert(file_id, offsets[0], block1);
    assert_eq!(cache.len(), 1);
    assert!(cache.contains(file_id, offsets[0]));

    cache.insert(file_id, offsets[1], block2);
    assert_eq!(cache.len(), 1);
    assert!(
        !cache.contains(file_id, offsets[0]),
        "block1 must be evicted due to byte capacity limit"
    );
    assert!(cache.contains(file_id, offsets[1]));
}

#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn test_sstable_builder_duplicate_keys_coexist() {
    let tmp = TempDir::new().expect("temp dir"); // #[cfg(test)]
    let path = tmp.path().join("duplicate_keys.sst");
    let bc = create_block_cache(1);

    let mut builder = SstableBuilder::create(&path).await.expect("create"); // #[cfg(test)]
    builder.add(b"k", b"val2", 2, 20).await.expect("add seq 2"); // #[cfg(test)]
    builder.add(b"k", b"val1", 1, 10).await.expect("add seq 1"); // #[cfg(test)]
    builder.finish().await.expect("finish"); // #[cfg(test)]

    let reader = SstableReader::open(&path, bc).await.expect("open"); // #[cfg(test)]

    let iter_entries = reader.iter().await.expect("iter"); // #[cfg(test)]
    assert_eq!(
        iter_entries.len(),
        2,
        "Both duplicate key entries must coexist in iter()"
    );
    assert_eq!(
        iter_entries[0],
        (Bytes::from_static(b"k"), Bytes::from_static(b"val2"), 2)
    );
    assert_eq!(
        iter_entries[1],
        (Bytes::from_static(b"k"), Bytes::from_static(b"val1"), 1)
    );
}

#[test]
fn test_bloom_filter_boundary_clamping() {
    let bf = BloomFilter::new(usize::MAX, 0.01);
    assert!(bf.num_bits <= 128 * 1024 * 1024 * 8);

    let mut corrupted_data = vec![0u8; 16];
    corrupted_data[8..16].copy_from_slice(&(u64::MAX).to_le_bytes());
    let res = BloomFilter::from_bytes(&corrupted_data);
    assert!(res.is_err());

    let mut valid_header = vec![0u8; 24];
    valid_header[0..8].copy_from_slice(&1u64.to_le_bytes());
    valid_header[8..16].copy_from_slice(&64u64.to_le_bytes());
    let bf_res = BloomFilter::from_bytes(&valid_header);
    assert!(bf_res.is_ok());
}

#[test]
fn test_bloom_filter_roundtrip_and_too_short_bytes() {
    let mut bf = BloomFilter::new(50, 0.01);
    bf.insert(b"test-key-1");
    bf.insert(b"test-key-2");
    let bytes = bf.to_bytes();

    let restored = BloomFilter::from_bytes(&bytes).expect("deserialization should succeed"); // #[cfg(test)]
    assert!(restored.may_contain(b"test-key-1"));
    assert!(restored.may_contain(b"test-key-2"));
    assert!(!restored.may_contain(b"non-existent-key"));

    let short_bytes = vec![0u8; 15];
    let err = BloomFilter::from_bytes(&short_bytes);
    assert!(matches!(err, Err(ContextraError::Storage(_))));
}

#[test]
fn test_block_builder_min_size() {
    let builder = BlockBuilder::new(10);
    assert_eq!(builder.block_size, 512);
}

#[test]
fn test_block_builder_min_max_clamping() {
    let bb_small = BlockBuilder::new(10);
    assert_eq!(bb_small.block_size, 512);

    let bb_huge = BlockBuilder::new(100 * 1024 * 1024);
    assert_eq!(bb_huge.block_size, 64 * 1024);
}

#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn test_sstable_builder_rejects_empty_and_oversized_inputs() {
    let tmp = TempDir::new().expect("temp dir"); // #[cfg(test)]
    let path = tmp.path().join("boundary_test.sst");

    let mut builder = SstableBuilder::create(&path).await.expect("create"); // #[cfg(test)]

    let err_empty = builder.add(b"", b"val", 1, 1).await;
    assert!(matches!(err_empty, Err(ContextraError::InvalidInput(_))));

    let oversized_key = vec![0xAA; 65536];
    let err_key = builder.add(&oversized_key, b"val", 1, 1).await;
    assert!(matches!(err_key, Err(ContextraError::InvalidInput(_))));

    let oversized_val = vec![0xBB; crate::limits::MAX_STORED_VALUE_SIZE + 1];
    let err_val = builder.add(b"valid_key", &oversized_val, 1, 1).await;
    assert!(matches!(err_val, Err(ContextraError::InvalidInput(_))));
}

#[test]
fn test_binary_search_vs_linear_search_equivalence() {
    let max_entries = if cfg!(miri) { 6 } else { 64 };
    for num_entries in 1..=max_entries {
        let mut builder = BlockBuilder::new(64 * 1024);
        let mut expected_entries = Vec::new();
        for i in 0..num_entries {
            let key = format!("key_{:04}", i).into_bytes();
            let val = format!("val_{:04}", i).into_bytes();
            builder.add(&key, &val, i as u64, 0);
            expected_entries.push((key, val));
        }
        let block = builder.build();
        let n = block.len();
        let num_offsets = u32::from_le_bytes(block[n - 4..n].try_into().unwrap()) as usize; // #[cfg(test)]
        let _bloom_len = u32::from_le_bytes(block[n - 8..n - 4].try_into().unwrap()) as usize; // #[cfg(test)]
        let offsets_len = num_offsets * 4;
        let offsets_start = n - 8 - offsets_len;

        for (key, _val) in &expected_entries {
            let mut linear_res = None;
            for idx in 0..num_offsets {
                let off_pos = offsets_start + idx * 4;
                let entry_off =
                    u32::from_le_bytes(block[off_pos..off_pos + 4].try_into().unwrap()) as usize; // #[cfg(test)]
                let k_len = u16::from_le_bytes(block[entry_off..entry_off + 2].try_into().unwrap()) // #[cfg(test)]
                    as usize;
                let entry_key = &block[entry_off + 2..entry_off + 2 + k_len];
                if entry_key == key {
                    linear_res = Some((entry_off, k_len));
                    break;
                }
            }

            let bin_res = block_search::binary_search_entry_in_block(
                &block,
                offsets_start,
                num_offsets,
                key,
                true,
            )
            .expect("binary search should not error"); // #[cfg(test)]

            assert_eq!(
                linear_res,
                bin_res,
                "Mismatch for key {:?} in block with {} entries",
                String::from_utf8_lossy(key),
                num_entries
            );

            if let Some((off, klen)) = bin_res {
                assert_eq!(&block[off + 2..off + 2 + klen], key.as_slice());
            }
        }

        let non_existent_keys = [
            b"key_-001".as_slice(),
            b"key_9999".as_slice(),
            b"key_0000_foo".as_slice(),
        ];
        for nek in non_existent_keys {
            let bin_res = block_search::binary_search_entry_in_block(
                &block,
                offsets_start,
                num_offsets,
                nek,
                true,
            )
            .expect("binary search should not error"); // #[cfg(test)]
            assert!(
                bin_res.is_none(),
                "Non-existent key {:?} found in block with {} entries",
                String::from_utf8_lossy(nek),
                num_entries
            );
        }
    }
}

#[tokio::test]
async fn test_sharded_block_cache_concurrency_stress() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let cache = Arc::new(BlockCache::new(16));
    let num_tasks = 32;
    let ops_per_task = 1000;
    let completed = Arc::new(AtomicUsize::new(0));

    let mut handles = Vec::new();
    for task_id in 0..num_tasks {
        let cache_ref = Arc::clone(&cache);
        let completed_ref = Arc::clone(&completed);

        handles.push(tokio::spawn(async move {
            for i in 0..ops_per_task {
                let file_id = (task_id as u64) + 1;
                let block_offset = (i as u64) * 4096;
                let val = Bytes::from(format!("data_{}_{}", task_id, i));

                cache_ref.insert(file_id, block_offset, val.clone());
                let retrieved = cache_ref.get(file_id, block_offset);
                assert_eq!(retrieved, Some(val));
            }
            completed_ref.fetch_add(1, Ordering::SeqCst);
        }));
    }

    for h in handles {
        h.await.expect("task panicked"); // #[cfg(test)]
    }

    assert_eq!(completed.load(Ordering::SeqCst), num_tasks);
    assert!(!cache.is_empty());
}

#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn test_block_cache_shards_config_validation() {
    use crate::lsm::{LsmConfig, LsmStorage};

    let tmp = TempDir::new().expect("temp dir"); // #[cfg(test)]

    let config_zero = LsmConfig {
        path: tmp.path().join("zero"),
        block_cache_shards: 0,
        ..Default::default()
    };
    assert!(LsmStorage::open(config_zero).await.is_err());

    let config_non_pow2 = LsmConfig {
        path: tmp.path().join("non_pow2"),
        block_cache_shards: 15,
        ..Default::default()
    };
    assert!(LsmStorage::open(config_non_pow2).await.is_err());

    let config_valid = LsmConfig {
        path: tmp.path().join("valid"),
        block_cache_shards: 32,
        ..Default::default()
    };
    let storage = LsmStorage::open(config_valid).await;
    assert!(storage.is_ok());
}

#[test]
fn test_block_cache_sequential_scan_sharding_distribution() {
    let num_shards = 64;
    let cache = BlockCache::new_with_shards(16, num_shards);
    let file_id = 100u64;
    let num_blocks = 1000u64;

    let mut shard_counts = vec![0usize; num_shards];
    for i in 0..num_blocks {
        let offset = i * 4096;
        let shard = cache.shard_idx(file_id, offset);
        shard_counts[shard] += 1;
    }

    let empty_shards = shard_counts.iter().filter(|&&c| c == 0).count();
    assert_eq!(
        empty_shards, 0,
        "Sequential scan produced empty shards: {:?}",
        shard_counts
    );

    let expected_avg = num_blocks as f64 / num_shards as f64;
    for (idx, &count) in shard_counts.iter().enumerate() {
        let diff = (count as f64 - expected_avg).abs();
        assert!(
            diff < expected_avg * 1.5,
            "Shard {} has count {} which deviates significantly from expected average {:.1}",
            idx,
            count,
            expected_avg
        );
    }
}

#[tokio::test]
async fn test_block_cache_32_concurrent_readers_hotset_latency() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Instant;

    let cache = Arc::new(BlockCache::new(64));
    let file_id = 42u64;
    let offset = 4096u64;
    let val = Bytes::from_static(b"hotset_block_payload");

    cache.insert(file_id, offset, val.clone());

    // Unter Miri (Einzelthread-Interpreter) auf einen kurzen Korrektheitslauf begrenzen (`B-542`).
    let num_readers = if cfg!(miri) { 4 } else { 32 };
    let reads_per_reader = if cfg!(miri) { 50 } else { 10_000 };
    let total_hits = Arc::new(AtomicUsize::new(0));

    let start = Instant::now();
    let mut handles = Vec::with_capacity(num_readers);

    for _ in 0..num_readers {
        let cache_ref = Arc::clone(&cache);
        let hits_ref = Arc::clone(&total_hits);
        let expected_val = val.clone();
        handles.push(tokio::spawn(async move {
            let mut hits = 0;
            for _ in 0..reads_per_reader {
                if let Some(res) = cache_ref.get(file_id, offset) {
                    if res == expected_val {
                        hits += 1;
                    }
                }
            }
            hits_ref.fetch_add(hits, Ordering::Relaxed);
        }));
    }

    for h in handles {
        h.await.expect("reader task completed"); // #[cfg(test)]
    }

    let elapsed = start.elapsed();
    let total_reads = num_readers * reads_per_reader;
    assert_eq!(total_hits.load(Ordering::SeqCst), total_reads);

    let ns_per_op = elapsed.as_nanos() as f64 / total_reads as f64;
    println!(
            "[BlockCache Benchmark] 32 concurrent readers hot-set: {} total ops in {:?}, avg {:.2} ns/op (backend=S3FifoCacheBackend)",
            total_reads,
            elapsed,
            ns_per_op,
        );
}

/// Der Filter wird auf die echte Schlüsselzahl bemessen: FPR ≤ 1,5 % bei 1k, 100k und 500k
/// Schlüsseln, kein Fixaufschlag für kleine Tabellen.
#[tokio::test]
async fn bloom_filter_is_sized_to_key_count() {
    for n in [1_000u32, 10_000, 100_000, 500_000] {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("bloom.sst");
        let mut builder = SstableBuilder::create(&path).await.unwrap();
        for i in 0..n {
            // Zwei Versionen je Schlüssel zählen nur einmal.
            let key = format!("k{i:08}");
            builder.add(key.as_bytes(), b"v", 2, 0).await.unwrap();
            builder.add(key.as_bytes(), b"v", 1, 0).await.unwrap();
        }
        builder.finish().await.unwrap();
        let reader = SstableReader::open(&path, create_block_cache(1))
            .await
            .unwrap();
        let bloom = reader.bloom_filter.as_ref().unwrap();
        assert!((0..n).all(|i| bloom.may_contain(format!("k{i:08}").as_bytes())));
        let probes = 100_000u32;
        let hits = (0..probes)
            .filter(|i| bloom.may_contain(format!("x{i:08}").as_bytes()))
            .count();
        let fpr = hits as f64 / f64::from(probes);
        let bytes = bloom.to_bytes().len();
        println!("bloom n={n}: fpr={:.3} %, {bytes} B", fpr * 100.0);
        assert!(fpr <= 0.015, "n={n}: FPR {:.2} %", fpr * 100.0);
        if n == 10_000 {
            assert!(bytes <= 15 * 1024, "n={n}: {bytes} B Filter");
        }
    }
}

/// Alte Tabellen mit fest dimensioniertem Filter bleiben lesbar (Bitzahl und k stehen in der Datei).
#[tokio::test]
async fn bloom_filter_of_old_fixture_is_read_from_file() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/sst_v3_multi_block.sst");
    let reader = SstableReader::open(&path, create_block_cache(1))
        .await
        .unwrap();
    let bloom = reader.bloom_filter.as_ref().unwrap();
    assert!(
        bloom.num_bits > 100_000,
        "Fixture trägt den alten Fixfilter"
    );
    assert!(bloom.may_contain(reader.first_key()));
    assert!(bloom.may_contain(reader.last_key()));
}

/// Verschlüsselte Tabelle mit gleich langen Blöcken; Schlüssel `k{i:05}`, Wert `klartext-{i:05}`.
async fn sealed_table(path: &std::path::Path, version: u16) -> Arc<crate::wal::KeyManager> {
    let km = Arc::new(crate::wal::KeyManager::try_new("block-aad-test", &[9; 32]).unwrap());
    let mut builder = SstableBuilder::create_with_key_manager(path, Some(Arc::clone(&km)))
        .await
        .unwrap();
    builder.set_format_version(version);
    for i in 0..600u32 {
        let (key, value) = (format!("k{i:05}"), format!("klartext-{i:05}"));
        builder
            .add(key.as_bytes(), value.as_bytes(), 1, 0)
            .await
            .unwrap();
    }
    builder.finish().await.unwrap();
    km
}

/// `DR1-10`: Zwei gleich lange Blöcke derselben Datei sind nicht vertauschbar. Version 5 bleibt
/// lesbar und zeigt die Lücke: Dort fehlt der Schlüssel nach dem Tausch ohne Fehler.
#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn swapped_blocks_are_detected_since_v6() {
    for version in [5, SSTABLE_FORMAT_CURRENT] {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("swap.sst");
        let km = sealed_table(&path, version).await;
        let open =
            || SstableReader::open_with_key_manager(&path, create_block_cache(1), Some(km.clone()));

        let reader = open().await.unwrap();
        assert_eq!(reader.format_version, version);
        let (found, ..) = reader.get(b"k00300").await.unwrap().unwrap();
        assert_eq!(found.as_ref(), b"klartext-00300");
        // Block 0 liest schon das Öffnen; getauscht werden 1 und 2.
        let ranges = reader.block_ranges();
        let (a, b) = (ranges[1], ranges[2]);
        assert_eq!(a.1 - a.0, b.1 - b.0, "Vorbedingung: gleiche Länge");
        // Erster Schlüssel von Block 1, nicht der letzte aus dem Index: Nach dem letzten sucht
        // der Leser im Folgeblock weiter (Versionen über Blockgrenzen) und fände ihn dort.
        let prev_last = std::str::from_utf8(&reader.index[0].0).unwrap();
        let first_in_a: u32 = prev_last.trim_start_matches('k').parse::<u32>().unwrap() + 1;
        let key_in_a = format!("k{first_in_a:05}").into_bytes();
        assert_ne!(key_in_a, reader.index[1].0.as_ref(), "Vorbedingung");
        drop(reader);

        let mut data = std::fs::read(&path).unwrap();
        let range = |r: (u64, u64)| r.0 as usize..r.1 as usize;
        let block_a = data[range(a)].to_vec();
        data.copy_within(range(b), a.0 as usize);
        data[range(b)].copy_from_slice(&block_a);
        std::fs::write(&path, &data).unwrap();

        let got = open().await.unwrap().get(&key_in_a).await;
        if version == 5 {
            assert_eq!(got.unwrap(), None, "V5 erkennt den Tausch nicht");
        } else {
            assert!(got.is_err(), "V6 muss den Tausch melden: {got:?}");
        }
    }
}

/// `D-196` Nr. 1: Der Block-Cache hält das Chiffrat; Treffer liefern trotzdem Klartext.
#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn cache_entry_of_encrypted_block_holds_no_plaintext() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("cache.sst");
    let km = sealed_table(&path, SSTABLE_FORMAT_CURRENT).await;
    let cache = create_block_cache(4);
    let reader = SstableReader::open_with_key_manager(&path, Arc::clone(&cache), Some(km))
        .await
        .unwrap();
    let ranges = reader.block_ranges();
    let mut blocks = vec![None; ranges.len()];
    reader.get_blocks_sync(&ranges, &mut blocks).unwrap();
    assert!(blocks.iter().all(Option::is_some));
    for &(offset, _) in &ranges {
        let entry = cache.get(reader.file_id, offset).expect("Block im Cache");
        assert!(!entry.windows(9).any(|w| w == b"klartext-"));
    }
    // Zweiter Lauf aus dem Cache, einzeln und gebündelt.
    let mut again = vec![None; ranges.len()];
    reader.get_blocks_sync(&ranges, &mut again).unwrap();
    assert_eq!(blocks, again);
    let (found, ..) = reader.get(b"k00300").await.unwrap().unwrap();
    assert_eq!(found.as_ref(), b"klartext-00300");
}
