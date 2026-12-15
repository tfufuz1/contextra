//! RAM-Tail und Segmentlisten als [`PostingSource`]. Kein Lock, kein I/O, keine Tombstones:
//! Sichtbarkeit entsteht allein aus `allowed` beim Suchen (I-TXT-3).

use std::collections::BTreeMap;

use contextra_types::ChunkSlot;
use roaring::RoaringBitmap;

use crate::analyzer::{Analysis, Term};
use crate::error::{Result, TextError};
use crate::search::CorpusStats;

/// `(Slot, tf)`, strikt nach Slot aufsteigend.
type Postings = Vec<(u32, u32)>;

/// Form der Textsicht in `FrozenCollectionView` und im `CSG2`-Segment.
pub type FrozenPostings = Vec<(String, Vec<(ChunkSlot, u32)>)>;

/// Lesezeiger auf eine Posting-Liste.
#[derive(Debug, Clone, Copy)]
pub struct PostingCursor<'a> {
    rest: &'a [(u32, u32)],
}

impl Iterator for PostingCursor<'_> {
    type Item = (ChunkSlot, u32);

    fn next(&mut self) -> Option<Self::Item> {
        let (&(slot, tf), rest) = self.rest.split_first()?;
        self.rest = rest;
        Some((ChunkSlot(slot), tf))
    }
}

/// Eine durchsuchbare Menge von Postings und Dokumentlängen.
pub trait PostingSource {
    /// Liste eines Terms, nach Slot aufsteigend.
    fn postings(&self, term: &Term) -> Option<PostingCursor<'_>>;
    /// Länge eines enthaltenen Slots.
    fn doc_len(&self, slot: ChunkSlot) -> Option<u32>;
}

/// Grenzen des RAM-Tails. Überschreitung ist Rückstau für den Aufrufer, kein Wachstum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextTailLimits {
    /// Slots müssen kleiner als dieser Wert sein (die Längentabelle ist dicht).
    pub max_slots: u32,
    /// Obergrenze für [`TextTail::approx_bytes`].
    pub max_bytes: usize,
}

impl Default for TextTailLimits {
    fn default() -> Self {
        Self {
            max_slots: 1 << 22,
            max_bytes: 512 << 20,
        }
    }
}

/// Wirkung von [`TextTail::insert`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertOutcome {
    /// Neu aufgenommen.
    Inserted,
    /// Slot mit gleichem Inhalt war schon da (Replay).
    Unchanged,
}

#[derive(Debug, Clone, Copy)]
struct DocEntry {
    len: u32,
    /// Prüfwert über `(Term, tf)`, um Replay und Konflikt zu unterscheiden.
    digest: [u8; 16],
}

/// Veränderlicher Teil des Textindex: ein Schreiber (Applier), viele Leser.
#[derive(Debug)]
pub struct TextTail {
    limits: TextTailLimits,
    postings: BTreeMap<Term, Postings>,
    docs: Vec<Option<DocEntry>>,
    stats: CorpusStats,
    bytes: usize,
}

impl TextTail {
    /// Leerer Tail.
    pub fn new(limits: TextTailLimits) -> Self {
        Self {
            limits,
            postings: BTreeMap::new(),
            docs: Vec::new(),
            stats: CorpusStats::default(),
            bytes: 0,
        }
    }

    /// Nimmt ein analysiertes Dokument auf.
    ///
    /// # Errors
    /// [`TextError::StateConflict`], wenn der Slot mit anderem Inhalt belegt ist (D-88);
    /// [`TextError::CapacityExceeded`], wenn ein Limit erreicht ist. Beides ohne Teilzustand.
    pub fn insert(&mut self, slot: ChunkSlot, analysis: &Analysis) -> Result<InsertOutcome> {
        let mut tf: BTreeMap<&Term, u32> = BTreeMap::new();
        for term in &analysis.terms {
            let count = tf.entry(term).or_insert(0);
            *count = count.saturating_add(1);
        }
        self.insert_counts(slot, analysis.doc_len, tf)
    }

