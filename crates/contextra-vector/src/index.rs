//! Einheitlicher Vektorindex: `FlatIndex` bis `flat_threshold`, darüber
//! `HNSW([0, covered)) ∪ Flat(tail)` (SPEC §8.3, `D-70`, `A-03`, `A-04`).
//!
//! Sichtbarkeit und Snapshots liegen nicht in diesem Crate, sondern kommen
//! ausschließlich als `&RoaringBitmap` (`allowed`) aus `QueryScope` (`I-VEC-1`).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use crate::types::LOCAL_MAX_SEARCH_K;
use roaring::RoaringBitmap;

use crate::build_pool::{BuildExecutor, BuildTask, ScopedThreads};
use crate::distance::validate_and_norm_sq_checked;
use crate::error::{Result, VectorError};
use crate::flat::{FlatIndex, Rescore, RescoreReader, DEFAULT_RESCORE_FACTOR};
use crate::hnsw::types::DEFAULT_LAYER_SEED;
use crate::hnsw::{HnswIndex, HNSW_REBUILD_DELETION_RATIO};
use crate::publish::PublishCell;
use crate::segmented_hnsw::{
    plan_adjacent_merge, ImmutableHnswSegment, SEGMENT_TOMBSTONE_REBUILD_RATIO,
};
use crate::types::{layer_rng, ChunkSlot, DistanceMetric};

/// Standard-Byte-Budget des reinen Flat-Scans (Vektoren × Dimension × 4 Byte `f32`, B-26).
///
/// Die Kosten des Flat-Scans wachsen mit den gelesenen Bytes, nicht mit der Stückzahl. Der Wert
/// entspricht der bisherigen Grenze von 20 000 Vektoren bei 384 Dimensionen; die Messung `E-V1`
/// auf R1 steht aus.
pub const DEFAULT_FLAT_BUDGET_BYTES: usize = 30_720_000;

/// Abgeleitete Stückzahl des Budgets bei 384 Dimensionen.
pub const DEFAULT_FLAT_THRESHOLD: usize = DEFAULT_FLAT_BUDGET_BYTES / (384 * F32_BYTES);

/// Wert von [`VectorConfig::flat_threshold`], der die Grenze aus [`DEFAULT_FLAT_BUDGET_BYTES`]
/// und der Dimension ableitet. `usize::MAX` bleibt „immer Flat“.
pub const FLAT_THRESHOLD_BY_BUDGET: usize = usize::MAX - 1;

const F32_BYTES: usize = std::mem::size_of::<f32>();

/// Wirksame Grenze in Vektoren für die Dimension `dim`.
fn resolve_flat_threshold(configured: usize, dim: usize) -> usize {
    if configured != FLAT_THRESHOLD_BY_BUDGET {
        return configured;
    }
    DEFAULT_FLAT_BUDGET_BYTES / dim.max(1).saturating_mul(F32_BYTES)
}

/// Standardgrenze für den Flat-Tail oberhalb von `flat_threshold` (`D-70`, `E-5`).
pub const DEFAULT_TAIL_LIMIT: usize = 8_192;

/// Konfiguration je Collection; die Engine setzt sie (`PLAN` §10, `E-5`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VectorConfig {
    /// Distanzmetrik.
    pub metric: DistanceMetric,
    /// Bis zu dieser Anzahl Vektoren sucht der Index nur exakt (Flat-Scan).
    /// [`FLAT_THRESHOLD_BY_BUDGET`] (Standard) leitet die Anzahl aus der Dimension ab.
    pub flat_threshold: usize,
    /// Größte Tail-Länge oberhalb von `flat_threshold`; darüber liefert `insert`
    /// [`InsertOutcome::TailFull`] (Rückstau, `D-55`).
    pub tail_limit: usize,
    /// Seed für die Ebenenwahl im [`BuildJob`]; gleiche Eingabe + Seed ⇒ gleicher Graph.
    pub build_seed: u64,
    /// `true` (Standard): `f32`-Rohvektoren bleiben im RAM.
    ///
    /// `false` (SQ8-only, `B-360`): nur SQ8-Codes. Dann gilt bis `DR2-06`/`DR2-07`: kein
    /// HNSW-Graph und damit kein `tail_limit`, [`VectorWriter::raw_vector`] und
    /// [`VectorWriter::freeze`] liefern nichts, [`VectorWriter::flush_segment`] ist ein Fehler.
    /// Vollpräzision kommt je Anfrage über [`SearchRequest::rescore`].
    pub store_raw: bool,
}

impl VectorConfig {
    /// Konfiguration mit Byte-Budget ([`DEFAULT_FLAT_BUDGET_BYTES`]) und [`DEFAULT_TAIL_LIMIT`].
    pub fn new(metric: DistanceMetric) -> Self {
        Self {
            metric,
            flat_threshold: FLAT_THRESHOLD_BY_BUDGET,
            tail_limit: DEFAULT_TAIL_LIMIT,
            build_seed: DEFAULT_LAYER_SEED,
            store_raw: true,
        }
    }
}

/// Ergebnis von [`VectorWriter::insert`].
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertOutcome {
    /// Der Vektor ist im Arbeitsstand gespeichert.
    Inserted,
    /// Nichts gespeichert: der Tail hat `tail_limit` erreicht. Der Aufrufer muss erst
    /// einen HNSW-Aufbau veröffentlichen lassen und dann erneut einfügen (`D-55`).
    TailFull,
}

/// Kennzahlen eines Standes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VectorStats {
    /// Gespeicherte Vektoren.
    pub len: usize,
    /// Präfixgrenze: Slots `< covered` liegen im HNSW, alle anderen im Flat-Tail.
    pub covered: u32,
    /// Vektoren mit Slot `>= covered`.
    pub tail_len: usize,
    /// Im HNSW als gelöscht markierte Knoten (Retire nach dem Aufbau, `I-VEC-4`).
    pub retired_in_graph: usize,
    /// Gefilterte Suchen, deren ACORN-Traversierung unterfüllt war und die deshalb exakt
    /// über den Flat-Scan beantwortet wurden (`D-122` (B) → (A)). Zählt über alle Stände
    /// eines Schreibers.
    pub acorn_fallback_total: u64,
}

/// Ergebnis von [`VectorWriter::publish_build`].
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishOutcome {
    /// Der neue Graph ist aktiv und für alle Leser veröffentlicht.
    Published,
    /// Der Graph passt nicht mehr zum Schreiber (anderer Aufbau veröffentlicht oder ein
    /// Slot der Eingabe überschrieben); nichts geändert, neu planen.
    Stale,
}

/// Reiner CPU-Job für den segmentierten HNSW-Aufbau über `[0, upto)` (`PLAN` §5.3, `V-01`/`B-718`).
///
/// Übernimmt bestehende unveränderliche Segmente für `[0, prev_covered)` und baut nur noch
/// den ungedeckten Tail `[prev_covered, upto)` als neues Segment hinzu. Benachbarte gleich
/// große Tiers werden anschließend per [`plan_adjacent_merge`] zusammengeführt.
/// Ergebnis deterministisch für `(Eingabe, build_seed)`. Läuft auf dem Rechen-Pool der Engine.
pub struct BuildJob {
    flat: FlatIndex,
    upto: u32,
    prev_covered: u32,
    prev_segments: Vec<Arc<ImmutableHnswSegment>>,
    retired: RoaringBitmap,
    metric: DistanceMetric,
    seed: u64,
    generation: u64,
    rewrite_seq: u64,
    build_thread_budget: usize,
    /// Optional `(sample_count, seed)` for background `ef_search` calibration.
    calib_samples: Option<(usize, u64)>,
}

/// Geplantes Segment eines Aufbaus.
enum BuildUnit {
    /// Unverändert übernommen.
    Keep(Arc<ImmutableHnswSegment>),
    /// Neu zu bauen.
    Build {
        seed: u64,
        entries: Vec<(ChunkSlot, Vec<f32>)>,
    },
}

impl BuildUnit {
    fn len(&self) -> usize {
        match self {
            Self::Keep(seg) => seg.len,
            Self::Build { entries, .. } => entries.len(),
        }
    }
}

/// Prüfintervall für das `cancel`-Flag in [`BuildJob::run`].
const CANCEL_CHECK_INTERVAL: usize = 64;

impl BuildJob {
    /// Aktiviert die Kalibrierung von `ef_search` direkt im Hintergrund-Job (`E-05`),
    /// damit [`VectorWriter::publish_build`] ohne Schreibsperren-Kalibrierung auskommt.
    #[must_use]
    pub fn with_ef_calibration(mut self, sample_count: usize, seed: u64) -> Self {
        self.calib_samples = Some((sample_count, seed));
        self
    }

    /// Sammelt alle nicht zurückgezogenen `(slot, vector)`-Paare im Bereich `[start, end)`.
    fn collect_entries(
        &self,
        start: u32,
        end: u32,
        cancel: &AtomicBool,
    ) -> Result<Vec<(ChunkSlot, Vec<f32>)>> {
        let mut entries = Vec::new();
        for (i, slot) in self
            .flat
            .slots_from(start)
            .take_while(|&slot| slot < end)
            .filter(|&slot| !self.retired.contains(slot))
            .enumerate()
        {
            if i % CANCEL_CHECK_INTERVAL == 0 && cancel.load(Ordering::Relaxed) {
                return Err(VectorError::Cancelled);
            }
            if let Some(vector) = self.flat.get_raw_vector(ChunkSlot(slot)) {
                entries.push((ChunkSlot(slot), vector.to_vec()));
            }
        }
        Ok(entries)
    }

