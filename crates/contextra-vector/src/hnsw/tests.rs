#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use super::*;
use crate::error::VectorError;
use crate::hnsw::config::HnswConfigBuilder;
use crate::types::ChunkSlot;
use crate::types::DistanceMetric;
use crate::types::MetricsSink;
use crate::types::Rng;
use parking_lot::Mutex;
use std::sync::Arc;

fn test_config(dim: usize) -> HnswConfig {
    HnswConfig {
        dimension: dim,
        max_elements: 10_000,
        m: 8,
        ef_construction: 100,
        ef_search: 64,

        distance_metric: DistanceMetric::Euclidean,
        rebuild_threshold: 0.8,
        quantize: false,
        ..Default::default()
    }
}

#[test]
fn test_hnsw_topology_and_search_determinism() {
    let dim = 8;
    let n = 100;
    let seed = 424242u64;

    let config = HnswConfigBuilder::new(dim)
        .m(16)
        .ef_construction(64)
        .ef_search(32)
        .build()
        .expect("valid config");

    let rng1 = std::sync::Arc::new(crate::types::layer_rng(seed));
    let rng2 = std::sync::Arc::new(crate::types::layer_rng(seed));

    let idx1 = HnswIndex::try_new_with_rng(config.clone(), rng1).expect("idx1 creation");
    let idx2 = HnswIndex::try_new_with_rng(config, rng2).expect("idx2 creation");

    let sm = crate::types::layer_rng(1001);
    let mut vecs = Vec::with_capacity(n);
    for _ in 0..n {
        let v: Vec<f32> = (0..dim).map(|_| sm.next_unit_f64() as f32).collect();
        vecs.push(v);
    }

    for (i, v) in vecs.iter().enumerate() {
        let doc_id = ChunkSlot(i as u32 + 1);
        idx1.insert_sync(doc_id, v).expect("idx1 insert");
        idx2.insert_sync(doc_id, v).expect("idx2 insert");
    }

    // 1. Verify exact layer assignments (topology) across all documents
    let docs_and_layers1 = idx1.all_doc_ids_and_layers();
    let docs_and_layers2 = idx2.all_doc_ids_and_layers();

    assert_eq!(
        docs_and_layers1.len(),
        n,
        "index 1 doc count matches inserted batch"
    );
    assert_eq!(
        docs_and_layers1, docs_and_layers2,
        "HNSW layer assignments must be identical when seeded with identical RNG"
    );

    // 2. Verify search results are bitwise/identical
    let query: Vec<f32> = (0..dim).map(|_| sm.next_unit_f64() as f32).collect();
    let res1 = idx1.search_for_test(&query, 10).expect("idx1 search");
    let res2 = idx2.search_for_test(&query, 10).expect("idx2 search");

    assert_eq!(res1.len(), res2.len());
    for (r1, r2) in res1.iter().zip(res2.iter()) {
        assert_eq!(r1.0, r2.0);
        assert_eq!(
            r1.1.to_bits(),
            r2.1.to_bits(),
            "Search distances must match identically"
        );
    }
}

#[test]
fn test_try_new_invalid_config_fails_immediately() {
    let config = HnswConfig {
        ef_construction: 1,
        m: 100,
        ..test_config(4)
    };
    let result = HnswIndex::try_new(config);
    assert!(
        result.is_err(),
        "try_new must fail immediately on invalid config"
    );
    let err_msg = format!("{}", result.err().unwrap());
    assert!(
        err_msg.contains("ef_construction (1) must be >= m (100)"),
        "Unexpected error message: {}",
        err_msg
    );
}

#[test]
fn test_hnsw_config_builder_and_validation() {
    let config = HnswConfigBuilder::new(128)
        .max_elements(1000)
        .m(32)
        .ef_construction(128)
        .ef_search(64)
        .distance_metric(DistanceMetric::Cosine)
        .quantize(true)
        .quantizer_recalibration_sample_size(500)
        .build()
        .expect("valid builder config");

    assert_eq!(config.dimension, 128);
    assert_eq!(config.max_elements, 1000);
    assert_eq!(config.m, 32);
    assert_eq!(config.ef_construction, 128);
    assert_eq!(config.ef_search, 64);
    assert_eq!(config.distance_metric, DistanceMetric::Cosine);
    assert!(config.quantize);
    assert_eq!(config.quantizer_recalibration_sample_size, 500);

    let res_ef_c = HnswConfig {
        m: 16,
        ef_construction: 8,
        ..Default::default()
    }
    .validate();
    assert!(matches!(res_ef_c, Err(VectorError::InvalidInput(_))));

    let res_builder_err = HnswConfigBuilder::new(128).m(16).ef_construction(8).build();
    assert!(matches!(res_builder_err, Err(VectorError::InvalidInput(_))));
}