    /// Baut einen Tail aus gespeicherten `CSG2`-Postings neu auf, ohne den Rohtext zu
    /// analysieren (B-26).
    ///
    /// Eingabe je Segment sind `(Dokumentlängen, Postings)`, wie sie
    /// `contextra_store::csg2::decode_csg2_text` liefert; beide nach Slot strikt aufsteigend.
    /// `include` filtert tote oder nicht sichtbare Slots. Ein späteres [`TextTail::insert`]
    /// desselben Dokuments (WAL-Replay) ist [`InsertOutcome::Unchanged`].
    ///
    /// Der Aufrufer muss sicherstellen, dass die Segmente mit dem aktuellen
    /// [`ANALYZER_VERSION`](crate::analyzer::ANALYZER_VERSION) erzeugt wurden; die Terme
    /// selbst verraten das nicht.
    ///
    /// # Errors
    /// Es entsteht nie ein Teilzustand, weil bei Fehlern kein Tail zurückkommt:
    /// [`TextError::Corrupt`] bei ungültigen Segmentlisten (siehe
    /// [`SegmentPostings::from_decoded`]), [`TextError::StateConflict`], wenn zwei Segmente
    /// denselben Slot mit verschiedenem Inhalt führen, [`TextError::CapacityExceeded`] an den
    /// Grenzen von `limits`.
    pub fn from_frozen<'a>(
        limits: TextTailLimits,
        segments: impl IntoIterator<Item = (&'a [(ChunkSlot, u32)], &'a FrozenPostings)>,
        include: impl Fn(ChunkSlot) -> bool,
    ) -> Result<Self> {
        let mut out = Self::new(limits);
        for (doc_lengths, postings) in segments {
            let segment = SegmentPostings::from_decoded(doc_lengths, postings)?;
            // Die invertierten Listen zurück auf `Slot -> (Term -> tf)` drehen.
            let mut docs: BTreeMap<u32, (u32, BTreeMap<&Term, u32>)> = segment
                .lengths
                .iter()
                .filter(|&&(slot, _)| include(ChunkSlot(slot)))
                .map(|&(slot, len)| (slot, (len, BTreeMap::new())))
                .collect();
            for (term, list) in &segment.postings {
                for &(slot, tf) in list {
                    if let Some((_, terms)) = docs.get_mut(&slot) {
                        terms.insert(term, tf);
                    }
                }
            }
            for (slot, (len, terms)) in docs {
                out.insert_counts(ChunkSlot(slot), len, terms)?;
            }
        }
        Ok(out)
    }

    fn insert_counts(
        &mut self,
        slot: ChunkSlot,
        len: u32,
        tf: BTreeMap<&Term, u32>,
    ) -> Result<InsertOutcome> {
        let entry = DocEntry {
            len,
            digest: digest(len, &tf),
        };
        let index = slot.0 as usize;
        if let Some(Some(old)) = self.docs.get(index) {
            return if old.digest == entry.digest {
                Ok(InsertOutcome::Unchanged)
            } else {
                Err(TextError::StateConflict(slot.0))
            };
        }
        if slot.0 >= self.limits.max_slots {
            return Err(TextError::CapacityExceeded {
                requested: index.saturating_add(1),
                maximum: self.limits.max_slots as usize,
            });
        }
        let grown = index.saturating_add(1).saturating_sub(self.docs.len());
        let mut added = grown.saturating_mul(size_of::<Option<DocEntry>>());
        for term in tf.keys() {
            added = added.saturating_add(size_of::<(u32, u32)>());
            if !self.postings.contains_key(*term) {
                added = added.saturating_add(size_of::<(Term, Postings)>() + term.as_str().len());
            }
        }
        let bytes = self.bytes.saturating_add(added);
        if bytes > self.limits.max_bytes {
            return Err(TextError::CapacityExceeded {
                requested: bytes,
                maximum: self.limits.max_bytes,
            });
        }

        for (term, count) in tf {
            let list = match self.postings.get_mut(term) {
                Some(list) => list,
                None => self.postings.entry(term.clone()).or_default(),
            };
            // Slots kommen fast immer aufsteigend; dann ist das Einfügen ein Anhängen.
            let at = list.partition_point(|&(s, _)| s < slot.0);
            list.insert(at, (slot.0, count));
        }
        if grown > 0 {
            self.docs.resize(index.saturating_add(1), None);
        }
        if let Some(place) = self.docs.get_mut(index) {
            *place = Some(entry);
        }
        self.stats.add(entry.len);
        self.bytes = bytes;
        Ok(InsertOutcome::Inserted)
    }

    /// Entfernt Slots samt Postings in einem Durchgang über alle Listen (O(Postings)).
    ///
    /// Aufrufer sammeln tote Slots und entfernen sie gebündelt. Die Sichtbarkeit hängt nie
    /// davon ab (`allowed` filtert), es geht nur um den Speicherbedarf.
    pub fn remove(&mut self, slots: &RoaringBitmap) {
        let mut freed = 0usize;
        self.postings.retain(|term, list| {
            let before = list.len();
            list.retain(|&(slot, _)| !slots.contains(slot));
            freed = freed.saturating_add((before - list.len()) * size_of::<(u32, u32)>());
            if list.is_empty() {
                freed = freed.saturating_add(size_of::<(Term, Postings)>() + term.as_str().len());
                return false;
            }
            if list.capacity() > list.len().saturating_mul(2) {
                list.shrink_to_fit();
            }
            true
        });
        for slot in slots {
            let Some(entry) = self.docs.get_mut(slot as usize).and_then(Option::take) else {
                continue;
            };
            self.stats.n = self.stats.n.saturating_sub(1);
            self.stats.total_len = self.stats.total_len.saturating_sub(u64::from(entry.len));
        }
        self.bytes = self.bytes.saturating_sub(freed);
    }

    /// Neuer Tail unter anderen Slot-Nummern (Generationswechsel). Slots ohne Zuordnung
    /// entfallen.
    ///
    /// # Errors
    /// [`TextError::InvalidInput`], wenn zwei Quell-Slots auf denselben Ziel-Slot abbilden;
    /// [`TextError::CapacityExceeded`], wenn ein Ziel-Slot `max_slots` erreicht oder überschreitet.
    pub fn remap(&self, slots: &BTreeMap<u32, u32>) -> Result<Self> {
        let mut targets = std::collections::BTreeSet::new();
        for &to in slots.values() {
            if to >= self.limits.max_slots {
                return Err(TextError::CapacityExceeded {
                    requested: (to as usize).saturating_add(1),
                    maximum: self.limits.max_slots as usize,
                });
            }
            if !targets.insert(to) {
                return Err(TextError::InvalidInput(format!(
                    "doppelter Ziel-Slot {to} bei TextTail::remap"
                )));
            }
        }
        let mut out = Self::new(self.limits);
        for (term, list) in &self.postings {
            let mut mapped: Postings = list
                .iter()
                .filter_map(|&(slot, tf)| slots.get(&slot).map(|&to| (to, tf)))
                .collect();
            if mapped.is_empty() {
                continue;
            }
            mapped.sort_unstable();
            out.bytes = out.bytes.saturating_add(
                size_of::<(Term, Postings)>()
                    + term.as_str().len()
                    + mapped.len() * size_of::<(u32, u32)>(),
            );
            out.postings.insert(term.clone(), mapped);
        }
        for (&from, &to) in slots {
            let Some(entry) = self.docs.get(from as usize).copied().flatten() else {
                continue;
            };
            let index = to as usize;
            if out.docs.len() <= index {
                out.docs.resize(index.saturating_add(1), None);
            }
            if let Some(place) = out.docs.get_mut(index) {
                *place = Some(entry);
                out.stats.add(entry.len);
            }
        }
        out.bytes = out
            .bytes
            .saturating_add(out.docs.len() * size_of::<Option<DocEntry>>());
        Ok(out)
    }

    /// `(N, Σlen)` über alle aufgenommenen Slots. Als Anfragestatistik nur gültig, wenn
    /// `allowed` genau diese Slots enthält (D-100).
    pub fn totals(&self) -> CorpusStats {
        self.stats
    }

    /// Geschätzter Speicherbedarf in Bytes, Grundlage für den Rückstau.
    pub fn approx_bytes(&self) -> usize {
        self.bytes
    }

    /// Sortierte Kopie der Slots, für die `in_view` gilt.
    pub fn freeze(
        &self,
        in_view: impl Fn(ChunkSlot) -> bool,
    ) -> (FrozenPostings, Vec<(ChunkSlot, u32)>) {
        let postings = self
            .postings
            .iter()
            .filter_map(|(term, list)| {
                let list: Vec<(ChunkSlot, u32)> = list
                    .iter()
                    .map(|&(slot, tf)| (ChunkSlot(slot), tf))
                    .filter(|&(slot, _)| in_view(slot))
                    .collect();
                (!list.is_empty()).then(|| (term.as_str().to_string(), list))
            })
            .collect();
        let lengths = (0u32..)
            .zip(&self.docs)
            .filter_map(|(slot, doc)| doc.map(|d| (ChunkSlot(slot), d.len)))
            .filter(|&(slot, _)| in_view(slot))
            .collect();
        (postings, lengths)
    }
}

