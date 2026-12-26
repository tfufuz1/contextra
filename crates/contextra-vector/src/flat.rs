//! Exakter Flat-Scan über SQ8-Codes mit `f32`-Rescoring als Grundpfad (SPEC §8.3, `D-70`).
//!
//! Bis `flat_threshold` Vektoren je Collection gibt es keinen HNSW-Graphen:
//! `FlatIndex` durchsucht alle erlaubten Slots (`allowed: &RoaringBitmap`) exakt
//! über 8-Bit-quantisierte Codes (SQ8) und berechnet für die Top `max(2·k, 64)`
//! Kandidaten die exakte `f32`-Distanz nach.
//!
//! **SQ8 je Vektor (`F08`, `VEC-WP-20`/`21`).** Jeder Vektor trägt eine eigene affine Kalibrierung
//! `x̂ᵢ = lo + step · cᵢ` mit `lo = min x`, `step = (max x − min x)/255`. Es gibt keinen globalen
//! Bereich, der geclippt werden könnte, und keine Drift. Die Anfrage wird ebenso quantisiert
//! (`q̂ = a + t·d`). Das Skalarprodukt `q̂·x̂` ergibt sich aus `Σ dᵢcᵢ` (SIMD-`u8`-Kernel) plus
//! Zero-Point-Korrektur über `Σc`, `Σd`. Fehlerschranke:
//! `|q·x − q̂·x̂| ≤ (‖q‖₁·s + ‖x‖₁·t + n·s·t/2)/2`; das `f32`-Rescoring der Top `max(2·k, 64)`
//! macht die Rangfolge exakt. Die Codes liegen nur im Speicher (die Persistenz speichert
//! Roh-`f32`), eine Formatänderung auf der Platte entfällt.
//!
//! **Nachbewertung (`B-360`).** Liegt kein `f32` im RAM ([`FlatIndex::new_sq8_only`]), liefert die
//! Suche ohne [`RescoreReader`] die SQ8-Ränge. Mit Reader werden die besten
//! `max(end_k · rescore_factor, 32)` Kandidaten in **einem** gebündelten Lesen geholt und mit
//! `canonical_rescore_distance` neu bewertet. Alle übrigen folgen dahinter in SQ8-Reihenfolge.

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::sync::Arc;

use roaring::RoaringBitmap;

use crate::distance::{try_dot_product_u8, validate_and_norm_sq_checked, ValidatedVec};
use crate::error::{Result, VectorError};
use crate::stop::{StopFn, StopGate};
use crate::types::{ChunkSlot, DistanceMetric};

/// Slots je Seite. Eine Seite ist die Einheit für Copy-on-Write: ein Snapshot teilt alle Seiten,
/// der Schreiber kopiert höchstens die Seite, die ein Leser noch hält (SPEC §6.9, `PLAN` §5.3).
pub const PAGE_SLOTS: usize = 128;

/// Größter erlaubter Abstand eines neuen Slots hinter dem bisher höchsten Slot. Schützt vor
/// unbegrenzter Allokation durch einen fehlerhaften Slot (gleiche Grenze wie die HNSW-Slot-Tabelle).
pub const MAX_SLOT_GAP: u32 = 1 << 20;

/// Weist einen Slot ab, der zu weit hinter `next_slot` liegt ([`MAX_SLOT_GAP`]).
pub(crate) fn check_slot_gap(slot: u32, next_slot: u32) -> Result<()> {
    if slot > next_slot.saturating_add(MAX_SLOT_GAP) {
        return Err(VectorError::InvalidInput(format!(
            "slot {slot} liegt mehr als {MAX_SLOT_GAP} hinter dem höchsten Slot {next_slot}"
        )));
    }
    Ok(())
}

/// Prüft, ob `quantize_into` diese Kalibrierung zu `code` erzeugt haben kann: Fremde Werte
/// dürfen weder Distanzen überlaufen lassen noch den Offset-Term verfälschen (`B-377`).
fn check_calibration(params: Sq8Params, code: &[u8]) -> Result<()> {
    let csum = code
        .iter()
        .fold(0u32, |sum, &c| sum.saturating_add(u32::from(c)));
    #[expect(clippy::cast_precision_loss, reason = "wie in `quantize_into`")]
    let csum = csum as f32;
    let lo = f64::from(params.lo);
    let hi = lo + 255.0 * f64::from(params.step);
    let max_abs = lo.abs().max(hi.abs());
    #[expect(clippy::cast_precision_loss, reason = "Schranke, Rundung unerheblich")]
    let dim = code.len() as f64;
    // Halbe Reserve der Einfügegrenze (B-353): `hi` darf durch Rundung knapp darüber liegen.
    let fits = max_abs * max_abs * dim * 16.0 <= f64::from(f32::MAX);
    let plausible = params.step >= 0.0
        && params.norm_sq >= 0.0
        && params.norm_sq.is_finite()
        && params.csum.to_bits() == csum.to_bits();
    if fits && plausible {
        Ok(())
    } else {
        Err(VectorError::InvalidInput(
            "Sq8Params passen nicht zu den Codes".into(),
        ))
    }
}

/// Affine SQ8-Kalibrierung eines Vektors: `x̂ᵢ = lo + step · cᵢ`.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Sq8Params {
    pub(crate) lo: f32,
    pub(crate) step: f32,
    /// `Σ cᵢ` (Offset-Korrektur im Integer-Skalarprodukt).
    pub(crate) csum: f32,
    /// `‖x̂‖²` der Rekonstruktion (für Euklid und Kosinus im Grobscan).
    pub(crate) norm_sq: f32,
}

/// Quantisiert `vector` mit eigener Kalibrierung nach `out`.
fn quantize_into(vector: &[f32], out: &mut [u8]) -> Sq8Params {
    let (lo, hi) = vector
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &x| {
            (lo.min(x), hi.max(x))
        });
    if !lo.is_finite() || !hi.is_finite() {
        return Sq8Params::default();
    }
    let step = (hi - lo) / 255.0;
    let inv = if step > 0.0 { 1.0 / step } else { 0.0 };
    let mut norm_sq = 0.0f32;
    let mut csum = 0u32;
    for (c, &x) in out.iter_mut().zip(vector) {
        // Wertebereich durch `lo`/`hi` begrenzt; `clamp` fängt Rundung ab.
        let code = ((x - lo) * inv).round().clamp(0.0, 255.0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "auf 0..=255 geklemmt und gerundet, der Cast ist exakt"
        )]
        let code = code as u8;
        *c = code;
        csum = csum.saturating_add(u32::from(code));
        let r = lo + step * f32::from(code);
        norm_sq += r * r;
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "SQ8-Korrekturterm, Rundung im f32-Fehlerbudget"
    )]
    let csum = csum as f32;
    Sq8Params {
        lo,
        step,
        csum,
        norm_sq,
    }
}

/// Anfrage für den Grobscan: ebenfalls affin quantisiert, dazu die exakte Norm.
#[derive(Debug, Default)]
struct Query {
    code: Vec<u8>,
    params: Sq8Params,
    /// `n` als `f32` (Offset-Term `n · lo_q · lo_x`).
    n: f32,
    /// Exaktes `‖q‖²`.
    norm_sq: f32,
}

impl Query {
    /// Übernimmt die bereits geprüfte Anfrage samt `‖q‖²`; kein zweiter Durchlauf.
    fn prepare(&mut self, valid: ValidatedVec<'_>) {
        let query = valid.slice;
        self.code.clear();
        self.code.resize(query.len(), 0);
        self.params = quantize_into(query, &mut self.code);
        #[expect(clippy::cast_precision_loss, reason = "Dimension < 2^24, in f32 exakt")]
        let n = query.len() as f32;
        self.n = n;
        self.norm_sq = valid.norm_sq;
    }
}