#[test]
fn test_invalid_config_error() {
    let config = HnswConfig {
        ef_construction: 5,
        m: 10,
        ..test_config(4)
    };
    #[allow(deprecated)]
    let index = HnswIndex::new(config);
    let result = index.insert_sync(ChunkSlot(1u32), &[1.0, 0.0, 0.0, 0.0]);
    assert!(result.is_err());
    let err_msg = format!("{}", result.unwrap_err());
    assert!(err_msg.contains("Invalid index configuration"));
    assert!(err_msg.contains("ef_construction (5) must be >= m (10)"));
}

#[test]
fn test_insert_and_search() {
    let index = HnswIndex::try_new(test_config(4)).unwrap();

    index
        .insert_sync(ChunkSlot(1u32), &[1.0, 0.0, 0.0, 0.0])
        .expect("insert 1");
    index
        .insert_sync(ChunkSlot(2u32), &[0.0, 1.0, 0.0, 0.0])
        .expect("insert 2");
    index
        .insert_sync(ChunkSlot(3u32), &[0.9, 0.1, 0.0, 0.0])
        .expect("insert 3");

    let results = index
        .search_for_test(&[1.0, 0.0, 0.0, 0.0], 2)
        .expect("search");
    assert!(!results.is_empty());
    assert_eq!(results[0].0, ChunkSlot(1u32));
}

#[test]
fn test_delete() {
    let index = HnswIndex::try_new(test_config(4)).unwrap();

    index
        .insert_sync(ChunkSlot(1u32), &[1.0, 0.0, 0.0, 0.0])
        .expect("insert");

    assert_eq!(index.live_len(), 1);

    index.retire_sync(ChunkSlot(1u32)).expect("delete");

    assert_eq!(index.live_len(), 0);
}

type MetricCounterEntry = (String, u64, Vec<(String, String)>);
type MetricHistogramEntry = (String, f64, Vec<(String, String)>);

#[derive(Default)]
struct TestMetricsSink {
    counters: Mutex<Vec<MetricCounterEntry>>,
    histograms: Mutex<Vec<MetricHistogramEntry>>,
}

impl crate::types::MetricsSink for TestMetricsSink {
    fn record_counter(&self, name: &str, value: u64, labels: &[(&str, &str)]) {
        let label_vec = labels
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        self.counters
            .lock()
            .push((name.to_string(), value, label_vec));
    }

    fn record_gauge(&self, _name: &str, _value: f64, _labels: &[(&str, &str)]) {
        let _ = &self.counters;
    }

    fn record_histogram(&self, name: &str, value: f64, labels: &[(&str, &str)]) {
        let label_vec = labels
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        self.histograms
            .lock()
            .push((name.to_string(), value, label_vec));
    }
}

#[test]
fn test_hnsw_rebuild_metrics_duration() {
    let sink = std::sync::Arc::new(TestMetricsSink::default());
    sink.record_gauge("test_init", 1.0, &[]);
    let config = test_config(4);
    let index = HnswIndex::try_new(config)
        .expect("valid config")
        .with_metrics_sink(sink.clone());

    index
        .insert_sync(ChunkSlot(1u32), &[1.0, 0.0, 0.0, 0.0])
        .expect("insert");

    index.rebuild().expect("rebuild must succeed");

    let hists = sink.histograms.lock();
    assert!(
        hists
            .iter()
            .any(|(name, _, _)| name == "vector_rebuild_duration_seconds"),
        "vector_rebuild_duration_seconds histogram must be recorded"
    );

    let cnts = sink.counters.lock();
    assert!(
        cnts.iter()
            .any(|(name, val, labels)| name == "vector_rebuild_total"
                && *val == 1
                && labels.contains(&("status".to_string(), "success".to_string()))),
        "vector_rebuild_total success counter must be recorded"
    );
}

