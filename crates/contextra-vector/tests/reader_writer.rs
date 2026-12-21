//! `VectorReader`/`VectorWriter`: atomare Veröffentlichung (`VEC-WP-12`, `I-VEC-6`, T-18),
//! `covered` als Präfix und Tail-Grenze (`VEC-WP-13`, `D-70`).
// Integrationstest: unwrap und Casts erlaubt
#![allow(clippy::unwrap_used, clippy::cast_possible_truncation)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use contextra_vector::{
    ChunkSlot, DistanceMetric, InsertOutcome, PublishOutcome, SearchRequest, VectorConfig,
    VectorReader, VectorWriter,
};
use roaring::RoaringBitmap;

const DIM: usize = 8;

fn writer(flat_threshold: usize) -> VectorWriter {
    VectorWriter::new(VectorConfig {
        flat_threshold,
        ..VectorConfig::new(DistanceMetric::Cosine)
    })
}

fn build(writer: &mut VectorWriter, upto: u32) {
    let job = writer.build_job(upto).unwrap();
    let built = job.run(&std::sync::atomic::AtomicBool::new(false)).unwrap();
    assert_eq!(
        writer.publish_build(built).unwrap(),
        PublishOutcome::Published
    );
}

fn insert(writer: &mut VectorWriter, slot: u32) -> InsertOutcome {
    writer.insert(ChunkSlot(slot), &vector_for(slot)).unwrap()
}

fn vec_for(slot: u32, dim: usize) -> Vec<f32> {
    (0..dim)
        .map(|d| ((slot as f32) * 0.37 + d as f32 * 1.3).sin())
        .collect()
}

fn vector_for(slot: u32) -> Vec<f32> {
    vec_for(slot, DIM)
}

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn reader_and_writer_are_send_sync() {
    assert_send_sync::<VectorReader>();
    assert_send_sync::<VectorWriter>();
}

#[test]
fn search_takes_shared_ref() {
    let mut writer = writer(1_000);
    for slot in 0..32u32 {
        assert_eq!(insert(&mut writer, slot), InsertOutcome::Inserted);
    }
    writer.publish();
    let reader = Arc::new(writer.reader());
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let reader = Arc::clone(&reader);
            std::thread::spawn(move || {
                let mut allowed = RoaringBitmap::new();
                allowed.insert_range(0..32);
                let query = vector_for(7);
                let req = SearchRequest::new(&query, 1, &allowed);
                reader.search(&req).unwrap()
            })
        })
        .collect();
    for h in handles {
        assert_eq!(
            h.join().unwrap().first().map(|hit| hit.0),
            Some(ChunkSlot(7))
        );
    }
}

#[test]
fn unpublished_inserts_are_invisible_to_readers() {
    let mut writer = writer(1_000);
    assert_eq!(insert(&mut writer, 0), InsertOutcome::Inserted);
    writer.publish();
    let reader = writer.reader();
    assert_eq!(insert(&mut writer, 1), InsertOutcome::Inserted);

    let mut allowed = RoaringBitmap::new();
    allowed.insert_range(0..2);
    let query = vector_for(1);
    let req = SearchRequest::new(&query, 10, &allowed);
    assert_eq!(reader.search(&req).unwrap().len(), 1);
    writer.publish();
    assert_eq!(reader.search(&req).unwrap().len(), 2);
}

/// 8 Leser, 1 Schreiber: jeder Snapshot enthält genau einen veröffentlichten Präfix
/// `0..n·BATCH`, ohne verlorene und ohne doppelte Treffer – auch über die Grenze
/// zwischen HNSW-Präfix und Flat-Tail hinweg.
#[test]
fn readers_see_complete_published_prefix_under_concurrent_writes() {
    const BATCH: u32 = 16;
    const BATCHES: u32 = 12;
    const TOTAL: u32 = BATCH * BATCHES;

    let mut writer = writer(8);
    let reader = writer.reader();
    let done = Arc::new(AtomicBool::new(false));
    let mut allowed = RoaringBitmap::new();
    allowed.insert_range(0..TOTAL);
    let allowed = Arc::new(allowed);

    let readers: Vec<_> = (0..8)
        .map(|r| {
            let reader = reader.clone();
            let done = Arc::clone(&done);
            let allowed = Arc::clone(&allowed);
            std::thread::spawn(move || {
                let query = vector_for(r);
                let mut seen_max = 0usize;
                loop {
                    let finished = done.load(Ordering::Acquire);
                    let req = SearchRequest::new(&query, TOTAL as usize, &allowed);
                    let hits = reader.search(&req).unwrap();
                    let mut slots: Vec<u32> = hits.iter().map(|h| h.0 .0).collect();
                    slots.sort_unstable();
                    let n = slots.len();
                    assert_eq!(n % BATCH as usize, 0, "halber Batch sichtbar: {n}");
                    assert_eq!(
                        slots,
                        (0..n as u32).collect::<Vec<_>>(),
                        "Lücke oder Duplikat"
                    );
                    assert!(n >= seen_max, "Snapshot ging zurück");
                    seen_max = n;
                    if finished {
                        return seen_max;
                    }
                }
            })
        })
        .collect();

    for batch in 0..BATCHES {
        for slot in batch * BATCH..(batch + 1) * BATCH {
            assert_eq!(insert(&mut writer, slot), InsertOutcome::Inserted);
        }
        if batch % 3 == 2 {
            build(&mut writer, (batch + 1) * BATCH);
        }
        writer.publish();
    }
    done.store(true, Ordering::Release);
    for r in readers {
        assert_eq!(r.join().unwrap(), TOTAL as usize);
    }
}