fn digest(len: u32, tf: &BTreeMap<&Term, u32>) -> [u8; 16] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&len.to_le_bytes());
    for (term, count) in tf {
        hasher.update(&(term.as_str().len() as u64).to_le_bytes());
        hasher.update(term.as_str().as_bytes());
        hasher.update(&count.to_le_bytes());
    }
    let mut out = [0u8; 16];
    hasher.finalize_xof().fill(&mut out);
    out
}

impl PostingSource for TextTail {
    fn postings(&self, term: &Term) -> Option<PostingCursor<'_>> {
        self.postings
            .get(term)
            .map(|list| PostingCursor { rest: list })
    }

    fn doc_len(&self, slot: ChunkSlot) -> Option<u32> {
        self.docs
            .get(slot.0 as usize)
            .copied()
            .flatten()
            .map(|d| d.len)
    }
}

impl contextra_ports::SyncTextIndex for TextTail {
    fn search_slots(
        &self,
        query: &str,
        k: usize,
        allowed: &dyn Fn(ChunkSlot) -> bool,
    ) -> contextra_types::Result<Vec<(ChunkSlot, f64)>> {
        let terms =
            crate::analyzer::analyze_query(query, &crate::analyzer::AnalyzerConfig::default())
                .map_err(contextra_types::ContextraError::from)?;
        let mut allowed_bitmap = RoaringBitmap::new();
        for (idx, entry) in self.docs.iter().enumerate() {
            if entry.is_some() {
                if let Ok(raw) = u32::try_from(idx) {
                    let slot = ChunkSlot(raw);
                    if allowed(slot) {
                        allowed_bitmap.insert(raw);
                    }
                }
            }
        }
        let sources: [&dyn PostingSource; 1] = [self];
        let stats = CorpusStats::over(&allowed_bitmap, &sources);
        let hits = crate::search::search(
            &sources,
            &terms,
            &allowed_bitmap,
            &stats,
            &crate::search::Bm25Params::default(),
            k,
        )
        .map_err(contextra_types::ContextraError::from)?;
        Ok(hits.into_iter().map(|h| (h.slot, h.score)).collect())
    }

