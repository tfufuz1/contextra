//! `DR2-05` (`B-360`): SQ8-only-Betrieb mit und ohne [`RescoreReader`] über die öffentliche API.
// Integrationstest: expect/Indexierung/Casts erlaubt
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss
)]

use std::sync::atomic::{AtomicUsize, Ordering};

use contextra_vector::{
    ChunkSlot, DistanceMetric, InsertOutcome, RescoreReader, RoaringBitmap, SearchRequest,
    VectorConfig, VectorError, VectorResult, VectorWriter,
};

const DIM: usize = 16;
const COUNT: u32 = 200;

fn vector(i: u32) -> Vec<f32> {
    (0..DIM)
        .map(|j| (i as f32 * 0.37 + j as f32 * 0.11).sin() + 0.05)
        .collect()
}

fn writer(metric: DistanceMetric, store_raw: bool) -> VectorWriter {
    let mut w = VectorWriter::new(VectorConfig {
        store_raw,
        // Die hohe Schwelle hält den `f32`-Schreiber auf dem exakten Flat-Pfad.
        flat_threshold: if store_raw { usize::MAX } else { 4 },
        tail_limit: usize::MAX,
        ..VectorConfig::new(metric)
    });
    for i in 0..COUNT {
        let outcome = w.insert(ChunkSlot(i), &vector(i)).unwrap();
        assert_eq!(outcome, InsertOutcome::Inserted, "Slot {i}");
    }
    w.publish();
    w
}

/// Liefert `sign · vector(slot)` und zählt Lesezugriffe.
struct Reader {
    sign: f32,
    missing: Option<u32>,
    batches: AtomicUsize,
    slots: AtomicUsize,
}

impl Reader {
    fn new(sign: f32) -> Self {
        Self {
            sign,
            missing: None,
            batches: AtomicUsize::new(0),
            slots: AtomicUsize::new(0),
        }
    }
}

impl RescoreReader for Reader {
    fn read_vectors_batch(
        &self,
        slots: &[ChunkSlot],
        out: &mut Vec<Option<Vec<f32>>>,
    ) -> VectorResult<()> {
        self.batches.fetch_add(1, Ordering::Relaxed);
        self.slots.fetch_add(slots.len(), Ordering::Relaxed);
        out.clear();
        out.extend(slots.iter().map(|s| {
            (self.missing != Some(s.0)).then(|| vector(s.0).iter().map(|x| x * self.sign).collect())
        }));
        Ok(())
    }
}

struct Failing;

impl RescoreReader for Failing {
    fn read_vectors_batch(
        &self,
        _: &[ChunkSlot],
        _: &mut Vec<Option<Vec<f32>>>,
    ) -> VectorResult<()> {
        Err(VectorError::Io("Sektor unlesbar".into()))
    }
}

fn all() -> RoaringBitmap {
    (0..COUNT).collect()
}

fn slots(hits: &[(ChunkSlot, f32)]) -> Vec<u32> {
    hits.iter().map(|(s, _)| s.0).collect()
}

#[test]
fn without_reader_the_sq8_ranks_are_returned_in_metric_scale() {
    for metric in [
        DistanceMetric::Cosine,
        DistanceMetric::Euclidean,
        DistanceMetric::DotProduct,
    ] {
        let w = writer(metric, false);
        let (query, allowed) = (vector(3), all());
        let request = SearchRequest::new(&query, 10, &allowed);
        let approx = w.search(&request).unwrap();
        let exact = writer(metric, true).search(&request).unwrap();
        assert_eq!(approx.len(), 10, "{metric:?}");
        assert_eq!(approx[0].0, exact[0].0, "{metric:?}");
        // Euklid wird grob quadriert gerechnet, gemeldet wird die Metrik selbst.
        assert!(
            (approx[5].1 - exact[5].1).abs() < 0.05,
            "{metric:?}: {} gegen {}",
            approx[5].1,
            exact[5].1
        );
    }
}