impl Drop for Query {
    /// Als Anfrage dienen auch gespeicherte Vektoren (Kalibrierung): Codes nicht liegen lassen.
    fn drop(&mut self) {
        zeroize::Zeroize::zeroize(&mut self.code);
    }
}

/// Berechnet die Grobdistanz aus dem bereits berechneten `u8×u8`-Skalarprodukt `dc` (infallible, V-04).
#[inline]
fn sq8_distance_from_dot(
    km: contextra_simd::KernelMetric,
    q: &Query,
    q_norm: f32,
    x: Sq8Params,
    dc: u32,
) -> f32 {
    let qp = q.params;
    #[expect(
        clippy::cast_precision_loss,
        reason = "Grobdistanz, Rundung im f32-Fehlerbudget"
    )]
    let dc_f = dc as f32;
    let dot = q.n * qp.lo * x.lo
        + qp.lo * x.step * x.csum
        + qp.step * x.lo * qp.csum
        + qp.step * x.step * dc_f;
    match km {
        contextra_simd::KernelMetric::Euclidean => q.norm_sq - 2.0 * dot + x.norm_sq,
        contextra_simd::KernelMetric::DotProduct => -dot,
        contextra_simd::KernelMetric::Cosine => {
            // Getrennte Wurzeln: das Produkt zweier Normquadrate läuft in `f32` über.
            let denom = q_norm * x.norm_sq.sqrt();
            if denom <= f32::EPSILON {
                1.0
            } else {
                1.0 - dot / denom
            }
        }
    }
}

/// Grobdistanz zwischen quantisierter Anfrage und SQ8-Vektor (kleiner = besser).
///
/// `q̂·x̂ = n·a·b + a·s·Σc + t·b·Σd + t·s·Σdᵢcᵢ` mit `q̂ = a + t·d`, `x̂ = b + s·c`; nur `Σdᵢcᵢ`
/// läuft über den SIMD-Kernel (`u8`×`u8`, `u32`-Akkumulator).
#[cfg(test)]
#[inline]
fn sq8_distance(
    km: contextra_simd::KernelMetric,
    q: &Query,
    code: &[u8],
    x: Sq8Params,
) -> Result<f32> {
    let dc = try_dot_product_u8(&q.code, code)?;
    Ok(sq8_distance_from_dot(km, q, q.norm_sq.sqrt(), x, dc))
}

/// Wiederverwendbarer Arbeitsspeicher für [`FlatIndex::search_into`] (Anfrage-Codes, Heap).
#[derive(Debug, Default)]
pub struct FlatScratch {
    query: Query,
    heap: BinaryHeap<HeapCandidate>,
    /// Kandidaten mit Distanz auf der Skala der Metrik.
    pub(crate) cands: Vec<(ChunkSlot, f64)>,
    rescore: RescoreBuffers,
    /// Letzte Suche wurde kooperativ abgebrochen (`B-45d`); Ergebnis ist ein Teilergebnis.
    stopped: bool,
}

impl FlatScratch {
    #[inline]
    pub(crate) fn set_stopped(&mut self, v: bool) {
        self.stopped = v;
    }

    /// `true`, wenn die letzte Suche mit diesem Scratch wegen `should_stop` vorzeitig endete.
    #[inline]
    pub fn stopped(&self) -> bool {
        self.stopped
    }
}

/// Standardwert des Nachbewertungsfaktors (`rescore_k = end_k · Faktor`, mindestens 32).
pub const DEFAULT_RESCORE_FACTOR: u8 = 3;

/// Untergrenze der nachbewerteten Kandidaten, sobald ein [`RescoreReader`] aktiv ist.
const MIN_RESCORE_CANDIDATES: usize = 32;

/// Austauschbare Quelle für Vollpräzisions-`f32`-Vektoren beim Nachbewerten (`B-350`, `B-360`).
pub trait RescoreReader: Send + Sync {
    /// Lädt die Vektoren aller `slots` in einem Durchlauf. `slots` ist aufsteigend und eindeutig.
    ///
    /// `out` wird geleert und erhält genau einen Eintrag je Slot in Eingabereihenfolge; `None`,
    /// wenn die Quelle den Vektor nicht kennt. Ein solcher Slot bleibt mit seiner bisherigen
    /// Distanz im Ergebnis: Sichtbarkeit und Löschung regelt allein `allowed`, eine Lücke der
    /// Quelle darf keinen Treffer verschlucken. Ein `Err` bricht die Suche ab.
    fn read_vectors_batch(
        &self,
        slots: &[ChunkSlot],
        out: &mut Vec<Option<Vec<f32>>>,
    ) -> Result<()>;

    /// Einzelabruf über den Batch-Pfad.
    fn read_vector(&self, slot: ChunkSlot) -> Result<Option<Vec<f32>>> {
        let mut out = Vec::with_capacity(1);
        self.read_vectors_batch(&[slot], &mut out)?;
        Ok(out.pop().flatten())
    }
}

/// Nachbewertungsauftrag einer Anfrage.
#[derive(Clone, Copy)]
pub(crate) struct Rescore<'a> {
    pub(crate) reader: Option<&'a dyn RescoreReader>,
    pub(crate) factor: u8,
    /// Zahl der Treffer, die der Aufrufer am Ende braucht (nicht die Kandidatenzahl).
    pub(crate) end_k: usize,
}

impl<'a> Rescore<'a> {
    pub(crate) const NONE: Self = Self {
        reader: None,
        factor: 0,
        end_k: 0,
    };

    /// Reader und Zahl der nachzubewertenden Kandidaten; `None` ohne Reader oder bei Faktor 0.
    fn active(self) -> Option<(&'a dyn RescoreReader, usize)> {
        let reader = self.reader.filter(|_| self.factor > 0)?;
        let n = self.end_k.saturating_mul(usize::from(self.factor));
        Some((reader, n.max(MIN_RESCORE_CANDIDATES)))
    }

    /// Kandidatenzahl, die eine Quelle für `k` Treffer sammeln muss.
    pub(crate) fn pool(self, k: usize) -> usize {
        self.active().map_or(k, |(_, n)| n.max(k))
    }
}

/// Wiederverwendete Puffer des gebündelten Lesens.
#[derive(Debug, Default)]
struct RescoreBuffers {
    slots: Vec<ChunkSlot>,
    vectors: Vec<Option<Vec<f32>>>,
}

/// Sortiert nach `(Distanz, Slot)`, bewertet die Spitze über den Reader neu und kürzt auf `k`.
///
/// Die nicht nachbewerteten Kandidaten behalten ihre Reihenfolge hinter der Spitze; ihre
/// gemeldete Distanz wird auf die schlechteste der Spitze angehoben, damit die Liste
/// monoton bleibt und eine SQ8-Schätzung keinen exakt bewerteten Treffer überholt.
fn rank_candidates(
    query: &[f32],
    metric: DistanceMetric,
    k: usize,
    rescore: Rescore<'_>,
    cands: &mut Vec<(ChunkSlot, f64)>,
    buffers: &mut RescoreBuffers,
    out: &mut Vec<(ChunkSlot, f32)>,
) -> Result<()> {
    let by_distance =
        |a: &(ChunkSlot, f64), b: &(ChunkSlot, f64)| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0));
    cands.sort_unstable_by(by_distance);
    cands.dedup_by(|a, b| a.0 == b.0);
    if let Some((reader, n)) = rescore.active() {
        let n = n.min(cands.len());
        if let Some(head) = cands.get_mut(..n).filter(|head| !head.is_empty()) {
            // Aufsteigende Slots erlauben der Quelle sortiertes, gebündeltes Lesen.
            head.sort_unstable_by_key(|c| c.0);
            let RescoreBuffers { slots, vectors } = buffers;
            slots.clear();
            slots.extend(head.iter().map(|c| c.0));
            vectors.clear();
            let read = reader.read_vectors_batch(slots, vectors);
            let applied = read.and_then(|()| apply_vectors(query, metric, head, vectors));
            for vector in vectors.iter_mut().flatten() {
                zeroize::Zeroize::zeroize(vector);
            }
            let missing = applied?;
            if missing > 0 {
                tracing::warn!(
                    missing,
                    requested = head.len(),
                    "Nachbewertung: Vektoren fehlen, diese Treffer behalten ihre Schätzdistanz"
                );
            }
            head.sort_unstable_by(by_distance);
            let worst = head.last().map_or(f64::NEG_INFINITY, |c| c.1);
            for cand in cands.iter_mut().skip(n) {
                cand.1 = cand.1.max(worst);
            }
        }
    }
    cands.truncate(k);
    out.clear();
    out.reserve(cands.len());
    for &(slot, distance) in cands.iter() {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "API-Rückgabetyp ist f32; Sortierung erfolgte in f64"
        )]
        out.push((slot, distance as f32));
    }
    Ok(())
}