    /// Plant die Segmente über `[0, upto)`, ohne etwas zu bauen: Reihenfolge und Zuschnitt
    /// stehen damit vor dem Aufbau fest, und kein Segment wird zweimal gebaut.
    ///
    /// - Gültige Segmente für `[0, prev_covered)` werden übernommen; nur der Tail
    ///   `[prev_covered, upto)` kommt neu hinzu.
    /// - Überschreitet der Tombstone-Anteil eines Segments
    ///   [`SEGMENT_TOMBSTONE_REBUILD_RATIO`], wird nur dieses Segment neu gebaut.
    /// - Benachbarte gleich große Tiers werden über [`plan_adjacent_merge`] zusammengeführt.
    fn plan_units(&self, cancel: &AtomicBool) -> Result<Vec<BuildUnit>> {
        let reuse_prev = self.prev_covered > 0
            && self.prev_covered <= self.upto
            && !self.prev_segments.is_empty();
        let mut units = Vec::new();
        let new_from = if reuse_prev {
            for (seg_idx, seg) in self.prev_segments.iter().enumerate() {
                let retired_in_seg = self.retired.range_cardinality(seg.slot_min..=seg.slot_max);
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "Tombstone-Anteil zur Rebuild-Entscheidung"
                )]
                let ratio = if seg.len > 0 {
                    retired_in_seg as f32 / seg.len as f32
                } else {
                    0.0
                };
                if ratio > SEGMENT_TOMBSTONE_REBUILD_RATIO {
                    let entries =
                        self.collect_entries(seg.slot_min, seg.slot_max.saturating_add(1), cancel)?;
                    if !entries.is_empty() {
                        units.push(BuildUnit::Build {
                            seed: self.seed.wrapping_add(seg_idx as u64),
                            entries,
                        });
                    }
                } else {
                    units.push(BuildUnit::Keep(Arc::clone(seg)));
                }
            }
            self.prev_covered
        } else {
            0
        };
        if new_from < self.upto {
            let entries = self.collect_entries(new_from, self.upto, cancel)?;
            if !entries.is_empty() {
                units.push(BuildUnit::Build {
                    seed: self.seed.wrapping_add(u64::from(new_from)),
                    entries,
                });
            }
        }

        loop {
            let sizes: Vec<usize> = units.iter().map(BuildUnit::len).collect();
            let Some(merge_idx) = plan_adjacent_merge(&sizes) else {
                return Ok(units);
            };
            let mut entries = Vec::new();
            for unit in units.iter().skip(merge_idx).take(2) {
                match unit {
                    BuildUnit::Keep(seg) => entries.extend(self.collect_entries(
                        seg.slot_min,
                        seg.slot_max.saturating_add(1),
                        cancel,
                    )?),
                    BuildUnit::Build { entries: own, .. } => entries.extend_from_slice(own),
                }
            }
            let merged = BuildUnit::Build {
                seed: self.seed.wrapping_add(merge_idx as u64),
                entries,
            };
            let end = merge_idx.saturating_add(2).min(units.len());
            units.splice(merge_idx..end, [merged]);
        }
    }

    /// Wie [`Self::run_on`] mit bis zu vier eigenen Scope-Threads.
    pub fn run(self, cancel: &AtomicBool) -> Result<BuiltGraph> {
        let executor = ScopedThreads(self.build_thread_budget);
        self.run_on(cancel, &executor)
    }

    /// Baut oder erweitert die unveränderlichen HNSW-Segmente über `[0, upto)` auf den
    /// Threads von `executor`.
    ///
    /// Sind mehrere Segmente zu bauen, ist jedes eine eigene Aufgabe; ein einzelnes Segment
    /// verteilt seine Batches auf den Executor. Der Graph hängt nicht von der Threadzahl ab.
    pub fn run_on(self, cancel: &AtomicBool, executor: &dyn BuildExecutor) -> Result<BuiltGraph> {
        if cancel.load(Ordering::Relaxed) {
            return Err(VectorError::Cancelled);
        }
        let dim = self.flat.dimension();
        let metric = self.metric;
        let units = self.plan_units(cancel)?;
        let pending = units
            .iter()
            .filter(|u| matches!(u, BuildUnit::Build { .. }))
            .count();
        let build = |seed: u64, entries: &[(ChunkSlot, Vec<f32>)], exec: &dyn BuildExecutor| {
            ImmutableHnswSegment::build_on(dim, metric, seed, entries, exec, Some(cancel))
                .map(Arc::new)
        };

        let mut built: Vec<Option<Result<Arc<ImmutableHnswSegment>>>> =
            units.iter().map(|_| None).collect();
        let mut tasks: Vec<BuildTask<'_>> = Vec::new();
        for (unit, out) in units.iter().zip(built.iter_mut()) {
            match unit {
                BuildUnit::Keep(seg) => *out = Some(Ok(Arc::clone(seg))),
                BuildUnit::Build { seed, entries } if pending == 1 => {
                    *out = Some(build(*seed, entries, executor));
                }
                BuildUnit::Build { seed, entries } => {
                    let build = &build;
                    tasks.push(Box::new(move || {
                        *out = Some(build(*seed, entries, &ScopedThreads(1)));
                    }));
                }
            }
        }
        executor.run_all(tasks);
        let segments = built
            .into_iter()
            .map(|seg| {
                seg.unwrap_or_else(|| {
                    Err(VectorError::Index(
                        "HNSW segment build did not finish".into(),
                    ))
                })
            })
            .collect::<Result<Vec<_>>>()?;

        let graph_len = segments
            .iter()
            .fold(0usize, |acc, s| acc.saturating_add(s.len));
        let ef_cert = match (self.calib_samples, segments.first()) {
            (Some((sample_count, calib_seed)), Some(first_seg)) if segments.len() == 1 => {
                Some(calibrate_ef_for_snapshot(
                    &self.flat,
                    &first_seg.index,
                    self.upto,
                    &self.retired,
                    sample_count,
                    calib_seed,
                    Some(cancel),
                )?)
            }
            (Some((sample_count, calib_seed)), Some(first_seg)) => {
                // Multi-Segment: Kalibrierung gegen das erste Segment auf seinem Bereich.
                let seg_end = first_seg.slot_max.saturating_add(1).min(self.upto);
                Some(calibrate_ef_for_snapshot(
                    &self.flat,
                    &first_seg.index,
                    seg_end,
                    &self.retired,
                    sample_count,
                    calib_seed,
                    Some(cancel),
                )?)
            }
            _ => None,
        };
        Ok(BuiltGraph {
            segments,
            graph_len,
            upto: self.upto,
            retired: self.retired,
            generation: self.generation,
            rewrite_seq: self.rewrite_seq,
            ef_cert,
        })
    }

    /// Obere Grenze (exklusiv) der Eingabe.
    pub fn upto(&self) -> u32 {
        self.upto
    }
}