#[test]
fn insert_returns_tail_full_at_limit() {
    let mut writer = VectorWriter::new(VectorConfig {
        flat_threshold: 4,
        tail_limit: 8,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    for slot in 0..8 {
        assert_eq!(insert(&mut writer, slot), InsertOutcome::Inserted);
    }
    assert_eq!(writer.stats().tail_len, 8);
    // Tail voll: nichts wird gespeichert, der Aufrufer muss zuerst bauen lassen (D-55).
    assert_eq!(insert(&mut writer, 8), InsertOutcome::TailFull);
    assert_eq!(writer.len(), 8);

    build(&mut writer, 8);
    assert_eq!(writer.stats().tail_len, 0);
    assert_eq!(insert(&mut writer, 8), InsertOutcome::Inserted);
    assert_eq!(writer.stats().tail_len, 1);
}

#[test]
fn tail_limit_does_not_apply_below_flat_threshold() {
    let mut writer = VectorWriter::new(VectorConfig {
        flat_threshold: 100,
        tail_limit: 4,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    for slot in 0..50 {
        assert_eq!(insert(&mut writer, slot), InsertOutcome::Inserted);
    }
}

#[test]
fn covered_is_prefix_semantics() {
    let mut writer = writer(1);
    // Lücke im Slot-Raum (5..10 ohne Vektor) ist erlaubt.
    for slot in (0..5).chain(10..13) {
        assert_eq!(insert(&mut writer, slot), InsertOutcome::Inserted);
    }
    build(&mut writer, 11);
    let stats = writer.stats();
    assert_eq!(stats.covered, 11, "Präfix endet hinter Slot 10");
    assert_eq!(stats.tail_len, 2);
    assert_eq!(writer.hnsw_covered(), 6);

    // Slots unterhalb von `covered` sind unveränderlich (kein Slot-Reuse, D-88).
    assert!(writer.insert(ChunkSlot(3), &vector_for(3)).is_err());
    assert!(writer.insert(ChunkSlot(7), &vector_for(7)).is_err());

    // Präfix über HNSW, Tail über Flat: beide Seiten finden ihren Slot.
    for slot in [2u32, 10, 12] {
        let mut allowed = RoaringBitmap::new();
        allowed.insert(slot);
        let query = vector_for(slot);
        let hits = writer
            .search(&SearchRequest::new(&query, 1, &allowed))
            .unwrap();
        assert_eq!(hits.first().map(|h| h.0), Some(ChunkSlot(slot)));
    }
}

/// `WP-24`: Ungültige Anfragen werden auf jedem Pfad gleich und typisiert abgelehnt, auch bei
/// leerem `allowed`.
#[test]
fn search_rejects_invalid_requests_on_every_path() {
    use contextra_vector::VectorError;
    let mut w = contextra_vector::VectorWriter::new(contextra_vector::VectorConfig::new(
        contextra_vector::DistanceMetric::Euclidean,
    ));
    let _ = w
        .insert(contextra_vector::ChunkSlot(0), &[1.0, 0.0])
        .unwrap();
    for allowed in [
        roaring::RoaringBitmap::new(),
        std::iter::once(0u32).collect(),
    ] {
        let search = |query: &[f32], k: usize| {
            w.search(&contextra_vector::SearchRequest::new(query, k, &allowed))
        };
        for (query, k) in [
            (&[1.0f32, 0.0][..], 0),
            (&[1.0, 0.0][..], usize::MAX),
            (&[f32::NAN, 0.0][..], 1),
            (&[0.0, f32::INFINITY][..], 1),
        ] {
            assert!(
                matches!(search(query, k), Err(VectorError::InvalidInput(_))),
                "k={k}, query={query:?}"
            );
        }
        assert!(matches!(
            search(&[1.0], 1),
            Err(VectorError::DimensionMismatch { .. })
        ));
    }
}

#[test]
fn recommended_ef_without_certificate_is_floor() {
    use contextra_vector::{
        recommended_ef, recommended_ef_with_cert, EfCertificate, RECALL_EF_FLOOR,
    };

    assert_eq!(recommended_ef(10), RECALL_EF_FLOOR);
    assert_eq!(recommended_ef_with_cert(10, None), RECALL_EF_FLOOR);
    assert_eq!(recommended_ef_with_cert(300, None), 1_200);

    let cert = EfCertificate {
        ef: 64,
        target_recall: 0.98,
        sample_count: 50,
        seed: 1,
        target_reached: true,
    };
    assert_eq!(recommended_ef_with_cert(10, Some(cert)), 64);
    assert_eq!(recommended_ef_with_cert(30, Some(cert)), 120);
}

#[test]
fn calibrate_ef_excludes_self_hit_and_falls_back_to_max_ef() {
    use std::sync::atomic::AtomicBool;

    let dim = 16;
    let mut writer = VectorWriter::new(VectorConfig {
        metric: DistanceMetric::Cosine,
        flat_threshold: 0,
        tail_limit: 10,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    let _ = writer.insert(ChunkSlot(0), &vec_for(0, dim)).unwrap();
    let job = writer.build_job(1).unwrap();
    let built = job.run(&AtomicBool::new(false)).unwrap();
    let _ = writer.publish_build(built).unwrap();

    // Mit nur einem Vektor darf der Selbsttreffer nicht in den Recall einfließen:
    // Wahrheitsmenge bleibt leer, Ziel wird nicht erreicht -> Rückfall auf ef = 800.
    let cert = writer.calibrate_ef(1, 7).unwrap();
    assert!(!cert.target_reached);
    assert_eq!(cert.ef, 800);
    assert_eq!(writer.reader().ef_certificate(), Some(cert));
}

#[test]
fn calibrate_ef_publishes_certificate_and_holds_recall() {
    use std::sync::atomic::AtomicBool;

    let dim = 32;
    let n = 400u32;
    let mut writer = VectorWriter::new(VectorConfig {
        metric: DistanceMetric::Cosine,
        flat_threshold: 50,
        tail_limit: 500,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    for s in 0..n {
        let _ = writer.insert(ChunkSlot(s), &vec_for(s, dim)).unwrap();
    }
    let job = writer.build_job(n).unwrap();
    let built = job.run(&AtomicBool::new(false)).unwrap();
    let _ = writer.publish_build(built).unwrap();

    assert!(writer.reader().ef_certificate().is_none());
    let cert = writer.calibrate_ef(50, 42).unwrap();
    assert!(cert.sample_count <= 50 && cert.sample_count > 0);
    assert!(cert.ef >= 32);
    assert_eq!(writer.reader().ef_certificate(), Some(cert));
}

#[test]
fn freeze_skips_g1_and_from_frozen_restores_without_rebuild() {
    let dim = 16;
    let mut writer = VectorWriter::new(VectorConfig {
        metric: DistanceMetric::Cosine,
        flat_threshold: 100,
        tail_limit: 50,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    for s in 0..30u32 {
        let _ = writer.insert(ChunkSlot(s), &vec_for(s, dim)).unwrap();
    }
    writer.retire(ChunkSlot(5)).unwrap();
    let mut skip = RoaringBitmap::new();
    skip.insert(10);
    skip.insert(20);

    let frozen = writer.freeze(&skip);
    assert_eq!(frozen.len(), 27);
    assert!(!frozen.present.contains(5));
    assert!(!frozen.present.contains(10));
    assert!(!frozen.present.contains(20));
    assert!(frozen.present.contains(0));

    let restored = VectorWriter::from_frozen(writer.config(), frozen.iter()).unwrap();
    assert_eq!(restored.len(), 27);
    assert_eq!(restored.hnsw_covered(), 0);
    let reader = restored.reader();
    let hits = reader
        .search(&SearchRequest::new(&vec_for(0, dim), 3, &frozen.present))
        .unwrap();
    assert_eq!(hits.first().map(|h| h.0), Some(ChunkSlot(0)));
}

/// B-26(3): Ohne eigene Vorgabe folgt die Flat-Schwelle aus einem Byte-Budget
/// (Vektoren × Dimension × 4), nicht aus einer Stückzahl: 30 720 000 B / 61 440 B = 500.
#[test]
#[allow(clippy::expect_used)]
fn standard_flat_schwelle_ist_ein_byte_budget() {
    let dim = 15_360;
    let mut w = VectorWriter::new(VectorConfig {
        tail_limit: 2,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    let vector = vec![1.0f32; dim];
    for slot in 0..500 {
        let outcome = w.insert(ChunkSlot(slot), &vector).expect("insert");
        assert_eq!(outcome, InsertOutcome::Inserted, "Slot {slot}");
    }
    let outcome = w.insert(ChunkSlot(500), &vector).expect("insert");
    assert_eq!(outcome, InsertOutcome::TailFull);
}
