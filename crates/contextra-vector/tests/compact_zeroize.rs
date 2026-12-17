#![allow(clippy::unwrap_used, clippy::expect_used, clippy::cast_precision_loss)]
//! `VEC-WP-32`: Physisches Entfernen (`compact_into`), `Zeroize` und `VectorScanner` (`D-102`).

use contextra_vector::scan::{ScanMeasurement, VectorScanner};
use contextra_vector::types::{ChunkSlot, DistanceMetric};
use contextra_vector::{RoaringBitmap, SearchRequest, VectorConfig, VectorWriter};

fn marker_vector(dim: usize) -> Vec<f32> {
    (0..dim).map(|i| (i as f32 + 1.0) * 0.1337).collect()
}

fn filler_vector(slot: u32, dim: usize) -> Vec<f32> {
    (0..dim)
        .map(|i| ((slot as f32 * 0.37) + (i as f32 * 0.19)).sin())
        .collect()
}

#[test]
fn scanner_positive_control_hits() {
    let dim = 32;
    let marker = marker_vector(dim);
    let mut writer = VectorWriter::new(VectorConfig::new(DistanceMetric::Cosine));
    for s in 0..20u32 {
        let v = if s == 7 {
            marker.clone()
        } else {
            filler_vector(s, dim)
        };
        let _ = writer.insert(ChunkSlot(s), &v).unwrap();
    }

    let report = VectorScanner::scan_writer(&writer, &[marker.as_slice()]);
    assert_eq!(report.measurement, ScanMeasurement::Complete);
    assert!(report.hits >= 1, "Positivkontrolle im RAM muss treffen");

    let dir = tempfile::tempdir().unwrap();
    let path = writer.flush_segment(dir.path(), 1).unwrap();
    let file_report = VectorScanner::scan_file(&path, &[marker.as_slice()]).unwrap();
    assert_eq!(file_report.measurement, ScanMeasurement::Complete);
    assert!(
        file_report.hits >= 1,
        "Positivkontrolle auf Platte muss treffen"
    );
}

#[test]
fn compact_into_removes_all_copies() {
    let dim = 32;
    let marker = marker_vector(dim);
    let mut writer = VectorWriter::new(VectorConfig {
        metric: DistanceMetric::Cosine,
        flat_threshold: 20,
        tail_limit: 100,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    for s in 0..50u32 {
        let v = if s == 42 {
            marker.clone()
        } else {
            filler_vector(s, dim)
        };
        let _ = writer.insert(ChunkSlot(s), &v).unwrap();
    }
    let job = writer.build_job(50).unwrap();
    let built = job.run(&std::sync::atomic::AtomicBool::new(false)).unwrap();
    let _ = writer.publish_build(built).unwrap();

    // Slot 42 wird entfernt; alle anderen dicht neu nummeriert.
    let mut keep = RoaringBitmap::new();
    let mut old_to_new = vec![u32::MAX; 50];
    let mut next_new = 0u32;
    for s in 0..50u32 {
        if s != 42 {
            keep.insert(s);
            *old_to_new.get_mut(s as usize).unwrap() = next_new;
            next_new += 1;
        }
    }

    let compacted = writer.compact_into(&old_to_new, &keep).unwrap();
    drop(writer);

    assert_eq!(compacted.len(), 49);
    let report = VectorScanner::scan_writer(&compacted, &[marker.as_slice()]);
    assert_eq!(report.measurement, ScanMeasurement::Complete);
    assert_eq!(
        report.hits, 0,
        "Marker-Vektor darf nach compact_into nicht mehr existieren"
    );

    let reader = compacted.reader();
    let all: RoaringBitmap = (0..49u32).collect();
    let hits = reader
        .search(&SearchRequest::new(&marker, 5, &all))
        .unwrap();
    assert_eq!(hits.len(), 5);
    assert!(hits.iter().all(|(_, d)| *d > 1e-4));
}

/// B-369: `TailFull` des frischen Schreibers darf keinen behaltenen Vektor verschlucken.
#[test]
fn compact_into_keeps_all_vectors_beyond_tail_limit() {
    let dim = 8;
    let config = VectorConfig {
        flat_threshold: 100,
        tail_limit: 50,
        ..VectorConfig::new(DistanceMetric::Euclidean)
    };
    let mut writer = VectorWriter::new(config);
    let mut next = 0u32;
    while next < 400 {
        match writer
            .insert(ChunkSlot(next), &filler_vector(next, dim))
            .unwrap()
        {
            contextra_vector::InsertOutcome::Inserted => next += 1,
            contextra_vector::InsertOutcome::TailFull => {
                let job = writer.build_job(next).unwrap();
                let built = job.run(&std::sync::atomic::AtomicBool::new(false)).unwrap();
                let _ = writer.publish_build(built).unwrap();
            }
        }
    }
    let mut keep = RoaringBitmap::new();
    keep.insert_range(0..400);
    let old_to_new: Vec<u32> = (0..400).collect();
    let compacted = writer.compact_into(&old_to_new, &keep).unwrap();
    assert_eq!(compacted.len(), 400);
    for s in 0..400u32 {
        assert_eq!(
            compacted.raw_vector(ChunkSlot(s)),
            Some(filler_vector(s, dim).as_slice()),
            "Slot {s}"
        );
    }
    assert_eq!(compacted.config().tail_limit, 50);
}

/// B-369: zwei Quell-Slots auf denselben Ziel-Slot wären stiller Datenverlust.
#[test]
fn compact_into_rejects_non_injective_mapping() {
    let mut writer = VectorWriter::new(VectorConfig::new(DistanceMetric::Euclidean));
    for s in 0..3u32 {
        let _ = writer.insert(ChunkSlot(s), &filler_vector(s, 8)).unwrap();
    }
    let mut keep = RoaringBitmap::new();
    keep.insert_range(0..3);
    assert!(writer.compact_into(&[0, 1, 1], &keep).is_err());
}
