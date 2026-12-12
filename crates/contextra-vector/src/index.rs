//! Einheitlicher Vektorindex: `FlatIndex` bis `flat_threshold`, darüber
//! `HNSW([0, covered)) ∪ Flat(tail)` (SPEC §8.3, `D-70`, `A-03`, `A-04`).
//!
//! Sichtbarkeit und Snapshots liegen nicht in diesem Crate, sondern kommen
//! ausschließlich als `&RoaringBitmap` (`allowed`) aus `QueryScope` (`I-VEC-1`).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use crate::types::MAX_SEARCH_K;
use roaring::RoaringBitmap;

use crate::error::{Result, VectorError};
use crate::flat::FlatIndex;
use crate::hnsw::types::DEFAULT_LAYER_SEED;
use crate::hnsw::{HnswConfig, HnswIndex, HNSW_REBUILD_DELETION_RATIO};
use crate::publish::PublishCell;
use crate::types::{layer_rng, ChunkSlot, DistanceMetric};

/// Standard-Umschaltgrenze zwischen reinem Flat-Scan und HNSW+Tail (SPEC §8.3, `E-V1`).
pub const DEFAULT_FLAT_THRESHOLD: usize = 20_000;

/// Standardgrenze für den Flat-Tail oberhalb von `flat_threshold` (`D-70`, `E-5`).
pub const DEFAULT_TAIL_LIMIT: usize = 8_192;

/// Konfiguration je Collection; die Engine setzt sie (`PLAN` §10, `E-5`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VectorConfig {
    /// Distanzmetrik.
    pub metric: DistanceMetric,
    /// Bis zu dieser Anzahl Vektoren sucht der Index nur exakt (Flat-Scan).
    pub flat_threshold: usize,
    /// Größte Tail-Länge oberhalb von `flat_threshold`; darüber liefert `insert`
    /// [`InsertOutcome::TailFull`] (Rückstau, `D-55`).
    pub tail_limit: usize,
    /// Seed für die Ebenenwahl im [`BuildJob`]; gleiche Eingabe + Seed ⇒ gleicher Graph.
    pub build_seed: u64,
}

impl VectorConfig {
    /// Konfiguration mit den Standardgrenzen [`DEFAULT_FLAT_THRESHOLD`] und [`DEFAULT_TAIL_LIMIT`].
    pub fn new(metric: DistanceMetric) -> Self {
        Self {
            metric,
            flat_threshold: DEFAULT_FLAT_THRESHOLD,
            tail_limit: DEFAULT_TAIL_LIMIT,
            build_seed: DEFAULT_LAYER_SEED,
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

/// Reiner CPU-Job für den HNSW-Aufbau über `[0, upto)` (`PLAN` §5.3).
///
/// Hält einen Snapshot der Eingabe (geteilte Flat-Seiten), kein I/O, keine Wanduhr.
/// Ergebnis deterministisch für `(Eingabe, build_seed)`. Läuft auf dem Rechen-Pool der Engine.
pub struct BuildJob {
    flat: FlatIndex,
    upto: u32,
    retired: RoaringBitmap,
    metric: DistanceMetric,
    seed: u64,
    generation: u64,
    rewrite_seq: u64,
}

/// Prüfintervall für das `cancel`-Flag in [`BuildJob::run`].
const CANCEL_CHECK_INTERVAL: usize = 64;

impl BuildJob {
    /// Baut den Graphen aus den Roh-`f32` aller nicht zurückgezogenen Slots `< upto`.
    ///
    /// Prüft `cancel` alle [`CANCEL_CHECK_INTERVAL`] Vektoren; ein Abbruch liefert
    /// [`VectorError::Cancelled`] und lässt den Schreiber unverändert.
    pub fn run(self, cancel: &AtomicBool) -> Result<BuiltGraph> {
        let hnsw = HnswIndex::try_new_with_rng(
            HnswConfig {
                dimension: self.flat.dimension(),
                distance_metric: self.metric,
                ..HnswConfig::default()
            },
            Arc::new(layer_rng(self.seed)),
        )?;
        let input = self
            .flat
            .slots_from(0)
            .take_while(|&slot| slot < self.upto)
            .filter(|&slot| !self.retired.contains(slot));
        let mut graph_len = 0usize;
        for (i, slot) in input.enumerate() {
            if i % CANCEL_CHECK_INTERVAL == 0 && cancel.load(Ordering::Relaxed) {
                return Err(VectorError::Cancelled);
            }
            if let Some(vector) = self.flat.get_raw_vector(ChunkSlot(slot)) {
                hnsw.insert_sync(ChunkSlot(slot), vector)?;
                graph_len = graph_len.saturating_add(1);
            }
        }
        Ok(BuiltGraph {
            hnsw,
            graph_len,
            upto: self.upto,
            retired: self.retired,
            generation: self.generation,
            rewrite_seq: self.rewrite_seq,
        })
    }

    /// Obere Grenze (exklusiv) der Eingabe.
    pub fn upto(&self) -> u32 {
        self.upto
    }
}

/// Fertiger Graph aus [`BuildJob::run`]; wird über [`VectorWriter::publish_build`] aktiv.
pub struct BuiltGraph {
    hnsw: HnswIndex,
    graph_len: usize,
    upto: u32,
    retired: RoaringBitmap,
    generation: u64,
    rewrite_seq: u64,
}

/// Suchanfrage für [`VectorIndex::search`] (abgestimmt mit `contextra-engine`).
#[derive(Debug, Clone, Copy)]
pub struct SearchRequest<'a> {
    /// Suchvektor in `f32`.
    pub query: &'a [f32],
    /// Maximale Anzahl zurückgegebener Treffer.
    pub k: usize,
    /// Sichtbare Slots aus `QueryScope` (`I-VEC-1`: Treffer ⊆ `allowed`).
    pub allowed: &'a RoaringBitmap,
    /// Optionales `ef_search` für den HNSW-Anteil.
    pub ef: Option<usize>,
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
        }
    }

