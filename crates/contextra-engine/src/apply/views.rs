//! Abgeleitete RAM-Sichten je Collection-Generation (`SPEC §6.9`, §5.2).

use super::metadata::MetadataIndex;
use super::vis_table::VisTable;
use contextra_ports::FrozenCollectionView;
use contextra_store::record::DocumentManifest;
use contextra_text::tail::{PostingSource, SegmentPostings, TextTail, TextTailLimits};
use contextra_text::{
    analyze, analyzer_fingerprint, Analysis, AnalyzerConfig, AnalyzerLimits, CorpusStats,
};
use contextra_types::{CatalogColId, ChunkSlot, CommitSeq, DocKey, GenerationId, TenantId};
use contextra_vector::index::{PublishOutcome, VectorConfig, VectorReader, VectorWriter};
use contextra_vector::segmented_hnsw::FLAT_TAIL_FLUSH_THRESHOLD;
use contextra_vector::DistanceMetric;
use parking_lot::{Mutex, RwLock};
use roaring::RoaringBitmap;
use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;

/// Ab dieser Vektorzahl baut ein Hintergrundjob die ersten HNSW-Segmente; darunter sucht der Index exakt (Flat).
const HNSW_MIN_VECTORS: usize = 20_000;

/// Vektorindex einer Collection-Sicht: Flat-Tail plus segmentierter HNSW (`B-718`, `V-01`, `I-19`, `I-20`).
///
/// Der Applier schreibt nur in den Flat-Tail und wartet nie auf den Graphen. Ein Hintergrundjob
/// flusht den ungedeckten Tail ab [`FLAT_TAIL_FLUSH_THRESHOLD`] (4.096) in ein neues unveränderliches
/// HNSW-Segment und führt benachbarte gleich große Tiers zusammen — ohne Voll-Rebuild ab Slot 0.
pub(crate) struct VectorState {
    writer: VectorWriter,
    reader: VectorReader,
    /// Der Arbeitsstand enthält Änderungen, die der Leser noch nicht sieht.
    dirty: bool,
    /// Ein Aufbaujob läuft; es läuft nie mehr als einer je Sicht.
    building: bool,
    /// Vektorzahl, ab der HNSW-Segmente gebaut werden.
    min_vectors: usize,
    /// Flush-Schwelle des ungedeckten Tails für ein neues Segment.
    min_tail: usize,
}

impl Default for VectorState {
    fn default() -> Self {
        Self::with_thresholds(HNSW_MIN_VECTORS, FLAT_TAIL_FLUSH_THRESHOLD)
    }
}

impl VectorState {
    pub(crate) fn with_thresholds(min_vectors: usize, min_tail: usize) -> Self {
        let mut config = VectorConfig::new(DistanceMetric::Cosine);
        // Vollpräzision liegt nur im Store (`B-717`); die Suche liest sie zur Nachbewertung nach.
        config.store_raw = false;
        config.flat_threshold = min_vectors;
        // Der Applier darf keinen Vektor ablehnen: der Tail wächst unbegrenzt, den Rückstau
        // regelt der Aufbauplan (`due`), nicht `TailFull`.
        config.tail_limit = usize::MAX;
        let writer = VectorWriter::new(config);
        let reader = writer.reader();
        Self {
            writer,
            reader,
            dirty: false,
            building: false,
            min_vectors,
            min_tail,
        }
    }

    /// Index der nächsten Generation unter `old_to_new`, nur mit den Slots aus `keep`. Die
    /// HNSW-Segmente werden übernommen statt neu gebaut (`B-718`).
    pub(crate) fn compacted(
        &self,
        old_to_new: &[u32],
        keep: &RoaringBitmap,
    ) -> Result<Self, String> {
        let writer = self
            .writer
            .compact_into(old_to_new, keep)
            .map_err(|e| e.to_string())?;
        let reader = writer.reader();
        Ok(Self {
            writer,
            reader,
            dirty: false,
            building: false,
            min_vectors: self.min_vectors,
            min_tail: self.min_tail,
        })
    }

    /// Legt den Vektor von `slot` im Tail ab.
    pub(crate) fn put(&mut self, slot: ChunkSlot, values: &[f32]) -> Result<(), String> {
        self.writer
            .insert(slot, values)
            .map(|_| ())
            .map_err(|e| e.to_string())?;
        self.dirty = true;
        Ok(())
    }

    /// Zieht `slot` im Graphen zurück (Sichtbarkeit regelt `allowed`).
    pub(crate) fn retire(&mut self, slot: ChunkSlot) -> Result<(), String> {
        self.writer.retire(slot).map_err(|e| e.to_string())?;
        self.dirty = true;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.writer.len()
    }

    /// Anzahl der vom HNSW abgedeckten Vektoren im Arbeitsstand.
    #[cfg(test)]
    pub(crate) fn hnsw_covered(&self) -> usize {
        self.writer.hnsw_covered()
    }

    pub(crate) fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Macht den Arbeitsstand für Leser sichtbar.
    pub(crate) fn publish(&mut self) {
        if self.dirty {
            self.writer.publish();
            self.dirty = false;
        }
    }

    /// Übernimmt einen fertigen Graphen. `dirty` fällt nur, wenn er wirklich veröffentlicht wurde
    /// (dann sieht der Leser den ganzen Arbeitsstand). Ein veralteter Graph (`Stale`) ändert
    /// nichts, offene Änderungen bleiben für das nächste `publish` vorgemerkt.
    /// Die `ef`-Kalibrierung läuft bereits im Hintergrund-Job (`with_ef_calibration`), nicht
    /// unter dieser Schreibsperre (`E-05`).
    fn finish_build(&mut self, graph: contextra_vector::index::BuiltGraph) {
        match self.writer.publish_build(graph) {
            Ok(PublishOutcome::Published) => {
                self.dirty = false;
            }
            Ok(PublishOutcome::Stale) => {
                tracing::warn!("HNSW-Aufbau veraltet, wird neu geplant");
            }
            Err(e) => tracing::error!(error = %e, "HNSW-Veröffentlichung fehlgeschlagen"),
        }
    }

    /// Leser auf den zuletzt veröffentlichten Stand.
    pub(crate) fn reader(&self) -> VectorReader {
        self.reader.clone()
    }

    /// Kein Aufbau läuft und keiner ist fällig (Index eingeschwungen).
    pub(crate) fn is_idle(&self) -> bool {
        !self.building && !self.due()
    }

    /// Ein Segment-Flush ist fällig: genug Vektoren, kein Job in Arbeit, ungedeckter Tail hat
    /// `min_tail` erreicht (Standard: `FLAT_TAIL_FLUSH_THRESHOLD = 4_096`, kein `covered / 2`).
    fn due(&self) -> bool {
        let len = self.writer.len();
        let covered = self.writer.hnsw_covered();
        let tail = len.saturating_sub(covered);
        !self.building && len >= self.min_vectors && tail >= self.min_tail
    }
}