/// Kalibriert `ef_search` gegen den exakten Flat-Scan auf bis zu `sample_count.min(200)`
/// deterministischen Stichproben (`VEC-WP-61`, Ziel-Recall `0.98`).
///
/// Läuft rein auf unveränderlichen Snapshots und darf daher im Hintergrund-Job (`BuildJob::run`)
/// außerhalb jeder Schreibsperre ausgeführt werden (`E-05`).
fn calibrate_ef_for_snapshot(
    flat: &FlatIndex,
    hnsw: &HnswIndex,
    covered: u32,
    retired: &RoaringBitmap,
    sample_count: usize,
    seed: u64,
    cancel: Option<&AtomicBool>,
) -> Result<EfCertificate> {
    use crate::types::Rng as _;

    if covered == 0 {
        return Ok(EfCertificate {
            ef: RECALL_EF_FLOOR,
            target_recall: DEFAULT_TARGET_RECALL,
            sample_count: 0,
            seed,
            target_reached: false,
        });
    }

    let live_prefix: Vec<u32> = flat
        .slots_from(0)
        .take_while(|&s| s < covered)
        .filter(|&s| !retired.contains(s))
        .collect();
    if live_prefix.is_empty() {
        return Ok(EfCertificate {
            ef: RECALL_EF_FLOOR,
            target_recall: DEFAULT_TARGET_RECALL,
            sample_count: 0,
            seed,
            target_reached: false,
        });
    }

    let n_samples = sample_count.min(200).min(live_prefix.len()).max(1);
    let rng = layer_rng(seed);
    let mut allowed = RoaringBitmap::new();
    for &s in &live_prefix {
        allowed.insert(s);
    }

    let mut samples: Vec<u32> = Vec::with_capacity(n_samples);
    for _ in 0..n_samples {
        let idx = usize::try_from(rng.next_u64() % (live_prefix.len() as u64)).unwrap_or(0);
        if let Some(&slot) = live_prefix.get(idx) {
            samples.push(slot);
        }
    }

    const CALIB_K: usize = 10;
    const EF_GRID: [usize; 6] = [32, 64, RECALL_EF_FLOOR, 200, 400, 800];

    let mut flat_scratch = crate::flat::FlatScratch::default();
    let mut hnsw_scratch = crate::hnsw::HnswScratch::default();
    let mut truth_buf = Vec::new();
    let mut hnsw_buf = Vec::new();

    let mut truths: Vec<Vec<ChunkSlot>> = Vec::with_capacity(samples.len());
    for &slot in &samples {
        if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
            return Err(VectorError::Cancelled);
        }
        if let Some(q) = flat.get_raw_vector(ChunkSlot(slot)) {
            // Selbsttreffer aus Wahrheit und Ergebnis ausschließen (V-05).
            let had_self = allowed.remove(slot);
            flat.search_range_into(q, CALIB_K, &allowed, 0, &mut flat_scratch, &mut truth_buf)?;
            if had_self {
                allowed.insert(slot);
            }
            truths.push(truth_buf.iter().map(|(s, _)| *s).collect());
        } else {
            truths.push(Vec::new());
        }
    }

    let mut chosen_ef = *EF_GRID.last().unwrap_or(&800);
    let mut target_reached = false;
    for &cand_ef in &EF_GRID {
        if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
            return Err(VectorError::Cancelled);
        }
        let mut found = 0usize;
        let mut total = 0usize;
        for (&slot, truth) in samples.iter().zip(&truths) {
            if truth.is_empty() {
                continue;
            }
            if let Some(q) = flat.get_raw_vector(ChunkSlot(slot)) {
                let had_self = allowed.remove(slot);
                let req = SearchRequest::new(q, CALIB_K, &allowed).with_ef(cand_ef);
                hnsw.search_allowed_prefix_into(&req, covered, &mut hnsw_scratch, &mut hnsw_buf)?;
                if had_self {
                    allowed.insert(slot);
                }
                total = total.saturating_add(truth.len());
                found = found.saturating_add(
                    truth
                        .iter()
                        .filter(|s| hnsw_buf.iter().any(|(h, _)| h == *s))
                        .count(),
                );
            }
        }
        if total > 0 {
            #[expect(
                clippy::cast_precision_loss,
                reason = "Recall-Verhältnis auf ≤ 2000 Treffern"
            )]
            let recall = found as f32 / total as f32;
            if recall >= DEFAULT_TARGET_RECALL {
                chosen_ef = cand_ef;
                target_reached = true;
                break;
            }
        }
    }
    if !target_reached {
        tracing::warn!(
            ef = chosen_ef,
            target_recall = DEFAULT_TARGET_RECALL,
            sample_count = samples.len(),
            "calibrate_ef: Ziel-Recall nicht erreicht, nutze maximales Gitter-ef"
        );
    }

    Ok(EfCertificate {
        ef: chosen_ef,
        target_recall: DEFAULT_TARGET_RECALL,
        sample_count: samples.len(),
        seed,
        target_reached,
    })
}

/// Eingefrorene Sicht auf den Rohvektor-Bestand für den verschmolzenen `CSG2`-Flush (`E-3`, `D-99`).
///
/// Hält nur geteilte `FlatIndex`-Seiten und eine Präsenz-Bitmap ohne `skip`-Slots (G1) und
/// ohne zurückgezogene Slots; `iter()` streamt ohne Gesamtkopie.
pub struct FrozenVectors {
    /// Distanzmetrik der Collection.
    pub metric: DistanceMetric,
    /// Vektordimension (`0`, falls leer).
    pub dimension: usize,
    /// Belegte Slots ohne `skip` und ohne `retired`.
    pub present: RoaringBitmap,
    slots: Vec<u32>,
    flat: Option<FlatIndex>,
}

impl FrozenVectors {
    /// Anzahl eingefrorener Vektoren.
    #[inline]
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// `true`, wenn keine Vektoren eingefroren sind.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// Streamt alle eingefrorenen `(ChunkSlot, &[f32])`-Paare in aufsteigender Slot-Reihenfolge.
    pub fn iter(&self) -> impl Iterator<Item = (ChunkSlot, &[f32])> + '_ {
        self.slots.iter().filter_map(|&slot| {
            let cs = ChunkSlot(slot);
            let vec_data = self.flat.as_ref()?.get_raw_vector(cs)?;
            Some((cs, vec_data))
        })
    }
}

/// Fertiger Graph aus [`BuildJob::run`]; wird über [`VectorWriter::publish_build`] aktiv.
pub struct BuiltGraph {
    segments: Vec<Arc<ImmutableHnswSegment>>,
    graph_len: usize,
    upto: u32,
    retired: RoaringBitmap,
    generation: u64,
    rewrite_seq: u64,
    ef_cert: Option<EfCertificate>,
}

/// Suchanfrage für [`VectorIndex::search`] (abgestimmt mit `contextra-engine`).
#[derive(Clone, Copy)]
pub struct SearchRequest<'a> {
    /// Suchvektor in `f32`.
    pub query: &'a [f32],
    /// Maximale Anzahl zurückgegebener Treffer.
    pub k: usize,
    /// Sichtbare Slots aus `QueryScope` (`I-VEC-1`: Treffer ⊆ `allowed`).
    pub allowed: &'a RoaringBitmap,
    /// Optionales `ef_search` für den HNSW-Anteil.
    pub ef: Option<usize>,
    /// Kooperativer Abbruch (`B-45d`): alle `DEADLINE_CHECK_STRIDE` Kandidaten geprüft.
    pub should_stop: Option<crate::stop::StopFn<'a>>,
    /// Quelle für Vollpräzisions-Vektoren; `None` liefert die Ränge aus dem RAM-Bestand.
    pub rescore: Option<&'a dyn RescoreReader>,
    /// Nachbewertet werden `max(end_k · rescore_factor, 32)` Kandidaten; `0` schaltet ab.
    pub rescore_factor: u8,
    /// Zahl der Treffer, die am Ende gebraucht werden, wenn `k` eine größere Kandidatenzahl
    /// für eine Fusion ist. `None` bedeutet `k`.
    pub end_k: Option<usize>,
}

impl std::fmt::Debug for SearchRequest<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchRequest")
            .field("k", &self.k)
            .field("end_k", &self.end_k)
            .field("ef", &self.ef)
            .field("rescore", &self.rescore.is_some())
            .field("rescore_factor", &self.rescore_factor)
            .finish_non_exhaustive()
    }
}

impl<'a> SearchRequest<'a> {
    /// Erzeugt eine neue Suchanfrage ohne explizites `ef`.
    #[inline]
    pub fn new(query: &'a [f32], k: usize, allowed: &'a RoaringBitmap) -> Self {
        Self {
            query,
            k,
            allowed,
            ef: None,
            should_stop: None,
            rescore: None,
            rescore_factor: DEFAULT_RESCORE_FACTOR,
            end_k: None,
        }
    }

    /// Setzt die Abbruchprüfung (`B-45d`); bei `true` kommt das bisherige Teilergebnis zurück.
    #[inline]
    pub fn with_should_stop(mut self, f: &'a dyn Fn() -> bool) -> Self {
        self.should_stop = Some(crate::stop::StopFn(f));
        self
    }

    /// Setzt ein explizites `ef_search` für den HNSW-Beschleuniger; effektiv gilt `max(ef, 2·k)`.
    #[inline]
    pub fn with_ef(mut self, ef: usize) -> Self {
        self.ef = Some(ef);
        self
    }
}

/// Untergrenze für `ef_search` bei fusionierten Kandidatensuchen (`D-208`, `B-358`); einzige Definition in `contextra-types` (`R-14`).
pub use contextra_types::RECALL_EF_FLOOR;

/// Standard-Zielrecall für die Selbstkalibrierung von `ef` (`E-7`, `VEC-WP-61`).
pub const DEFAULT_TARGET_RECALL: f32 = 0.98;

/// Zertifikat über das selbstkalibrierte `ef_search` eines veröffentlichten Graphen (`VEC-WP-60`/`61`).
///
/// Wird nach `publish_build` gegen den exakten Flat-Scan kalibriert; Stichprobenvektoren
/// werden niemals auf Platte gespeichert.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EfCertificate {
    /// Kalibriertes `ef_search` für `k = 10` auf dem ungefilterten Präfix.
    pub ef: usize,
    /// Ziel-Recall@10, gegen den kalibriert wurde (Standard `0.98`).
    pub target_recall: f32,
    /// Anzahl verwendeter Stichproben (max. 200).
    pub sample_count: usize,
    /// Deterministischer Seed für die Stichprobenauswahl.
    pub seed: u64,
    /// `true`, wenn ein Gitter-`ef` das Ziel erreicht hat; `false` bei Rückfall auf das größte Gitter-`ef` (V-05).
    pub target_reached: bool,
}

/// Empfohlenes `ef_search` für `k` Kandidaten: `max(4·k, RECALL_EF_FLOOR)`.
#[must_use]
pub fn recommended_ef(k: usize) -> usize {
    recommended_ef_with_cert(k, None)
}

/// Empfohlenes `ef_search` unter Berücksichtigung eines optionalen [`EfCertificate`] (`VEC-WP-60`).
///
/// Ohne Zertifikat gilt `max(4·k, RECALL_EF_FLOOR)`.
#[must_use]
pub fn recommended_ef_with_cert(k: usize, cert: Option<EfCertificate>) -> usize {
    let floor = cert.map_or(RECALL_EF_FLOOR, |c| c.ef);
    k.saturating_mul(4).max(floor)
}