    fn stats(&self) -> contextra_ports::TextIndexStats {
        contextra_ports::TextIndexStats {
            num_documents: usize::try_from(self.stats.n).unwrap_or(usize::MAX),
            num_tokens: usize::try_from(self.stats.total_len).unwrap_or(usize::MAX),
            memory_usage_bytes: self.bytes,
        }
    }
}

/// Eingefrorene `(postings, doc_lengths)` eines Textsegments.
pub type FrozenTextParts = (Vec<(String, Vec<(ChunkSlot, u32)>)>, Vec<(ChunkSlot, u32)>);

/// Geprüfte, unveränderliche Listen aus einem dekodierten Store-Segment.
#[derive(Debug)]
pub struct SegmentPostings {
    postings: BTreeMap<Term, Postings>,
    lengths: Vec<(u32, u32)>,
    stats: CorpusStats,
}

impl SegmentPostings {
    /// Übernimmt dekodierte Listen. Die Größengrenzen prüft bereits der Segmentleser.
    ///
    /// # Errors
    /// [`TextError::Corrupt`] bei unsortierten oder doppelten Slots und Termen, `tf == 0`
    /// oder einem Posting ohne Dokumentlänge. Nichts wird ausgelassen.
    pub fn from_decoded(
        doc_lengths: &[(ChunkSlot, u32)],
        postings: &[(String, Vec<(ChunkSlot, u32)>)],
    ) -> Result<Self> {
        let lengths: Vec<(u32, u32)> = doc_lengths.iter().map(|&(s, l)| (s.0, l)).collect();
        if !strictly_ascending(&lengths) {
            return Err(TextError::Corrupt(
                "Dokumentlängen nicht strikt aufsteigend",
            ));
        }
        let mut map = BTreeMap::new();
        for (term, list) in postings {
            let list: Postings = list.iter().map(|&(s, tf)| (s.0, tf)).collect();
            if !strictly_ascending(&list) {
                return Err(TextError::Corrupt("Postings nicht strikt aufsteigend"));
            }
            if list.iter().any(|&(slot, tf)| {
                tf == 0 || lengths.binary_search_by_key(&slot, |&(s, _)| s).is_err()
            }) {
                return Err(TextError::Corrupt("Posting ohne Länge oder mit tf 0"));
            }
            if map.insert(Term::from_stored(term), list).is_some() {
                return Err(TextError::Corrupt("Term doppelt"));
            }
        }
        let stats = CorpusStats {
            n: u64::try_from(lengths.len()).unwrap_or(u64::MAX),
            total_len: lengths.iter().map(|&(_, l)| u64::from(l)).sum(),
        };
        Ok(Self {
            postings: map,
            lengths,
            stats,
        })
    }