/// Ersetzt die Distanzen durch die der gelesenen Vektoren; liefert die Zahl fehlender Vektoren.
fn apply_vectors(
    query: &[f32],
    metric: DistanceMetric,
    head: &mut [(ChunkSlot, f64)],
    vectors: &[Option<Vec<f32>>],
) -> Result<usize> {
    if vectors.len() != head.len() {
        return Err(VectorError::Index(format!(
            "RescoreReader lieferte {} Einträge für {} Slots",
            vectors.len(),
            head.len()
        )));
    }
    let mut missing = 0usize;
    for (cand, vector) in head.iter_mut().zip(vectors) {
        let Some(full) = vector else {
            missing = missing.saturating_add(1);
            continue;
        };
        if full.len() != query.len() {
            return Err(VectorError::DimensionMismatch {
                expected: query.len(),
                actual: full.len(),
            });
        }
        crate::distance::validate_vector(full)?;
        cand.1 = crate::distance::canonical_rescore_distance(query, full, metric)?;
    }
    Ok(missing)
}

/// Bringt eine SQ8-Grobdistanz auf die Skala der Metrik (Euklid wird grob quadriert geführt).
fn coarse_to_metric(metric: DistanceMetric, coarse: f32) -> f64 {
    let coarse = f64::from(coarse);
    match metric {
        DistanceMetric::Euclidean => coarse.max(0.0).sqrt(),
        _ => coarse,
    }
}

/// Eine Seite fester Größe: SQ8-Codes und optional `f32`-Rohvektoren für `PAGE_SLOTS` Slots.
#[derive(Debug, Clone)]
struct Page {
    codes: Vec<u8>,
    params: Vec<Sq8Params>,
    raw: Vec<f32>,
    /// Bit `i` gesetzt ⇔ Slot `page_start + i` trägt einen Vektor.
    present: u128,
}

impl Page {
    fn new(dimension: usize, store_raw: bool) -> Self {
        let raw = if store_raw {
            vec![0.0; PAGE_SLOTS.saturating_mul(dimension)]
        } else {
            Vec::new()
        };
        Self {
            codes: vec![0; PAGE_SLOTS.saturating_mul(dimension)],
            params: vec![Sq8Params::default(); PAGE_SLOTS],
            raw,
            present: 0,
        }
    }

    #[inline]
    fn has(&self, off: usize) -> bool {
        off < PAGE_SLOTS && (self.present >> off) & 1 == 1
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.codes.zeroize();
        self.raw.zeroize();
        for p in &mut self.params {
            p.lo.zeroize();
            p.step.zeroize();
            p.csum.zeroize();
            p.norm_sq.zeroize();
        }
        self.present.zeroize();
    }
}

/// Zerlegt einen Slot in (Seite, Versatz in der Seite).
#[inline]
fn locate(slot: u32) -> Option<(usize, usize)> {
    let Ok(idx) = usize::try_from(slot) else {
        return None;
    };
    Some((idx / PAGE_SLOTS, idx % PAGE_SLOTS))
}

/// Bereich `off * dim .. (off + 1) * dim` innerhalb einer Seite.
#[inline]
fn span(off: usize, dimension: usize) -> Option<std::ops::Range<usize>> {
    let start = off.checked_mul(dimension)?;
    Some(start..start.checked_add(dimension)?)
}

/// Max-Heap-Eintrag für die begrenzte Top-`rescore_k`-Vorauswahl.
#[derive(Debug, Clone, Copy)]
struct HeapCandidate {
    distance: f32,
    slot: u32,
}

impl PartialEq for HeapCandidate {
    fn eq(&self, other: &Self) -> bool {
        self.distance.to_bits() == other.distance.to_bits() && self.slot == other.slot
    }
}

impl Eq for HeapCandidate {}

impl PartialOrd for HeapCandidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for HeapCandidate {
    fn cmp(&self, other: &Self) -> Ordering {
        self.distance
            .total_cmp(&other.distance)
            .then_with(|| self.slot.cmp(&other.slot))
    }
}

/// Exakter Flat-Index über SQ8-Codes mit `f32`-Rescoring (SPEC §8.3).
///
/// Adressiert direkt über den Slot (Seite = `slot / PAGE_SLOTS`), ohne Positionstabelle.
/// `clone` ist billig (nur Seitenzeiger) und liefert einen unveränderlichen Snapshot für Leser.
#[derive(Debug, Clone)]
pub struct FlatIndex {
    dimension: usize,
    metric: DistanceMetric,
    pages: Vec<Option<Arc<Page>>>,
    len: usize,
    /// Eins hinter dem höchsten belegten Slot (`0` bei leerem Index).
    next_slot: u32,
    /// `true`: hält `f32`-Rohvektoren zusätzlich im RAM (Altverhalten).
    /// `false` (`new_sq8_only`, `B-350`): nur SQ8-Codes im RAM (−75 % Vektor-RAM),
    /// Rescoring läuft über [`RescoreReader`].
    store_raw: bool,
}

impl FlatIndex {
    /// Erzeugt einen leeren `FlatIndex`.
    pub fn new(dimension: usize, metric: DistanceMetric) -> Result<Self> {
        if dimension == 0 {
            return Err(VectorError::InvalidInput(
                "FlatIndex dimension must be greater than 0".into(),
            ));
        }
        Ok(Self {
            dimension,
            metric,
            pages: Vec::new(),
            len: 0,
            next_slot: 0,
            store_raw: true,
        })
    }

    /// Erzeugt einen SQ8-only-`FlatIndex` ohne `f32`-Rohvektoren im RAM (`B-350`, `B-360`).
    ///
    /// Unter `Cosine` wird vor dem Quantisieren L2-normalisiert. Ohne [`RescoreReader`] liefert
    /// die Suche die SQ8-Ränge.
    // TODO(DR2-06, DR1 §1.3, F-07, B-350): Nach `B-545` und `DR2-07` `store_raw` und
    // `raw: Vec<f32>` entfernen.
    pub(crate) fn new_sq8_only(dimension: usize, metric: DistanceMetric) -> Result<Self> {
        let mut idx = Self::new(dimension, metric)?;
        idx.store_raw = false;
        Ok(idx)
    }

    /// Geschätzte Byte-Größe aller Vektorpuffer (Codes + Params + optional Raw) im RAM.
    #[cfg(test)]
    pub(crate) fn estimated_vector_bytes(&self) -> usize {
        let mut total = 0usize;
        for page in self.pages.iter().flatten() {
            total = total
                .saturating_add(page.codes.len())
                .saturating_add(
                    page.params
                        .len()
                        .saturating_mul(std::mem::size_of::<Sq8Params>()),
                )
                .saturating_add(page.raw.len().saturating_mul(std::mem::size_of::<f32>()));
        }
        total
    }

