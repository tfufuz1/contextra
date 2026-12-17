#![allow(clippy::unwrap_used, clippy::expect_used)]
//! B-353: Endliche, aber übergroße Werte dürfen weder in den Index noch in eine Distanz gelangen.
//! Ohne die Größenschranke laufen Normen und SQ8-Terme in `f32` über und liefern `NaN`-Treffer.

use std::sync::atomic::AtomicBool;

use contextra_vector::error::VectorError;
use contextra_vector::types::{ChunkSlot, DistanceMetric};
use contextra_vector::{
    FlatIndex, InsertOutcome, PublishOutcome, RoaringBitmap, SearchRequest, VectorConfig,
    VectorWriter,
};
use proptest::prelude::*;

const DIM: usize = 16;
const METRICS: [DistanceMetric; 3] = [
    DistanceMetric::Cosine,
    DistanceMetric::Euclidean,
    DistanceMetric::DotProduct,
];

fn writer_with(metric: DistanceMetric, graph: bool) -> VectorWriter {
    let mut w = VectorWriter::new(VectorConfig {
        metric,
        flat_threshold: if graph { 20 } else { 1_000 },
        tail_limit: 1_000,
        ..VectorConfig::new(metric)
    });
    for s in 0..120u32 {
        let v: Vec<f32> = (0..DIM).map(|d| ((s as usize + d) as f32).sin()).collect();
        let outcome = w.insert(ChunkSlot(s), &v).expect("Insert normaler Vektor");
        assert_eq!(outcome, InsertOutcome::Inserted);
    }
    if graph {
        let built = w
            .build_job(100)
            .expect("Build-Job")
            .run(&AtomicBool::new(false))
            .expect("Build");
        let outcome = w.publish_build(built).expect("Publish");
        assert!(matches!(outcome, PublishOutcome::Published));
    } else {
        w.publish();
    }
    w
}

#[test]
fn insert_rejects_overflowing_values() {
    for metric in METRICS {
        for big in [3e38f32, -3e38, 1e20] {
            let mut w = writer_with(metric, false);
            let mut v = vec![1.0f32; DIM];
            *v.get_mut(3).unwrap() = big;
            assert!(
                matches!(
                    w.insert(ChunkSlot(500), &v),
                    Err(VectorError::InvalidInput(_))
                ),
                "{metric:?} akzeptiert {big:e}"
            );
        }
    }
}

/// Ein abgelehnter erster Insert darf die Dimension des leeren Index nicht festlegen.
#[test]
fn rejected_first_insert_does_not_fix_dimension() {
    let mut w = VectorWriter::new(VectorConfig::new(DistanceMetric::Euclidean));
    assert!(w.insert(ChunkSlot(0), &[3e38f32; 3]).is_err());
    assert!(w.insert(ChunkSlot(0), &[f32::NAN; 3]).is_err());
    let outcome = w.insert(ChunkSlot(0), &[1.0f32; DIM]).expect("Insert");
    assert_eq!(outcome, InsertOutcome::Inserted);
}

#[test]
fn failed_overwrite_leaves_slot_unchanged() {
    for metric in METRICS {
        let mut idx = FlatIndex::new(DIM, metric).unwrap();
        let old = vec![0.5f32; DIM];
        idx.insert(ChunkSlot(0), &old).expect("Insert");
        let allowed: RoaringBitmap = [0u32].into_iter().collect();
        let before = idx.search(&old, 1, &allowed).expect("Suche");
        assert!(idx.insert(ChunkSlot(0), &[3e38f32; DIM]).is_err());
        assert_eq!(idx.search(&old, 1, &allowed).expect("Suche"), before);
    }
}

#[test]
fn query_rejects_overflowing_values_flat_and_graph() {
    let allowed: RoaringBitmap = (0..120u32).collect();
    for metric in METRICS {
        for graph in [false, true] {
            let w = writer_with(metric, graph);
            let q = vec![1e20f32; DIM];
            let res = w.reader().search(&SearchRequest::new(&q, 5, &allowed));
            assert!(
                matches!(res, Err(VectorError::InvalidInput(_))),
                "{metric:?} graph={graph}: {res:?}"
            );
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// Was die Grenze passiert, erzeugt in keinem Pfad eine nicht-endliche Distanz, auch nicht
    /// bei gemischten Vorzeichen und Größenordnungen knapp an der Schranke.
    #[test]
    fn prop_accepted_vectors_yield_finite_distances(
        dim in 1usize..=96,
        exp in -38i32..=38,
        seed in any::<u64>(),
    ) {
        let gen = |salt: u64| -> Vec<f32> {
            (0..dim as u64)
                .map(|i| {
                    let h = (seed ^ salt ^ i).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    let unit = (h >> 40) as f32 / (1u64 << 24) as f32;
                    let sign = if h & 1 == 0 { 1.0 } else { -1.0 };
                    sign * (0.1 + unit) * 10f32.powi(exp)
                })
                .collect()
        };
        let (a, b, q) = (gen(1), gen(2), gen(3));
        // Abgelehnte Vektoren (Größenschranke) scheiden über die öffentliche Insert-Prüfung aus.
        let probe = FlatIndex::new(dim, DistanceMetric::Euclidean).unwrap();
        let mut probe = probe;
        prop_assume!([&a, &b, &q]
            .iter()
            .all(|v| probe.insert(ChunkSlot(9), v).is_ok()));
        let allowed: RoaringBitmap = [0u32, 1].into_iter().collect();
        for metric in METRICS {
            let mut idx = FlatIndex::new(dim, metric).unwrap();
            idx.insert(ChunkSlot(0), &a).unwrap();
            idx.insert(ChunkSlot(1), &b).unwrap();
            let hits = idx.search(&q, 2, &allowed).unwrap();
            prop_assert_eq!(hits.len(), 2);
            for (_, d) in hits {
                prop_assert!(d.is_finite(), "{:?}: Distanz {}", metric, d);
            }
        }
    }
}

/// V2: Der Nullvektor hat unter Cosine keine Richtung. Insert und Anfrage werden abgelehnt,
/// statt still Distanz 1.0 zu liefern; Euclidean und DotProduct bleiben unberührt.
#[test]
fn cosine_lehnt_nullvektor_ab() {
    let zero = vec![0.0f32; DIM];
    let mut cos = FlatIndex::new(DIM, DistanceMetric::Cosine).unwrap();
    assert!(matches!(
        cos.insert(ChunkSlot(0), &zero),
        Err(VectorError::InvalidInput(_))
    ));
    cos.insert(ChunkSlot(1), &[1.0; DIM]).unwrap();
    assert!(matches!(
        cos.search(&zero, 1, &RoaringBitmap::from_iter([1u32])),
        Err(VectorError::InvalidInput(_))
    ));
    let mut w = writer_with(DistanceMetric::Cosine, false);
    assert!(matches!(
        w.insert(ChunkSlot(500), &zero),
        Err(VectorError::InvalidInput(_))
    ));
    for m in [DistanceMetric::Euclidean, DistanceMetric::DotProduct] {
        let mut f = FlatIndex::new(DIM, m).unwrap();
        f.insert(ChunkSlot(0), &zero).unwrap();
    }
}
