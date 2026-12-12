//! Abgeleitete RAM-Sichten je Collection-Generation (`SPEC §6.9`, §5.2).

use super::vis_table::VisTable;
use contextra_ports::FrozenCollectionView;
use contextra_store::record::DocumentManifest;
use contextra_types::{CatalogColId, ChunkSlot, CommitSeq, DocKey, GenerationId, TenantId};
use contextra_vector::index::{VectorConfig, VectorReader, VectorWriter};
use contextra_vector::DistanceMetric;
use parking_lot::RwLock;
use roaring::RoaringBitmap;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;

/// Ab dieser Vektorzahl baut ein Hintergrundjob den HNSW; darunter sucht der Index exakt (Flat).
const HNSW_MIN_VECTORS: usize = 20_000;
/// Untergrenze des ungedeckten Tails, ab der ein Neuaufbau geplant wird.
const HNSW_MIN_TAIL: usize = 8_192;

/// Vektorindex einer Collection-Sicht: Flat-Tail plus nachgeführter HNSW (`P8.4`, `I-19`, `I-20`).
///
/// Der Applier schreibt nur in den Flat-Tail und wartet nie auf den Graphen. Ein Hintergrundjob
/// baut den HNSW aus einem Snapshot des Tails und veröffentlicht ihn atomar. Bis dahin (und für
/// den Tail danach) sucht der Index exakt, `HNSW([0,covered)) ∪ Flat([covered,next))`.
pub(crate) struct VectorState {
    writer: VectorWriter,
    reader: VectorReader,
    /// Der Arbeitsstand enthält Änderungen, die der Leser noch nicht sieht.
    dirty: bool,
    /// Ein Aufbaujob läuft; es läuft nie mehr als einer je Sicht.
    building: bool,
    /// Vektorzahl, ab der ein HNSW gebaut wird.
    min_vectors: usize,
    /// Untergrenze des ungedeckten Tails für einen Neuaufbau.
    min_tail: usize,
}

impl Default for VectorState {
    fn default() -> Self {
        Self::with_thresholds(HNSW_MIN_VECTORS, HNSW_MIN_TAIL)
    }
}

impl VectorState {
    pub(crate) fn with_thresholds(min_vectors: usize, min_tail: usize) -> Self {
        let mut config = VectorConfig::new(DistanceMetric::Cosine);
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

    pub(crate) fn raw(&self, slot: ChunkSlot) -> Option<&[f32]> {
        self.writer.raw_vector(slot)
    }

    pub(crate) fn slots(&self) -> impl Iterator<Item = u32> + '_ {
        self.writer.slots()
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

    /// Leser auf den zuletzt veröffentlichten Stand.
    pub(crate) fn reader(&self) -> VectorReader {
        self.reader.clone()
    }

    /// Kein Aufbau läuft und keiner ist fällig (Index eingeschwungen).
    pub(crate) fn is_idle(&self) -> bool {
        !self.building && !self.due()
    }

    /// Ein Neuaufbau ist fällig: genug Vektoren, kein Job in Arbeit, ungedeckter Tail groß genug.
    fn due(&self) -> bool {
        let len = self.writer.len();
        let covered = self.writer.hnsw_covered();
        let tail = len.saturating_sub(covered);
        !self.building && len >= self.min_vectors && tail >= self.min_tail.max(covered / 2)
    }
}

/// Plant bei Bedarf einen HNSW-Aufbau und führt ihn auf dem Blocking-Pool aus (`I-19`).
///
/// Ohne Tokio-Laufzeit (reiner Sync-Test) bleibt es beim exakten Flat-Scan. Ein fehlgeschlagener
/// oder veralteter Aufbau ändert nichts: der Flat-Pfad liefert weiter exakte Treffer.
pub(crate) fn maybe_spawn_hnsw_build(view: &Arc<CollectionView>) {
    let Ok(handle) = tokio::runtime::Handle::try_current() else {
        return;
    };
    let job = {
        let mut st = view.state.write();
        if !st.vectors.due() {
            return;
        }
        let upto = view.next_slot.load(Ordering::Acquire);
        let Some(job) = st.vectors.writer.build_job(upto) else {
            return;
        };
        st.vectors.building = true;
        job
    };
    let view = Arc::clone(view);
    drop(handle.spawn_blocking(move || {
        let built = job.run(&AtomicBool::new(false));
        let mut st = view.state.write();
        st.vectors.building = false;
        match built {
            Ok(graph) => match st.vectors.writer.publish_build(graph) {
                Ok(_) => st.vectors.dirty = false,
                Err(e) => tracing::error!(error = %e, "HNSW-Veröffentlichung fehlgeschlagen"),
            },
            Err(e) => tracing::error!(error = %e, "HNSW-Aufbau fehlgeschlagen"),
        }
    }));
}

/// Text-Tail mit invertiertem Index (`P8.4`): Tokens je Slot (für Freeze und Cutover) plus
/// Postings `term -> (slot, tf)` und dichte Dokumentlängen. Ein Slot wird einmal je Generation
/// geschrieben; Retire entfernt nichts, die ACL-/Retire-Sicht (`scope.allowed`) filtert.
#[derive(Default)]
pub(crate) struct TextTail {
    docs: BTreeMap<ChunkSlot, Vec<String>>,
    postings: BTreeMap<String, Vec<(u32, u32)>>,
    /// Länge je Slot; `u32::MAX` = kein Text.
    lens: Vec<u32>,
}

impl TextTail {
    pub(crate) const ABSENT: u32 = u32::MAX;