    /// Fügt einen Vektor für `slot` ein (oder überschreibt ihn bei erneutem Aufruf).
    ///
    /// Prüft Dimension, NaN/Inf und den Slot-Abstand ([`MAX_SLOT_GAP`]), bevor Daten
    /// gespeichert werden. Eine von einem Snapshot geteilte Seite wird vorher kopiert.
    pub fn insert(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<()> {
        self.check_dimension(vector)?;
        let valid = validate_and_norm_sq_checked(self.metric, vector)?;
        self.insert_validated(slot, valid)
    }

    /// Wie [`Self::insert`] mit einem an der Grenze unter derselben Metrik geprüften Vektor.
    pub(crate) fn insert_validated(
        &mut self,
        slot: ChunkSlot,
        valid: ValidatedVec<'_>,
    ) -> Result<()> {
        let vector = valid.slice;
        self.check_dimension(vector)?;
        check_slot_gap(slot.0, self.next_slot)?;
        let (page_idx, off) =
            locate(slot.0).ok_or_else(|| VectorError::Index("ChunkSlot overflows usize".into()))?;
        let range = span(off, self.dimension)
            .ok_or_else(|| VectorError::Index("FlatIndex offset overflow".into()))?;

        if page_idx >= self.pages.len() {
            self.pages.resize(page_idx.saturating_add(1), None);
        }
        let dimension = self.dimension;
        let store_raw = self.store_raw;
        let entry = self
            .pages
            .get_mut(page_idx)
            .ok_or_else(|| VectorError::Index("FlatIndex page missing".into()))?;
        let page =
            Arc::make_mut(entry.get_or_insert_with(|| Arc::new(Page::new(dimension, store_raw))));
        let code = page
            .codes
            .get_mut(range.clone())
            .ok_or_else(|| VectorError::Index("FlatIndex code range out of bounds".into()))?;
        let norm_buf;
        let stored_vec: &[f32] = if self.metric == DistanceMetric::Cosine && !store_raw {
            norm_buf = zeroize::Zeroizing::new(crate::distance::l2_normalize_cosine(valid)?);
            &norm_buf
        } else {
            vector
        };
        let params = quantize_into(stored_vec, code);
        *page
            .params
            .get_mut(off)
            .ok_or_else(|| VectorError::Index("FlatIndex params out of bounds".into()))? = params;
        if store_raw {
            page.raw
                .get_mut(range)
                .ok_or_else(|| VectorError::Index("FlatIndex raw range out of bounds".into()))?
                .copy_from_slice(vector);
        }
        if !page.has(off) {
            page.present |= 1u128 << off;
            self.len = self.len.saturating_add(1);
        }
        self.next_slot = self.next_slot.max(slot.0.saturating_add(1));
        Ok(())
    }

    /// Erzeugt einen neuen, unabhängigen `FlatIndex` mit umgeschlüsselten Slots (`B-359`).
    ///
    /// Überträgt SQ8-Codes, Parameter und optionale Rohvektoren bit-identisch ohne
    /// Neuquantisierung. Slots mit `old_to_new[old] == u32::MAX` (oder außerhalb der Karte)
    /// werden weggelassen. Die Quellinstanz bleibt unverändert.
    pub(crate) fn remapped(&self, old_to_new: &[u32]) -> Result<Self> {
        let mut out = if self.store_raw {
            Self::new(self.dimension, self.metric)?
        } else {
            Self::new_sq8_only(self.dimension, self.metric)?
        };
        let dim = self.dimension;
        for (page_idx, page_opt) in self.pages.iter().enumerate() {
            let Some(src_page) = page_opt.as_deref() else {
                continue;
            };
            for off in 0..PAGE_SLOTS {
                if !src_page.has(off) {
                    continue;
                }
                let Some(old_slot_usize) = page_idx
                    .checked_mul(PAGE_SLOTS)
                    .and_then(|base| base.checked_add(off))
                else {
                    return Err(VectorError::Index("FlatIndex remap slot overflow".into()));
                };
                let new_slot = old_to_new.get(old_slot_usize).copied().unwrap_or(u32::MAX);
                if new_slot == u32::MAX {
                    continue;
                }
                check_slot_gap(new_slot, out.next_slot)?;
                let (dst_page_idx, dst_off) = locate(new_slot)
                    .ok_or_else(|| VectorError::Index("ChunkSlot overflows usize".into()))?;
                let src_range = span(off, dim)
                    .ok_or_else(|| VectorError::Index("FlatIndex src offset overflow".into()))?;
                let dst_range = span(dst_off, dim)
                    .ok_or_else(|| VectorError::Index("FlatIndex dst offset overflow".into()))?;
                if dst_page_idx >= out.pages.len() {
                    out.pages.resize(dst_page_idx.saturating_add(1), None);
                }
                let entry = out
                    .pages
                    .get_mut(dst_page_idx)
                    .ok_or_else(|| VectorError::Index("FlatIndex dst page missing".into()))?;
                let dst_page = Arc::make_mut(
                    entry.get_or_insert_with(|| Arc::new(Page::new(dim, out.store_raw))),
                );
                let src_codes = src_page.codes.get(src_range.clone()).ok_or_else(|| {
                    VectorError::Index("FlatIndex src code range out of bounds".into())
                })?;
                let dst_codes = dst_page.codes.get_mut(dst_range.clone()).ok_or_else(|| {
                    VectorError::Index("FlatIndex dst code range out of bounds".into())
                })?;
                dst_codes.copy_from_slice(src_codes);
                let src_param = src_page
                    .params
                    .get(off)
                    .copied()
                    .ok_or_else(|| VectorError::Index("FlatIndex src param missing".into()))?;
                *dst_page
                    .params
                    .get_mut(dst_off)
                    .ok_or_else(|| VectorError::Index("FlatIndex dst param missing".into()))? =
                    src_param;
                if out.store_raw {
                    let src_raw = src_page.raw.get(src_range).ok_or_else(|| {
                        VectorError::Index("FlatIndex src raw range out of bounds".into())
                    })?;
                    let dst_raw = dst_page.raw.get_mut(dst_range).ok_or_else(|| {
                        VectorError::Index("FlatIndex dst raw range out of bounds".into())
                    })?;
                    dst_raw.copy_from_slice(src_raw);
                }
                if !dst_page.has(dst_off) {
                    dst_page.present |= 1u128 << dst_off;
                    out.len = out.len.saturating_add(1);
                }
                out.next_slot = out.next_slot.max(new_slot.saturating_add(1));
            }
        }
        Ok(out)
    }

    /// Iteriert deterministisch in aufsteigender Slot-Reihenfolge über alle SQ8-Einträge (`B-356`).
    pub(crate) fn for_each_sq8_entry(&self, mut f: impl FnMut(ChunkSlot, Sq8Params, &[u8])) {
        for (page_idx, page_opt) in self.pages.iter().enumerate() {
            let Some(page) = page_opt.as_deref() else {
                continue;
            };
            for off in 0..PAGE_SLOTS {
                if !page.has(off) {
                    continue;
                }
                let Some(slot_usize) = page_idx
                    .checked_mul(PAGE_SLOTS)
                    .and_then(|base| base.checked_add(off))
                else {
                    continue;
                };
                let Ok(slot_u32) = u32::try_from(slot_usize) else {
                    continue;
                };
                let (Some(&params), Some(range)) =
                    (page.params.get(off), span(off, self.dimension))
                else {
                    continue;
                };
                let Some(code) = page.codes.get(range) else {
                    continue;
                };
                f(ChunkSlot(slot_u32), params, code);
            }
        }
    }

    /// Fügt einen bereits quantisierten SQ8-Eintrag direkt ein (für den `IndexCache`-Codec, `B-356`).
    /// Nur für SQ8-only-Indizes: ein Index mit Rohvektoren bekäme sonst Nullvektoren.
    pub(crate) fn insert_sq8_raw(
        &mut self,
        slot: ChunkSlot,
        params: Sq8Params,
        code: &[u8],
    ) -> Result<()> {
        if self.store_raw {
            return Err(VectorError::InvalidInput(
                "SQ8-Eintrag in einem Index mit Rohvektoren".into(),
            ));
        }
        if code.len() != self.dimension {
            return Err(VectorError::DimensionMismatch {
                expected: self.dimension,
                actual: code.len(),
            });
        }
        check_calibration(params, code)?;
        check_slot_gap(slot.0, self.next_slot)?;
        let (page_idx, off) =
            locate(slot.0).ok_or_else(|| VectorError::Index("ChunkSlot overflows usize".into()))?;
        let range = span(off, self.dimension)
            .ok_or_else(|| VectorError::Index("FlatIndex offset overflow".into()))?;
        if page_idx >= self.pages.len() {
            self.pages.resize(page_idx.saturating_add(1), None);
        }
        let dim = self.dimension;
        let store_raw = self.store_raw;
        let entry = self
            .pages
            .get_mut(page_idx)
            .ok_or_else(|| VectorError::Index("FlatIndex page missing".into()))?;
        let page = Arc::make_mut(entry.get_or_insert_with(|| Arc::new(Page::new(dim, store_raw))));
        page.codes
            .get_mut(range)
            .ok_or_else(|| VectorError::Index("FlatIndex code range out of bounds".into()))?
            .copy_from_slice(code);
        *page
            .params
            .get_mut(off)
            .ok_or_else(|| VectorError::Index("FlatIndex params out of bounds".into()))? = params;
        if !page.has(off) {
            page.present |= 1u128 << off;
            self.len = self.len.saturating_add(1);
        }
        self.next_slot = self.next_slot.max(slot.0.saturating_add(1));
        Ok(())
    }

    /// Anzahl gespeicherter Vektoren.
    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    /// `true`, wenn der Index leer ist.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Eins hinter dem höchsten belegten Slot (`0` bei leerem Index).
    #[inline]
    pub fn next_slot(&self) -> u32 {
        self.next_slot
    }

    /// Dimension der gespeicherten Vektoren.
    #[inline]
    pub fn dimension(&self) -> usize {
        self.dimension
    }

    /// Distanzmetrik dieses Index.
    #[inline]
    pub fn metric(&self) -> DistanceMetric {
        self.metric
    }

    #[inline]
    fn page_of(&self, slot: u32) -> Option<(&Page, usize)> {
        let (page_idx, off) = locate(slot)?;
        let page = self.pages.get(page_idx)?.as_deref()?;
        page.has(off).then_some((page, off))
    }

    /// `true`, wenn `slot` belegt ist, unabhängig davon, ob `f32` im RAM liegt.
    #[inline]
    pub(crate) fn contains(&self, slot: ChunkSlot) -> bool {
        self.page_of(slot.0).is_some()
    }

    /// Liefert den gespeicherten `f32`-Rohvektor für `slot`, falls vorhanden und `store_raw == true`.
    #[inline]
    pub(crate) fn get_raw_vector(&self, slot: ChunkSlot) -> Option<&[f32]> {
        if !self.store_raw {
            return None;
        }
        let (page, off) = self.page_of(slot.0)?;
        page.raw.get(span(off, self.dimension)?)
    }

    /// `true`, wenn die `f32`-Rohvektoren im RAM liegen.
    #[inline]
    pub(crate) fn stores_raw(&self) -> bool {
        self.store_raw
    }

    /// Code und Kalibrierung von `slot`.
    fn sq8_entry(&self, slot: ChunkSlot) -> Option<(&[u8], Sq8Params)> {
        let (page, off) = self.page_of(slot.0)?;
        Some((
            page.codes.get(span(off, self.dimension)?)?,
            *page.params.get(off)?,
        ))
    }

    /// Schreibt den Vektor von `slot` nach `out`: den Rohvektor, sonst die SQ8-Rekonstruktion.
    /// `false`, wenn der Slot nicht belegt ist.
    pub(crate) fn vector_into(&self, slot: ChunkSlot, out: &mut Vec<f32>) -> bool {
        out.clear();
        if let Some(raw) = self.get_raw_vector(slot) {
            out.extend_from_slice(raw);
            return true;
        }
        let Some((code, p)) = self.sq8_entry(slot) else {
            return false;
        };
        out.extend(code.iter().map(|&c| p.lo + p.step * f32::from(c)));
        true
    }

    /// Distanz der `f32`-Anfrage zur SQ8-Rekonstruktion von `slot`, auf der Skala der Metrik.
    /// Ein nicht belegter Slot zählt wie der Nullvektor: entfernte Knoten bleiben Wegpunkte.
    pub(crate) fn query_distance(&self, query: &[f32], slot: ChunkSlot) -> Result<f32> {
        thread_local! {
            static DECODED: std::cell::RefCell<Vec<f32>> = const { std::cell::RefCell::new(Vec::new()) };
        }
        DECODED.with_borrow_mut(|buf| {
            if !self.vector_into(slot, buf) {
                buf.resize(self.dimension, 0.0);
            }
            let distance = crate::distance::compute_distance_trusted(query, buf, self.metric);
            zeroize::Zeroize::zeroize(buf);
            distance
        })
    }

    /// Distanz zweier SQ8-Vektoren über das Integer-Skalarprodukt, ohne Dekodieren.
    pub(crate) fn slot_distance(&self, a: ChunkSlot, b: ChunkSlot) -> Result<f32> {
        let (Some((code_a, pa)), Some((code_b, pb))) = (self.sq8_entry(a), self.sq8_entry(b))
        else {
            return Ok(f32::MAX);
        };
        #[expect(clippy::cast_precision_loss, reason = "Dimension < 2^24, in f32 exakt")]
        let n = self.dimension as f32;
        let q = Query {
            code: Vec::new(),
            params: pa,
            n,
            norm_sq: pa.norm_sq,
        };
        let dc = try_dot_product_u8(code_a, code_b)?;
        let km = crate::distance::kernel_metric(self.metric)?;
        let coarse = sq8_distance_from_dot(km, &q, pa.norm_sq.sqrt(), pb, dc);
        #[expect(clippy::cast_possible_truncation, reason = "zurück auf die f32-Skala")]
        let distance = coarse_to_metric(self.metric, coarse) as f32;
        Ok(distance)
    }

    /// Gibt alle Seiten außerhalb von `min..=max` frei. Nur für die Vektorquelle eines
    /// HNSW-Segments, das ausschließlich nachschlägt: `len` und `next_slot` bleiben stehen.
    pub(crate) fn restrict_to(&mut self, min: u32, max: u32) {
        let (Some((first, _)), Some((last, _))) = (locate(min), locate(max)) else {
            return;
        };
        for (i, page) in self.pages.iter_mut().enumerate() {
            if i < first || i > last {
                *page = None;
            }
        }
    }

    /// Suche über alle erlaubten Slots mit [`RescoreReader`]; `k` ist zugleich das End-`k`.
    #[cfg(test)]
    pub(crate) fn search_with_rescore(
        &self,
        query: &[f32],
        k: usize,
        allowed: &RoaringBitmap,
        reader: Option<&dyn RescoreReader>,
        scratch: &mut FlatScratch,
        out: &mut Vec<(ChunkSlot, f32)>,
    ) -> Result<()> {
        out.clear();
        scratch.stopped = false;
        let valid = self.validate_query(query)?;
        let rescore = Rescore {
            reader,
            factor: DEFAULT_RESCORE_FACTOR,
            end_k: k,
        };
        self.search_validated_into(valid, k, allowed, 0, None, rescore, (scratch, out))
    }

    /// Prüft Dimension, Endlichkeit und Norm einer Anfrage in einem Durchlauf.
    fn validate_query<'q>(&self, query: &'q [f32]) -> Result<ValidatedVec<'q>> {
        self.check_dimension(query)?;
        validate_and_norm_sq_checked(self.metric, query)
    }

    /// Belegte Slots ab `start` in aufsteigender Reihenfolge.
    pub(crate) fn slots_from(&self, start: u32) -> impl Iterator<Item = u32> + '_ {
        let first_page = locate(start).map_or(usize::MAX, |(page, _)| page);
        self.pages
            .iter()
            .enumerate()
            .skip(first_page)
            .filter_map(|(page_idx, page)| Some((page_idx, page.as_deref()?)))
            .flat_map(|(page_idx, page)| {
                (0..PAGE_SLOTS)
                    .filter(|&off| page.has(off))
                    .filter_map(move |off| {
                        let idx = page_idx.checked_mul(PAGE_SLOTS)?.checked_add(off)?;
                        let Ok(slot) = u32::try_from(idx) else {
                            return None;
                        };
                        Some(slot)
                    })
            })
            .filter(move |&slot| slot >= start)
    }

    /// Exakte Suche über alle erlaubten Slots in `allowed` (`I-VEC-1`, `I-VEC-2`, `I-VEC-3`).
    ///
    /// 1. Grobscan über SQ8-Codes für alle `slot ∈ allowed` → Top `max(2·k, 64)`.
    /// 2. Exaktes `f32`-Rescoring dieser Kandidaten.
    /// 3. Deterministische Sortierung nach `(distance, slot)`.
    pub fn search(
        &self,
        query: &[f32],
        k: usize,
        allowed: &RoaringBitmap,
    ) -> Result<Vec<(ChunkSlot, f32)>> {
        let mut out = Vec::new();
        self.search_into(query, k, allowed, &mut FlatScratch::default(), &mut out)?;
        Ok(out)
    }

    /// Lehnt Anfragevektoren falscher Länge typisiert ab.
    pub(crate) fn check_dimension(&self, query: &[f32]) -> Result<()> {
        if query.len() == self.dimension {
            return Ok(());
        }
        Err(VectorError::DimensionMismatch {
            expected: self.dimension,
            actual: query.len(),
        })
    }

    /// Wie [`Self::search`], schreibt aber nach `out` und nutzt `scratch` wieder.
    ///
    /// Mit wiederverwendetem `scratch` und `out` allokiert die Suche im eingeschwungenen
    /// Zustand nicht (`VEC-WP-21`).
    pub fn search_into(
        &self,
        query: &[f32],
        k: usize,
        allowed: &RoaringBitmap,
        scratch: &mut FlatScratch,
        out: &mut Vec<(ChunkSlot, f32)>,
    ) -> Result<()> {
        self.search_range_into(query, k, allowed, 0, scratch, out)
    }

    /// Wie [`Self::search_into`], beschränkt auf Slots `>= min_slot` (für den Flat-Tail).
    pub(crate) fn search_range_into(
        &self,
        query: &[f32],
        k: usize,
        allowed: &RoaringBitmap,
        min_slot: u32,
        scratch: &mut FlatScratch,
        out: &mut Vec<(ChunkSlot, f32)>,
    ) -> Result<()> {
        self.search_range_stoppable_into(query, k, allowed, min_slot, None, (scratch, out))
    }

    /// Wie [`Self::search_range_into`] mit kooperativem Abbruch (`B-45d`).
    ///
    /// Alle `DEADLINE_CHECK_STRIDE` bewerteten Kandidaten wird `stop` gefragt. Bei Abbruch
    /// werden die bis dahin gesammelten Kandidaten normal nachbewertet und sortiert
    /// (Teilergebnis, nie Fehler); `scratch.stopped()` kennzeichnet es.
    pub(crate) fn search_range_stoppable_into(
        &self,
        query: &[f32],
        k: usize,
        allowed: &RoaringBitmap,
        min_slot: u32,
        stop: Option<StopFn<'_>>,
        (scratch, out): (&mut FlatScratch, &mut Vec<(ChunkSlot, f32)>),
    ) -> Result<()> {
        out.clear();
        scratch.stopped = false;
        let valid = self.validate_query(query)?;
        self.search_validated_into(
            valid,
            k,
            allowed,
            min_slot,
            stop,
            Rescore::NONE,
            (scratch, out),
        )
    }

    /// Suche mit bereits geprüfter Anfrage.
    #[expect(
        clippy::too_many_arguments,
        reason = "Suchparameter einer Anfrage, ein Sammeltyp verschöbe sie nur"
    )]
    pub(crate) fn search_validated_into(
        &self,
        valid: ValidatedVec<'_>,
        k: usize,
        allowed: &RoaringBitmap,
        min_slot: u32,
        stop: Option<StopFn<'_>>,
        rescore: Rescore<'_>,
        (scratch, out): (&mut FlatScratch, &mut Vec<(ChunkSlot, f32)>),
    ) -> Result<()> {
        out.clear();
        self.candidates_into(valid, rescore.pool(k), allowed, min_slot, stop, scratch)?;
        let FlatScratch {
            cands,
            rescore: buffers,
            ..
        } = scratch;
        rank_candidates(valid.slice, self.metric, k, rescore, cands, buffers, out)
    }

    /// Ordnet in `scratch.cands` gesammelte Kandidaten (auch aus dem HNSW) und bewertet nach.
    pub(crate) fn rank_into(
        &self,
        valid: ValidatedVec<'_>,
        k: usize,
        rescore: Rescore<'_>,
        scratch: &mut FlatScratch,
        cands: &mut Vec<(ChunkSlot, f64)>,
        out: &mut Vec<(ChunkSlot, f32)>,
    ) -> Result<()> {
        let buffers = &mut scratch.rescore;
        rank_candidates(valid.slice, self.metric, k, rescore, cands, buffers, out)
    }

    /// Sammelt die besten `pool` Kandidaten nach `scratch.cands` (unsortiert).
    ///
    /// Mit Rohvektoren im RAM ist die Distanz kanonisch, sonst eine SQ8-Schätzung.
    pub(crate) fn candidates_into(
        &self,
        valid: ValidatedVec<'_>,
        pool: usize,
        allowed: &RoaringBitmap,
        min_slot: u32,
        stop: Option<StopFn<'_>>,
        scratch: &mut FlatScratch,
    ) -> Result<()> {
        scratch.stopped = false;
        scratch.cands.clear();
        if pool == 0 || allowed.is_empty() || self.is_empty() || min_slot >= self.next_slot {
            return Ok(());
        }

        let FlatScratch {
            query: q,
            heap,
            stopped,
            cands,
            ..
        } = scratch;
        let mut gate = StopGate::new(stop);
        q.prepare(valid);
        // Mehr als alle Vektoren gibt es nicht: `k` und `end_k` kommen ungeprüft vom Aufrufer
        // und dürfen die Vorab-Allokation des Heaps nicht bestimmen.
        let pool = pool.min(self.len);
        // Mit `f32` im RAM überprüft die exakte Distanz eine breitere SQ8-Vorauswahl.
        let rescore_k = if self.store_raw {
            pool.saturating_mul(2).max(64).min(self.len)
        } else {
            pool
        };
        heap.clear();
        heap.reserve(rescore_k.saturating_add(1));

        let metric = self.metric;
        let km = crate::distance::kernel_metric(metric)?;
        let q_norm = q.norm_sq.sqrt();
        let dim = self.dimension;
        let mut worst_dist = f32::INFINITY;
        let mut insert_cand = |distance: f32, slot: u32| -> bool {
            if heap.len() < rescore_k {
                heap.push(HeapCandidate { distance, slot });
                if heap.len() == rescore_k {
                    worst_dist = heap.peek().map_or(f32::INFINITY, |w| w.distance);
                }
            } else if distance <= worst_dist {
                let cand = HeapCandidate { distance, slot };
                if let Some(&worst) = heap.peek() {
                    if cand < worst {
                        let _ = heap.pop();
                        heap.push(cand);
                        worst_dist = heap.peek().map_or(f32::INFINITY, |w| w.distance);
                    }
                }
            }
            gate.tick()
        };
        let mut push_candidate = |slot: u32, page: &Page, off: usize| -> Result<bool> {
            let Some(code) = span(off, dim).and_then(|r| page.codes.get(r)) else {
                return Ok(false);
            };
            let Some(&params) = page.params.get(off) else {
                return Ok(false);
            };
            let distance =
                sq8_distance_from_dot(km, q, q_norm, params, try_dot_product_u8(&q.code, code)?);
            Ok(insert_cand(distance, slot))
        };

        let mut halted = false;
        let range_count = allowed.range_cardinality(min_slot..self.next_slot);
        if range_count == 0 {
            return Ok(());
        }
        if range_count <= u64::try_from(self.pages.len()).unwrap_or(u64::MAX) {
            for slot in allowed.range(min_slot..self.next_slot) {
                if let Some((page, off)) = self.page_of(slot) {
                    if push_candidate(slot, page, off)? {
                        halted = true;
                        break;
                    }
                }
            }
        } else {
            let page_slots_u32 = u32::try_from(PAGE_SLOTS).unwrap_or(u32::MAX);
            let first_page = usize::try_from(min_slot / page_slots_u32).unwrap_or(0);
            let mut batch_slots = [0u32; 4];
            let mut batch_params = [Sq8Params::default(); 4];
            let mut batch_codes: [&[u8]; 4] = [&[]; 4];
            let mut dots = [0u32; 4];
            for (page_idx, page_opt) in self.pages.iter().enumerate().skip(first_page) {
                let Some(page) = page_opt.as_deref() else {
                    continue;
                };
                if page.present == 0 {
                    continue;
                }
                let Ok(page_start) = u32::try_from(page_idx.saturating_mul(PAGE_SLOTS)) else {
                    break;
                };
                if page_start >= self.next_slot {
                    break;
                }
                let page_end = page_start.saturating_add(page_slots_u32);
                let eff_start = page_start.max(min_slot);
                let in_range = allowed.range_cardinality(eff_start..page_end);
                if in_range == 0 {
                    continue;
                }
                let all_allowed = eff_start == page_start && in_range == u64::from(page_slots_u32);
                if all_allowed && page.present == u128::MAX {
                    let mut slot = page_start;
                    for (code, &p) in page.codes.chunks_exact(dim).zip(page.params.iter()) {
                        let dc = try_dot_product_u8(&q.code, code)?;
                        let d = sq8_distance_from_dot(km, q, q_norm, p, dc);
                        if insert_cand(d, slot) {
                            halted = true;
                            break;
                        }
                        slot = slot.saturating_add(1);
                    }
                    if halted {
                        break;
                    }
                    continue;
                }
                let mut batch_len = 0usize;
                let mut mask = page.present;
                while mask != 0 {
                    let off = mask.trailing_zeros() as usize;
                    mask &= mask - 1;
                    let Ok(off_u32) = u32::try_from(off) else {
                        continue;
                    };
                    let slot = page_start.saturating_add(off_u32);
                    if slot < min_slot || !(all_allowed || allowed.contains(slot)) {
                        continue;
                    }
                    let Some(code) = span(off, dim).and_then(|r| page.codes.get(r)) else {
                        continue;
                    };
                    let Some(&params) = page.params.get(off) else {
                        continue;
                    };
                    if let (Some(bs), Some(bp), Some(bc)) = (
                        batch_slots.get_mut(batch_len),
                        batch_params.get_mut(batch_len),
                        batch_codes.get_mut(batch_len),
                    ) {
                        *bs = slot;
                        *bp = params;
                        *bc = code;
                        batch_len += 1;
                    }
                    if batch_len == 4 {
                        contextra_simd::batch_dot_u8_u8_x4(&q.code, batch_codes, &mut dots)
                            .map_err(|e| VectorError::InvalidInput(e.to_string()))?;
                        for ((&s, &p), &dc) in
                            batch_slots.iter().zip(batch_params.iter()).zip(dots.iter())
                        {
                            let d = sq8_distance_from_dot(km, q, q_norm, p, dc);
                            if insert_cand(d, s) {
                                halted = true;
                                break;
                            }
                        }
                        batch_len = 0;
                        if halted {
                            break;
                        }
                    }
                }
                if !halted && batch_len > 0 {
                    for ((&s, &p), &code) in batch_slots
                        .iter()
                        .zip(batch_params.iter())
                        .zip(batch_codes.iter())
                        .take(batch_len)
                    {
                        let d = sq8_distance_from_dot(
                            km,
                            q,
                            q_norm,
                            p,
                            try_dot_product_u8(&q.code, code)?,
                        );
                        if insert_cand(d, s) {
                            halted = true;
                            break;
                        }
                    }
                }
                if halted {
                    break;
                }
            }
        }
        *stopped = halted;

        cands.reserve(heap.len());
        for cand in heap.drain() {
            let slot = ChunkSlot(cand.slot);
            let distance = match self.get_raw_vector(slot) {
                // Kanonisch: Die schnellen `f32`-Kerne summieren je Befehlssatz anders und
                // lieferten auf AVX2 und Skalar verschiedene Bits.
                Some(raw) => {
                    crate::distance::canonical_rescore_distance(valid.slice, raw, self.metric)?
                }
                None => coarse_to_metric(self.metric, cand.distance),
            };
            cands.push((slot, distance));
        }
        // Ohne Reader zählen nur die besten `pool`; `sort_unstable_by` allokiert nicht.
        cands.sort_unstable_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        cands.truncate(pool);
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod sq8_tests {
    use super::*;
    use crate::distance::compute_distance_trusted;

    /// Die Grobdistanz weicht von der exakten höchstens um die dokumentierte Schranke ab
    /// (`|q·x − q·x̂| ≤ ‖q‖₁ · step/2`), auch bei Offset und großer Norm.
    #[test]
    fn sq8_cosine_matches_reference_within_bound() {
        let dim = 96;
        for seed in 0..50u32 {
            let f = |i: usize, k: u32| {
                ((i as f32 * 0.731 + k as f32 * 1.37).sin() + 0.6) * (1.0 + k as f32)
            };
            let x: Vec<f32> = (0..dim).map(|i| f(i, seed)).collect();
            let qv: Vec<f32> = (0..dim).map(|i| f(i * 3 + 1, seed + 7)).collect();
            let mut code = vec![0u8; dim];
            let p = quantize_into(&x, &mut code);
            let mut q = Query::default();
            q.prepare(validate_and_norm_sq_checked(DistanceMetric::DotProduct, &qv).unwrap());
            let exact_dot: f32 = qv.iter().zip(&x).map(|(a, b)| a * b).sum();
            let l1: f32 = qv.iter().map(|v| v.abs()).sum();
            let x_l1: f32 = x.iter().map(|v| v.abs()).sum();
            // Fehler aus beiden Quantisierungen plus Produkt der Rundungsfehler.
            let bound = (l1 * p.step
                + x_l1 * q.params.step
                + qv.len() as f32 * p.step * q.params.step / 2.0)
                / 2.0
                * 1.001
                + 1e-3;
            let dot_err = (-sq8_distance(contextra_simd::KernelMetric::DotProduct, &q, &code, p)
                .unwrap()
                - exact_dot)
                .abs();
            assert!(dot_err <= bound, "dot {dot_err} > {bound}");
            let exact_cos = compute_distance_trusted(&qv, &x, DistanceMetric::Cosine).unwrap();
            let cos = sq8_distance(contextra_simd::KernelMetric::Cosine, &q, &code, p).unwrap();
            assert!((cos - exact_cos).abs() < 0.01, "cos {cos} vs {exact_cos}");
        }
    }

    #[test]
    fn drop_zeroizes_page_buffers() {
        let mut page = Page::new(8, true);
        page.codes.fill(0xAA);
        page.raw.fill(1.25);
        page.params[0] = Sq8Params {
            lo: -1.0,
            step: 0.5,
            csum: 42.0,
            norm_sq: 10.0,
        };
        page.present = 1;
        drop(page);
    }

    struct MemRescore(std::collections::BTreeMap<u32, Vec<f32>>);
    impl RescoreReader for MemRescore {
        fn read_vectors_batch(
            &self,
            slots: &[ChunkSlot],
            out: &mut Vec<Option<Vec<f32>>>,
        ) -> Result<()> {
            out.clear();
            out.extend(slots.iter().map(|s| self.0.get(&s.0).cloned()));
            Ok(())
        }
    }

    #[test]
    fn sq8_only_ram_reduktion_und_rescore_reader() {
        let dim = 384usize;
        let mut full = FlatIndex::new(dim, DistanceMetric::Cosine).unwrap();
        let mut sq8 = FlatIndex::new_sq8_only(dim, DistanceMetric::Cosine).unwrap();
        let mut reader = MemRescore(std::collections::BTreeMap::new());
        for i in 0..200u32 {
            let v: Vec<f32> = (0..dim)
                .map(|j| ((i as f32 * 0.37 + j as f32 * 0.11).sin()) + 0.05)
                .collect();
            full.insert(ChunkSlot(i), &v).unwrap();
            sq8.insert(ChunkSlot(i), &v).unwrap();
            reader.0.insert(i, v);
        }
        let full_bytes = full.estimated_vector_bytes();
        let sq8_bytes = sq8.estimated_vector_bytes();
        assert!(
            sq8_bytes * 10 <= full_bytes * 4,
            "SQ8-RAM muss >= 60% kleiner sein: sq8={sq8_bytes} full={full_bytes}"
        );
        let q: Vec<f32> = (0..dim).map(|j| (j as f32 * 0.11).sin() + 0.05).collect();
        let allowed: RoaringBitmap = (0..200u32).collect();
        let mut out_full = Vec::new();
        let mut out_sq8 = Vec::new();
        let mut scratch = FlatScratch::default();
        full.search_with_rescore(&q, 10, &allowed, None, &mut scratch, &mut out_full)
            .unwrap();
        sq8.search_with_rescore(&q, 10, &allowed, Some(&reader), &mut scratch, &mut out_sq8)
            .unwrap();
        assert_eq!(out_full.len(), 10);
        assert_eq!(out_sq8.len(), 10);
        assert_eq!(out_sq8[0].0, ChunkSlot(0));
        assert_eq!(
            out_full.iter().map(|(s, _)| *s).collect::<Vec<_>>(),
            out_sq8.iter().map(|(s, _)| *s).collect::<Vec<_>>(),
            "Top-10 nach Rescoring muss identisch sein"
        );
    }

    #[test]
    fn sq8_only_cosine_lehnt_nullvektor_ab() {
        let mut sq8 = FlatIndex::new_sq8_only(8, DistanceMetric::Cosine).unwrap();
        let err = sq8.insert(ChunkSlot(0), &[0.0f32; 8]);
        assert!(
            err.is_err(),
            "Nullvektor muss unter Cosine abgelehnt werden"
        );
    }

    #[test]
    fn b351_exakter_scan_bei_1_prozent_selektivitaet() {
        let dim = 32usize;
        let mut sq8 = FlatIndex::new_sq8_only(dim, DistanceMetric::Euclidean).unwrap();
        let mut reader = MemRescore(std::collections::BTreeMap::new());
        let mut allowed = RoaringBitmap::new();
        for i in 0..1000u32 {
            let v: Vec<f32> = (0..dim)
                .map(|j| ((i as f32 * 0.29 + j as f32 * 0.17).cos()) * 2.0)
                .collect();
            sq8.insert(ChunkSlot(i), &v).unwrap();
            reader.0.insert(i, v);
            if i % 100 == 7 {
                allowed.insert(i);
            }
        }
        let q = reader.0.get(&7).cloned().unwrap();
        let mut hits = Vec::new();
        sq8.search_with_rescore(
            &q,
            5,
            &allowed,
            Some(&reader),
            &mut FlatScratch::default(),
            &mut hits,
        )
        .unwrap();
        assert_eq!(hits.len(), 5);
        assert_eq!(hits[0].0, ChunkSlot(7));
        assert!(hits.iter().all(|(s, _)| allowed.contains(s.0)));
    }

    #[derive(Default)]
    struct Counting(
        std::sync::atomic::AtomicUsize,
        std::sync::atomic::AtomicUsize,
    );
    impl RescoreReader for Counting {
        fn read_vectors_batch(
            &self,
            slots: &[ChunkSlot],
            out: &mut Vec<Option<Vec<f32>>>,
        ) -> Result<()> {
            assert!(
                slots.windows(2).all(|w| w[0] < w[1]),
                "aufsteigend: {slots:?}"
            );
            self.0
                .fetch_add(slots.len(), std::sync::atomic::Ordering::Relaxed);
            self.1.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            out.clear();
            out.resize(slots.len(), None);
            Ok(())
        }
    }

    fn probe_index() -> (FlatIndex, Vec<f32>, RoaringBitmap) {
        let dim = 16usize;
        let v = |i: u32| -> Vec<f32> {
            (0..dim)
                .map(|j| (i as f32 * 0.37 + j as f32 * 0.11).sin() + 0.05)
                .collect()
        };
        let mut idx = FlatIndex::new_sq8_only(dim, DistanceMetric::Cosine).unwrap();
        for i in 0..200u32 {
            idx.insert(ChunkSlot(i), &v(i)).unwrap();
        }
        (idx, v(3), (0..200u32).collect())
    }

    #[test]
    fn sq8_only_ohne_reader_liefert_sq8_raenge() {
        let (idx, q, allowed) = probe_index();
        assert_eq!(idx.search(&q, 10, &allowed).unwrap().len(), 10);
    }

    #[test]
    fn rescoring_liest_32_vektoren_bei_k_10() {
        let (idx, q, allowed) = probe_index();
        let reader = Counting::default();
        let mut out = Vec::new();
        idx.search_with_rescore(
            &q,
            10,
            &allowed,
            Some(&reader),
            &mut FlatScratch::default(),
            &mut out,
        )
        .unwrap();
        assert_eq!(reader.0.load(std::sync::atomic::Ordering::Relaxed), 32);
        assert_eq!(reader.1.load(std::sync::atomic::Ordering::Relaxed), 1);
        // Der Reader kennt keinen Vektor: kein Treffer geht verloren.
        assert_eq!(out, idx.search(&q, 10, &allowed).unwrap());
    }
}