/// Plant bei Bedarf einen HNSW-Aufbau und führt ihn als `L2`-Auftrag auf dem
/// [`ComputePool`](crate::compute_pool::ComputePool) aus (`I-19`, F-11).
///
/// Ein fehlgeschlagener, abgebrochener oder veralteter Aufbau ändert nichts: der Flat-Pfad
/// liefert weiter exakte Treffer. Ist kein `L2`-Permit frei, plant der nächste Anstoß neu.
pub(crate) fn maybe_spawn_hnsw_build(view: &Arc<CollectionView>) {
    // Lesesperre für den Normalfall: Jede Suche und jeder Vektor-Commit läuft hier vorbei.
    if view.hnsw_cancel.load(Ordering::Acquire) || !view.state.read().vectors.due() {
        return;
    }
    let Some(pool) = crate::compute_pool::default_pool() else {
        return;
    };
    let job = {
        let mut st = view.state.write();
        if !st.vectors.due() {
            return;
        }
        let upto = view.next_slot.load(Ordering::Acquire);
        let Some(job) = st
            .vectors
            .writer
            .build_job(upto)
            .map(|j| j.with_ef_calibration(64, 0xC0FF_EE42))
        else {
            return;
        };
        st.vectors.building = true;
        job
    };
    let target = Arc::clone(view);
    let started = pool.try_spawn_background(move || {
        let built = job.run(&target.hnsw_cancel);
        let mut st = target.state.write();
        st.vectors.building = false;
        match built {
            Ok(graph) => st.vectors.finish_build(graph),
            Err(contextra_vector::VectorError::Cancelled) => {
                tracing::debug!("HNSW-Aufbau kooperativ abgebrochen");
            }
            Err(e) => tracing::error!(error = %e, "HNSW-Aufbau fehlgeschlagen"),
        }
    });
    if !started {
        view.state.write().vectors.building = false;
    }
}

/// Analyzer-Konfiguration der Engine. Keine Größengrenzen: Beim Anwenden ist der Text bereits
/// dauerhaft, ein Fehler hier würde die Engine vergiften.
pub(crate) fn analyzer_config() -> AnalyzerConfig {
    AnalyzerConfig {
        limits: AnalyzerLimits {
            max_input_bytes: usize::MAX,
            max_terms: usize::MAX,
        },
        ..AnalyzerConfig::default()
    }
}

/// 64-Bit-Fingerabdruck der aktuellen Analyzer-Konfiguration (`0` steht für Altstand).
pub(crate) fn current_analyzer_fp() -> u64 {
    let fp = analyzer_fingerprint(&analyzer_config());
    let raw = <[u8; 8]>::try_from(fp.get(..8).unwrap_or(&[])).map_or(0, u64::from_le_bytes);
    if raw == 0 {
        1
    } else {
        raw
    }
}

/// Zerlegt einen Chunk-Text in Terme; rein, daher parallel aufrufbar.
pub(crate) fn analyze_text(text: &str) -> contextra_text::LocalResult<Analysis> {
    let mut analysis = Analysis::default();
    analyze(text, &analyzer_config(), &mut analysis)?;
    Ok(analysis)
}

/// Erst ab dieser Zahl toter Slots werden Postings bereinigt (amortisiert O(1) je Retire).
const PURGE_MIN_DEAD: usize = 64;

/// Textsicht einer Collection-Generation: Postings und Längen aus `contextra-text`, dazu die
/// noch nicht bereinigten toten Slots. Sie ist aus den Chunk-Texten vollständig herleitbar.
pub(crate) struct TextView {
    pub(crate) segments: Option<SegmentPostings>,
    pub(crate) tail: TextTail,
    /// Alle aktuell in `segments`/`tail` enthaltenen Slots für den Statistik-Schnellpfad (S4c).
    slots: RoaringBitmap,
    /// `(Retire-Seq, Slot)` in Anwendungsreihenfolge.
    dead: VecDeque<(CommitSeq, u32)>,
    /// Ein Bereinigungslauf entfernt nur, was bis zum vorigen Lauf tot war. So bleibt ein
    /// Lesestand erhalten, der zwischen `pin_current` und der Anmeldung als Leser liegt.
    purge_floor: CommitSeq,
    /// P4: `true`, wenn die Textsicht direkt aus geladenen Segment-Postings stammt.
    restored_from_segments: bool,
}

impl Default for TextView {
    fn default() -> Self {
        Self {
            segments: None,
            // Die Engine hatte nie eine Obergrenze; ein Rückstau fehlt noch (Fehlerinventar).
            tail: TextTail::new(TextTailLimits {
                max_slots: u32::MAX,
                max_bytes: usize::MAX,
            }),
            slots: RoaringBitmap::new(),
            dead: VecDeque::new(),
            purge_floor: CommitSeq::ZERO,
            restored_from_segments: false,
        }
    }
}

impl TextView {
    /// Baut eine Textsicht direkt aus dekodierten Segment-Postings (P4-Schnellpfad).
    pub(crate) fn from_segment_postings(
        doc_lengths: &[(ChunkSlot, u32)],
        text_postings: &[(String, Vec<(ChunkSlot, u32)>)],
    ) -> contextra_text::LocalResult<Self> {
        let seg = SegmentPostings::from_decoded(doc_lengths, text_postings)?;
        let mut slots = RoaringBitmap::new();
        for &(slot, _) in doc_lengths {
            slots.insert(slot.0);
        }
        Ok(Self {
            segments: Some(seg),
            tail: TextTail::new(TextTailLimits {
                max_slots: u32::MAX,
                max_bytes: usize::MAX,
            }),
            slots,
            dead: VecDeque::new(),
            purge_floor: CommitSeq::ZERO,
            restored_from_segments: true,
        })
    }

    pub(crate) fn is_restored_from_segments(&self) -> bool {
        self.restored_from_segments
    }
    /// Analysiert und indiziert den Text eines Slots.
    pub(crate) fn insert(
        &mut self,
        slot: ChunkSlot,
        text: &str,
    ) -> contextra_text::LocalResult<()> {
        self.insert_analysis(slot, &analyze_text(text)?)
    }

    /// Indiziert einen bereits analysierten Text.
    pub(crate) fn insert_analysis(
        &mut self,
        slot: ChunkSlot,
        analysis: &Analysis,
    ) -> contextra_text::LocalResult<()> {
        self.tail.insert(slot, analysis)?;
        self.slots.insert(slot.0);
        Ok(())
    }

    /// Überträgt den Textindex auf neue Slot-Nummern (Generationswechsel).
    pub(crate) fn remap(&self, slots: &BTreeMap<u32, u32>) -> contextra_text::LocalResult<Self> {
        let tail = self.tail.remap(slots)?;
        let segments = if let Some(ref seg) = self.segments {
            let (seg_p, seg_dl) = seg.freeze(|s| slots.contains_key(&s.0));
            let mut new_dl: Vec<(ChunkSlot, u32)> = seg_dl
                .into_iter()
                .filter_map(|(s, l)| slots.get(&s.0).map(|&to| (ChunkSlot(to), l)))
                .collect();
            new_dl.sort_by_key(|(s, _)| s.0);
            let new_p: Vec<(String, Vec<(ChunkSlot, u32)>)> = seg_p
                .into_iter()
                .filter_map(|(term, list)| {
                    let mut remapped: Vec<(ChunkSlot, u32)> = list
                        .into_iter()
                        .filter_map(|(s, tf)| slots.get(&s.0).map(|&to| (ChunkSlot(to), tf)))
                        .collect();
                    remapped.sort_by_key(|(s, _)| s.0);
                    (!remapped.is_empty()).then_some((term, remapped))
                })
                .collect();
            Some(SegmentPostings::from_decoded(&new_dl, &new_p)?)
        } else {
            None
        };
        let mapped_slots: RoaringBitmap = slots
            .iter()
            .filter(|(from, _)| self.slots.contains(**from))
            .map(|(_, &to)| to)
            .collect();
        Ok(Self {
            segments,
            tail,
            slots: mapped_slots,
            dead: VecDeque::new(),
            purge_floor: CommitSeq::ZERO,
            restored_from_segments: self.restored_from_segments,
        })
    }

    fn total_stats(&self) -> CorpusStats {
        let mut stats = self.tail.totals();
        if let Some(ref seg) = self.segments {
            let s = seg.totals();
            stats.n = stats.n.saturating_add(s.n);
            stats.total_len = stats.total_len.saturating_add(s.total_len);
        }
        stats
    }

