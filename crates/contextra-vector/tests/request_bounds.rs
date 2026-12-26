//! `B-376`, `B-379`: Beliebig große Anfragewerte und abgelehnte Einfügungen.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_precision_loss
)]

use contextra_vector::flat::{FlatIndex, RescoreReader, MAX_SLOT_GAP};
use contextra_vector::types::{ChunkSlot, DistanceMetric};
use contextra_vector::{
    InsertOutcome, RoaringBitmap, SearchRequest, VectorConfig, VectorError, VectorIndex,
    VectorResult, VectorWriter,
};

const DIM: usize = 8;
const N: u32 = 64;

fn vector(seed: u32) -> Vec<f32> {
    (0..u32::try_from(DIM).unwrap())
        .map(|d| ((seed * 31 + d * 17) as f32 * 0.13).sin() + 0.01)
        .collect()
}

struct Exact;

impl RescoreReader for Exact {
    fn read_vectors_batch(
        &self,
        slots: &[ChunkSlot],
        out: &mut Vec<Option<Vec<f32>>>,
    ) -> VectorResult<()> {
        out.clear();
        out.extend(slots.iter().map(|s| Some(vector(s.0))));
        Ok(())
    }
}

#[test]
fn flat_suche_mit_riesigem_k_liefert_alle_treffer() {
    let mut flat = FlatIndex::new(DIM, DistanceMetric::Cosine).unwrap();
    for slot in 0..N {
        flat.insert(ChunkSlot(slot), &vector(slot)).unwrap();
    }
    let all: RoaringBitmap = (0..N).collect();
    let hits = flat.search(&vector(3), usize::MAX, &all).unwrap();
    assert_eq!(hits.len(), N as usize);
    assert_eq!(hits, flat.search(&vector(3), N as usize, &all).unwrap());
}

#[test]
fn riesiges_ef_und_end_k_liefern_dieselben_treffer_wie_passende_werte() {
    for store_raw in [true, false] {
        let mut writer = VectorWriter::new(VectorConfig {
            store_raw,
            flat_threshold: 4,
            tail_limit: usize::MAX,
            ..VectorConfig::new(DistanceMetric::Cosine)
        });
        for slot in 0..N {
            assert_eq!(
                writer.insert(ChunkSlot(slot), &vector(slot)).unwrap(),
                InsertOutcome::Inserted
            );
        }
        let job = writer.build_job(N).unwrap();
        let built = job.run(&std::sync::atomic::AtomicBool::new(false)).unwrap();
        let _published = writer.publish_build(built).unwrap();
        let all: RoaringBitmap = (0..N).collect();
        let query = vector(1000);
        let search = |ef: usize, end_k: usize| {
            let mut req = SearchRequest::new(&query, 10, &all).with_ef(ef);
            req.end_k = Some(end_k);
            req.rescore = Some(&Exact);
            writer.search(&req).unwrap()
        };
        assert_eq!(
            search(usize::MAX, usize::MAX),
            search(N as usize, N as usize),
            "store_raw={store_raw}"
        );
    }
}

#[test]
fn abgelehnter_erster_insert_legt_die_dimension_nicht_fest() {
    let mut writer = VectorWriter::new(VectorConfig::new(DistanceMetric::Cosine));
    let far = ChunkSlot(MAX_SLOT_GAP + 1);
    assert!(matches!(
        writer.insert(far, &vector(1)),
        Err(VectorError::InvalidInput(_))
    ));
    assert_eq!(
        writer.insert(ChunkSlot(0), &[1.0, 2.0]).unwrap(),
        InsertOutcome::Inserted
    );
}

#[test]
fn voller_tail_meldet_falsche_dimension_als_fehler() {
    let mut writer = VectorWriter::new(VectorConfig {
        flat_threshold: 1,
        tail_limit: 1,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    assert_eq!(
        writer.insert(ChunkSlot(0), &vector(0)).unwrap(),
        InsertOutcome::Inserted
    );
    assert!(matches!(
        writer.insert(ChunkSlot(1), &[1.0, 2.0]),
        Err(VectorError::DimensionMismatch { .. })
    ));
}

/// Beide Umschlüsselungswege lehnen denselben Ziel-Abstand ab.
#[test]
fn umschluesseln_prueft_den_slot_abstand_in_beiden_betriebsarten() {
    for store_raw in [true, false] {
        let mut writer = VectorWriter::new(VectorConfig {
            store_raw,
            ..VectorConfig::new(DistanceMetric::Cosine)
        });
        assert_eq!(
            writer.insert(ChunkSlot(0), &vector(0)).unwrap(),
            InsertOutcome::Inserted
        );
        let keep: RoaringBitmap = std::iter::once(0).collect();
        assert!(
            matches!(
                writer.compact_into(&[MAX_SLOT_GAP + 1], &keep),
                Err(VectorError::InvalidInput(_))
            ),
            "store_raw={store_raw}"
        );
    }
}

#[test]
fn fassade_mit_riesigem_k_wird_abgelehnt() {
    let index = VectorIndex::new(DistanceMetric::Cosine, 0);
    let all: RoaringBitmap = (0..N).collect();
    assert!(matches!(
        index.search(&SearchRequest::new(&vector(1), usize::MAX, &all)),
        Err(VectorError::InvalidInput(_))
    ));
}