#[test]
fn test_hnsw_rebuild_exponential_backoff_and_alarm() {
    let sink = std::sync::Arc::new(TestMetricsSink::default());
    sink.record_gauge("test_init", 1.0, &[]);
    let config = HnswConfigBuilder::new(4)
        .rebuild_threshold(0.9)
        .backoff_base_delay(std::time::Duration::from_millis(200))
        .backoff_max_delay(std::time::Duration::from_secs(2))
        .backoff_alert_threshold(2)
        .build()
        .expect("valid config");

    let clock = std::sync::Arc::new(crate::hnsw::clock::MonotonicCounterClock::default());
    let index = HnswIndex::try_new(config)
        .expect("valid index")
        .with_metrics_sink(sink.clone())
        .with_clock(clock.clone());

    index
        .insert_sync(ChunkSlot(1u32), &[1.0, 0.0, 0.0, 0.0])
        .expect("insert 1");
    index
        .insert_sync(ChunkSlot(2u32), &[0.0, 1.0, 0.0, 0.0])
        .expect("insert 2");

    // Artificially induce high deletion rate (> 10%)
    index.retire_sync(ChunkSlot(1u32)).expect("delete 1");

    assert!(
        index.is_rebuild_required(),
        "rebuild must be required due to high deletion ratio"
    );

    // E-2 (VEC-WP-11): Der Commit startet keinen Rebuild, die Engine plant ihn.
    // Früher wartete der Test hier auf einen Hintergrund-Rebuild und hing endlos (B-10).
    assert_eq!(
        index.rebuild_count(),
        0,
        "commit must not start a rebuild (E-2)"
    );
    assert_ne!(index.rebuild_status(), RebuildStatus::Running);

    // First rebuild attempt -> succeeds
    index.rebuild().expect("first rebuild must succeed");

    // Second rapid rebuild attempt -> suppressed by backoff cooldown
    let res2 = index.rebuild();
    assert!(res2.is_err(), "rapid rebuild must fail due to backoff");
    let err_msg2 = format!("{}", res2.unwrap_err());
    assert!(err_msg2.contains("Rebuild rate limited by backoff cooldown"));

    // Third rapid rebuild attempt -> suppressed and triggers alert threshold alarm
    let res3 = index.rebuild();
    assert!(
        res3.is_err(),
        "subsequent rapid rebuild must fail due to backoff"
    );

    let cnts = sink.counters.lock();
    assert!(
        cnts.iter()
            .any(|(name, _, _)| name == "vector_rebuild_backoff_suppressed_total"),
        "vector_rebuild_backoff_suppressed_total must be incremented"
    );
    assert!(
        cnts.iter()
            .any(|(name, _, labels)| name == "vector_rebuild_alarm_total"
                && labels
                    .contains(&("reason".to_string(), "excessive_rapid_rebuilds".to_string()))),
        "vector_rebuild_alarm_total alarm metric must be recorded"
    );

    drop(cnts);

    // Advance clock past exponential backoff cooldown (200ms base * 2 = 400ms)
    clock.advance_nanos(1_000_000_000);

    // Rebuild after cooldown expires -> succeeds
    index
        .rebuild()
        .expect("rebuild after cooldown must succeed");
}

#[test]
fn test_config_rejects_m_beyond_u8_layer_counts() {
    let config = HnswConfig {
        m: 128,
        ef_construction: 200,
        ..test_config(4)
    };
    let err = HnswIndex::try_new(config).err();
    assert!(
        matches!(err, Some(VectorError::InvalidInput(_))),
        "m = 128 overflows the u8 neighbor counts, got {err:?}"
    );

    let max = HnswConfig {
        m: 127,
        ef_construction: 200,
        ..test_config(4)
    };
    assert!(max.validate().is_ok());
    let built = HnswConfigBuilder::new(4)
        .m(256)
        .ef_construction(300)
        .build()
        .expect("builder clamps m");
    assert_eq!(built.m, 127);
}