#[test]
fn an_inverting_reader_turns_the_ranking() {
    let w = writer(DistanceMetric::Cosine, false);
    let (query, allowed) = (vector(3), all());
    let reader = Reader::new(-1.0);
    let mut request = SearchRequest::new(&query, 10, &allowed);
    let plain = w.search(&request).unwrap();
    request.rescore = Some(&reader);
    let turned = w.search(&request).unwrap();
    assert_eq!(plain[0].0, ChunkSlot(3));
    assert!(!slots(&turned).contains(&3), "{turned:?}");
    assert!(turned.windows(2).all(|p| p[0].1 <= p[1].1));
    assert!(turned.iter().all(|(_, d)| *d > 1.0), "{turned:?}");
}

#[test]
fn rescore_count_follows_the_final_k_in_one_batch() {
    let w = writer(DistanceMetric::Cosine, false);
    let (query, allowed) = (vector(3), all());
    let reader = Reader::new(1.0);
    let mut request = SearchRequest::new(&query, 10, &allowed);
    request.rescore = Some(&reader);
    assert_eq!(w.search(&request).unwrap().len(), 10);
    assert_eq!(reader.slots.load(Ordering::Relaxed), 32);
    assert_eq!(reader.batches.load(Ordering::Relaxed), 1);

    // Kandidatenzahl 50 für eine Fusion, gebraucht werden am Ende 10.
    let reader = Reader::new(1.0);
    let mut request = SearchRequest::new(&query, 50, &allowed);
    request.rescore = Some(&reader);
    request.end_k = Some(10);
    let hits = w.search(&request).unwrap();
    assert_eq!(hits.len(), 50);
    assert!(hits.windows(2).all(|p| p[0].1 <= p[1].1));
    assert_eq!(reader.slots.load(Ordering::Relaxed), 32);

    let reader = Reader::new(1.0);
    let mut request = SearchRequest::new(&query, 10, &allowed);
    request.rescore = Some(&reader);
    request.rescore_factor = 0;
    w.search(&request).unwrap();
    assert_eq!(reader.batches.load(Ordering::Relaxed), 0);
}

#[test]
fn a_vector_the_reader_does_not_know_stays_in_the_result() {
    let w = writer(DistanceMetric::Cosine, false);
    let (query, allowed) = (vector(3), all());
    let mut reader = Reader::new(1.0);
    reader.missing = Some(3);
    let mut request = SearchRequest::new(&query, 10, &allowed);
    request.rescore = Some(&reader);
    let hits = w.search(&request).unwrap();
    assert_eq!(hits.len(), 10);
    assert!(slots(&hits).contains(&3), "{hits:?}");
}

#[test]
fn a_reader_error_reaches_the_caller() {
    let w = writer(DistanceMetric::Cosine, false);
    let (query, allowed) = (vector(3), all());
    let mut request = SearchRequest::new(&query, 10, &allowed);
    request.rescore = Some(&Failing);
    let err = w.reader().search(&request).unwrap_err();
    assert!(
        matches!(&err, VectorError::Io(m) if m == "Sektor unlesbar"),
        "{err:?}"
    );
}

