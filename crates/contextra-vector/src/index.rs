//! Einheitlicher Vektorindex: `FlatIndex` bis `flat_threshold`, darüber
//! `HNSW([0, covered)) ∪ Flat(tail)` (SPEC §8.3, `D-70`, `A-03`, `A-04`).
//!
//! Sichtbarkeit und Snapshots liegen nicht in diesem Crate, sondern kommen
//! ausschließlich als `&RoaringBitmap` (`allowed`) aus `QueryScope` (`I-VEC-1`).

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use crate::types::LOCAL_MAX_SEARCH_K;
use roaring::RoaringBitmap;

use crate::build_pool::{BuildExecutor, BuildTask, ScopedThreads};
use crate::distance::validate_and_norm_sq_checked;
use crate::error::{Result, VectorError};
use crate::flat::{check_slot_gap, FlatIndex, Rescore, RescoreReader, DEFAULT_RESCORE_FACTOR};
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
    /// `false` (SQ8-only, `B-360`, `B-350`): nur SQ8-Codes, die Flat-Index und HNSW-Segmente
    /// teilen. [`VectorWriter::raw_vector`] liefert nichts.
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
    /// Obere Grenze des HNSW: Slots ab `covered` liegen im Flat-Tail, nach `compact_into`
    /// auch Lücken darunter.
    pub covered: u32,
    /// Vektoren im Flat-Tail.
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
    prev_holes: Arc<RoaringBitmap>,
    prev_segments: Vec<Arc<ImmutableHnswSegment>>,
    retired: RoaringBitmap,
    seed: u64,
    writer: Arc<()>,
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
    Build { seed: u64, slots: Vec<ChunkSlot> },
}