    /// Statistik über `allowed`: O(1), wenn keine Text-Slots ausgeschlossen sind; bei wenigen
    /// Ausschlüssen O(|excluded|) über `totals() - Σ len(excluded)`, sonst `CorpusStats::over`.
    /// `None`: `should_stop` hat abgebrochen (`B-738`).
    pub(crate) fn stats_over(
        &self,
        allowed: &RoaringBitmap,
        should_stop: &dyn Fn() -> bool,
    ) -> Option<CorpusStats> {
        let excluded_count = self.slots.difference_len(allowed);
        if excluded_count == 0 {
            return Some(self.total_stats());
        }
        if should_stop() {
            return None;
        }
        if excluded_count < allowed.len() {
            let mut stats = self.total_stats();
            for (i, slot) in (&self.slots - allowed).into_iter().enumerate() {
                if i % 64 == 63 && should_stop() {
                    return None;
                }
                let len = self.tail.doc_len(ChunkSlot(slot)).or_else(|| {
                    self.segments
                        .as_ref()
                        .and_then(|s| s.doc_len(ChunkSlot(slot)))
                });
                if let Some(len) = len {
                    stats.n = stats.n.saturating_sub(1);
                    stats.total_len = stats.total_len.saturating_sub(u64::from(len));
                }
            }
            return Some(stats);
        }
        Some(if let Some(ref seg) = self.segments {
            let sources: [&dyn PostingSource; 2] = [seg, &self.tail];
            CorpusStats::over(allowed, &sources)
        } else {
            let sources: [&dyn PostingSource; 1] = [&self.tail];
            CorpusStats::over(allowed, &sources)
        })
    }

    /// Merkt einen Slot zum Entfernen vor.
    pub(crate) fn retire(&mut self, slot: ChunkSlot, seq: CommitSeq) {
        self.dead.push_back((seq, slot.0));
    }

    /// Entfernt tote Slots, die kein Lesestand mehr sehen kann (`oldest_reader`).
    ///
    /// Nur im Normalbetrieb: unterhalb von `PURGE_MIN_DEAD` bzw. eines Viertels der lebenden
    /// Slots wird nichts bereinigt (amortisiert O(1) je Retire).
    pub(crate) fn purge(&mut self, now: CommitSeq, oldest_reader: Option<CommitSeq>) {
        let live = usize::try_from(self.total_stats().n)
            .unwrap_or(usize::MAX)
            .saturating_sub(self.dead.len());
        if self.dead.len() < PURGE_MIN_DEAD.max(live / 4) {
            return;
        }
        let horizon = oldest_reader.map_or(self.purge_floor, |r| r.min(self.purge_floor));
        self.drop_dead_up_to(horizon);
        self.purge_floor = now;
    }

    /// Löschpfad (`B-24`, `D-34`, `D-158`): bereinigt alle toten Slots ohne Mengenschwelle und
    /// ohne Wartelauf. Nur ein angemeldeter Leser, der den Slot noch sehen kann, hält ihn.
    pub(crate) fn purge_dead_now(&mut self, oldest_reader: Option<CommitSeq>) {
        let Some(&(newest, _)) = self.dead.back() else {
            return;
        };
        let horizon = oldest_reader.map_or(newest, |r| r.min(newest));
        self.drop_dead_up_to(horizon);
        self.purge_floor = self.purge_floor.max(horizon);
    }

    fn drop_dead_up_to(&mut self, horizon: CommitSeq) {
        let mut slots = RoaringBitmap::new();
        while let Some(&(seq, slot)) = self.dead.front() {
            if seq > horizon {
                break;
            }
            slots.insert(slot);
            self.dead.pop_front();
        }
        if let Some(ref mut seg) = self.segments {
            seg.remove(&slots);
        }
        self.tail.remove(&slots);
        self.slots -= &slots;
    }

    /// Friert `segments` und `tail` gemeinsam für `keep` ein.
    pub(crate) fn freeze(
        &self,
        keep: impl Fn(ChunkSlot) -> bool + Copy,
    ) -> contextra_text::tail::FrozenTextParts {
        let Some(ref seg) = self.segments else {
            return self.tail.freeze(keep);
        };
        let (seg_p, seg_dl) = seg.freeze(keep);
        let (tail_p, tail_dl) = self.tail.freeze(keep);
        let mut dl_map: BTreeMap<ChunkSlot, u32> = seg_dl.into_iter().collect();
        dl_map.extend(tail_dl);
        let mut p_map: BTreeMap<String, BTreeMap<ChunkSlot, u32>> = BTreeMap::new();
        for (term, list) in seg_p.into_iter().chain(tail_p) {
            p_map.entry(term).or_default().extend(list);
        }
        let postings = p_map
            .into_iter()
            .map(|(t, m)| (t, m.into_iter().collect()))
            .collect();
        let doc_lengths = dl_map.into_iter().collect();
        (postings, doc_lengths)
    }
}

/// Veränderliche Sekundärsichten einer [`CollectionView`] (Single-Writer durch Applier-Task).
#[derive(Default)]
pub(crate) struct CollectionViewState {
    /// Beim Wiedereinspielen lagen versiegelte Datensätze vor, deren Inhalt der Applier nicht
    /// kennt. Das Öffnen baut Text, Metadaten und Relationen aus dem Store nach.
    pub(crate) content_pending: bool,
    /// Slots mit vorhandenem Vektor (`PutVector` empfangen).
    pub(crate) has_vector: RoaringBitmap,
    /// Als tainted markierte Slots (`RecordFlags::tainted`).
    pub(crate) tainted: RoaringBitmap,
    /// ACL-Bitmap je Label: `label -> Slots mit diesem Label`.
    pub(crate) acl_by_label: BTreeMap<String, RoaringBitmap>,
    /// Slots ohne ACL-Label (für jeden Principal sichtbar, `D-54`).
    pub(crate) no_acl: RoaringBitmap,
    /// Vektorindex (Flat-Tail plus HNSW im Hintergrund).
    pub(crate) vectors: VectorState,
    /// Text-Tail im RAM (`slot -> deterministisch tokenisierte Terme`).
    pub(crate) text: TextView,
    /// Metadaten-Bitmap-Index (`feld -> wert -> slots`, `E-2`).
    pub(crate) metadata: MetadataIndex,
    /// Aktuelle Dokument-Manifeste (`doc_key -> DocumentManifest`).
    pub(crate) relations: crate::relations::index::RelationIndex,
    pub(crate) manifests: BTreeMap<DocKey, DocumentManifest>,
    /// Rückabbildung `ChunkSlot -> DocKey` dieser Generation für die AAD-Prüfung versiegelter
    /// Vektoren im `StoreRescoreReader` (`D-229`).
    pub(crate) slot_doc: BTreeMap<ChunkSlot, DocKey>,
}

impl CollectionViewState {
    /// Übernimmt ein Manifest und setzt die ACL- sowie `slot_doc`-Zuordnung seiner Slots neu (`D-54`, `D-229`).
    pub(crate) fn index_manifest(&mut self, doc_key: DocKey, manifest: DocumentManifest) {
        for &slot in &manifest.chunk_slots {
            let raw = slot.as_u32();
            self.no_acl.remove(raw);
            self.acl_by_label.retain(|_, bm| {
                bm.remove(raw);
                !bm.is_empty()
            });
            if manifest.acl_labels.is_empty() {
                self.no_acl.insert(raw);
            } else {
                for label in &manifest.acl_labels {
                    self.acl_by_label
                        .entry(label.clone())
                        .or_default()
                        .insert(raw);
                }
            }
            self.slot_doc.insert(slot, doc_key.clone());
        }
        self.manifests.insert(doc_key, manifest);
    }