    /// Gesamtstatistik des geladenen Segments.
    pub fn totals(&self) -> CorpusStats {
        self.stats
    }

    /// Entfernt zurückgezogene Slots aus den Segmentlisten.
    pub fn remove(&mut self, slots: &roaring::RoaringBitmap) {
        if slots.is_empty() {
            return;
        }
        self.lengths.retain(|&(s, len)| {
            if slots.contains(s) {
                self.stats.n = self.stats.n.saturating_sub(1);
                self.stats.total_len = self.stats.total_len.saturating_sub(u64::from(len));
                false
            } else {
                true
            }
        });
        self.postings.retain(|_, list| {
            list.retain(|&(s, _)| !slots.contains(s));
            !list.is_empty()
        });
    }

    /// Friert die Segmentdaten für `keep` ein (analog zu [`TextTail::freeze`]).
    pub fn freeze(&self, keep: impl Fn(ChunkSlot) -> bool) -> crate::tail::FrozenTextParts {
        let doc_lengths: Vec<(ChunkSlot, u32)> = self
            .lengths
            .iter()
            .filter(|&&(s, _)| keep(ChunkSlot(s)))
            .map(|&(s, l)| (ChunkSlot(s), l))
            .collect();
        let postings = self
            .postings
            .iter()
            .filter_map(|(term, list)| {
                let kept: Vec<(ChunkSlot, u32)> = list
                    .iter()
                    .filter(|&&(s, _)| keep(ChunkSlot(s)))
                    .map(|&(s, tf)| (ChunkSlot(s), tf))
                    .collect();
                (!kept.is_empty()).then(|| (term.as_str().to_owned(), kept))
            })
            .collect();
        (postings, doc_lengths)
    }
}

fn strictly_ascending(list: &[(u32, u32)]) -> bool {
    list.iter().zip(list.iter().skip(1)).all(|(a, b)| a.0 < b.0)
}

