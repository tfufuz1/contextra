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