    /// Setzt die Tokens eines Slots; ein vorhandener Eintrag wird samt Postings ersetzt.
    pub(crate) fn insert(&mut self, slot: ChunkSlot, tokens: Vec<String>) {
        if let Some(old) = self.docs.get(&slot) {
            for term in old.iter().collect::<std::collections::BTreeSet<_>>() {
                if let Some(list) = self.postings.get_mut(term.as_str()) {
                    list.retain(|&(s, _)| s != slot.0);
                }
            }
        }
        let mut tf: BTreeMap<&str, u32> = BTreeMap::new();
        for t in &tokens {
            let e = tf.entry(t.as_str()).or_insert(0);
            *e = e.saturating_add(1);
        }
        for (term, n) in tf {
            self.postings
                .entry(term.to_owned())
                .or_default()
                .push((slot.0, n));
        }
        let idx = slot.0 as usize;
        if self.lens.len() <= idx {
            self.lens.resize(idx + 1, Self::ABSENT);
        }
        if let Some(l) = self.lens.get_mut(idx) {
            *l = u32::try_from(tokens.len()).unwrap_or(Self::ABSENT - 1);
        }
        self.docs.insert(slot, tokens);
    }

    pub(crate) fn get(&self, slot: &ChunkSlot) -> Option<&Vec<String>> {
        self.docs.get(slot)
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (&ChunkSlot, &Vec<String>)> {
        self.docs.iter()
    }

    /// Länge des Slots in Tokens, falls Text vorhanden.
    pub(crate) fn len_of(&self, slot: u32) -> Option<u32> {
        self.lens
            .get(slot as usize)
            .copied()
            .filter(|&l| l != Self::ABSENT)
    }

    /// Postings eines Terms (`(slot, tf)`, unsortiert).
    pub(crate) fn postings(&self, term: &str) -> &[(u32, u32)] {
        self.postings.get(term).map_or(&[], Vec::as_slice)
    }
}

/// Veränderliche Sekundärsichten einer [`CollectionView`] (Single-Writer durch Applier-Task).
#[derive(Default)]
pub(crate) struct CollectionViewState {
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
    pub(crate) text_tail: TextTail,
    /// Aktuelle Dokument-Manifeste (`doc_key -> DocumentManifest`).
    pub(crate) manifests: BTreeMap<DocKey, DocumentManifest>,
    /// SUPERSEDES-Beziehungen (`ersetzendes_doc -> [ersetzte_docs]`, `E-53`).
    pub(crate) supersedes: BTreeMap<DocKey, Vec<DocKey>>,
}

impl CollectionViewState {
    /// Übernimmt ein Manifest und setzt die ACL-Zuordnung seiner Slots neu (`D-54`).
    pub(crate) fn index_manifest(&mut self, doc_key: DocKey, manifest: DocumentManifest) {
        for &slot in &manifest.chunk_slots {
            let raw = slot.as_u32();
            self.no_acl.remove(raw);
            for bm in self.acl_by_label.values_mut() {
                bm.remove(raw);
            }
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
        }
        self.manifests.insert(doc_key, manifest);
    }
}

/// Abgeleitete Sicht einer Collection-Generation.
pub(crate) struct CollectionView {
    pub(crate) tenant: TenantId,
    pub(crate) col: CatalogColId,
    pub(crate) gen: GenerationId,
    pub(crate) vis: VisTable,
    pub(crate) next_slot: AtomicU32,
    pub(crate) total_slots: AtomicU64,
    pub(crate) retired_slots: AtomicU64,
    pub(crate) state: RwLock<CollectionViewState>,
}

impl CollectionView {
    pub(crate) fn new(tenant: TenantId, col: CatalogColId, gen: GenerationId) -> Self {
        Self {
            tenant,
            col,
            gen,
            vis: VisTable::new(),
            next_slot: AtomicU32::new(0),
            total_slots: AtomicU64::new(0),
            retired_slots: AtomicU64::new(0),
            state: RwLock::new(CollectionViewState::default()),
        }
    }