/// Magic-Bytes für Vektor-Segmentdateien (`VSEG`).
pub const SEGMENT_MAGIC: [u8; 4] = *b"VSEG";
/// Aktuelle Segment-Formatversion.
pub const SEGMENT_VERSION: u32 = 1;
/// Feste Header-Größe in Bytes (4 Magic + 4 Version + 4 Dim + 1 Metric + 3 Reserved + 8 Count + 32 BLAKE3 = 56).
pub const SEGMENT_HEADER_SIZE: usize = 56;

/// Geparster Header einer Vektor-Segmentdatei (zero-panic, fuzzbar).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentHeader {
    pub version: u32,
    pub dimension: u32,
    pub metric: DistanceMetric,
    pub vector_count: u64,
    pub payload_blake3: [u8; 32],
}

/// Parst einen [`SegmentHeader`] aus fremden Bytes ohne Panics (SPEC §8.3).
pub(crate) fn parse_segment_header(bytes: &[u8]) -> Result<SegmentHeader> {
    if bytes.len() < SEGMENT_HEADER_SIZE {
        return Err(VectorError::Io("Segment header truncated".into()));
    }
    let magic = bytes
        .get(0..4)
        .ok_or_else(|| VectorError::Io("Segment magic missing".into()))?;
    if magic != SEGMENT_MAGIC {
        return Err(VectorError::Io("Invalid segment magic".into()));
    }
    let version = u32::from_le_bytes(
        bytes
            .get(4..8)
            .ok_or_else(|| VectorError::Io("Segment version missing".into()))?
            .try_into()
            .map_err(|_| VectorError::Io("Invalid segment version".into()))?,
    );
    if version != SEGMENT_VERSION {
        return Err(VectorError::Io(format!(
            "Unsupported segment version: {version}"
        )));
    }
    let dimension = u32::from_le_bytes(
        bytes
            .get(8..12)
            .ok_or_else(|| VectorError::Io("Segment dimension missing".into()))?
            .try_into()
            .map_err(|_| VectorError::Io("Invalid segment dimension".into()))?,
    );
    let metric_byte = *bytes
        .get(12)
        .ok_or_else(|| VectorError::Io("Segment metric missing".into()))?;
    let metric = match metric_byte {
        0 => DistanceMetric::Cosine,
        1 => DistanceMetric::Euclidean,
        2 => DistanceMetric::DotProduct,
        other => {
            return Err(VectorError::Io(format!(
                "Invalid segment metric tag: {other}"
            )));
        }
    };
    let vector_count = u64::from_le_bytes(
        bytes
            .get(16..24)
            .ok_or_else(|| VectorError::Io("Segment vector_count missing".into()))?
            .try_into()
            .map_err(|_| VectorError::Io("Invalid segment vector_count".into()))?,
    );
    let mut payload_blake3 = [0u8; 32];
    let hash_slice = bytes
        .get(24..56)
        .ok_or_else(|| VectorError::Io("Segment checksum missing".into()))?;
    payload_blake3.copy_from_slice(hash_slice);

    Ok(SegmentHeader {
        version,
        dimension,
        metric,
        vector_count,
        payload_blake3,
    })
}

/// Wiederverwendbarer Arbeitsspeicher für [`VectorReader::search_into`] (`VEC-WP-23`).
///
/// Hält Scratch-Puffer für Flat-Scan, HNSW/ACORN-Traversierung und Tail-Zusammenführung;
/// im eingeschwungenen Zustand allokiert die Suche damit nicht.
#[derive(Debug, Default)]
pub struct SearchScratch {
    flat: crate::flat::FlatScratch,
    hnsw: crate::hnsw::HnswScratch,
    tail_hits: Vec<(ChunkSlot, f32)>,
    /// Zusammenführung von Segmenten und Tail vor der Nachbewertung.
    merged: Vec<(ChunkSlot, f64)>,
}

impl SearchScratch {
    /// `true`, wenn die letzte Suche wegen `should_stop` vorzeitig endete (`B-45d`): das
    /// Ergebnis ist dann ein gültiges Teilergebnis, kein vollständiges.
    #[inline]
    pub fn stopped(&self) -> bool {
        self.flat.stopped() || self.hnsw.stopped()
    }
}

/// Ergebnisvertrag (`VEC-WP-24`): gleiche Ablehnung auf allen Suchpfaden, unabhängig vom
/// Inhalt von `allowed`.
fn validate_request(req: &SearchRequest<'_>) -> Result<()> {
    if req.k == 0 || req.k > LOCAL_MAX_SEARCH_K {
        return Err(VectorError::InvalidInput(format!(
            "k muss zwischen 1 und {LOCAL_MAX_SEARCH_K} liegen, ist {}",
            req.k
        )));
    }
    if req.query.iter().any(|x| !x.is_finite()) {
        return Err(VectorError::InvalidInput(
            "Anfragevektor enthält NaN oder Inf".into(),
        ));
    }
    Ok(())
}

/// Unveränderlicher Stand des Index: Flat-Daten, HNSW-Beschleuniger und abgedeckte Slots.
///
/// Ein `View` ist entweder der Arbeitsstand des [`VectorWriter`] oder ein veröffentlichter
/// Snapshot hinter [`PublishCell`]. `clone` kopiert nur Zeiger (`FlatIndex` teilt Seiten).
#[derive(Clone)]
struct View {
    flat: Option<FlatIndex>,
    segments: Vec<Arc<ImmutableHnswSegment>>,
    /// Präfixgrenze dieses Standes: Slots `< covered` sucht der HNSW, den Rest der Flat-Tail.
    /// Slots, die der Graph erst nach dem Snapshot aufnimmt, liegen für den Snapshot
    /// oberhalb seiner Grenze und bleiben damit im Tail.
    covered: u32,
    /// Vektoren mit Slot `>= covered`.
    tail_len: usize,
    retired_in_graph: usize,
    /// Knotenzahl des Graphen; Bezugsgröße der Löschschwelle.
    graph_len: usize,
    flat_threshold: usize,
    /// Gemeinsamer Zähler aller Stände eines Schreibers (`clone` teilt ihn).
    acorn_fallbacks: Arc<AtomicU64>,
    /// Optionales Zertifikat über das selbstkalibrierte `ef_search` (`VEC-WP-61`).
    ef_cert: Option<EfCertificate>,
}

impl View {
    fn empty(flat_threshold: usize) -> Self {
        Self {
            flat: None,
            segments: Vec::new(),
            covered: 0,
            tail_len: 0,
            retired_in_graph: 0,
            graph_len: 0,
            flat_threshold,
            acorn_fallbacks: Arc::new(AtomicU64::new(0)),
            ef_cert: None,
        }
    }

    fn len(&self) -> usize {
        self.flat.as_ref().map_or(0, FlatIndex::len)
    }

    fn stats(&self) -> VectorStats {
        VectorStats {
            len: self.len(),
            covered: self.covered,
            tail_len: self.tail_len,
            retired_in_graph: self.retired_in_graph,
            acorn_fallback_total: self.acorn_fallbacks.load(Ordering::Relaxed),
        }
    }

    /// Rein lesende Suche (`I-VEC-1`, `I-VEC-2`, `I-VEC-3`), Filterplan nach `D-122`.
    ///
    /// - (A) `len() <= flat_threshold`, `|allowed| <= flat_threshold` oder kein HNSW-Präfix:
    ///   exakter `FlatIndex`-Scan über `allowed`.
    /// - (B) sonst ACORN-Pre-Filter-Traversierung über `[0, covered)` vereinigt mit dem
    ///   exakten Flat-Scan des Tails. Liefert die Traversierung weniger als
    ///   `min(k, |allowed ∩ [0, covered)|)` Treffer, fällt die ganze Anfrage auf (A) zurück
    ///   und `acorn_fallback_total` steigt.
    fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>> {
        let mut scratch = SearchScratch::default();
        let mut out = Vec::new();
        self.search_into(req, &mut scratch, &mut out)?;
        Ok(out)
    }