#[test]
fn test_insert_surfaces_arena_slot_mismatch_without_appending() {
    let index = HnswIndex::try_new(test_config(4)).expect("index");
    index
        .insert_sync(ChunkSlot(1u32), &[1.0, 0.0, 0.0, 0.0])
        .expect("insert");

    // An extra arena slot without a RAM node lets arena slot and RAM index diverge.
    index
        .inner
        .hot
        .arena
        .allocate_node(0, index.inner.cold.config.m, &[Vec::new()])
        .expect("extra slot");

    let result = index.insert_sync(ChunkSlot(2u32), &[0.0, 1.0, 0.0, 0.0]);

    assert!(
        matches!(result, Err(VectorError::Index(_))),
        "arena failure must reach the caller, got {result:?}"
    );
    assert_eq!(index.inner.hot.nodes.read().len(), 1);
    assert!(!index.inner.hot.doc_to_node.read().contains(ChunkSlot(2)));
}

#[test]
fn test_delete_then_insert_keeps_ram_idx_and_doc_id_consistent() {
    let index = HnswIndex::try_new(test_config(4)).expect("index");
    for i in 1..=8u64 {
        index
            .insert_sync(ChunkSlot(i as u32), &[i as f32, 1.0, 0.0, 0.0])
            .expect("insert");
    }

    index.retire_sync(ChunkSlot(3u32)).expect("delete");

    index
        .insert_sync(ChunkSlot(9u32), &[9.0, 1.0, 0.0, 0.0])
        .expect("insert");

    let nodes = index.inner.hot.nodes.read();
    for (doc, idx) in index.inner.hot.doc_to_node.read().iter() {
        let node = nodes.get(idx).expect("mapped node exists");
        assert_eq!(node.doc_id, doc);
    }
    assert_eq!(index.inner.hot.arena.offsets.read().len(), nodes.len());
}

/// N9-VECTOR-2: a rebuild must not renumber nodes while a search still holds node indices.
#[test]
fn test_rebuild_cannot_renumber_nodes_during_search() {
    let mut config = test_config(4);
    config.quantize = false;
    config.rebuild_threshold = 0.0; // no automatic background rebuild
    let index = std::sync::Arc::new(HnswIndex::try_new(config).expect("index"));
    for i in 0..64u64 {
        let v = [i as f32, 1.0, 0.0, 0.0];
        index.insert_sync(ChunkSlot(i as u32), &v).expect("insert");
    }
    for i in 0..48u64 {
        index.retire_sync(ChunkSlot(i as u32)).expect("delete");
    }

    let (rebuild_tx, rebuild_rx) = std::sync::mpsc::channel();
    let (handle_tx, handle_rx) = std::sync::mpsc::channel();
    let rebuilding = std::sync::Arc::clone(&index);
    *index.inner.hot.after_traversal_hook.lock() = Some(Box::new(move || {
        let handle = std::thread::spawn(move || {
            let result = rebuilding.rebuild();
            let _ = rebuild_tx.send(());
            result
        });
        // Returns early if the rebuild can swap underneath the search; times out if it waits.
        let _ = rebuild_rx.recv_timeout(std::time::Duration::from_secs(2));
        let _ = handle_tx.send(handle);
    }));

    let hits = index.search_filtered_internal(&[60.0, 1.0, 0.0, 0.0], 3, None, None);
    let handle = handle_rx.recv().expect("hook ran");
    handle.join().expect("rebuild thread").expect("rebuild");

    let hits = hits.expect("search overlapping a rebuild");
    assert_eq!(hits.len(), 3);
    assert!(hits.iter().all(|h| h.doc_id >= ChunkSlot(48u32)));
    assert_eq!(index.inner.hot.nodes.read().len(), 16, "rebuild did swap");
}

/// N9-VECTOR-3: with a loaded mmap tier, the filtered search must map candidate
/// indices `>= mmap_node_count` to RAM nodes and resolve mmap candidates from the file.
#[test]
fn test_filtered_search_resolves_mmap_and_ram_candidates() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("n9v3.hnsw");
    let saved = HnswIndex::try_new(test_config(4)).expect("index");
    for i in 0..20u64 {
        saved
            .insert_sync(ChunkSlot(i as u32), &[i as f32, 1.0, 0.0, 0.0])
            .expect("insert");
    }
    saved.save(&path).expect("save");

    let index = HnswIndex::try_new(test_config(4)).expect("index");
    index.load_mmap(&path).expect("load mmap");
    for i in 100..103u64 {
        index
            .insert_sync(ChunkSlot(i as u32), &[i as f32, 1.0, 0.0, 0.0])
            .expect("insert ram");
    }

    let only_mmap_doc = |d: ChunkSlot| d == ChunkSlot(5u32);
    let hits = index
        .search_filtered_internal(&[5.0, 1.0, 0.0, 0.0], 3, Some(&only_mmap_doc), None)
        .expect("filtered search over mmap doc");
    assert_eq!(
        hits.iter().map(|h| h.doc_id).collect::<Vec<_>>(),
        vec![ChunkSlot(5u32)]
    );

    let only_ram_doc = |d: ChunkSlot| d == ChunkSlot(101u32);
    let hits = index
        .search_filtered_internal(&[101.0, 1.0, 0.0, 0.0], 3, Some(&only_ram_doc), None)
        .expect("filtered search over ram doc");
    assert_eq!(
        hits.iter().map(|h| h.doc_id).collect::<Vec<_>>(),
        vec![ChunkSlot(101u32)]
    );
}