impl PostingSource for SegmentPostings {
    fn postings(&self, term: &Term) -> Option<PostingCursor<'_>> {
        self.postings
            .get(term)
            .map(|list| PostingCursor { rest: list })
    }

    fn doc_len(&self, slot: ChunkSlot) -> Option<u32> {
        let Ok(at) = self.lengths.binary_search_by_key(&slot.0, |&(s, _)| s) else {
            return None;
        };
        self.lengths.get(at).map(|&(_, len)| len)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod neuaufbau_tests {
    use super::*;
    use crate::analyzer::{analyze, AnalyzerConfig};

    fn analysis(text: &str) -> Analysis {
        let mut out = Analysis::default();
        analyze(text, &AnalyzerConfig::default(), &mut out).expect("analyze");
        out
    }

    fn gefuellt(texte: &[(u32, &str)]) -> TextTail {
        let mut tail = TextTail::new(TextTailLimits::default());
        for &(slot, text) in texte {
            tail.insert(ChunkSlot(slot), &analysis(text))
                .expect("insert");
        }
        tail
    }

    const TEXTE: &[(u32, &str)] = &[
        (0, "Der Speicher ist dauerhaft und dauerhaft"),
        (2, ""),
        (5, "Volltextsuche im Speicher"),
    ];

    #[test]
    fn neuaufbau_aus_postings_gleicht_der_analyse_und_replay_bleibt_idempotent() {
        let original = gefuellt(TEXTE);
        let (postings, lengths) = original.freeze(|_| true);
        let mut neu = TextTail::from_frozen(
            TextTailLimits::default(),
            [(lengths.as_slice(), &postings)],
            |_| true,
        )
        .expect("Neuaufbau");
        assert_eq!(neu.freeze(|_| true), (postings, lengths));
        assert_eq!(neu.totals(), original.totals());
        assert_eq!(neu.approx_bytes(), original.approx_bytes());
        for &(slot, text) in TEXTE {
            assert!(matches!(
                neu.insert(ChunkSlot(slot), &analysis(text)),
                Ok(InsertOutcome::Unchanged)
            ));
        }
    }

    #[test]
    fn neuaufbau_filtert_und_vereint_segmente() {
        let (p1, l1) = gefuellt(TEXTE.get(..2).unwrap_or_default()).freeze(|_| true);
        // Slot 2 liegt in beiden Segmenten mit gleichem Inhalt.
        let (p2, l2) = gefuellt(TEXTE.get(1..).unwrap_or_default()).freeze(|_| true);
        let neu = TextTail::from_frozen(
            TextTailLimits::default(),
            [(l1.as_slice(), &p1), (l2.as_slice(), &p2)],
            |slot| slot.0 != 0,
        )
        .expect("Neuaufbau");
        assert_eq!(
            neu.freeze(|_| true),
            gefuellt(TEXTE.get(1..).unwrap_or_default()).freeze(|_| true)
        );
    }

    #[test]
    fn neuaufbau_lehnt_widerspruch_korruption_und_limit_ab() {
        let (p1, l1) = gefuellt(&[(1, "alpha")]).freeze(|_| true);
        let (p2, l2) = gefuellt(&[(1, "beta")]).freeze(|_| true);
        let widerspruch = TextTail::from_frozen(
            TextTailLimits::default(),
            [(l1.as_slice(), &p1), (l2.as_slice(), &p2)],
            |_| true,
        );
        assert!(matches!(widerspruch, Err(TextError::StateConflict(1))));

        let ohne_laenge =
            TextTail::from_frozen(TextTailLimits::default(), [(&[][..], &p1)], |_| true);
        assert!(matches!(ohne_laenge, Err(TextError::Corrupt(_))));

        let limits = TextTailLimits {
            max_slots: 1,
            ..TextTailLimits::default()
        };
        let zu_gross = TextTail::from_frozen(limits, [(l1.as_slice(), &p1)], |_| true);
        assert!(matches!(zu_gross, Err(TextError::CapacityExceeded { .. })));
    }
}