    fn search_into(
        &self,
        req: &SearchRequest<'_>,
        scratch: &mut SearchScratch,
        out: &mut Vec<(ChunkSlot, f32)>,
    ) -> Result<()> {
        out.clear();
        scratch.flat.set_stopped(false);
        scratch.hnsw.reset_stopped();
        validate_request(req)?;
        let Some(ref flat) = self.flat else {
            crate::distance::validate_vector(req.query)?;
            return Ok(());
        };
        flat.check_dimension(req.query)?;
        // Einzige Prüfung und Normberechnung dieser Anfrage.
        let valid = validate_and_norm_sq_checked(flat.metric(), req.query)?;
        if req.allowed.is_empty() {
            return Ok(());
        }
        let rescore = Rescore {
            reader: req.rescore,
            factor: req.rescore_factor,
            end_k: req.end_k.unwrap_or(req.k),
        };

        let flat_threshold = resolve_flat_threshold(self.flat_threshold, flat.dimension());
        let allowed_count = usize::try_from(req.allowed.len()).unwrap_or(usize::MAX);
        if self.segments.is_empty()
            || self.len() < flat_threshold
            || allowed_count <= flat_threshold
            || self.covered == 0
        {
            return flat.search_validated_into(
                valid,
                req.k,
                req.allowed,
                0,
                req.should_stop,
                rescore,
                (&mut scratch.flat, out),
            );
        }

        // Segmentierte HNSW-Abfrage: jedes Segment separat mit ACORN; bei Unterfüllung
        // fällt die Anfrage auf den exakten SQ8-Scan zurück (V-01).
        let pool = rescore.pool(req.k);
        let seg_req = SearchRequest { k: pool, ..*req };
        let SearchScratch {
            flat: flat_scratch,
            hnsw,
            tail_hits,
            merged,
        } = scratch;
        merged.clear();
        let mut halted = false;
        for seg in &self.segments {
            let seg_end = seg.slot_max.saturating_add(1).min(self.covered);
            let seg_allowed_len = req.allowed.range_cardinality(seg.slot_min..seg_end);
            if seg_allowed_len == 0 {
                continue;
            }
            seg.index
                .search_validated_prefix_into(valid, &seg_req, seg_end, hnsw, tail_hits)?;
            // Die HNSW-Distanzen kommen aus den schnellen Kernen; vor dem Zusammenführen
            // kanonisch nachbewerten.
            for &(slot, distance) in tail_hits.iter() {
                let distance = match flat.get_raw_vector(slot) {
                    Some(raw) => crate::distance::canonical_rescore_distance(
                        valid.slice,
                        raw,
                        flat.metric(),
                    )?,
                    None => f64::from(distance),
                };
                merged.push((slot, distance));
            }
            if hnsw.stopped() {
                // Teilergebnis (`B-45d`): kein Fallback, kein Tail.
                halted = true;
                break;
            }
            let expected = usize::try_from(seg_allowed_len)
                .unwrap_or(usize::MAX)
                .min(req.k);
            if tail_hits.len() < expected {
                self.acorn_fallbacks.fetch_add(1, Ordering::Relaxed);
                return flat.search_validated_into(
                    valid,
                    req.k,
                    req.allowed,
                    0,
                    req.should_stop,
                    rescore,
                    (flat_scratch, out),
                );
            }
        }

        if !halted
            && req
                .allowed
                .range_cardinality(self.covered..flat.next_slot())
                > 0
        {
            flat.candidates_into(
                valid,
                pool,
                req.allowed,
                self.covered,
                req.should_stop,
                flat_scratch,
            )?;
            merged.extend_from_slice(&flat_scratch.cands);
        } else if halted {
            flat_scratch.set_stopped(true);
        }

        flat.rank_into(valid, req.k, rescore, flat_scratch, merged, out)
    }
}

/// Lesender Zugriff auf den zuletzt veröffentlichten Stand (`PLAN` §5.2).
///
/// Klonbar, `Send + Sync`; jede Suche arbeitet auf genau einem Snapshot (`I-VEC-6`).
#[derive(Clone)]
pub struct VectorReader {
    published: PublishCell<View>,
}

impl VectorReader {
    /// Sucht im aktuell veröffentlichten Snapshot (`I-VEC-1`…`I-VEC-3`, `I-VEC-6`).
    pub fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>> {
        self.published.load().search(req)
    }

    /// Wie [`Self::search`], schreibt nach `out` und nutzt `scratch` wieder (0 Allokationen im
    /// eingeschwungenen Zustand, `VEC-WP-23`).
    pub fn search_into(
        &self,
        req: &SearchRequest<'_>,
        scratch: &mut SearchScratch,
        out: &mut Vec<(ChunkSlot, f32)>,
    ) -> Result<()> {
        self.published.load().search_into(req, scratch, out)
    }

    /// Anzahl der Vektoren im veröffentlichten Snapshot.
    pub fn len(&self) -> usize {
        self.published.load().len()
    }

    /// `true`, wenn der veröffentlichte Snapshot leer ist.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Kennzahlen des veröffentlichten Snapshots.
    pub fn stats(&self) -> VectorStats {
        self.published.load().stats()
    }

    /// Liefert das aktuelle `ef`-Zertifikat des veröffentlichten Snapshots, falls kalibriert.
    pub fn ef_certificate(&self) -> Option<EfCertificate> {
        self.published.load().ef_cert
    }
}

/// Einziger Schreiber eines Vektorindex (`PLAN` §5.2).
///
/// Änderungen landen im Arbeitsstand und werden erst mit [`Self::publish`] für alle
/// [`VectorReader`] sichtbar. `insert` schreibt nur in den Flat-Tail und wartet nie auf HNSW.
pub struct VectorWriter {
    work: View,
    published: PublishCell<View>,
    config: VectorConfig,
    /// Zurückgezogene Slots (Retire); ein neuer Aufbau lässt sie aus.
    retired: RoaringBitmap,
    /// Zählt veröffentlichte Aufbauten; ein `BuiltGraph` mit anderer Generation ist veraltet.
    generation: u64,
    /// Zählt Überschreibungen bestehender Slots; ändert sich der Zähler während eines
    /// Aufbaus, passt dessen Eingabe nicht mehr.
    rewrite_seq: u64,
}

impl VectorWriter {
    /// Erzeugt einen leeren Schreiber.
    pub fn new(config: VectorConfig) -> Self {
        let work = View::empty(config.flat_threshold);
        Self {
            published: PublishCell::new(work.clone()),
            work,
            config,
            retired: RoaringBitmap::new(),
            generation: 0,
            rewrite_seq: 0,
        }
    }

    /// Neuer Leser auf den veröffentlichten Stand dieses Schreibers.
    pub fn reader(&self) -> VectorReader {
        VectorReader {
            published: self.published.clone(),
        }
    }

    /// Veröffentlicht den Arbeitsstand atomar für alle Leser (`I-VEC-6`).
    pub fn publish(&self) {
        self.published.store(self.work.clone());
    }