    /// Entfernt ein Dokument-Manifest aus der Live-Sicht. `slot_doc` behält bereits vergebene
    /// Slots für gepinnte ältere Lesestände bis `purge_text_now`, `rekey_view` oder `reload_manifests`.
    pub(crate) fn remove_manifest(&mut self, doc_key: &DocKey) {
        self.manifests.remove(doc_key);
    }
}

/// Abgeleitete Sicht einer Collection-Generation.
#[cfg_attr(contextra_engine_loom, allow(dead_code))]
pub struct CollectionView {
    pub(crate) tenant: TenantId,
    pub(crate) col: CatalogColId,
    pub(crate) gen: GenerationId,
    /// Sequenz, ab der umgeschlüsselte Slots dieser Generation sichtbar sind (`CommitSeq(0)` bei Gen 0).
    cutover_seq: CommitSeq,
    pub vis: VisTable,
    pub(crate) next_slot: AtomicU32,
    pub(crate) total_slots: AtomicU64,
    pub(crate) retired_slots: AtomicU64,
    pub(crate) state: RwLock<CollectionViewState>,
    /// Kooperatives Abbruch-Flag für laufende Hintergrund-HNSW-Aufbauten (`E-05`).
    pub(crate) hnsw_cancel: AtomicBool,
    /// `true`, sobald die `MandatorySync`-Schichten (`VisTable`, `MetadataIndex`,
    /// `RelationIndex`, ACL/Taint) vollständig synchron aufgebaut sind (`Z-9`, `F-01`, `D-184`).
    /// Solange `false`, antwortet die Suche fail-closed (`hits = []`, `security_index_rebuilding`).
    security_index_ready: AtomicBool,
    /// Lesestände laufender Anfragen: `CommitSeq -> Anzahl`.
    readers: Mutex<BTreeMap<CommitSeq, usize>>,
}

impl super::view_slot::CutoverView for CollectionView {
    fn cutover_seq(&self) -> CommitSeq {
        self.cutover_seq
    }
}

/// Meldet einen Lesestand bis zum Drop an; Postings, die er sieht, bleiben so lange.
pub(crate) struct ReaderGuard {
    view: Arc<CollectionView>,
    seq: CommitSeq,
}

impl Drop for ReaderGuard {
    fn drop(&mut self) {
        let mut readers = self.view.readers.lock();
        if let Some(n) = readers.get_mut(&self.seq) {
            *n = n.saturating_sub(1);
            if *n == 0 {
                readers.remove(&self.seq);
            }
        }
    }
}

impl CollectionView {
    /// Meldet den Lesestand einer Anfrage an.
    pub(crate) fn enter(self: &Arc<Self>, seq: CommitSeq) -> ReaderGuard {
        let mut readers = self.readers.lock();
        let n = readers.entry(seq).or_insert(0);
        *n = n.saturating_add(1);
        ReaderGuard {
            view: Arc::clone(self),
            seq,
        }
    }

    /// `true`, wenn `slot` zurückgezogen ist und kein angemeldeter Lesestand (`>= oldest`)
    /// ihn mehr sehen kann.
    fn can_purge_slot(&self, slot: ChunkSlot, oldest: Option<CommitSeq>) -> bool {
        if !self.vis.is_retired(slot) {
            return false;
        }
        match oldest {
            None => true,
            Some(seq) => {
                self.vis.ins(slot).is_some_and(|ins| ins <= seq) && !self.vis.visible(slot, seq)
            }
        }
    }

    /// Löschpfad (`B-24`, `#A2`): entfernt tote Einträge in Text-, Relations-, Metadaten- und
    /// ACL-/Taint-Sichten sofort, unabhängig von Kompaktierungsschwellen.
    pub(crate) fn purge_text_now(&self) {
        let oldest = self.oldest_reader();
        let mut st = self.state.write();
        st.text.purge_dead_now(oldest);
        st.relations.purge_dead_now(oldest);
        let _purged_metadata = st.metadata.purge_dead_now(oldest);
        st.acl_by_label.retain(|_, bm| {
            let dead: RoaringBitmap = bm
                .iter()
                .filter(|&raw| self.can_purge_slot(ChunkSlot(raw), oldest))
                .collect();
            if !dead.is_empty() {
                *bm -= &dead;
            }
            !bm.is_empty()
        });
        let dead_no_acl: RoaringBitmap = st
            .no_acl
            .iter()
            .filter(|&raw| self.can_purge_slot(ChunkSlot(raw), oldest))
            .collect();
        if !dead_no_acl.is_empty() {
            st.no_acl -= &dead_no_acl;
        }
        let dead_tainted: RoaringBitmap = st
            .tainted
            .iter()
            .filter(|&raw| self.can_purge_slot(ChunkSlot(raw), oldest))
            .collect();
        if !dead_tainted.is_empty() {
            st.tainted -= &dead_tainted;
        }
        st.slot_doc
            .retain(|&slot, _| !self.can_purge_slot(slot, oldest));
    }

    /// Ältester angemeldeter Lesestand.
    pub(crate) fn oldest_reader(&self) -> Option<CommitSeq> {
        self.readers.lock().keys().next().copied()
    }

    pub fn new(tenant: TenantId, col: CatalogColId, gen: GenerationId) -> Self {
        Self::with_cutover_seq(tenant, col, gen, CommitSeq::ZERO)
    }

    pub fn with_cutover_seq(
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
        cutover_seq: CommitSeq,
    ) -> Self {
        Self {
            tenant,
            col,
            gen,
            cutover_seq,
            vis: VisTable::new(),
            next_slot: AtomicU32::new(0),
            total_slots: AtomicU64::new(0),
            retired_slots: AtomicU64::new(0),
            readers: Mutex::default(),
            hnsw_cancel: AtomicBool::new(false),
            security_index_ready: AtomicBool::new(true),
            state: RwLock::new(CollectionViewState::default()),
        }
    }

    /// Prüft, ob die `MandatorySync`-Sicherheitsschichten vollständig bereit sind (`Z-9`, `F-01`).
    pub(crate) fn is_security_index_ready(&self) -> bool {
        self.security_index_ready.load(Ordering::Acquire)
    }

    /// Markiert den Zustand der `MandatorySync`-Sicherheitsschichten (`Z-9`, `F-01`).
    pub(crate) fn set_security_index_ready(&self, ready: bool) {
        self.security_index_ready.store(ready, Ordering::Release);
    }

    /// Signalisiert laufenden Hintergrund-HNSW-Aufbauten den kooperativen Abbruch (`E-05`).
    pub(crate) fn cancel_hnsw_build(&self) {
        self.hnsw_cancel.store(true, Ordering::Release);
    }

    /// Sequenz, ab der diese Sicht nach einem Cutover gültig ist.
    #[cfg_attr(not(any(test, contextra_engine_loom)), allow(dead_code))]
    pub fn cutover_seq(&self) -> CommitSeq {
        self.cutover_seq
    }

    /// Generation dieser Sicht (für Loom-Tests gegen die echten Cutover-Typen, `P09`).
    #[cfg(contextra_engine_loom)]
    pub const fn generation(&self) -> GenerationId {
        self.gen
    }

    /// Aktualisiert `next_slot` monoton auf mindestens `slot + 1`.
    pub(crate) fn observe_slot(&self, slot: ChunkSlot) {
        let candidate = slot.as_u32().saturating_add(1);
        self.next_slot.fetch_max(candidate, Ordering::AcqRel);
    }