// ── V-04: no read lock may be acquired twice by one search ────────────────────
// parking_lot blocks new readers while a writer is queued, so a recursive read
// deadlocks as soon as a writer arrives between the two acquisitions.

/// Spawns a writer and returns once it is queued behind the caller's read guard.
fn queue_writer<T: 'static + Send + Sync>(
    index: &Arc<HnswIndex>,
    lock: fn(&HnswIndex) -> &parking_lot::RwLock<T>,
) -> std::thread::JoinHandle<()> {
    let owner = Arc::clone(index);
    let writer = std::thread::spawn(move || {
        let _guard = lock(&owner).write();
    });
    while !writer.is_finished() && lock(index).try_read().is_some() {
        std::thread::yield_now();
    }
    writer
}

fn lock_test_index(dir: &std::path::Path) -> Arc<HnswIndex> {
    let path = dir.join("v04.hnsw");
    let saved = HnswIndex::try_new(test_config(4)).expect("index");
    for i in 0..32u64 {
        saved
            .insert_sync(ChunkSlot(i as u32), &[i as f32, 1.0, 0.0, 0.0])
            .expect("insert");
    }
    saved.save(&path).expect("save");
    let index = Arc::new(HnswIndex::try_new(test_config(4)).expect("index"));
    index.load_mmap(&path).expect("load mmap");
    index
}

/// Fails instead of hanging when the search deadlocks.
fn within_deadline(name: &str, search: impl FnOnce() + Send + 'static) {
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        search();
        let _ = done_tx.send(());
    });
    done_rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .unwrap_or_else(|_| panic!("{name}: deadlock or panic with a queued writer"));
}

#[test]
fn test_search_does_not_relock_mmap_while_writer_waits() {
    let dir = tempfile::tempdir().expect("tempdir");
    let index = lock_test_index(dir.path());
    within_deadline("search", move || {
        let probe = Arc::clone(&index);
        let (tx, rx) = std::sync::mpsc::channel();
        *index.inner.hot.before_traversal_hook.lock() = Some(Box::new(move || {
            tx.send(queue_writer(&probe, |i| &i.inner.cold.mmap_index))
                .expect("send");
        }));
        let hits = (index.search_for_test(&[3.0, 1.0, 0.0, 0.0], 3)).expect("search");
        assert_eq!(hits.len(), 3);
        rx.recv().expect("hook ran").join().expect("writer");
    });
}

#[test]
fn test_adaptive_search_does_not_relock_nodes_while_writer_waits() {
    let dir = tempfile::tempdir().expect("tempdir");
    let index = lock_test_index(dir.path());
    within_deadline("search_adaptive_with_stats", move || {
        let probe = Arc::clone(&index);
        let writer = Mutex::new(None);
        let queued = std::sync::atomic::AtomicBool::new(false);
        let slot = Arc::new(writer);
        let slot_in_filter = Arc::clone(&slot);
        // The filter first runs while the search already holds `nodes`.
        let filter = move |_: ChunkSlot| {
            if !queued.swap(true, std::sync::atomic::Ordering::SeqCst) {
                *slot_in_filter.lock() = Some(queue_writer(&probe, |i| &i.inner.hot.nodes));
            }
            true
        };
        let policy = crate::hnsw::adaptive_ef::AdaptiveEfPolicy::default();
        let hits =
            (index.search_adaptive_filtered(&[3.0, 1.0, 0.0, 0.0], 3, &policy, Some(&filter)))
                .expect("search");
        assert_eq!(hits.len(), 3);
        let handle = slot.lock().take().expect("writer queued");
        handle.join().expect("writer");
    });
}