    /// Fügt einen Vektor in den Flat-Tail ein. Wartet niemals auf HNSW.
    ///
    /// - Slots unterhalb von `covered` sind unveränderlich (`InvalidInput`, kein Slot-Reuse `D-88`).
    /// - Oberhalb von `flat_threshold` gilt `tail_limit`: ist der Tail voll, wird nichts
    ///   gespeichert und [`InsertOutcome::TailFull`] geliefert.
    pub fn insert(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<InsertOutcome> {
        if vector.is_empty() {
            return Err(VectorError::InvalidInput(
                "Vector dimension must be > 0".into(),
            ));
        }
        if slot.0 < self.work.covered {
            return Err(VectorError::InvalidInput(format!(
                "slot {} liegt unter der HNSW-Präfixgrenze {}",
                slot.0, self.work.covered
            )));
        }
        // Vor jeder Zustandsänderung: ein abgelehnter erster Insert legt sonst die Dimension fest.
        let valid = validate_and_norm_sq_checked(self.config.metric, vector)?;
        let flat = match self.work.flat.as_mut() {
            Some(f) => f,
            None => {
                let flat = if self.config.store_raw {
                    FlatIndex::new(vector.len(), self.config.metric)?
                } else {
                    FlatIndex::new_sq8_only(vector.len(), self.config.metric)?
                };
                self.work.flat.insert(flat)
            }
        };
        let is_new = !flat.contains(slot);
        if !is_new || slot.0 < flat.next_slot() {
            // Kein reines Anhängen: ein laufender Aufbau könnte diesen Slot schon gelesen haben.
            self.rewrite_seq = self.rewrite_seq.wrapping_add(1);
        }
        // Ohne Rohvektoren gibt es keinen Aufbau, der den Tail je leeren würde.
        if is_new
            && self.config.store_raw
            && flat.len() >= resolve_flat_threshold(self.config.flat_threshold, flat.dimension())
            && self.work.tail_len >= self.config.tail_limit
        {
            return Ok(InsertOutcome::TailFull);
        }
        flat.insert_validated(slot, valid)?;
        if is_new {
            self.work.tail_len = self.work.tail_len.saturating_add(1);
        }
        Ok(InsertOutcome::Inserted)
    }

    /// Zieht `slot` zurück (Retire): reine Buchführung, Sichtbarkeit regelt `allowed`.
    ///
    /// Der Graph bleibt unverändert, weil er mit veröffentlichten Ständen geteilt ist
    /// (`I-VEC-6`). Ab 20 % zurückgezogener Knoten liefert [`Self::plan_build`]
    /// einen Aufbau ohne sie (`I-VEC-4`). Wiederholtes Retire ist wirkungslos.
    pub fn retire(&mut self, slot: ChunkSlot) -> Result<()> {
        if !self.retired.insert(slot.0) {
            return Ok(());
        }
        let in_graph = slot.0 < self.work.covered
            && self
                .work
                .flat
                .as_ref()
                .is_some_and(|flat| flat.contains(slot));
        if in_graph {
            self.work.retired_in_graph = self.work.retired_in_graph.saturating_add(1);
        }
        Ok(())
    }

    /// Plant einen Aufbau über alle Slots, wenn der Tail die halbe Grenze erreicht hat
    /// (oberhalb `flat_threshold`) oder der Graph 20 % gelöschte Knoten trägt.
    pub fn plan_build(&self) -> Option<BuildJob> {
        let flat = self.work.flat.as_ref()?;
        let tail_due = flat.len()
            > resolve_flat_threshold(self.config.flat_threshold, flat.dimension())
            && self.work.tail_len > 0
            && self.work.tail_len >= self.config.tail_limit / 2;
        let repair_due = self.work.retired_in_graph > 0
            && self.work.retired_in_graph as f64
                >= self.work.graph_len as f64 * HNSW_REBUILD_DELETION_RATIO;
        if tail_due || repair_due {
            self.build_job(flat.next_slot())
        } else {
            None
        }
    }

    /// Aufbau über `[0, upto)` unabhängig von den Schwellen (Tests, Fassade, erzwungener
    /// Aufbau). `None`, wenn keine Daten vorliegen.
    pub fn build_job(&self, upto: u32) -> Option<BuildJob> {
        if !self.config.store_raw {
            return None;
        }
        let flat = self.work.flat.as_ref()?;
        let upto = upto.min(flat.next_slot());
        if upto == 0 {
            return None;
        }
        let build_thread_budget = std::thread::available_parallelism()
            .map_or(1, std::num::NonZeroUsize::get)
            .min(4);
        Some(BuildJob {
            flat: flat.clone(),
            upto,
            prev_covered: self.work.covered,
            prev_segments: self.work.segments.clone(),
            retired: self.retired.clone(),
            metric: self.config.metric,
            seed: self.config.build_seed,
            generation: self.generation,
            rewrite_seq: self.rewrite_seq,
            build_thread_budget,
            calib_samples: None,
        })
    }

    /// Übernimmt einen fertigen Graphen und veröffentlicht ihn atomar (`I-VEC-6`).
    ///
    /// Slots ab `upto`, die während des Aufbaus dazukamen, bleiben im Tail. Retires seit
    /// dem Planen werden im neuen Graphen nachgetragen. Ein veralteter Graph ändert nichts.
    pub fn publish_build(&mut self, built: BuiltGraph) -> Result<PublishOutcome> {
        if built.generation != self.generation || built.rewrite_seq != self.rewrite_seq {
            return Ok(PublishOutcome::Stale);
        }
        let Some(ref flat) = self.work.flat else {
            return Ok(PublishOutcome::Stale);
        };
        let mut late_retires = self.retired.clone();
        late_retires -= &built.retired;
        late_retires.remove_range(built.upto..);
        let retired_in_graph = late_retires
            .iter()
            .filter(|&slot| flat.contains(ChunkSlot(slot)))
            .count();
        self.work.tail_len = flat.slots_from(built.upto).count();
        self.work.covered = built.upto;
        self.work.retired_in_graph = retired_in_graph;
        self.work.graph_len = built.graph_len;
        self.work.segments = built.segments;
        self.work.ef_cert = built.ef_cert;
        self.generation = self.generation.wrapping_add(1);
        self.publish();
        Ok(PublishOutcome::Published)
    }

    /// Kalibriert `ef_search` gegen den exakten Flat-Scan auf bis zu `sample_count.min(200)`
    /// deterministischen Stichproben (`VEC-WP-61`, Ziel-Recall `0.98`) und veröffentlicht das Zertifikat.
    pub fn calibrate_ef(&mut self, sample_count: usize, seed: u64) -> Result<EfCertificate> {
        let cert = match (self.work.flat.as_ref(), self.work.segments.first()) {
            (Some(flat), Some(first_seg)) => {
                let seg_end = if self.work.segments.len() == 1 {
                    self.work.covered
                } else {
                    first_seg.slot_max.saturating_add(1).min(self.work.covered)
                };
                calibrate_ef_for_snapshot(
                    flat,
                    &first_seg.index,
                    seg_end,
                    &self.retired,
                    sample_count,
                    seed,
                    None,
                )?
            }
            _ => EfCertificate {
                ef: RECALL_EF_FLOOR,
                target_recall: DEFAULT_TARGET_RECALL,
                sample_count: 0,
                seed,
                target_reached: false,
            },
        };
        self.work.ef_cert = Some(cert);
        self.publish();
        Ok(cert)
    }

    /// Gespeicherter `f32`-Rohvektor von `slot` im Arbeitsstand (zum Umschlüsseln und Einfrieren).
    pub fn raw_vector(&self, slot: ChunkSlot) -> Option<&[f32]> {
        self.work.flat.as_ref()?.get_raw_vector(slot)
    }

    /// Belegte Slots des Arbeitsstandes in aufsteigender Reihenfolge.
    pub fn slots(&self) -> impl Iterator<Item = u32> + '_ {
        self.work.flat.iter().flat_map(|flat| flat.slots_from(0))
    }

    /// Friert den aktuellen Bestand für den verschmolzenen `CSG2`-Flush ein (`E-3`, `D-99`).
    ///
    /// Slots in `skip` (G1-gesperrt) und zurückgezogene Slots erhalten keine Nutzbytes und
    /// werden aus `FrozenVectors::present` entfernt.
    pub fn freeze(&self, skip: &RoaringBitmap) -> FrozenVectors {
        let Some(ref flat) = self.work.flat else {
            return FrozenVectors {
                metric: self.config.metric,
                dimension: 0,
                present: RoaringBitmap::new(),
                slots: Vec::new(),
                flat: None,
            };
        };
        let mut present = RoaringBitmap::new();
        let mut slots = Vec::new();
        for slot in flat
            .slots_from(0)
            .filter(|&slot| flat.get_raw_vector(ChunkSlot(slot)).is_some())
        {
            if !skip.contains(slot) && !self.retired.contains(slot) {
                present.insert(slot);
                slots.push(slot);
            }
        }
        FrozenVectors {
            metric: self.config.metric,
            dimension: flat.dimension(),
            present,
            slots,
            flat: Some(flat.clone()),
        }
    }

    /// Stellt einen [`VectorWriter`] aus `CSG2`-dekodierten `(ChunkSlot, &[f32])`-Paaren
    /// ohne HNSW-Neuaufbau wieder her (Kaltstart ohne Modell, `E-3`).
    pub fn from_frozen<'a>(
        config: VectorConfig,
        entries: impl IntoIterator<Item = (ChunkSlot, &'a [f32])>,
    ) -> Result<Self> {
        let saved_tail_limit = config.tail_limit;
        let mut writer = Self::new(VectorConfig {
            tail_limit: usize::MAX,
            ..config
        });
        for (slot, vec_data) in entries {
            writer.insert_unbounded(slot, vec_data)?;
        }
        writer.config.tail_limit = saved_tail_limit;
        writer.publish();
        Ok(writer)
    }

    /// Erzeugt einen kompaktierten [`VectorWriter`] der nächsten Generation (`SPEC §5.4`, `VEC-WP-32`).
    ///
    /// Übernimmt nur Slots in `keep` (ohne zurückgezogene Slots) und nummeriert sie über
    /// `old_to_new` um. Die Abbildung muss für jeden behaltenen Slot ein Ziel haben
    /// ([`VectorError::SlotMapMissing`]) und injektiv sein ([`VectorError::SlotMapDuplicate`]).
    ///
    /// HNSW-Segmente mit höchstens [`SEGMENT_TOMBSTONE_REBUILD_RATIO`] toten Knoten werden
    /// ohne Distanzberechnung übernommen; entfernte Knoten bleiben als genullte, gesperrte
    /// Wegpunkte. Die Schwelle ist dieselbe, ab der [`BuildJob`] ein Segment neu baut: ein
    /// stärker ausgedünntes zu übernehmen, verschöbe den Neubau nur. Übernommen wird nur ein
    /// lückenloses Präfix der Ziel-Slots; der Rest liegt im Flat-Tail, bis `plan_build` ihn
    /// aufnimmt. Beim Drop des alten Schreibers werden dessen Puffer genullt.
    pub fn compact_into(&self, old_to_new: &[u32], keep: &RoaringBitmap) -> Result<VectorWriter> {
        // Ohne Rückstau aufbauen: ein `TailFull` ließe behaltene Vektoren verschwinden.
        let mut next = VectorWriter::new(VectorConfig {
            tail_limit: usize::MAX,
            ..self.config
        });
        let mut targets = RoaringBitmap::new();
        // Enthält nur geprüfte, behaltene Slots; alles andere gilt Flat und Graph als entfernt.
        let mut kept_map = Vec::new();
        for old_slot in self.slots() {
            if !keep.contains(old_slot) || self.retired.contains(old_slot) {
                continue;
            }
            let slot_idx = usize::try_from(old_slot).map_err(|_| {
                VectorError::InvalidInput(format!(
                    "compact_into: Slot {old_slot} überschreitet usize"
                ))
            })?;
            let new_slot = old_to_new
                .get(slot_idx)
                .copied()
                .filter(|&new| new != u32::MAX)
                .ok_or(VectorError::SlotMapMissing { old_slot })?;
            if !targets.insert(new_slot) {
                return Err(VectorError::SlotMapDuplicate { old_slot, new_slot });
            }
            if kept_map.len() <= slot_idx {
                kept_map.resize(slot_idx.saturating_add(1), u32::MAX);
            }
            if let Some(entry) = kept_map.get_mut(slot_idx) {
                *entry = new_slot;
            }
            if !self.config.store_raw {
                continue;
            }
            let Some(vec_data) = self.raw_vector(ChunkSlot(old_slot)) else {
                return Err(VectorError::InvalidInput(format!(
                    "compact_into: Rohvektor für Slot {old_slot} fehlt"
                )));
            };
            next.insert_unbounded(ChunkSlot(new_slot), vec_data)?;
        }
        if let (false, Some(flat)) = (self.config.store_raw, self.work.flat.as_ref()) {
            let remapped = flat.remapped(&kept_map)?;
            next.work.tail_len = remapped.len();
            next.work.flat = Some(remapped);
        }
        self.carry_segments(&kept_map, &targets, &mut next.work)?;
        next.config.tail_limit = self.config.tail_limit;
        next.publish();
        Ok(next)
    }