    /// Setzt ein explizites `ef_search` für den HNSW-Beschleuniger; effektiv gilt `max(ef, 2·k)`.
    #[inline]
    pub fn with_ef(mut self, ef: usize) -> Self {
        self.ef = Some(ef);
        self
    }
}

/// Untergrenze für `ef_search` bei Kandidatensuchen, deren Treffer danach fusioniert werden.
///
/// Gemessen (`evidence/2026-12-12-hnsw-recall/`): bei 128 d, Zufallsvektoren, Kosinus liegt
/// Recall@10 mit ef=200 bei 0,82 (22k) bzw. 0,77 (30k), mit ef=800 bei 0,99 bzw. 0,98.
pub const RECALL_EF_FLOOR: usize = 800;

/// Empfohlenes `ef_search` für `k` Kandidaten: `max(4·k, RECALL_EF_FLOOR)`.
#[must_use]
pub fn recommended_ef(k: usize) -> usize {
    k.saturating_mul(4).max(RECALL_EF_FLOOR)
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
pub fn parse_segment_header(bytes: &[u8]) -> Result<SegmentHeader> {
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

/// Ergebnisvertrag (`VEC-WP-24`): gleiche Ablehnung auf allen Suchpfaden, unabhängig vom
/// Inhalt von `allowed`.
fn validate_request(req: &SearchRequest<'_>) -> Result<()> {
    if req.k == 0 || req.k > MAX_SEARCH_K {
        return Err(VectorError::InvalidInput(format!(
            "k muss zwischen 1 und {MAX_SEARCH_K} liegen, ist {}",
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
    hnsw: Option<Arc<HnswIndex>>,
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
}

impl View {
    fn empty(flat_threshold: usize) -> Self {
        Self {
            flat: None,
            hnsw: None,
            covered: 0,
            tail_len: 0,
            retired_in_graph: 0,
            graph_len: 0,
            flat_threshold,
            acorn_fallbacks: Arc::new(AtomicU64::new(0)),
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
        validate_request(req)?;
        let Some(ref flat) = self.flat else {
            return Ok(Vec::new());
        };
        flat.check_dimension(req.query)?;
        if req.allowed.is_empty() {
            return Ok(Vec::new());
        }

        let allowed_count = usize::try_from(req.allowed.len()).unwrap_or(usize::MAX);
        let hnsw = match self.hnsw {
            Some(ref hnsw)
                if self.len() > self.flat_threshold
                    && allowed_count > self.flat_threshold
                    && self.covered > 0 =>
            {
                hnsw
            }
            _ => return flat.search(req.query, req.k, req.allowed),
        };

        let mut allowed_hnsw = req.allowed.clone();
        allowed_hnsw.remove_range(self.covered..);
        let mut results = Vec::with_capacity(req.k.saturating_mul(2));

        if !allowed_hnsw.is_empty() {
            let hits = hnsw.search_allowed_sync(req.query, req.k, &allowed_hnsw, req.ef)?;
            let expected = usize::try_from(allowed_hnsw.len())
                .unwrap_or(usize::MAX)
                .min(req.k);
            if hits.len() < expected {
                self.acorn_fallbacks.fetch_add(1, Ordering::Relaxed);
                return flat.search(req.query, req.k, req.allowed);
            }
            results.extend(hits);
        }

        let mut allowed_tail = allowed_hnsw;
        allowed_tail.clear();
        allowed_tail |= req.allowed;
        allowed_tail.remove_range(..self.covered);
        if !allowed_tail.is_empty() {
            results.extend(flat.search(req.query, req.k, &allowed_tail)?);
        }

        // Präfix und Tail sind disjunkt; es gibt keine Doppelten.
        results.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        results.truncate(req.k);
        Ok(results)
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
        let flat = match self.work.flat.as_mut() {
            Some(f) => f,
            None => self
                .work
                .flat
                .insert(FlatIndex::new(vector.len(), self.config.metric)?),
        };
        let is_new = flat.get_raw_vector(slot).is_none();
        if !is_new || slot.0 < flat.next_slot() {
            // Kein reines Anhängen: ein laufender Aufbau könnte diesen Slot schon gelesen haben.
            self.rewrite_seq = self.rewrite_seq.wrapping_add(1);
        }
        if is_new
            && flat.len() >= self.config.flat_threshold
            && self.work.tail_len >= self.config.tail_limit
        {
            return Ok(InsertOutcome::TailFull);
        }
        flat.insert(slot, vector)?;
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
                .is_some_and(|flat| flat.get_raw_vector(slot).is_some());
        if in_graph {
            self.work.retired_in_graph = self.work.retired_in_graph.saturating_add(1);
        }
        Ok(())
    }

    /// Plant einen Aufbau über alle Slots, wenn der Tail die halbe Grenze erreicht hat
    /// (oberhalb `flat_threshold`) oder der Graph 20 % gelöschte Knoten trägt.
    pub fn plan_build(&self) -> Option<BuildJob> {
        let flat = self.work.flat.as_ref()?;
        let tail_due = flat.len() > self.config.flat_threshold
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
        Some(BuildJob {
            flat: flat.clone(),
            upto,
            retired: self.retired.clone(),
            metric: self.config.metric,
            seed: self.config.build_seed,
            generation: self.generation,
            rewrite_seq: self.rewrite_seq,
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
            .filter(|&slot| flat.get_raw_vector(ChunkSlot(slot)).is_some())
            .count();
        self.work.tail_len = flat.slots_from(built.upto).count();
        self.work.covered = built.upto;
        self.work.retired_in_graph = retired_in_graph;
        self.work.graph_len = built.graph_len;
        self.work.hnsw = Some(Arc::new(built.hnsw));
        self.generation = self.generation.wrapping_add(1);
        self.publish();
        Ok(PublishOutcome::Published)
    }

    /// Gespeicherter `f32`-Rohvektor von `slot` im Arbeitsstand (zum Umschlüsseln und Einfrieren).
    pub fn raw_vector(&self, slot: ChunkSlot) -> Option<&[f32]> {
        self.work.flat.as_ref()?.get_raw_vector(slot)
    }

    /// Belegte Slots des Arbeitsstandes in aufsteigender Reihenfolge.
    pub fn slots(&self) -> impl Iterator<Item = u32> + '_ {
        self.work.flat.iter().flat_map(|flat| flat.slots_from(0))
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
        let dest = dir.join(format!("vec_seg_{segment_id:08}.bin"));
        let dim = self.work.flat.as_ref().map_or(0, FlatIndex::dimension);
        let dim_u32 =
            u32::try_from(dim).map_err(|_| VectorError::Index("Dimension overflows u32".into()))?;
        let metric_tag: u8 = match self.config.metric {
            DistanceMetric::Cosine => 0,
            DistanceMetric::Euclidean => 1,
            DistanceMetric::DotProduct => 2,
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
        let file = std::fs::File::open(&path)
            .map_err(|e| VectorError::Io(format!("Failed to open segment: {e}")))?;

        let mapped = crate::persistence::mmap::map_file(&file)
            .map_err(|e| VectorError::Io(format!("Failed to map segment: {e}")))?;
        let bytes: &[u8] = &mapped;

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
}