#[test]
fn test_acorn_search_does_not_relock_while_writer_waits() {
    use crate::acorn::FilteredIndex;
    let dir = tempfile::tempdir().expect("tempdir");
    let index = lock_test_index(dir.path());
    within_deadline("search_knn_acorn", move || {
        // The descent over upper layers only exists with `max_layer > 0`.
        assert!(
            index
                .inner
                .hot
                .max_layer
                .load(std::sync::atomic::Ordering::SeqCst)
                > 0
        );
        let probe = Arc::clone(&index);
        let (tx, rx) = std::sync::mpsc::channel();
        *index.inner.hot.before_traversal_hook.lock() = Some(Box::new(move || {
            tx.send(queue_writer(&probe, |i| &i.inner.hot.nodes))
                .expect("send");
        }));
        let hits = index
            .search_knn_acorn(&[3.0, 1.0, 0.0, 0.0], 3, &|_| true, 2)
            .expect("search");
        assert_eq!(hits.len(), 3);
        rx.recv().expect("hook ran").join().expect("writer");
    });
}

#[test]
fn test_insert_traversal_does_not_relock_while_writer_waits() {
    let dir = tempfile::tempdir().expect("tempdir");
    let index = lock_test_index(dir.path());
    within_deadline("compute_insert", move || {
        let probe = Arc::clone(&index);
        let (tx, rx) = std::sync::mpsc::channel();
        *index.inner.hot.before_traversal_hook.lock() = Some(Box::new(move || {
            tx.send(queue_writer(&probe, |i| &i.inner.hot.nodes))
                .expect("send");
        }));
        index
            .insert_sync(ChunkSlot(100u32), &[100.0, 1.0, 0.0, 0.0])
            .expect("insert");
        rx.recv().expect("hook ran").join().expect("writer");
    });
}

#[test]
fn insert_nan_rejected() {
    let index = HnswIndex::try_new(test_config(4)).expect("index");

    let invalid_vectors: &[(&str, [f32; 4])] = &[
        ("NaN", [1.0, f32::NAN, 0.0, 0.0]),
        ("+Inf", [1.0, f32::INFINITY, 0.0, 0.0]),
        ("-Inf", [1.0, f32::NEG_INFINITY, 0.0, 0.0]),
    ];

    for &(label, vec) in invalid_vectors {
        let err = index
            .insert_sync(ChunkSlot(1u32), &vec)
            .expect_err("insert_sync muss NaN/Inf ablehnen");
        assert!(
            matches!(err, VectorError::InvalidInput(_)),
            "insert_sync ({label}): erwartet InvalidInput, erhalten: {err:?}"
        );

        let err = index
            .inner
            .compute_insert(ChunkSlot(1u32), &vec)
            .err()
            .expect("compute_insert muss NaN/Inf ablehnen");
        assert!(
            matches!(err, VectorError::InvalidInput(_)),
            "compute_insert ({label}): erwartet InvalidInput, erhalten: {err:?}"
        );
    }

    // Auch ScalarQuantizer::quantize darf keine NaN/Inf-Werte still verarbeiten.
    let samples: [&[f32]; 2] = [&[0.0, 0.0, 0.0, 0.0], &[1.0, 1.0, 1.0, 1.0]];
    let quantizer = crate::quantize::ScalarQuantizer::try_train(&samples, 4).expect("train");
    for &(label, vec) in invalid_vectors {
        let err = quantizer
            .quantize(&vec)
            .expect_err("ScalarQuantizer::quantize muss NaN/Inf ablehnen");
        assert!(
            matches!(err, VectorError::InvalidInput(_)),
            "quantize ({label}): erwartet InvalidInput, erhalten: {err:?}"
        );
    }
}

/// VEC-WP-10c: ein weit entfernter Slot wird vor jeder Mutation abgewiesen.
#[test]
fn test_far_slot_rejected_before_mutation() {
    let index = HnswIndex::try_new(test_config(4)).expect("index");
    let res = index.insert_sync(ChunkSlot(u32::MAX), &[1.0, 0.0, 0.0, 0.0]);
    assert!(matches!(res, Err(VectorError::InvalidInput(_))), "{res:?}");
    assert!(index.inner.hot.nodes.read().is_empty());
    assert!(index.inner.hot.doc_to_node.read().is_empty());
}