    /// Anteil der retirten Slots an allen jemals angelegten Slots dieser Generation (`D-95`).
    #[expect(
        clippy::cast_precision_loss,
        reason = "D-93/compaction-heuristic: Verhältnisschätzung für retired_ratio"
    )]
    pub(crate) fn retired_ratio(&self) -> f64 {
        let total = self.total_slots.load(Ordering::Acquire);
        if total == 0 {
            return 0.0;
        }
        let retired = self.retired_slots.load(Ordering::Acquire);
        (retired as f64) / (total as f64)
    }

    /// Erzeugt eine eingefrorene Kopie dieser Collection-Sicht bei `seq` für V4-Flush.
    ///
    /// `since = None`: Vollstand (`freeze_at`). `since = Some(s)`: nur das Delta `(s, seq]`
    /// (`freeze_delta`, WPS-04): Nutzdaten der in `(s, seq]` eingefügten Slots und die
    /// Sichtbarkeitseinträge der darin eingefügten oder zurückgezogenen Slots.
    pub(crate) fn freeze(&self, seq: CommitSeq, since: Option<CommitSeq>) -> FrozenCollectionView {
        let next_slot = self.next_slot.load(Ordering::Acquire);
        let after_since = |s: CommitSeq| since.is_none_or(|b| s > b);
        let mut vis_entries = self.vis.snapshot_entries(seq, next_slot);
        vis_entries.retain(|(_, ins, ret)| after_since(*ins) || ret.is_some_and(after_since));
        // Zum Stand `seq` bereits retirte Slots gehören nicht in den Segmentinhalt (`B-24`).
        let in_view = |slot: ChunkSlot| {
            self.vis
                .ins(slot)
                .is_some_and(|i| i <= seq && after_since(i))
                && self.vis.visible(slot, seq)
        };
        let (text_postings, doc_lengths) = self.state.read().text.freeze(in_view);

        FrozenCollectionView {
            tenant: self.tenant,
            col: self.col,
            gen: self.gen,
            next_slot,
            // Vektoren stehen dauerhaft unter eigenen Schlüsseln im Store (`B-545`, `B-717`).
            vectors: Vec::new(),
            text_postings,
            doc_lengths,
            vis_entries,
            hnsw_snapshot: None,
            text_analyzer_fp: Some(current_analyzer_fp()),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod text_view_tests {
    use super::*;
    use contextra_text::tail::PostingSource;

    fn seq(n: u64) -> CommitSeq {
        CommitSeq::from_wire(n)
    }

    /// Postings verschwinden erst, wenn kein angemeldeter Leser den Slot mehr sehen kann.
    #[test]
    fn bereinigung_wartet_auf_den_aeltesten_leser() {
        let mut view = TextView::default();
        for slot in 0..200u32 {
            view.insert(ChunkSlot(slot), "apfel").unwrap();
        }
        let retire = |view: &mut TextView, range: std::ops::Range<u32>, now: u64| {
            for slot in range {
                view.retire(ChunkSlot(slot), seq(now));
            }
        };
        let present = |view: &TextView, slot| view.tail.doc_len(ChunkSlot(slot)).is_some();

        retire(&mut view, 0..100, 10);
        // Erster Lauf: nur die Grenze setzen.
        view.purge(seq(10), None);
        assert!(present(&view, 0));
        // Ein Leser am Stand 9 sieht die Slots noch.
        view.purge(seq(11), Some(seq(9)));
        assert!(present(&view, 0));
        view.purge(seq(12), None);
        assert!(!present(&view, 0));
        assert!(present(&view, 100));
    }

    /// `B-24`: Der Löschpfad bereinigt unabhängig von der Mindestzahl toter Einträge.
    #[test]
    fn erase_bereinigt_auch_unter_der_schwelle() {
        let mut view = TextView::default();
        for slot in 0..4u32 {
            view.insert(ChunkSlot(slot), "geheimwort").unwrap();
        }
        view.retire(ChunkSlot(1), seq(5));
        // Normalbetrieb: unter der Schwelle bleibt der Eintrag stehen.
        view.purge(seq(5), None);
        view.purge(seq(6), None);
        assert!(view.tail.doc_len(ChunkSlot(1)).is_some());
        view.purge_dead_now(None);
        assert!(view.tail.doc_len(ChunkSlot(1)).is_none());
        assert!(view.tail.doc_len(ChunkSlot(0)).is_some());
    }

    /// `B-24`: Ein angemeldeter älterer Leser hält den Eintrag auch beim Löschpfad.
    #[test]
    fn erase_respektiert_aeltesten_leser() {
        let mut view = TextView::default();
        view.insert(ChunkSlot(0), "geheimwort").unwrap();
        view.retire(ChunkSlot(0), seq(5));
        view.purge_dead_now(Some(seq(4)));
        assert!(view.tail.doc_len(ChunkSlot(0)).is_some());
        view.purge_dead_now(Some(seq(5)));
        assert!(view.tail.doc_len(ChunkSlot(0)).is_none());
    }

    /// `#A2`: `CollectionView::purge_text_now` bereinigt auch Metadaten und leer gewordene
    /// `acl_by_label`-Einträge und respektiert dabei aktive ältere Leser.
    #[test]
    fn purge_text_now_bereinigt_metadaten_und_acl_labels() {
        use contextra_store::record::MetadataScalar;
        use contextra_types::FilterExpr;

        let view = Arc::new(CollectionView::new(
            TenantId::SYSTEM,
            CatalogColId(1),
            GenerationId(0),
        ));
        view.vis.record_insert(ChunkSlot(0), seq(1));
        view.vis.record_insert(ChunkSlot(1), seq(1));
        {
            let mut st = view.state.write();
            st.metadata.insert(
                ChunkSlot(0),
                &BTreeMap::from([(
                    "geheim".to_string(),
                    MetadataScalar::Str("klartext-aus-view".into()),
                )]),
            );
            st.acl_by_label
                .entry("nur-geloescht".to_string())
                .or_default()
                .insert(0);
            st.acl_by_label
                .entry("geteilt".to_string())
                .or_default()
                .insert(0);
            st.acl_by_label
                .entry("geteilt".to_string())
                .or_default()
                .insert(1);
        }

        view.vis.record_retire(ChunkSlot(0), seq(5));
        view.state.write().metadata.retire(ChunkSlot(0), seq(5));

        // Ein älterer aktiver Leser hält Metadaten und ACL-Label noch fest.
        let guard = view.enter(seq(4));
        view.purge_text_now();
        {
            let st = view.state.read();
            assert!(st.acl_by_label.contains_key("nur-geloescht"));
            let uni = RoaringBitmap::from_iter([0u32, 1u32]);
            let hits = st
                .metadata
                .eval(
                    &FilterExpr::Eq {
                        field: "geheim".into(),
                        value: serde_json::json!("klartext-aus-view"),
                    },
                    &uni,
                    &|| false,
                )
                .unwrap();
            assert_eq!(hits.iter().collect::<Vec<_>>(), vec![0]);
        }

        // Nach Freigabe des Lesers verschwinden Metadaten und das leere ACL-Label vollständig.
        drop(guard);
        view.purge_text_now();
        let st = view.state.read();
        assert!(!st.acl_by_label.contains_key("nur-geloescht"));
        assert_eq!(
            st.acl_by_label
                .get("geteilt")
                .unwrap()
                .iter()
                .collect::<Vec<_>>(),
            vec![1]
        );
        let uni = RoaringBitmap::from_iter([0u32, 1u32]);
        let hits = st
            .metadata
            .eval(
                &FilterExpr::Eq {
                    field: "geheim".into(),
                    value: serde_json::json!("klartext-aus-view"),
                },
                &uni,
                &|| false,
            )
            .unwrap();
        assert!(hits.is_empty());
    }

    /// `B-24`: `freeze` enthält keine zum Stand `seq` bereits retirten Slots.
    #[test]
    fn freeze_enthaelt_keine_retirten_slots() {
        let view = CollectionView::new(TenantId::SYSTEM, CatalogColId(1), GenerationId(0));
        {
            let mut st = view.state.write();
            for slot in 0..3u32 {
                view.vis.record_insert(ChunkSlot(slot), seq(1));
                st.text.insert(ChunkSlot(slot), "geheimwort").unwrap();
            }
        }
        view.next_slot.store(3, Ordering::Release);
        view.vis.record_retire(ChunkSlot(1), seq(3));
        view.state.write().text.retire(ChunkSlot(1), seq(3));

        let frozen = view.freeze(seq(4), None);
        assert!(frozen.doc_lengths.iter().all(|(s, _)| *s != ChunkSlot(1)));
        assert!(frozen
            .text_postings
            .iter()
            .flat_map(|(_, list)| list)
            .all(|(s, _)| *s != ChunkSlot(1)));
        // Ein Stand vor dem Retire sieht den Slot noch.
        let before = view.freeze(seq(2), None);
        assert!(before.doc_lengths.iter().any(|(s, _)| *s == ChunkSlot(1)));
    }

    /// S4c: `TextView::stats_over` gleicht in allen Zweigen (voll, kleiner Ausschluss,
    /// großer Ausschluss, nach `purge` und `remap`) exakt `CorpusStats::over`.
    #[test]
    fn stats_over_gleicht_corpus_stats_over_nach_insert_purge_und_remap() {
        let mut view = TextView::default();
        for slot in 0..100u32 {
            let text = match slot % 3 {
                0 => "arbeitsvertrag frist kuendigung",
                1 => "datenschutzrichtlinie speicherung",
                _ => "allgemeiner abschnitt",
            };
            view.insert(ChunkSlot(slot), text).unwrap();
        }
        // Einige Slots bereinigen.
        for slot in 0..30u32 {
            view.retire(ChunkSlot(slot), seq(1));
        }
        view.purge(seq(1), None);
        view.purge(seq(2), None);

        let check = |v: &TextView, allowed: &RoaringBitmap| {
            let expected = CorpusStats::over(allowed, &[&v.tail]);
            assert_eq!(v.stats_over(allowed, &|| false), Some(expected));
        };

        // `B-738`: Die Differenzschleife prüft die Frist.
        let fewer: RoaringBitmap = (33..100).collect();
        assert_eq!(view.stats_over(&fewer, &|| true), None);

        // 1. Alle sichtbaren Slots (O(1)-Pfad).
        let all: RoaringBitmap = (30..100).collect();
        check(&view, &all);

        // 2. Wenige ausgeschlossene Slots (Differenzpfad).
        let few_excluded: RoaringBitmap = (33..100).collect();
        check(&view, &few_excluded);

        // 3. Viele ausgeschlossene Slots (Fallback auf CorpusStats::over).
        let many_excluded: RoaringBitmap = (90..100).collect();
        check(&view, &many_excluded);

        // 4. Nach `remap`.
        let mapping: BTreeMap<u32, u32> = (30..100).map(|s| (s, s - 30)).collect();
        let remapped = view.remap(&mapping).unwrap();
        let remapped_all: RoaringBitmap = (0..70).collect();
        check(&remapped, &remapped_all);
        let remapped_few: RoaringBitmap = (2..70).collect();
        check(&remapped, &remapped_few);
    }

    /// S5: `freeze -> encode_csg2_text -> decode_csg2_text -> SegmentPostings` + Tail
    /// liefert bei `search` bitgleiche Ergebnisse zu einem einzigen `TextTail`.
    #[test]
    fn restore_segment_postings_gleicht_tail() {
        use contextra_store::csg2::{decode_csg2_text, encode_csg2_text};
        use contextra_text::tail::SegmentPostings;
        use contextra_text::{analyze_query, search, Bm25Params};
        use std::collections::BTreeSet;

        let mut full = TextTail::new(TextTailLimits::default());
        let mut frozen_src = TextTail::new(TextTailLimits::default());
        let mut delta = TextTail::new(TextTailLimits::default());

        let docs = [
            (0u32, "Arbeitsvertrag Regelung Datenschutzrichtlinie"),
            (1u32, "Kündigungsfrist Probezeit Arbeitsvertrag"),
            (2u32, "Datenschutzrichtlinie Auskunft Speicherung"),
            (3u32, "Haftpflichtversicherungsvertrag Kündigungsfrist"),
        ];
        for (slot, text) in docs {
            let a = analyze_text(text).unwrap();
            full.insert(ChunkSlot(slot), &a).unwrap();
            if slot < 2 {
                frozen_src.insert(ChunkSlot(slot), &a).unwrap();
            } else {
                delta.insert(ChunkSlot(slot), &a).unwrap();
            }
        }

        let (postings, lengths) = frozen_src.freeze(|_| true);
        let (encoded, _, _) = encode_csg2_text(
            TenantId::SYSTEM,
            CatalogColId(1),
            GenerationId(1),
            &lengths,
            &postings,
            &BTreeSet::new(),
            None,
        )
        .unwrap();
        let (_, decoded_lengths, decoded_postings) =
            decode_csg2_text(bytes::Bytes::from(encoded), "restore_test.csg", None).unwrap();
        let segment = SegmentPostings::from_decoded(&decoded_lengths, &decoded_postings).unwrap();

        let allowed: RoaringBitmap = [0u32, 1, 2, 3].into_iter().collect();
        let q = analyze_query("Arbeitsvertrag Kündigungsfrist", &analyzer_config()).unwrap();
        let params = Bm25Params::default();

        let full_sources: [&dyn PostingSource; 1] = [&full];
        let full_stats = CorpusStats::over(&allowed, &full_sources);
        let expected = search(&full_sources, &q, &allowed, &full_stats, &params, 10).unwrap();

        let split_sources: [&dyn PostingSource; 2] = [&segment, &delta];
        let split_stats = CorpusStats::over(&allowed, &split_sources);
        let got = search(&split_sources, &q, &allowed, &split_stats, &params, 10).unwrap();

        assert_eq!(got.len(), expected.len());
        for (g, e) in got.iter().zip(&expected) {
            assert_eq!(g.slot, e.slot);
            assert_eq!(g.score.to_bits(), e.score.to_bits());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use contextra_types::{CatalogColId, GenerationId, TenantId};
    use contextra_vector::index::SearchRequest;
    use contextra_vector::RoaringBitmap;

    const DIM: usize = 16;

    /// Deterministische Pseudovektoren (xorshift), keine Zeit und kein Zufall aus der Umgebung.
    fn vector(i: u32) -> Vec<f32> {
        let mut x = u64::from(i).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        (0..DIM)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                (f32::from(u16::try_from(x % 2000).unwrap_or(0)) / 1000.0) - 1.0
            })
            .collect()
    }

    const MIN_VECTORS: u32 = 600;

    fn view() -> Arc<CollectionView> {
        let v = Arc::new(CollectionView::new(
            TenantId(1),
            CatalogColId(1),
            GenerationId(1),
        ));
        v.state.write().vectors =
            VectorState::with_thresholds(usize::try_from(MIN_VECTORS).unwrap_or(0), 100);
        v
    }

    fn fill(view: &Arc<CollectionView>, n: u32) {
        for i in 0..n {
            let mut st = view.state.write();
            st.vectors.put(ChunkSlot(i), &vector(i)).unwrap();
            st.has_vector.insert(i);
            view.observe_slot(ChunkSlot(i));
        }
    }

    /// I-19: Der Aufbau läuft im Hintergrund; Schreiben und Suchen bleiben währenddessen möglich.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn hnsw_catches_up_without_blocking_commit() {
        let v = view();
        fill(&v, MIN_VECTORS + 100);
        // Ein belegter `L2`-Permit (Nachbartests) lässt den Anstoß verfallen, siehe `wait_for_hnsw`.
        for _ in 0..1200 {
            maybe_spawn_hnsw_build(&v);
            let st = v.state.read();
            if st.vectors.building || st.vectors.hnsw_covered() > 0 {
                break;
            }
            drop(st);
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        {
            let st = v.state.read();
            assert!(
                st.vectors.building || st.vectors.hnsw_covered() > 0,
                "Job muss geplant sein"
            );
        }
        // Weiter schreiben, während der Job läuft.
        fill_range(&v, MIN_VECTORS + 100, 50);
        for _ in 0..600 {
            if v.state.read().vectors.hnsw_covered() > 0 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        let st = v.state.read();
        assert!(
            st.vectors.hnsw_covered() >= usize::try_from(MIN_VECTORS).unwrap_or(0),
            "HNSW nicht veröffentlicht"
        );
        assert!(!st.vectors.building);
    }

    /// B-354: Ein veralteter Aufbau (Slot der Eingabe überschrieben) darf `dirty` nicht löschen,
    /// sonst bliebe die Änderung für Leser unsichtbar.
    #[test]
    fn stale_build_keeps_dirty() {
        let mut vs = VectorState::with_thresholds(10, 1);
        for i in 0..20u32 {
            vs.put(ChunkSlot(i), &vector(i)).unwrap();
        }
        vs.publish();
        assert!(!vs.is_dirty());
        let job = vs.writer.build_job(20).expect("Job");
        let graph = job.run(&AtomicBool::new(false)).unwrap();
        // Überschreiben eines Eingabe-Slots macht den Graphen veraltet.
        vs.put(ChunkSlot(3), &vector(999)).unwrap();
        assert!(vs.is_dirty());
        vs.finish_build(graph);
        assert!(vs.is_dirty(), "Stale darf dirty nicht zurücksetzen");
        vs.publish();
        assert!(!vs.is_dirty());
        // Gegenprobe: ein passender Graph veröffentlicht und löscht dirty.
        let job = vs.writer.build_job(20).expect("Job");
        let graph = job.run(&AtomicBool::new(false)).unwrap();
        vs.put(ChunkSlot(20), &vector(20)).unwrap();
        vs.finish_build(graph);
        assert!(!vs.is_dirty());
        assert!(vs.hnsw_covered() >= 20);
    }

    fn fill_range(view: &Arc<CollectionView>, from: u32, n: u32) {
        for i in from..from + n {
            let mut st = view.state.write();
            st.vectors.put(ChunkSlot(i), &vector(i)).unwrap();
            st.has_vector.insert(i);
        }
    }

    /// Differenzialtest: HNSW ∪ Flat findet gegenüber dem exakten Scan fast alle Top-10.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn hnsw_union_flat_matches_exact_scan() {
        let v = view();
        let n = MIN_VECTORS + 500;
        fill(&v, n);
        wait_for_hnsw(&v);
        // Tail oberhalb des Präfixes: noch nicht im Graphen.
        fill_range(&v, n, 200);
        let total = n + 200;
        let mut allowed = RoaringBitmap::new();
        allowed.insert_range(0..total);
        let reader = {
            let mut st = v.state.write();
            st.vectors.publish();
            st.vectors.reader()
        };
        let mut hit = 0usize;
        let queries = 20u32;
        for q in 0..queries {
            let query = vector(1_000_000 + q);
            let got = reader
                .search(&SearchRequest::new(&query, 10, &allowed).with_ef(200))
                .unwrap();
            let mut exact: Vec<(u32, f32)> = (0..total)
                .map(|i| {
                    let d = cosine_distance(&query, &vector(i));
                    (i, d)
                })
                .collect();
            exact.sort_by(|a, b| a.1.total_cmp(&b.1));
            let truth: Vec<u32> = exact.iter().take(10).map(|e| e.0).collect();
            hit += got.iter().filter(|(s, _)| truth.contains(&s.0)).count();
        }
        let recall = f64::from(u32::try_from(hit).unwrap_or(0)) / f64::from(queries * 10);
        assert!(recall >= 0.9, "Recall@10 {recall} < 0.9");
    }

    /// F-11: Der Aufbau hängt nicht am Tokio-Blocking-Pool, sondern am `ComputePool`.
    #[test]
    fn hnsw_build_runs_without_tokio_runtime() {
        let v = view();
        fill(&v, MIN_VECTORS + 100);
        wait_for_hnsw(&v);
    }

    /// Stößt den Aufbau an, bis ein Segment steht. Der `L2`-Permit des prozessweiten Pools kann
    /// von Nachbartests belegt sein (bei 3 Kernen gibt es genau einen); ein Anstoß verfällt dann
    /// folgenlos, und im Betrieb plant die nächste Suche oder der nächste Commit neu.
    fn wait_for_hnsw(v: &Arc<CollectionView>) {
        for _ in 0..1200 {
            maybe_spawn_hnsw_build(v);
            if v.state.read().vectors.hnsw_covered() > 0 {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("HNSW-Aufbau nach 120 s nicht fertig");
    }

    /// Ein bei belegtem `L2`-Permit verfallener Anstoß hinterlässt keinen hängenden Zustand.
    #[test]
    fn hnsw_build_recovers_after_busy_pool() {
        let pool = crate::compute_pool::default_pool().unwrap();
        let gate = Arc::new(parking_lot::RwLock::new(()));
        let closed = gate.write();
        let mut held = 0;
        // Alle freien Permits belegen; Nachbartests können welche halten, dann sind es weniger.
        loop {
            let gate = Arc::clone(&gate);
            if !pool.try_spawn_background(move || drop(gate.read())) {
                break;
            }
            held += 1;
        }
        let v = view();
        fill(&v, MIN_VECTORS + 100);
        maybe_spawn_hnsw_build(&v);
        {
            let st = v.state.read();
            assert!(!st.vectors.building, "verfallener Anstoß ({held} belegt)");
            assert_eq!(st.vectors.hnsw_covered(), 0);
        }
        drop(closed);
        wait_for_hnsw(&v);
    }

    /// F-11: Wird die Engine ohne `close` verworfen, bricht der Aufbau trotzdem ab.
    #[test]
    fn drop_of_applier_cancels_builds() {
        let applier = crate::apply::EngineApplier::new();
        let v = applier.get_or_create_view(TenantId(1), CatalogColId(1), GenerationId(0));
        drop(applier);
        assert!(v.hnsw_cancel.load(Ordering::Acquire));
    }

    /// E-05: Ein gesetztes `hnsw_cancel`-Flag verhindert das Starten neuer Aufbauten und
    /// bricht `BuildJob::run` kooperativ ab, ohne einen Teilgraphen zu veröffentlichen.
    #[test]
    fn hnsw_build_respects_view_cancel_flag() {
        let v = view();
        fill(&v, MIN_VECTORS + 100);
        let job = {
            let st = v.state.read();
            st.vectors
                .writer
                .build_job(MIN_VECTORS + 100)
                .expect("Job")
                .with_ef_calibration(8, 0xC0FF_EE42)
        };
        v.cancel_hnsw_build();
        let err = job.run(&v.hnsw_cancel);
        assert!(
            matches!(err, Err(contextra_vector::VectorError::Cancelled)),
            "erwartet Cancelled, bekam {:?}",
            err.err()
        );
        assert_eq!(v.state.read().vectors.hnsw_covered(), 0);
    }

    /// E-05: `BuildJob::with_ef_calibration` berechnet das Zertifikat außerhalb des
    /// Schreib-Locks; `finish_build` veröffentlicht Graph und Zertifikat atomar.
    #[test]
    fn hnsw_build_attaches_precomputed_ef_cert() {
        let mut vs = VectorState::with_thresholds(10, 1);
        for i in 0..32u32 {
            vs.put(ChunkSlot(i), &vector(i)).unwrap();
        }
        vs.publish();
        let job = vs
            .writer
            .build_job(32)
            .expect("Job")
            .with_ef_calibration(8, 0xC0FF_EE42);
        let graph = job.run(&AtomicBool::new(false)).unwrap();
        assert!(vs.reader().ef_certificate().is_none());
        vs.finish_build(graph);
        let cert = vs
            .reader()
            .ef_certificate()
            .expect("ef_certificate muss nach publish_build gesetzt sein");
        assert!(cert.sample_count > 0);
        assert_eq!(cert.seed, 0xC0FF_EE42);
    }

    fn cosine_distance(a: &[f32], b: &[f32]) -> f32 {
        let (mut dot, mut na, mut nb) = (0.0f32, 0.0f32, 0.0f32);
        for (x, y) in a.iter().zip(b) {
            dot += x * y;
            na += x * x;
            nb += y * y;
        }
        1.0 - dot / (na.sqrt() * nb.sqrt())
    }
}

#[cfg(test)]
// `disallowed_methods`: `Instant::now` misst hier nur Laufzeiten.
#[allow(clippy::unwrap_used, clippy::disallowed_methods)]
mod exact_path_measurement {
    use super::*;

    const QUERIES: usize = 300;
    const RECALL_QUERIES: usize = 50;
    const CLUSTERS: u64 = 100;

    fn noise(mut state: u64, dim: usize) -> Vec<f32> {
        state = state.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        (0..dim)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (f32::from(u16::try_from(state % 20_001).unwrap_or(0)) / 10_000.0) - 1.0
            })
            .collect()
    }

    /// Vektor Nummer `i`: gleichverteilt oder um eines von `CLUSTERS` Zentren gruppiert.
    fn sample(i: u64, dim: usize, clustered: bool) -> Vec<f32> {
        let raw = noise(i + 1_000, dim);
        if !clustered {
            return raw;
        }
        noise(i % CLUSTERS + 1, dim)
            .iter()
            .zip(&raw)
            .map(|(c, r)| c + 0.25 * r)
            .collect()
    }

    fn cosine(a: &[f32], b: &[f32]) -> f64 {
        let (mut dot, mut na, mut nb) = (0.0f64, 0.0f64, 0.0f64);
        for (x, y) in a.iter().zip(b) {
            dot += f64::from(*x) * f64::from(*y);
            na += f64::from(*x) * f64::from(*x);
            nb += f64::from(*y) * f64::from(*y);
        }
        1.0 - dot / (na.sqrt() * nb.sqrt())
    }

    fn rss_mib() -> f64 {
        let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        status
            .lines()
            .find_map(|l| l.strip_prefix("VmRSS:"))
            .and_then(|v| v.split_whitespace().next())
            .and_then(|v| v.parse::<f64>().ok())
            .map_or(0.0, |kib| kib / 1024.0)
    }

    /// Messlauf zur Schwelle `HNSW_MIN_VECTORS` (E5/F-08): Latenz, Recall und RSS des exakten
    /// Pfads, wie ihn die Suche aufruft (`k = 50` Kandidaten). Aufruf:
    /// `cargo test --release -p contextra-engine --lib exact_path -- --ignored --nocapture`
    #[test]
    #[ignore = "Messlauf, nur im Release-Build aussagekräftig"]
    fn exact_path_30k() {
        measure(30_000);
    }

    #[test]
    #[ignore = "Messlauf, nur im Release-Build aussagekräftig"]
    fn exact_path_100k() {
        measure(100_000);
    }

    fn measure(n: u32) {
        for (dim, clustered) in [(128usize, false), (128, true), (384, false), (384, true)] {
            let before = rss_mib();
            let mut vs = VectorState::with_thresholds(usize::MAX - 1, usize::MAX);
            for i in 0..n {
                vs.put(ChunkSlot(i), &sample(u64::from(i), dim, clustered))
                    .unwrap();
            }
            vs.publish();
            let rss = rss_mib() - before;
            let raw_mib = f64::from(n) * dim as f64 * 4.0 / 1_048_576.0;
            let reader = vs.reader();
            let kind = if clustered { "gruppiert" } else { "zufall" };
            println!("dim={dim} n={n} {kind}: RSS-Zuwachs={rss:.0}MiB (f32 roh {raw_mib:.0}MiB)");
            let queries: Vec<Vec<f32>> = (0..QUERIES)
                .map(|q| sample(10_000_000 + q as u64, dim, clustered))
                .collect();
            for stride in [1u32, 10, 100, 1000] {
                let allowed: RoaringBitmap = (0..n).filter(|i| i % stride == stride / 2).collect();
                let mut times = Vec::with_capacity(QUERIES);
                let mut results = Vec::with_capacity(RECALL_QUERIES);
                for (q, query) in queries.iter().enumerate() {
                    let request = contextra_vector::index::SearchRequest::new(query, 50, &allowed)
                        .with_ef(128);
                    let start = std::time::Instant::now();
                    let got = reader.search(&request).unwrap();
                    times.push(start.elapsed());
                    if q < RECALL_QUERIES {
                        results.push(got);
                    }
                }
                let mut exact = vec![Vec::new(); RECALL_QUERIES];
                for i in &allowed {
                    let v = sample(u64::from(i), dim, clustered);
                    for (list, query) in exact.iter_mut().zip(&queries) {
                        list.push((cosine(query, &v), i));
                    }
                }
                let (mut hit10, mut want10, mut hit50, mut want50) = (0u32, 0u32, 0u32, 0u32);
                for (list, got) in exact.iter_mut().zip(&results) {
                    list.sort_by(|a, b| a.0.total_cmp(&b.0));
                    for (k, hit, want) in
                        [(10, &mut hit10, &mut want10), (50, &mut hit50, &mut want50)]
                    {
                        *want += u32::try_from(list.len().min(k)).unwrap();
                        let found = list
                            .iter()
                            .take(k)
                            .filter(|(_, s)| got.iter().take(k).any(|(g, _)| g.0 == *s))
                            .count();
                        *hit += u32::try_from(found).unwrap();
                    }
                }
                times.sort();
                let pct = |p: usize| {
                    times
                        .get(times.len() * p / 100)
                        .map_or(0.0, |d| d.as_secs_f64() * 1e3)
                };
                println!(
                    "dim={dim} n={n} {kind} zulässig={:.1}% p50={:.2}ms p99={:.2}ms recall@10={:.4} recall@50={:.4}",
                    100.0 / f64::from(stride),
                    pct(50),
                    pct(99),
                    f64::from(hit10) / f64::from(want10),
                    f64::from(hit50) / f64::from(want50),
                );
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod umschluesseln_tests {
    use super::*;

    /// `B-718`: Die Umschlüsselung übernimmt die Segmente.
    #[test]
    fn umschluesseln_behaelt_die_segmente() {
        let mut old = VectorState::with_thresholds(4, 4);
        for slot in 0..32u32 {
            let angle = slot as f32 * 0.1;
            old.put(ChunkSlot(slot), &[angle.cos(), angle.sin()])
                .unwrap();
        }
        let job = old.writer.build_job(32).unwrap();
        old.finish_build(job.run(&AtomicBool::new(false)).unwrap());
        assert_eq!(old.hnsw_covered(), 32);

        let identity: Vec<u32> = (0..32).collect();
        let new = old.compacted(&identity, &(0..32).collect()).unwrap();
        assert_eq!((new.len(), new.hnsw_covered()), (32, 32));
    }
}