    /// Übernimmt die führenden Segmente in `next`, solange sie unter `old_to_new` genug
    /// lebende Knoten haben und die Ziel-Slots `< covered` genau die ihren sind. Beim ersten
    /// Segment, das das nicht erfüllt, endet die Übernahme: `covered` ist eine Präfixgrenze,
    /// eine Lücke darunter wäre für jede Suche unsichtbar.
    fn carry_segments(
        &self,
        old_to_new: &[u32],
        targets: &RoaringBitmap,
        next: &mut View,
    ) -> Result<()> {
        for seg in &self.work.segments {
            let (live, total) = seg.index.surviving_nodes(old_to_new);
            if live == 0 {
                continue;
            }
            #[expect(clippy::cast_precision_loss, reason = "Totanteil zur Übernahme")]
            let dead_ratio = total.saturating_sub(live) as f32 / total as f32;
            if dead_ratio > SEGMENT_TOMBSTONE_REBUILD_RATIO {
                break;
            }
            let mapped = seg.remapped(old_to_new)?;
            let end = mapped.slot_max.saturating_add(1);
            let live = u64::try_from(mapped.len)
                .map_err(|_| VectorError::Index("segment length overflows u64".into()))?;
            if mapped.slot_min < next.covered
                || targets.range_cardinality(next.covered..end) != live
            {
                break;
            }
            next.covered = end;
            next.graph_len = next.graph_len.saturating_add(mapped.len);
            next.segments.push(Arc::new(mapped));
        }
        if let Some(flat) = next.flat.as_ref() {
            next.tail_len = flat.slots_from(next.covered).count();
        }
        Ok(())
    }

    /// Insert für Wiederaufbauten mit `tail_limit = usize::MAX`: alles außer
    /// [`InsertOutcome::Inserted`] ist ein Fehler, nie ein stilles Auslassen.
    fn insert_unbounded(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<()> {
        match self.insert(slot, vector)? {
            InsertOutcome::Inserted => Ok(()),
            InsertOutcome::TailFull => Err(VectorError::InvalidInput(format!(
                "Wiederaufbau: Slot {} wurde trotz unbegrenztem Tail nicht aufgenommen",
                slot.0
            ))),
        }
    }

    /// Anzahl der im Arbeitsstand vom HNSW-Präfix abgedeckten Vektoren (inklusive Retires).
    #[inline]
    pub fn hnsw_covered(&self) -> usize {
        self.work.len().saturating_sub(self.work.tail_len)
    }

    /// Kennzahlen des Arbeitsstandes.
    #[inline]
    pub fn stats(&self) -> VectorStats {
        self.work.stats()
    }

    /// Anzahl der Vektoren im Arbeitsstand.
    #[inline]
    pub fn len(&self) -> usize {
        self.work.len()
    }

    /// `true`, wenn der Arbeitsstand leer ist.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Konfiguration dieses Schreibers.
    #[inline]
    pub fn config(&self) -> VectorConfig {
        self.config
    }

    /// Sucht im Arbeitsstand (inklusive unveröffentlichter Änderungen).
    pub fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>> {
        self.work.search(req)
    }

    /// Persistiert das Vektorsegment atomar über `contextra-sys` (kein eigenes `sync_all`).
    ///
    /// EIO/ENOSPC-Fehler aus `contextra-sys` werden unverändert an den Flush zurückgegeben.
    ///
    /// Übergang: ohne Aufrufer außerhalb des Crates, Entfernung bzw. Ersatz mit Rückfrage E-3.
    #[doc(hidden)]
    pub fn flush_segment(&self, dir: &Path, segment_id: u64) -> Result<PathBuf> {
        if !self.config.store_raw {
            return Err(VectorError::InvalidInput(
                "SQ8-only hält keine Rohvektoren; ein Segment wäre leer".into(),
            ));
        }
        let dest = dir.join(format!("vec_seg_{segment_id:08}.bin"));
        let dim = self.work.flat.as_ref().map_or(0, FlatIndex::dimension);
        let dim_u32 =
            u32::try_from(dim).map_err(|_| VectorError::Index("Dimension overflows u32".into()))?;
        let metric_tag: u8 = match crate::distance::kernel_metric(self.config.metric)? {
            contextra_simd::KernelMetric::Cosine => 0,
            contextra_simd::KernelMetric::Euclidean => 1,
            contextra_simd::KernelMetric::DotProduct => 2,
        };

        let mut payload = Vec::new();
        let mut count: u64 = 0;
        if let Some(ref flat) = self.work.flat {
            for slot in flat.slots_from(0) {
                if let Some(vec_data) = flat.get_raw_vector(ChunkSlot(slot)) {
                    payload.extend_from_slice(&slot.to_le_bytes());
                    for &val in vec_data {
                        payload.extend_from_slice(&val.to_le_bytes());
                    }
                    count = count.saturating_add(1);
                }
            }
        }

        let hash = blake3::hash(&payload);
        let mut buf = Vec::with_capacity(SEGMENT_HEADER_SIZE.saturating_add(payload.len()));
        buf.extend_from_slice(&SEGMENT_MAGIC);
        buf.extend_from_slice(&SEGMENT_VERSION.to_le_bytes());
        buf.extend_from_slice(&dim_u32.to_le_bytes());
        buf.push(metric_tag);
        buf.extend_from_slice(&[0u8; 3]);
        buf.extend_from_slice(&count.to_le_bytes());
        buf.extend_from_slice(hash.as_bytes());
        buf.extend_from_slice(&payload);

        contextra_sys::durable::write_atomic_bytes(&dest, &buf)
            .map_err(|e| VectorError::Io(format!("Segment flush failed: {e}")))?;
        Ok(dest)
    }

    /// Öffnet ein zuvor per [`Self::flush_segment`] geschriebenes Segment ohne HNSW-Neuaufbau.
    ///
    /// Die Metrik stammt aus dem Segment-Header. Alle Vektoren liegen danach im Tail;
    /// `tail_limit` greift erst für spätere Inserts.
    ///
    /// Übergang: ohne Aufrufer außerhalb des Crates, Entfernung bzw. Ersatz mit Rückfrage E-3.
    #[doc(hidden)]
    pub fn open_segment(
        dir: &Path,
        segment_id: u64,
        flat_threshold: usize,
        tail_limit: usize,
    ) -> Result<Self> {
        let path = dir.join(format!("vec_seg_{segment_id:08}.bin"));
        let data = zeroize::Zeroizing::new(
            std::fs::read(&path)
                .map_err(|e| VectorError::Io(format!("Failed to read segment: {e}")))?,
        );
        let bytes: &[u8] = &data;

        let header = parse_segment_header(bytes)?;
        let payload = bytes
            .get(SEGMENT_HEADER_SIZE..)
            .ok_or_else(|| VectorError::Io("Segment payload missing".into()))?;
        let actual_hash = blake3::hash(payload);
        if actual_hash.as_bytes() != &header.payload_blake3 {
            return Err(VectorError::Io("Segment BLAKE3 checksum mismatch".into()));
        }

        let mut index = Self::new(VectorConfig {
            metric: header.metric,
            flat_threshold,
            tail_limit: usize::MAX,
            ..VectorConfig::new(header.metric)
        });
        let dim = usize::try_from(header.dimension)
            .map_err(|_| VectorError::Index("Segment dimension overflows usize".into()))?;
        if dim == 0 || header.vector_count == 0 {
            index.config.tail_limit = tail_limit;
            return Ok(index);
        }

        let record_bytes = 4usize
            .checked_add(
                dim.checked_mul(4)
                    .ok_or_else(|| VectorError::Io("Segment record size overflow".into()))?,
            )
            .ok_or_else(|| VectorError::Io("Segment record size overflow".into()))?;
        let count_usize = usize::try_from(header.vector_count)
            .map_err(|_| VectorError::Io("Segment count overflows usize".into()))?;
        let expected_len = count_usize
            .checked_mul(record_bytes)
            .ok_or_else(|| VectorError::Io("Segment payload size overflow".into()))?;
        if payload.len() != expected_len {
            return Err(VectorError::Io(format!(
                "Segment payload length mismatch: expected {expected_len}, got {}",
                payload.len()
            )));
        }

        let mut vec_buf = vec![0.0f32; dim];
        for i in 0..count_usize {
            let offset = i.saturating_mul(record_bytes);
            let slot_bytes = payload
                .get(offset..offset.saturating_add(4))
                .ok_or_else(|| VectorError::Io("Segment slot truncated".into()))?;
            let slot_u32 = u32::from_le_bytes(
                slot_bytes
                    .try_into()
                    .map_err(|_| VectorError::Io("Invalid slot bytes".into()))?,
            );
            for (d, dst) in vec_buf.iter_mut().enumerate() {
                let f_off = offset.saturating_add(4).saturating_add(d.saturating_mul(4));
                let f_bytes = payload
                    .get(f_off..f_off.saturating_add(4))
                    .ok_or_else(|| VectorError::Io("Segment vector truncated".into()))?;
                *dst = f32::from_le_bytes(
                    f_bytes
                        .try_into()
                        .map_err(|_| VectorError::Io("Invalid f32 bytes".into()))?,
                );
            }
            // Mit `tail_limit = usize::MAX` kann hier kein `TailFull` entstehen.
            let _inserted = index.insert(ChunkSlot(slot_u32), &vec_buf)?;
        }

        index.config.tail_limit = tail_limit;
        Ok(index)
    }
}

/// Einfache Fassade für Tests, Beispiele und Benchmarks: ein Schreiber, der nach jeder
/// Änderung selbst sucht (`PLAN` §5.2). Nebenläufige Leser nutzen [`VectorWriter::reader`].
///
/// Ohne Tail-Grenze: Aufrufer bauen den HNSW-Präfix selbst mit [`Self::build_hnsw_prefix`].
pub struct VectorIndex {
    writer: VectorWriter,
}

impl VectorIndex {
    /// Erzeugt einen neuen `VectorIndex` mit gegebener Metrik und Umschaltgrenze.
    pub fn new(metric: DistanceMetric, flat_threshold: usize) -> Self {
        Self {
            writer: VectorWriter::new(VectorConfig {
                flat_threshold,
                tail_limit: usize::MAX,
                ..VectorConfig::new(metric)
            }),
        }
    }

