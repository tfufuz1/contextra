//! `VectorReader`/`VectorWriter` mit atomarer Veröffentlichung (`VEC-WP-12`, `I-VEC-6`, T-18).
// Integrationstest: unwrap und Casts erlaubt
#![allow(clippy::unwrap_used, clippy::cast_possible_truncation)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use contextra_vector::{ChunkSlot, DistanceMetric, SearchRequest, VectorReader, VectorWriter};
use roaring::RoaringBitmap;

const DIM: usize = 8;

fn vector_for(slot: u32) -> Vec<f32> {
    (0..DIM)
        .map(|d| ((slot as f32) * 0.37 + d as f32 * 1.3).sin())
        .collect()
}

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn reader_and_writer_are_send_sync() {
    assert_send_sync::<VectorReader>();
    assert_send_sync::<VectorWriter>();
}

#[test]
fn search_takes_shared_ref() {
    let mut writer = VectorWriter::new(DistanceMetric::Cosine, 1_000);
    for slot in 0..32u32 {
        writer.insert(ChunkSlot(slot), &vector_for(slot)).unwrap();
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
    let mut writer = VectorWriter::new(DistanceMetric::Cosine, 1_000);
    writer.insert(ChunkSlot(0), &vector_for(0)).unwrap();
    writer.publish();
    let reader = writer.reader();
    writer.insert(ChunkSlot(1), &vector_for(1)).unwrap();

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

    let mut writer = VectorWriter::new(DistanceMetric::Cosine, 8);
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
            writer.insert(ChunkSlot(slot), &vector_for(slot)).unwrap();
        }
        if batch % 3 == 2 {
            writer
                .build_hnsw_prefix(((batch + 1) * BATCH) as usize)
                .unwrap();
        }
        writer.publish();
    }
    done.store(true, Ordering::Release);
    for r in readers {
        assert_eq!(r.join().unwrap(), TOTAL as usize);
    }
}
