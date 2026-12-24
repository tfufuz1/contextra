#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use super::*;
use crate::error::VectorError;
use crate::hnsw::config::HnswConfigBuilder;
use crate::types::ChunkSlot;
use crate::types::DistanceMetric;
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
        .build()
        .expect("valid builder config");

    assert_eq!(config.dimension, 128);
    assert_eq!(config.max_elements, 1000);
    assert_eq!(config.m, 32);
    assert_eq!(config.ef_construction, 128);
    assert_eq!(config.ef_search, 64);
    assert_eq!(config.distance_metric, DistanceMetric::Cosine);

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

/// N9-VECTOR-2: Umnummerieren darf nicht unter eine laufende Suche greifen.
#[test]
fn test_remap_cannot_renumber_slots_during_search() {
    let index = std::sync::Arc::new(HnswIndex::try_new(test_config(4)).expect("index"));
    for i in 0..64u64 {
        let v = [i as f32, 1.0, 0.0, 0.0];
        index.insert_sync(ChunkSlot(i as u32), &v).expect("insert");
    }
    let old_to_new: Vec<u32> = (100..164).collect();

    let (done_tx, done_rx) = std::sync::mpsc::channel();
    let (handle_tx, handle_rx) = std::sync::mpsc::channel();
    let remapping = std::sync::Arc::clone(&index);
    *index.inner.hot.before_traversal_hook.lock() = Some(Box::new(move || {
        let handle = std::thread::spawn(move || {
            let result = remapping.remap_slots(&old_to_new);
            let _ = done_tx.send(());
            result
        });
        // Endet vorzeitig, falls das Umnummerieren nicht auf die Suche wartet.
        let waited = done_rx.recv_timeout(std::time::Duration::from_millis(500));
        let _ = handle_tx.send((handle, waited.is_err()));
    }));

    let hits = index.search_for_test(&[60.0, 1.0, 0.0, 0.0], 3);
    let (handle, waited) = handle_rx.recv().expect("hook ran");
    handle.join().expect("remap thread").expect("remap");

    assert!(waited, "remap überholte die Suche");
    let hits = hits.expect("search overlapping a remap");
    assert_eq!(hits.len(), 3);
    assert_eq!(hits[0].0, ChunkSlot(60u32), "alte Nummerierung");
    let after = index
        .search_for_test(&[60.0, 1.0, 0.0, 0.0], 3)
        .expect("search");
    assert_eq!(after[0].0, ChunkSlot(160u32), "neue Nummerierung");
}

/// `B-374`: Entfernte Knoten bleiben Wegpunkte (auch Einstiegspunkt) und behalten ihre
/// Dimension, aber keine Werte, und erscheinen nie als Treffer.
#[test]
fn test_search_after_remap_with_removed_slots_skips_them() {
    let index = HnswIndex::try_new(test_config(4)).expect("index");
    for i in 0..64u32 {
        let v = [i as f32, 1.0, 0.0, 0.0];
        index.insert_sync(ChunkSlot(i), &v).expect("insert");
    }
    // Jeder zweite Slot und auf jeden Fall der Einstiegspunkt fallen weg.
    let entry = index.inner.hot.get_entry_point().expect("entry point");
    let entry_slot = index.inner.hot.nodes.read()[entry].doc_id.0;
    let removed = |i: u32| i % 2 == 0 || i == entry_slot;
    let old_to_new: Vec<u32> = (0..64u32)
        .map(|i| if removed(i) { u32::MAX } else { 100 + i })
        .collect();
    index.remap_slots(&old_to_new).expect("remap");

    for node in index.inner.hot.nodes.read().iter() {
        if node.doc_id.0 == u32::MAX {
            assert!(
                matches!(&node.vector, super::types::VectorData::F32(v)
                    if v.len() == 4 && v.iter().all(|&x| x == 0.0)),
                "entfernter Knoten: Länge verloren oder Werte erhalten"
            );
        }
    }
    // Die Anfrage liegt auf dem Vektor des entfernten Einstiegspunkts.
    let hits = index
        .search_for_test(&[entry_slot as f32, 1.0, 0.0, 0.0], 3)
        .expect("search");
    assert_eq!(hits.len(), 3);
    assert!(
        hits.iter().all(|h| !removed(h.0 .0 - 100)),
        "entfernter Slot in Treffern: {hits:?}"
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

fn lock_test_index() -> Arc<HnswIndex> {
    let index = HnswIndex::try_new(test_config(4)).expect("index");
    for i in 0..32u64 {
        index
            .insert_sync(ChunkSlot(i as u32), &[i as f32, 1.0, 0.0, 0.0])
            .expect("insert");
    }
    Arc::new(index)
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
fn test_adaptive_search_does_not_relock_nodes_while_writer_waits() {
    let index = lock_test_index();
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
    let index = lock_test_index();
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
    let index = lock_test_index();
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