/// `VEC-WP-62`: ACORN mit aktivem SQ8 traversiert quantisiert und bewertet exakt nach;
/// der gefilterte Recall liegt innerhalb von `f32 - 0,005`.
#[test]
fn filtered_sq8_recall_within_f32_minus_0005() {
    use crate::acorn::FilteredIndex;
    use crate::naive_reference::NaiveReferenceIndex;

    const DIM: usize = 64;
    const N: usize = 1_500;
    const CLUSTERS: usize = 20;
    const K: usize = 10;

    let mut state = 0xAC0_6201u64;
    let mut next = || -> f32 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 32) as u32) as f32 / (u32::MAX as f32) * 2.0 - 1.0
    };
    let normalize = |v: &mut Vec<f32>| {
        let n = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
        v.iter_mut().for_each(|x| *x /= n);
    };
    let centers: Vec<Vec<f32>> = (0..CLUSTERS)
        .map(|_| {
            let mut c: Vec<f32> = (0..DIM).map(|_| next()).collect();
            normalize(&mut c);
            c
        })
        .collect();
    let vectors: Vec<Vec<f32>> = (0..N)
        .map(|i| {
            let mut v: Vec<f32> = centers[i % CLUSTERS]
                .iter()
                .map(|c| c + next() * 0.15)
                .collect();
            normalize(&mut v);
            v
        })
        .collect();

    let mut naive = NaiveReferenceIndex::new(DistanceMetric::Cosine);
    let hnsw_f32 = HnswIndex::try_new(HnswConfig {
        dimension: DIM,
        distance_metric: DistanceMetric::Cosine,
        ef_search: 64,
        quantize: false,
        ..Default::default()
    })
    .expect("f32 hnsw");
    let hnsw_sq8 = HnswIndex::try_new(HnswConfig {
        dimension: DIM,
        distance_metric: DistanceMetric::Cosine,
        ef_search: 64,
        quantize: true,
        ..Default::default()
    })
    .expect("sq8 hnsw");

    let samples: Vec<&[f32]> = vectors.iter().map(Vec::as_slice).collect();
    hnsw_sq8.install_quantizer_for_test(&samples);
    for (i, v) in vectors.iter().enumerate() {
        let slot = ChunkSlot(i as u32);
        naive.insert(slot, v.clone());
        hnsw_f32.insert_sync(slot, v).expect("ins f32");
        hnsw_sq8.insert_sync(slot, v).expect("ins sq8");
    }
    assert!(hnsw_sq8.quantizer().is_some());

    let allowed: roaring::RoaringBitmap = (0..N as u32)
        .filter(|s| (s.wrapping_mul(2_654_435_761) >> 7) % 10 == 0)
        .collect();

    let mut found_f32 = 0usize;
    let mut found_sq8 = 0usize;
    let mut total = 0usize;
    for q in vectors.iter().step_by(37).take(40) {
        let a_ref = allowed.clone();
        let truth = naive
            .search_knn_acorn(q, K, &move |s| a_ref.contains(s.0), 1)
            .expect("ref");
        let a_f32 = allowed.clone();
        let hits_f32 = hnsw_f32
            .search_knn_acorn(q, K, &move |s| a_f32.contains(s.0), 2)
            .expect("acorn f32");
        let a_sq8 = allowed.clone();
        let hits_sq8 = hnsw_sq8
            .search_knn_acorn(q, K, &move |s| a_sq8.contains(s.0), 2)
            .expect("acorn sq8");
        total += truth.len();
        found_f32 += truth
            .iter()
            .filter(|(s, _)| hits_f32.iter().any(|(h, _)| h == s))
            .count();
        found_sq8 += truth
            .iter()
            .filter(|(s, _)| hits_sq8.iter().any(|(h, _)| h == s))
            .count();
    }
    let recall_f32 = found_f32 as f64 / total as f64;
    let recall_sq8 = found_sq8 as f64 / total as f64;
    assert!(
        recall_sq8 >= recall_f32 - 0.005,
        "sq8 recall {recall_sq8:.4} < f32 recall {recall_f32:.4} - 0.005"
    );
}