/// Ohne `f32` bremst der volle Tail wie mit: der Aufbau kann ihn jetzt leeren.
#[test]
fn sq8_only_meldet_rueckstau() {
    let mut w = VectorWriter::new(VectorConfig {
        store_raw: false,
        flat_threshold: 4,
        tail_limit: 8,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    let outcomes: Vec<_> = (0..9)
        .map(|i| w.insert(ChunkSlot(i), &vector(i)).unwrap())
        .collect();
    assert_eq!(outcomes.last(), Some(&InsertOutcome::TailFull));
    assert!(w.plan_build().is_some());
}

/// Ohne `f32` darf kein Pfad still leer laufen.
#[test]
fn sq8_only_writer_keeps_every_vector_or_says_no() {
    let mut w = writer(DistanceMetric::Cosine, false);
    assert!(w.build_job(COUNT).is_some());
    assert!(w.raw_vector(ChunkSlot(0)).is_none());

    // Überschreiben zählt nicht doppelt.
    assert_eq!(
        w.insert(ChunkSlot(5), &vector(5)).unwrap(),
        InsertOutcome::Inserted
    );
    assert_eq!((w.len(), w.stats().tail_len), (200, 200));

    w.retire(ChunkSlot(1)).unwrap();
    let keep = all();
    let old_to_new: Vec<u32> = (0..COUNT).collect();
    let compacted = w.compact_into(&old_to_new, &keep).unwrap();
    assert_eq!(compacted.len(), 199);
    let query = vector(3);
    let mut visible = all();
    visible.remove(1);
    let request = SearchRequest::new(&query, 10, &visible);
    assert_eq!(
        compacted.search(&request).unwrap(),
        w.search(&request).unwrap()
    );
}

/// Zahl der Vektoren je Recall-Lauf und Dimension.
const RECALL_N: u32 = 3_000;
const RECALL_DIM: usize = 48;

/// Deterministische, gehäufte Daten (fester Seed über die Indizes).
fn recall_vector(i: u32) -> Vec<f32> {
    let mut x = u64::from(i).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5151;
    let cluster = i % 40;
    (0..RECALL_DIM)
        .map(|j| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let noise = (x % 10_000) as f32 / 10_000.0 - 0.5;
            (cluster as f32 * 1.7 + j as f32 * 0.9).sin() + 1.2 * noise
        })
        .collect()
}

struct Originals;

impl RescoreReader for Originals {
    fn read_vectors_batch(
        &self,
        slots: &[ChunkSlot],
        out: &mut Vec<Option<Vec<f32>>>,
    ) -> VectorResult<()> {
        out.clear();
        out.extend(slots.iter().map(|s| Some(recall_vector(s.0))));
        Ok(())
    }
}

/// Recall@10 des HNSW-Graphen nach Nachbewertung mit Vollpräzision; bei `every > 1` ist etwa
/// jeder `every`-te Slot zugelassen.
fn graph_recall(metric: DistanceMetric, store_raw: bool, every: u32) -> f64 {
    let mut w = VectorWriter::new(VectorConfig {
        store_raw,
        flat_threshold: 100,
        tail_limit: usize::MAX,
        ..VectorConfig::new(metric)
    });
    let mut exact = VectorWriter::new(VectorConfig {
        flat_threshold: usize::MAX,
        tail_limit: usize::MAX,
        ..VectorConfig::new(metric)
    });
    for i in 0..RECALL_N {
        let v = recall_vector(i);
        assert_eq!(w.insert(ChunkSlot(i), &v).unwrap(), InsertOutcome::Inserted);
        assert_eq!(
            exact.insert(ChunkSlot(i), &v).unwrap(),
            InsertOutcome::Inserted
        );
    }
    let job = w.build_job(RECALL_N).expect("Aufbau");
    let graph = job.run(&std::sync::atomic::AtomicBool::new(false)).unwrap();
    let _ = w.publish_build(graph).unwrap();
    assert_eq!(w.stats().covered, RECALL_N);
    // Gestreut, damit der Filter nicht mit den Häufungen (`i % 40`) zusammenfällt.
    let allowed: RoaringBitmap = (0..RECALL_N)
        .filter(|s| (s.wrapping_mul(2_654_435_761) >> 7) % every == 0)
        .collect();
    let (mut found, mut total) = (0usize, 0usize);
    for q in 0..100u32 {
        let query = recall_vector(1_000_000 + q);
        let mut request = SearchRequest::new(&query, 10, &allowed);
        let truth = slots(&exact.search(&request).unwrap());
        request.rescore = Some(&Originals);
        let hits = slots(&w.search(&request).unwrap());
        total += truth.len();
        found += truth.iter().filter(|s| hits.contains(s)).count();
    }
    assert_eq!(w.stats().acorn_fallback_total, 0, "Graph nicht benutzt");
    found as f64 / total as f64
}

#[test]
fn der_sq8_graph_verliert_hoechstens_ein_hundertstel_recall() {
    for metric in [DistanceMetric::Cosine, DistanceMetric::Euclidean] {
        for every in [1, 4] {
            let raw = graph_recall(metric, true, every);
            let sq8 = graph_recall(metric, false, every);
            println!("Recall@10 {metric:?} /{every}: f32 {raw:.4}, sq8 {sq8:.4}");
            assert!(
                sq8 >= raw - 0.01,
                "{metric:?} /{every}: f32 {raw}, sq8 {sq8}"
            );
        }
    }
}