    /// Aktualisiert `next_slot` monoton auf mindestens `slot + 1`.
    pub(crate) fn observe_slot(&self, slot: ChunkSlot) {
        let candidate = slot.as_u32().saturating_add(1);
        self.next_slot.fetch_max(candidate, Ordering::AcqRel);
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
        let in_view = |slot: ChunkSlot| {
            self.vis
                .ins(slot)
                .is_some_and(|i| i <= seq && after_since(i))
        };
        let st = self.state.read();

        let vectors: Vec<(ChunkSlot, u32, Vec<f32>)> = st
            .vectors
            .slots()
            .map(ChunkSlot)
            .filter(|&slot| in_view(slot))
            .filter_map(|slot| {
                let vals = st.vectors.raw(slot)?;
                let dim = u32::try_from(vals.len()).unwrap_or(u32::MAX);
                Some((slot, dim, vals.to_vec()))
            })
            .collect();

        let mut postings_map: BTreeMap<String, Vec<(ChunkSlot, u32)>> = BTreeMap::new();
        let mut doc_lengths: Vec<(ChunkSlot, u32)> = Vec::new();
        for (&slot, tokens) in st.text_tail.iter() {
            if !in_view(slot) {
                continue;
            }
            let len_u32 = u32::try_from(tokens.len()).unwrap_or(u32::MAX);
            doc_lengths.push((slot, len_u32));
            let mut tf_map: BTreeMap<&str, u32> = BTreeMap::new();
            for tok in tokens {
                let entry = tf_map.entry(tok.as_str()).or_insert(0);
                *entry = entry.saturating_add(1);
            }
            for (term, tf) in tf_map {
                postings_map
                    .entry(term.to_string())
                    .or_default()
                    .push((slot, tf));
            }
        }
        let text_postings = postings_map.into_iter().collect();

        FrozenCollectionView {
            tenant: self.tenant,
            col: self.col,
            gen: self.gen,
            next_slot,
            vectors,
            text_postings,
            doc_lengths,
            vis_entries,
            hnsw_snapshot: None,
        }
    }
}

/// Deterministische, I/O-freie Tokenisierung für den Applier-Text-Tail.
pub(crate) fn tokenize_deterministic(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .collect()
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
        maybe_spawn_hnsw_build(&v);
        assert!(v.state.read().vectors.building, "Job muss geplant sein");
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
        maybe_spawn_hnsw_build(&v);
        for _ in 0..600 {
            if v.state.read().vectors.hnsw_covered() > 0 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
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
mod text_tail_tests {
    use super::*;

    fn toks(s: &str) -> Vec<String> {
        s.split(' ').map(str::to_owned).collect()
    }

    #[test]
    fn postings_und_laengen() {
        let mut t = TextTail::default();
        t.insert(ChunkSlot(2), toks("a b a"));
        t.insert(ChunkSlot(5), toks("b"));
        assert_eq!(t.postings("a"), &[(2, 2)]);
        assert_eq!(t.postings("b"), &[(2, 1), (5, 1)]);
        assert_eq!(t.len_of(2), Some(3));
        assert_eq!(t.len_of(3), None);
        assert!(t.postings("zz").is_empty());
    }

    #[test]
    fn ersetzen_entfernt_alte_postings() {
        let mut t = TextTail::default();
        t.insert(ChunkSlot(1), toks("x y"));
        t.insert(ChunkSlot(1), toks("y"));
        assert!(t.postings("x").is_empty());
        assert_eq!(t.postings("y"), &[(1, 1)]);
        assert_eq!(t.len_of(1), Some(1));
    }
}