fn adaptive_index(n: u32) -> HnswIndex {
    let index = HnswIndex::try_new(test_config(4)).expect("index");
    for i in 0..n {
        let f = i as f32;
        index
            .insert_sync(
                ChunkSlot(i),
                &[
                    (f * 0.37).sin(),
                    (f * 0.11).cos(),
                    (f * 0.73).sin(),
                    f / 400.0,
                ],
            )
            .expect("insert");
    }
    index
}

#[test]
fn test_adaptive_search_matches_fixed_ef_top_k() {
    let index = adaptive_index(400);
    let q = [0.2_f32, 0.9, -0.3, 0.5];
    let policy = crate::hnsw::adaptive_ef::AdaptiveEfPolicy::default();
    let (hits, stats) = index
        .search_adaptive_with_stats(&q, 10, &policy, None)
        .expect("adaptiv");
    let fixed = index.search_for_test(&q, 10).expect("fest");
    assert_eq!(hits.len(), 10);
    let fixed_ids: Vec<_> = fixed.iter().map(|h| h.0).collect();
    let overlap = hits
        .iter()
        .filter(|h| fixed_ids.contains(&h.doc_id))
        .count();
    assert!(overlap >= 9, "Überlappung {overlap}/10 zu gering");
    assert!(stats.rounds >= 1);
    assert!(stats.final_ef >= policy.min_ef && stats.final_ef <= policy.max_ef);
    // Determinismus: gleicher Aufruf, gleiches Ergebnis.
    let (again, stats2) = index
        .search_adaptive_with_stats(&q, 10, &policy, None)
        .expect("adaptiv");
    assert_eq!(stats, stats2);
    assert_eq!(
        hits.iter().map(|h| h.doc_id).collect::<Vec<_>>(),
        again.iter().map(|h| h.doc_id).collect::<Vec<_>>()
    );
}

#[test]
fn test_adaptive_search_respects_filter() {
    let index = adaptive_index(200);
    let policy = crate::hnsw::adaptive_ef::AdaptiveEfPolicy::default();
    let even = |s: ChunkSlot| s.0 % 2 == 0;
    let hits = index
        .search_adaptive_filtered(&[0.2, 0.9, -0.3, 0.5], 5, &policy, Some(&even))
        .expect("adaptiv");
    assert!(!hits.is_empty());
    assert!(hits.iter().all(|h| h.doc_id.0 % 2 == 0));
}

#[test]
fn test_adaptive_search_rejects_invalid_policy() {
    let index = adaptive_index(10);
    let policy = crate::hnsw::adaptive_ef::AdaptiveEfPolicy {
        growth_factor: 1.0,
        ..Default::default()
    };
    let err = index
        .search_adaptive_with_stats(&[0.0; 4], 3, &policy, None)
        .err();
    assert!(matches!(err, Some(VectorError::InvalidInput(_))), "{err:?}");
}

/// F-08: Auf den oberen Ebenen fasst die Arena nur `m` Nachbarn. Eine volle Liste muss beim
/// Rückverweis neu ausgewählt werden; bloßes Anhängen verlöre den neuen Knoten still.
#[test]
fn upper_layer_backlink_survives_full_neighbor_list() {
    let m = 2;
    let index = HnswIndex::try_new(HnswConfig {
        dimension: 2,
        m,
        ef_construction: 16,
        distance_metric: DistanceMetric::Euclidean,
        ..HnswConfig::default()
    })
    .unwrap();
    // Zwei weit entfernte Nachbarn füllen die Liste des Ursprungs auf Ebene 1.
    let points = [[0.0f32, 0.0], [10.0, 0.0], [-10.0, 0.0], [0.0, 1.0]];
    for (i, p) in points.iter().enumerate() {
        let mut ctx = super::batch::BatchContext::new(&index.inner);
        let prepared = index
            .inner
            .compute_insert_with_layer_override(
                ChunkSlot(i as u32),
                p,
                0,
                &mut [],
                &mut ctx,
                Some(1),
            )
            .unwrap();
        index
            .inner
            .apply_prepared_batch_deterministic(vec![prepared], 1)
            .unwrap();
    }
    let adjacency = index.debug_adjacency_snapshot(m);
    assert!(
        adjacency[0][1].contains(&3),
        "nächster Nachbar fehlt auf Ebene 1: {:?}",
        adjacency[0][1]
    );
}