    /// Erzeugt einen `VectorIndex` mit der Standard-Umschaltgrenze [`DEFAULT_FLAT_THRESHOLD`].
    pub fn with_default_threshold(metric: DistanceMetric) -> Self {
        Self::new(metric, DEFAULT_FLAT_THRESHOLD)
    }

    /// Siehe [`VectorWriter::insert`].
    pub fn insert(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<()> {
        match self.writer.insert(slot, vector)? {
            InsertOutcome::Inserted => Ok(()),
            InsertOutcome::TailFull => Err(VectorError::Index(
                "Tail voll trotz unbegrenzter Fassaden-Konfiguration".into(),
            )),
        }
    }

    /// Zieht `slot` zurück, ohne den Graphen neu zu bauen (`I-VEC-4`). Den Neuaufbau ab
    /// 20 % gelöschter Knoten plant der Aufrufer über [`VectorWriter::plan_build`] bzw.
    /// ruft [`Self::build_hnsw_upto`].
    pub fn delete(&mut self, slot: ChunkSlot) -> Result<()> {
        self.writer.retire(slot)
    }

    /// Baut den Graphen im Aufruf über `[0, upto)` und veröffentlicht ihn.
    pub fn build_hnsw_upto(&mut self, upto: u32) -> Result<()> {
        let Some(job) = self.writer.build_job(upto) else {
            return Ok(());
        };
        match self
            .writer
            .publish_build(job.run(&AtomicBool::new(false))?)?
        {
            PublishOutcome::Published => Ok(()),
            PublishOutcome::Stale => Err(VectorError::Conflict(
                "Aufbau veraltet trotz exklusivem Schreiber".into(),
            )),
        }
    }

    /// Anzahl der bereits vom HNSW-Präfix abgedeckten Vektoren.
    #[inline]
    pub fn hnsw_covered(&self) -> usize {
        self.writer.hnsw_covered()
    }

    /// Gesamtanzahl gespeicherter Vektoren.
    #[inline]
    pub fn len(&self) -> usize {
        self.writer.len()
    }

    /// Kennzahlen des Arbeitsstands (siehe [`VectorWriter::stats`]).
    pub fn stats(&self) -> VectorStats {
        self.writer.stats()
    }

    /// `true`, wenn noch kein Vektor eingefügt wurde.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.writer.is_empty()
    }

    /// Aktuelle Umschaltgrenze `flat_threshold`.
    #[inline]
    pub fn flat_threshold(&self) -> usize {
        self.writer.config().flat_threshold
    }

    /// Persistiert das Vektorsegment, siehe [`VectorWriter::flush_segment`].
    ///
    /// Übergang: ohne Aufrufer außerhalb des Crates, Entfernung bzw. Ersatz mit Rückfrage E-3.
    #[doc(hidden)]
    pub fn flush_segment(&self, dir: &Path, segment_id: u64) -> Result<PathBuf> {
        self.writer.flush_segment(dir, segment_id)
    }

    /// Öffnet ein Segment ohne HNSW-Neuaufbau, siehe [`VectorWriter::open_segment`].
    ///
    /// Übergang: ohne Aufrufer außerhalb des Crates, Entfernung bzw. Ersatz mit Rückfrage E-3.
    #[doc(hidden)]
    pub fn open_segment(dir: &Path, segment_id: u64, flat_threshold: usize) -> Result<Self> {
        Ok(Self {
            writer: VectorWriter::open_segment(dir, segment_id, flat_threshold, usize::MAX)?,
        })
    }

    /// Rein lesende Suche im aktuellen Stand (`I-VEC-1`, `I-VEC-2`, `I-VEC-3`).
    pub fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>> {
        self.writer.search(req)
    }

    /// Wie [`Self::search`], schreibt nach `out` und nutzt `scratch` wieder (`VEC-WP-23`).
    pub fn search_into(
        &self,
        req: &SearchRequest<'_>,
        scratch: &mut SearchScratch,
        out: &mut Vec<(ChunkSlot, f32)>,
    ) -> Result<()> {
        self.writer.work.search_into(req, scratch, out)
    }
}

#[cfg(test)]
mod compact_tests {
    use super::*;
    use crate::segmented_hnsw::BUILT_NODES;

    const N: u32 = 300;

    fn vector(i: u32) -> Vec<f32> {
        (0..16u32)
            .map(|d| ((i * 37 + d * 11) as f32 * 0.123).sin() + (i as f32 * 0.017).cos())
            .collect()
    }

    fn built_writer() -> VectorWriter {
        let mut w = VectorWriter::new(VectorConfig {
            flat_threshold: 8,
            tail_limit: usize::MAX,
            ..VectorConfig::new(DistanceMetric::Euclidean)
        });
        for i in 0..N {
            assert_eq!(
                w.insert(ChunkSlot(i), &vector(i)).unwrap(),
                InsertOutcome::Inserted
            );
        }
        let built = w
            .build_job(N)
            .unwrap()
            .run(&AtomicBool::new(false))
            .unwrap();
        assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
        w
    }

    /// Dichte Umnummerierung aller Slots außer jedem `drop_every`-ten.
    fn dense_map(drop_every: u32) -> (Vec<u32>, RoaringBitmap, Vec<u32>) {
        let mut map = vec![u32::MAX; N as usize];
        let mut keep = RoaringBitmap::new();
        let mut new_to_old = Vec::new();
        for old in (0..N).filter(|i| i % drop_every != 0) {
            map[old as usize] = new_to_old.len() as u32;
            keep.insert(old);
            new_to_old.push(old);
        }
        (map, keep, new_to_old)
    }

    fn ids(w: &VectorWriter, query: &[f32], allowed: &RoaringBitmap) -> Vec<u32> {
        w.search(&SearchRequest::new(query, 5, allowed).with_ef(N as usize))
            .unwrap()
            .into_iter()
            .map(|(slot, _)| slot.0)
            .collect()
    }

    #[test]
    fn umschluesseln_uebernimmt_den_graphen_ohne_neue_knoten() {
        let old = built_writer();
        let (map, keep, new_to_old) = dense_map(20);
        BUILT_NODES.with(|n| n.set(0));
        let new = old.compact_into(&map, &keep).unwrap();

        let live = new_to_old.len();
        assert_eq!(new.stats().covered as usize, live);
        assert_eq!(new.stats().tail_len, 0);
        assert!(new.plan_build().is_none());
        // Auch ein erzwungener Aufbau fügt nichts ein.
        let job = new.build_job(live as u32).unwrap();
        let _built = job.run(&AtomicBool::new(false)).unwrap();
        assert_eq!(BUILT_NODES.with(std::cell::Cell::get), 0);

        let all: RoaringBitmap = (0..live as u32).collect();
        for q in [1u32, 77, 150, 299] {
            let query = vector(q);
            let got: Vec<u32> = ids(&new, &query, &all)
                .into_iter()
                .map(|slot| new_to_old[slot as usize])
                .collect();
            assert_eq!(got, ids(&old, &query, &keep), "Anfrage {q}");
        }
    }

    #[test]
    fn stark_ausgeduenntes_segment_faellt_in_den_tail() {
        let old = built_writer();
        let (map, keep, new_to_old) = dense_map(3);
        let new = old.compact_into(&map, &keep).unwrap();
        assert_eq!(new.stats().covered, 0);
        assert_eq!(new.stats().tail_len, new_to_old.len());
    }

    #[test]
    fn luecken_in_der_abbildung_sind_typisierte_fehler() {
        let old = built_writer();
        let (mut map, keep, _) = dense_map(20);
        map[1] = u32::MAX;
        assert_eq!(
            old.compact_into(&map, &keep).err(),
            Some(VectorError::SlotMapMissing { old_slot: 1 })
        );
        map[1] = map[2];
        assert_eq!(
            old.compact_into(&map, &keep).err(),
            Some(VectorError::SlotMapDuplicate {
                old_slot: 2,
                new_slot: map[2]
            })
        );
    }
}