impl BuildUnit {
    fn len(&self) -> usize {
        match self {
            Self::Keep(seg) => seg.len,
            Self::Build { slots, .. } => slots.len(),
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

    /// Sammelt alle nicht zurückgezogenen Slots im Bereich `[start, end)`.
    fn collect_slots(&self, start: u32, end: u32, cancel: &AtomicBool) -> Result<Vec<ChunkSlot>> {
        let mut slots = Vec::new();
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
            slots.push(ChunkSlot(slot));
        }
        Ok(slots)
    }

    /// Plant die Segmente über `[0, upto)`, ohne etwas zu bauen: Reihenfolge und Zuschnitt
    /// stehen damit vor dem Aufbau fest, und kein Segment wird zweimal gebaut.
    ///
    /// - Gültige Segmente für `[0, prev_covered)` werden übernommen; neu hinzu kommen nur
    ///   die Lücken zwischen ihnen und der Tail `[prev_covered, upto)`.
    /// - Überschreitet der Tombstone-Anteil eines Segments
    ///   [`SEGMENT_TOMBSTONE_REBUILD_RATIO`], wird nur dieses Segment neu gebaut.
    /// - Benachbarte gleich große Tiers werden über [`plan_adjacent_merge`] zusammengeführt.
    fn plan_units(&self, cancel: &AtomicBool) -> Result<Vec<BuildUnit>> {
        let reuse_prev = self.prev_covered > 0
            && self.prev_covered <= self.upto
            && !self.prev_segments.is_empty();
        let mut units = Vec::new();
        let new_from = if reuse_prev {
            let mut cursor = 0u32;
            for (seg_idx, seg) in self.prev_segments.iter().enumerate() {
                let gap: Vec<ChunkSlot> = self
                    .prev_holes
                    .iter()
                    .skip_while(|&slot| slot < cursor)
                    .take_while(|&slot| slot < seg.slot_min)
                    .filter(|&slot| !self.retired.contains(slot))
                    .map(ChunkSlot)
                    .collect();
                if !gap.is_empty() {
                    units.push(BuildUnit::Build {
                        seed: self.seed.wrapping_add(u64::from(cursor)),
                        slots: gap,
                    });
                }
                cursor = seg.slot_max.saturating_add(1);
                let retired_in_seg = seg.retired_nodes(&self.retired);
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
                    let slots =
                        self.collect_slots(seg.slot_min, seg.slot_max.saturating_add(1), cancel)?;
                    if !slots.is_empty() {
                        units.push(BuildUnit::Build {
                            seed: self.seed.wrapping_add(seg_idx as u64),
                            slots,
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
            let slots = self.collect_slots(new_from, self.upto, cancel)?;
            if !slots.is_empty() {
                units.push(BuildUnit::Build {
                    seed: self.seed.wrapping_add(u64::from(new_from)),
                    slots,
                });
            }
        }

        loop {
            let sizes: Vec<usize> = units.iter().map(BuildUnit::len).collect();
            let Some(merge_idx) = plan_adjacent_merge(&sizes) else {
                return Ok(units);
            };
            let mut slots = Vec::new();
            for unit in units.iter().skip(merge_idx).take(2) {
                match unit {
                    BuildUnit::Keep(seg) => slots.extend(self.collect_slots(
                        seg.slot_min,
                        seg.slot_max.saturating_add(1),
                        cancel,
                    )?),
                    BuildUnit::Build { slots: own, .. } => slots.extend_from_slice(own),
                }
            }
            let merged = BuildUnit::Build {
                seed: self.seed.wrapping_add(merge_idx as u64),
                slots,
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
        let units = self.plan_units(cancel)?;
        let pending = units
            .iter()
            .filter(|u| matches!(u, BuildUnit::Build { .. }))
            .count();
        let build = |seed: u64, slots: &[ChunkSlot], exec: &dyn BuildExecutor| {
            ImmutableHnswSegment::build_on(&self.flat, seed, slots, exec, Some(cancel))
                .map(Arc::new)
        };

        let mut built: Vec<Option<Result<Arc<ImmutableHnswSegment>>>> =
            units.iter().map(|_| None).collect();
        let mut tasks: Vec<BuildTask<'_>> = Vec::new();
        for (unit, out) in units.iter().zip(built.iter_mut()) {
            match unit {
                BuildUnit::Keep(seg) => *out = Some(Ok(Arc::clone(seg))),
                BuildUnit::Build { seed, slots } if pending == 1 => {
                    *out = Some(build(*seed, slots, executor));
                }
                BuildUnit::Build { seed, slots } => {
                    let build = &build;
                    tasks.push(Box::new(move || {
                        *out = Some(build(*seed, slots, &ScopedThreads(1)));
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
            writer: self.writer,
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

    let n_samples = sample_count
        .min(MAX_CALIBRATION_SAMPLES)
        .min(live_prefix.len())
        .max(1);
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
    const EF_GRID: [usize; 6] = [32, 64, RECALL_EF_FLOOR, 200, 400, MAX_CALIBRATED_EF];

    let mut flat_scratch = crate::flat::FlatScratch::default();
    let mut hnsw_scratch = crate::hnsw::HnswScratch::default();
    let mut truth_buf = Vec::new();
    let mut hnsw_buf = Vec::new();

    // Stichproben sind gespeicherte Vektoren: beim Verlassen nullen.
    let mut q = zeroize::Zeroizing::new(Vec::new());
    let mut truths: Vec<Vec<ChunkSlot>> = Vec::with_capacity(samples.len());
    for &slot in &samples {
        if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
            return Err(VectorError::Cancelled);
        }
        if flat.vector_into(ChunkSlot(slot), &mut q) {
            // Selbsttreffer aus Wahrheit und Ergebnis ausschließen (V-05).
            let had_self = allowed.remove(slot);
            flat.search_range_into(&q, CALIB_K, &allowed, 0, &mut flat_scratch, &mut truth_buf)?;
            if had_self {
                allowed.insert(slot);
            }
            truths.push(truth_buf.iter().map(|(s, _)| *s).collect());
        } else {
            truths.push(Vec::new());
        }
    }

    let mut chosen_ef = MAX_CALIBRATED_EF;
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
            if flat.vector_into(ChunkSlot(slot), &mut q) {
                let had_self = allowed.remove(slot);
                let req = SearchRequest::new(&q, CALIB_K, &allowed).with_ef(cand_ef);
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

/// Größte Stichprobe und größtes Gitter-`ef` der Kalibrierung; ein geladenes Zertifikat darüber
/// stammt nicht von ihr.
pub(crate) const MAX_CALIBRATION_SAMPLES: usize = 200;
pub(crate) const MAX_CALIBRATED_EF: usize = 800;

/// Fertiger Graph aus [`BuildJob::run`]; wird über [`VectorWriter::publish_build`] aktiv.
pub struct BuiltGraph {
    segments: Vec<Arc<ImmutableHnswSegment>>,
    graph_len: usize,
    upto: u32,
    writer: Arc<()>,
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
pub(crate) struct View {
    pub(crate) flat: Option<FlatIndex>,
    pub(crate) segments: Vec<Arc<ImmutableHnswSegment>>,
    /// Grenze dieses Standes: Slots `< covered` außerhalb von `holes` sucht der HNSW, alles
    /// andere der Flat-Tail.
    /// Slots, die der Graph erst nach dem Snapshot aufnimmt, liegen für den Snapshot
    /// oberhalb seiner Grenze und bleiben damit im Tail.
    pub(crate) covered: u32,
    /// Belegte Slots unter `covered` ohne Segment (nach `compact_into`, `B-366`).
    pub(crate) holes: Arc<RoaringBitmap>,
    /// Vektoren ab `covered` und in `holes`.
    pub(crate) tail_len: usize,
    pub(crate) retired_in_graph: usize,
    /// Knotenzahl des Graphen; Bezugsgröße der Löschschwelle.
    pub(crate) graph_len: usize,
    pub(crate) flat_threshold: usize,
    /// Gemeinsamer Zähler aller Stände eines Schreibers (`clone` teilt ihn).
    pub(crate) acorn_fallbacks: Arc<AtomicU64>,
    /// Optionales Zertifikat über das selbstkalibrierte `ef_search` (`VEC-WP-61`).
    pub(crate) ef_cert: Option<EfCertificate>,
}

impl View {
    fn empty(flat_threshold: usize) -> Self {
        Self {
            flat: None,
            segments: Vec::new(),
            covered: 0,
            holes: Arc::default(),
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

        // Mit Lücken sucht der Tail ab 0, aber nur über Lücken und Slots ab `covered`.
        let (tail_allowed, tail_from) = if self.holes.is_empty() {
            (Cow::Borrowed(req.allowed), self.covered)
        } else {
            let mut tail = req.allowed.clone();
            tail.remove_range(..self.covered);
            tail |= req.allowed & &*self.holes;
            (Cow::Owned(tail), 0)
        };
        if !halted && tail_allowed.range_cardinality(tail_from..flat.next_slot()) > 0 {
            flat.candidates_into(
                valid,
                pool,
                &tail_allowed,
                tail_from,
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
    pub(crate) work: View,
    pub(crate) published: PublishCell<View>,
    pub(crate) config: VectorConfig,
    /// Zurückgezogene Slots (Retire); ein neuer Aufbau lässt sie aus.
    pub(crate) retired: RoaringBitmap,
    /// Unterscheidet Schreiber: Jeder beginnt mit `generation = 0`, auch der aus
    /// [`Self::compact_into`] mit neuen Slot-Nummern.
    identity: Arc<()>,
    /// Zählt veröffentlichte Aufbauten; ein `BuiltGraph` mit anderer Generation ist veraltet.
    pub(crate) generation: u64,
    /// Zählt Überschreibungen bestehender Slots; ändert sich der Zähler während eines
    /// Aufbaus, passt dessen Eingabe nicht mehr.
    pub(crate) rewrite_seq: u64,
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
            identity: Arc::new(()),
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
        let next_slot = self.work.flat.as_ref().map_or(0, FlatIndex::next_slot);
        check_slot_gap(slot.0, next_slot)?;
        if let Some(flat) = &self.work.flat {
            flat.check_dimension(vector)?;
        }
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
        if is_new
            && flat.len() >= resolve_flat_threshold(self.config.flat_threshold, flat.dimension())
            && self.work.tail_len >= self.config.tail_limit
        {
            return Ok(InsertOutcome::TailFull);
        }
        flat.insert_validated(slot, valid)?;
        // Ein wieder belegter Slot darf im nächsten Aufbau nicht fehlen.
        self.retired.remove(slot.0);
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
            && !self.work.holes.contains(slot.0)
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
            prev_holes: Arc::clone(&self.work.holes),
            prev_segments: self.work.segments.clone(),
            retired: self.retired.clone(),
            seed: self.config.build_seed,
            writer: Arc::clone(&self.identity),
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
        if !Arc::ptr_eq(&built.writer, &self.identity)
            || built.generation != self.generation
            || built.rewrite_seq != self.rewrite_seq
        {
            return Ok(PublishOutcome::Stale);
        }
        let Some(ref flat) = self.work.flat else {
            return Ok(PublishOutcome::Stale);
        };
        // Zählt auch Retires, deren Knoten in übernommenen Segmenten liegen (`I-VEC-4`).
        let retired_in_graph = built.segments.iter().fold(0usize, |acc, seg| {
            acc.saturating_add(seg.retired_nodes(&self.retired))
        });
        self.work.tail_len = flat.slots_from(built.upto).count();
        self.work.covered = built.upto;
        self.work.holes = Arc::default();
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
                    &(&self.retired | &*self.work.holes),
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

    /// Gespeicherter `f32`-Rohvektor von `slot` im Arbeitsstand.
    pub fn raw_vector(&self, slot: ChunkSlot) -> Option<&[f32]> {
        self.work.flat.as_ref()?.get_raw_vector(slot)
    }

    /// Belegte Slots des Arbeitsstandes in aufsteigender Reihenfolge.
    pub fn slots(&self) -> impl Iterator<Item = u32> + '_ {
        self.work.flat.iter().flat_map(|flat| flat.slots_from(0))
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
    /// stärker ausgedünntes zu übernehmen, verschöbe den Neubau nur. Die Slots der übrigen
    /// Segmente liegen im Flat-Tail, bis `plan_build` sie aufnimmt. Beim Drop des alten
    /// Schreibers werden dessen Puffer genullt.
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

    /// Übernimmt jedes Segment in `next`, das unter `old_to_new` genug lebende Knoten hat
    /// und dessen Ziel-Bereich hinter dem zuletzt übernommenen liegt und nur seine Slots
    /// enthält. Belegte Slots davor ohne Segment werden zu Lücken.
    fn carry_segments(
        &self,
        old_to_new: &[u32],
        targets: &RoaringBitmap,
        next: &mut View,
    ) -> Result<()> {
        let mut holes = RoaringBitmap::new();
        for seg in &self.work.segments {
            let (live, total) = seg.index.surviving_nodes(old_to_new);
            if live == 0 {
                continue;
            }
            #[expect(clippy::cast_precision_loss, reason = "Totanteil zur Übernahme")]
            let dead_ratio = total.saturating_sub(live) as f32 / total as f32;
            if dead_ratio > SEGMENT_TOMBSTONE_REBUILD_RATIO {
                continue;
            }
            let mapped = seg.remapped(old_to_new, next.flat.as_ref())?;
            let live = u64::try_from(mapped.len)
                .map_err(|_| VectorError::Index("segment length overflows u64".into()))?;
            if mapped.slot_min < next.covered
                || targets.range_cardinality(mapped.slot_min..=mapped.slot_max) != live
            {
                continue;
            }
            let mut gap = RoaringBitmap::new();
            gap.insert_range(next.covered..mapped.slot_min);
            gap &= targets;
            holes |= gap;
            next.covered = mapped.slot_max.saturating_add(1);
            next.graph_len = next.graph_len.saturating_add(mapped.len);
            next.segments.push(Arc::new(mapped));
        }
        if let Some(flat) = next.flat.as_ref() {
            next.tail_len = flat
                .slots_from(next.covered)
                .count()
                .saturating_add(usize::try_from(holes.len()).unwrap_or(usize::MAX));
        }
        next.holes = Arc::new(holes);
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
        built_with(true)
    }

    fn built_with(store_raw: bool) -> VectorWriter {
        let mut w = VectorWriter::new(VectorConfig {
            store_raw,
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

    /// Knoten eines SQ8-Segments tragen nur ihren Slot, auch nach dem Umschlüsseln.
    fn assert_vectorless(w: &VectorWriter) {
        use crate::hnsw::types::VectorData;
        assert!(!w.work.segments.is_empty());
        for seg in &w.work.segments {
            assert!(seg.index.source().is_some());
            let nodes = seg.index.inner.hot.nodes.read();
            assert!(nodes
                .iter()
                .all(|n| matches!(n.vector, VectorData::Shared(s) if s == n.doc_id)));
        }
    }

    #[test]
    fn sq8_segmente_speichern_keine_vektoren_und_bleiben_nach_umschluesseln_suchbar() {
        let old = built_with(false);
        assert_vectorless(&old);
        let (map, keep, new_to_old) = dense_map(20);
        let new = old.compact_into(&map, &keep).unwrap();
        assert_vectorless(&new);
        assert_eq!(new.stats().covered as usize, new_to_old.len());
        let all: RoaringBitmap = (0..new_to_old.len() as u32).collect();
        for q in [1u32, 77, 150, 299] {
            let got = ids(&new, &vector(q), &all);
            assert_eq!(new_to_old[got[0] as usize], q, "Anfrage {q}: {got:?}");
        }
    }

    /// Die ältesten Daten gehen zuerst: das erste Segment fällt durch, das zweite bleibt.
    #[test]
    fn ausgeduenntes_aeltestes_segment_laesst_die_folgenden_stehen() {
        const FIRST: u32 = 4_200;
        const ALL: u32 = 4_400;
        let mut w = VectorWriter::new(VectorConfig {
            flat_threshold: 8,
            tail_limit: usize::MAX,
            ..VectorConfig::new(DistanceMetric::Euclidean)
        });
        for i in 0..ALL {
            assert_eq!(
                w.insert(ChunkSlot(i), &vector(i)).unwrap(),
                InsertOutcome::Inserted
            );
        }
        for upto in [FIRST, ALL] {
            let job = w.build_job(upto).unwrap();
            let built = job.run(&AtomicBool::new(false)).unwrap();
            assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
        }
        assert_eq!(w.work.segments.len(), 2);

        let new_to_old: Vec<u32> = (0..ALL).filter(|&i| i >= FIRST || i % 5 != 0).collect();
        let mut map = vec![u32::MAX; ALL as usize];
        for (new, &old) in new_to_old.iter().enumerate() {
            map[old as usize] = new as u32;
        }
        let keep: RoaringBitmap = new_to_old.iter().copied().collect();
        BUILT_NODES.with(|n| n.set(0));
        let mut new = w.compact_into(&map, &keep).unwrap();
        assert_eq!(BUILT_NODES.with(std::cell::Cell::get), 0);

        let live = new_to_old.len();
        let thinned = live - (ALL - FIRST) as usize;
        assert_eq!(new.work.segments.len(), 1, "das zweite Segment bleibt");
        assert_eq!(new.stats().tail_len, thinned);
        assert_eq!(new.hnsw_covered(), (ALL - FIRST) as usize);

        let all: RoaringBitmap = (0..live as u32).collect();
        let check = |w: &VectorWriter| {
            // Ein Slot aus der Lücke und einer aus dem übernommenen Segment.
            for old in [1u32, ALL - 3] {
                let got = ids(w, &vector(old), &all);
                assert_eq!(new_to_old[got[0] as usize], old, "{got:?}");
            }
        };
        check(&new);

        let job = new.build_job(live as u32).unwrap();
        let built = job.run(&AtomicBool::new(false)).unwrap();
        assert_eq!(new.publish_build(built).unwrap(), PublishOutcome::Published);
        assert_eq!(new.stats().tail_len, 0);
        check(&new);
    }

    fn build_and_publish(w: &mut VectorWriter, upto: u32) {
        let job = w.build_job(upto).unwrap();
        let built = job.run(&AtomicBool::new(false)).unwrap();
        assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
    }

    fn filled(n: u32) -> VectorWriter {
        let mut w = VectorWriter::new(VectorConfig {
            flat_threshold: 8,
            tail_limit: usize::MAX,
            ..VectorConfig::new(DistanceMetric::Euclidean)
        });
        for i in 0..n {
            assert_eq!(
                w.insert(ChunkSlot(i), &vector(i)).unwrap(),
                InsertOutcome::Inserted
            );
        }
        w
    }

    /// `B-370`: Die Zählung folgt den Knoten, die wirklich im Graphen liegen.
    #[test]
    fn zurueckgezogene_knoten_zaehlen_nur_solange_sie_im_graphen_liegen() {
        const FIRST: u32 = 5_000;
        const ALL: u32 = 5_200;
        let mut w = filled(ALL);
        build_and_publish(&mut w, FIRST);
        for slot in (0..FIRST).step_by(20) {
            w.retire(ChunkSlot(slot)).unwrap();
        }
        build_and_publish(&mut w, ALL);
        assert_eq!(w.work.segments.len(), 2);
        assert_eq!(w.stats().retired_in_graph, 250, "übernommenes Segment");

        for slot in (1..FIRST).step_by(20).chain((2..FIRST).step_by(50)) {
            w.retire(ChunkSlot(slot)).unwrap();
        }
        build_and_publish(&mut w, ALL);
        assert_eq!(w.stats().retired_in_graph, 0, "ausgedünntes Segment neu");

        BUILT_NODES.with(|n| n.set(0));
        build_and_publish(&mut w, ALL);
        assert_eq!(
            BUILT_NODES.with(std::cell::Cell::get),
            0,
            "kein erneuter Neubau wegen schon ausgelassener Slots"
        );
    }

    /// `B-371`: Ein Graph gehört zu genau dem Schreiber, der ihn geplant hat.
    #[test]
    fn graph_eines_fremden_schreibers_ist_veraltet() {
        let a = filled(20);
        let mut b = filled(20);
        let job = a.build_job(20).unwrap();
        let built = job.run(&AtomicBool::new(false)).unwrap();
        assert_eq!(b.publish_build(built).unwrap(), PublishOutcome::Stale);
        assert_eq!(b.stats().covered, 0);
    }

    /// `B-372`: Ein neu eingefügter Slot gilt nicht länger als zurückgezogen.
    #[test]
    fn einfuegen_hebt_das_zurueckziehen_auf() {
        let mut w = filled(20);
        w.retire(ChunkSlot(20)).unwrap();
        assert_eq!(
            w.insert(ChunkSlot(20), &vector(20)).unwrap(),
            InsertOutcome::Inserted
        );
        build_and_publish(&mut w, 21);
        let all: RoaringBitmap = (0..21u32).collect();
        assert_eq!(ids(&w, &vector(20), &all).first(), Some(&20));
    }

    /// Löschkette: Zurückgezogene Slots kommen auch dann nicht in den neuen Stand, wenn
    /// `keep` und die Suche sie noch zulassen; ihre Graphknoten tragen keine Werte mehr.
    #[test]
    fn zurueckgezogene_slots_ueberleben_das_umschluesseln_nicht() {
        use crate::hnsw::types::VectorData;
        for store_raw in [true, false] {
            let mut old = built_with(store_raw);
            let retired: RoaringBitmap = (0..N).filter(|i| i % 20 == 3).collect();
            for slot in &retired {
                old.retire(ChunkSlot(slot)).unwrap();
            }
            let all: RoaringBitmap = (0..N).collect();
            let identity: Vec<u32> = (0..N).collect();
            let mut new = old.compact_into(&identity, &all).unwrap();
            assert_eq!(new.len(), (u64::from(N) - retired.len()) as usize);
            assert!(!new.work.segments.is_empty(), "Segment übernommen");
            for seg in &new.work.segments {
                for node in seg.index.inner.hot.nodes.read().iter() {
                    if node.doc_id.0 != u32::MAX {
                        assert!(!retired.contains(node.doc_id.0));
                    } else if let VectorData::F32(v) = &node.vector {
                        assert!(v.iter().all(|&x| x == 0.0));
                    }
                }
            }
            let check = |w: &VectorWriter| {
                for slot in &retired {
                    let got = ids(w, &vector(slot), &all);
                    assert_eq!(got.len(), 5, "store_raw={store_raw}");
                    assert!(got.iter().all(|&s| !retired.contains(s)), "{got:?}");
                }
            };
            check(&new);
            build_and_publish(&mut new, N);
            check(&new);
        }
    }

    /// Der alte Stand bleibt während und nach `compact_into` unverändert lesbar; der neue
    /// liefert bitgleiche Distanzen und hält von entfernten Knoten keine Vektorwerte.
    #[test]
    fn umschluesseln_neben_lesern_ist_bitgleich_und_nullt_entfernte_knoten() {
        use crate::hnsw::types::VectorData;
        let old = built_writer();
        let keep: RoaringBitmap = (0..N).filter(|i| i % 20 != 0).collect();
        let mut map = vec![u32::MAX; N as usize];
        for slot in &keep {
            map[slot as usize] = slot + 100;
        }
        let reader = old.reader();
        let query = vector(77);
        let search = |r: &VectorReader, allowed: &RoaringBitmap| -> Vec<(u32, u32)> {
            r.search(&SearchRequest::new(&query, 5, allowed).with_ef(N as usize))
                .unwrap()
                .into_iter()
                .map(|(slot, d)| (slot.0, d.to_bits()))
                .collect()
        };
        let before = search(&reader, &keep);

        let done = AtomicBool::new(false);
        let new = std::thread::scope(|scope| {
            let concurrent = scope.spawn(|| {
                while !done.load(Ordering::Relaxed) {
                    assert_eq!(search(&reader, &keep), before, "alter Stand verändert");
                }
            });
            let new = old.compact_into(&map, &keep);
            done.store(true, Ordering::Relaxed);
            concurrent.join().unwrap();
            new.unwrap()
        });
        assert_eq!(search(&reader, &keep), before);

        let shifted: RoaringBitmap = keep.iter().map(|slot| slot + 100).collect();
        let expected: Vec<(u32, u32)> = before.iter().map(|&(s, d)| (s + 100, d)).collect();
        assert_eq!(search(&new.reader(), &shifted), expected);

        let mut removed = 0;
        for seg in &new.work.segments {
            for node in seg.index.inner.hot.nodes.read().iter() {
                if node.doc_id.0 != u32::MAX {
                    continue;
                }
                removed += 1;
                assert!(
                    matches!(&node.vector, VectorData::F32(v)
                        if v.len() == vector(0).len() && v.iter().all(|&x| x == 0.0)),
                    "entfernter Knoten trägt noch Werte"
                );
            }
        }
        assert_eq!(removed, u64::from(N) - keep.len());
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
