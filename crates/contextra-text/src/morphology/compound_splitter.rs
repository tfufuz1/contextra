//! Zerlegung deutscher Komposita mittels Dynamischer Programmierung (DP) und Wörterbuch-Trie.

use super::stopwords::normalize_umlauts;
use super::trie::FlatTrie;
use crate::domain::DomainVocabulary;
#[cfg(feature = "domain-vocabs")]
use crate::domain::{LegalDomainVocabulary, MedicalDomainVocabulary};
use std::sync::{Arc, OnceLock};

// ANCHOR[contextra-text:MORPH-016]
/// KMU-Fachvokabular und allgemeiner deutscher Wortschatz.
///
/// Zur Kompilierzeit eingebettetes Wörterbuch (aus `data/german_words.txt`).
/// Verhindert Hartcodierung im Quelltext und ermöglicht einfache Erweiterbarkeit.
const DEFAULT_GERMAN_WORDS: &str = include_str!("../data/german_words.txt");

/// Einmalig kompilierter, geteilter [`FlatTrie`] für das Standard-Wörterbuch (WP-15).
/// Macht `GermanCompoundSplitter::new()` / `with_min_length()` zu O(1).
static DEFAULT_FLAT_TRIE: OnceLock<Arc<FlatTrie>> = OnceLock::new();

fn default_flat_trie() -> Arc<FlatTrie> {
    Arc::clone(DEFAULT_FLAT_TRIE.get_or_init(|| {
        let words = DEFAULT_GERMAN_WORDS.lines().filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                return None;
            }
            let norm = normalize_umlauts(trimmed);
            (norm.len() >= 2).then_some(norm)
        });
        Arc::new(FlatTrie::from_words(words))
    }))
}

/// Fugenelemente zwischen Kompositum-Komponenten (Längste zuerst).
const INTERFIXES: &[&[u8]] = &[b"en", b"er", b"es", b"e", b"n", b"s"];

/// Sentinel-Wert für Byte-Offsets im normalisierten Puffer, die keiner Original-Zeichengrenze entsprechen.
const INVALID_ORIG_OFFSET: u16 = u16::MAX;

// ANCHOR[contextra-text:MORPH-017]
/// Trait für morphologische Zerlegung von Wörtern in ihre Grundbestandteile.
///
/// # Eingabevertrag
/// Eingegebene Wörter MÜSSEN vor dem Aufruf von `decompose` in Kleinbuchstaben
/// vorliegen und idealerweise mit [`normalize_umlauts`] vorbereitet sein.
/// Bei Großbuchstaben oder ungültigen Zeichenfolgen wird das Token unzerlegt zurückgegeben.
///
/// Beispiel: "bundesverfassungsgericht" -> \["bundes", "verfassungs", "gericht"\]
pub trait MorphologicalTokenizer: Send + Sync {
    /// Zerlegt ein Token in morphologische Komponenten (Teilwörter).
    fn decompose<'a>(&self, token: &'a str) -> Vec<&'a str>;

    /// Liefert den Sprachcode (z. B. "de").
    fn language(&self) -> &str;
}

// ANCHOR[contextra-text:MORPH-018]
/// Deutscher Komposita-Zerleger basierend auf Dynamischer Programmierung und Fugenanalyse.
///
/// # Funktionsweise & Algorithmus
/// 1. **Eingebettetes Wörterbuch**: Tausende deutsche Stämme, Grundwörter und Affixe im [`FlatTrie`].
/// 2. **Dynamische Programmierung**: Sucht den optimalen Pfad durch das Wort mit minimaler
///    Segmentanzahl und maximaler Mindestsegmentlänge.
/// 3. **Fugenelemente**: Berücksichtigt Zwischenfugen (`-s-`, `-en-`, `-e-`, `-er-`, `-n-`, `-es-`).
///
/// Fallback: Bei unbekannten Wörtern oder fehlenden Treffern wird das Ursprungswort unzerlegt zurückgegeben.
pub struct GermanCompoundSplitter {
    /// Minimum component length for splitting.
    min_component_len: usize,
    /// Maximum decomposition depth (number of segments).
    max_depth: usize,
    /// Cache-lokaler Flat-Byte-Trie für inkrementelles Präfix-Stepping ohne Allokationen (WP-15).
    trie: Arc<FlatTrie>,
}

impl GermanCompoundSplitter {
    // ANCHOR[contextra-text:MORPH-019]
    /// Erzeugt einen neuen Zerleger mit der Standard-Mindestlänge (3 Zeichen) und Basis-Wortschatz.
    pub fn new() -> Self {
        Self::with_min_length(3)
    }

    // ANCHOR[contextra-text:MORPH-020]
    /// Erzeugt einen Zerleger mit konfigurierbarer Mindest-Segmentlänge.
    pub fn with_min_length(min_len: usize) -> Self {
        Self {
            min_component_len: min_len,
            max_depth: 8,
            trie: default_flat_trie(),
        }
    }

    // ANCHOR[contextra-text:MORPH-021]
    /// Erzeugt einen Zerleger mit benutzerdefiniertem Wörterbuch.
    pub fn with_dictionary(
        min_len: usize,
        custom_words: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Self {
        let words = custom_words.into_iter().filter_map(|word| {
            let norm = normalize_umlauts(word.as_ref());
            (norm.len() >= 2).then_some(norm)
        });
        Self {
            min_component_len: min_len,
            max_depth: 8,
            trie: Arc::new(FlatTrie::from_words(words)),
        }
    }

    // ANCHOR[contextra-text:MORPH-022]
    /// Erzeugt einen Zerleger erweitert um spezifische Fachvokabulare (z. B. Recht, Medizin).
    pub fn with_domains(min_len: usize, domains: &[&dyn DomainVocabulary]) -> Self {
        let mut extra = Vec::new();
        for domain in domains {
            for stem in domain.compound_stems() {
                let norm = normalize_umlauts(stem);
                if norm.len() >= 2 {
                    extra.push(norm);
                }
            }
            for term in domain.protected_terms() {
                let norm = normalize_umlauts(term);
                if norm.len() >= 2 {
                    extra.push(norm);
                }
            }
        }
        let base = default_flat_trie();
        let trie = if extra.is_empty() {
            base
        } else {
            Arc::new(base.extended_with(extra))
        };
        Self {
            min_component_len: min_len,
            max_depth: 8,
            trie,
        }
    }

    // ANCHOR[contextra-text:MORPH-023]
    /// Erzeugt einen Zerleger mit allen eingebauten Fachdomänen (Recht & Medizin, sofern Feature `domain-vocabs` aktiv).
    pub fn new_with_all_domains() -> Self {
        #[cfg(feature = "domain-vocabs")]
        {
            let legal = LegalDomainVocabulary;
            let medical = MedicalDomainVocabulary;
            Self::with_domains(3, &[&legal, &medical])
        }
        #[cfg(not(feature = "domain-vocabs"))]
        {
            Self::with_domains(3, &[])
        }
    }

    // ANCHOR[contextra-text:MORPH-024]
    /// Erweitert das Wörterbuch des Zerlegers dynamisch um zusätzliche Begriffe.
    pub fn extend_vocabulary(&mut self, words: impl IntoIterator<Item = impl AsRef<str>>) {
        let extra: Vec<String> = words
            .into_iter()
            .filter_map(|word| {
                let norm = normalize_umlauts(word.as_ref());
                (norm.len() >= 2).then_some(norm)
            })
            .collect();
        if !extra.is_empty() {
            self.trie = Arc::new(self.trie.extended_with(extra));
        }
    }

    // ANCHOR[contextra-text:MORPH-025]
    /// Liefert die Mindestlänge für Teilkomponenten.
    pub fn min_component_len(&self) -> usize {
        self.min_component_len
    }

    /// Setzt die maximale Rekursions-/Segmenttiefe für Zerlegungen.
    pub fn with_max_depth(mut self, max_depth: usize) -> Self {
        self.max_depth = max_depth;
        self
    }

    /// Liefert die maximale Segmenttiefe.
    pub fn max_depth(&self) -> usize {
        self.max_depth
    }

    /// Wie [`MorphologicalTokenizer::decompose`], meldet aber zusätzlich, ob die
    /// Segmentgrenze (`max_depth`) erreicht wurde.
    pub(crate) fn decompose_with_limit<'a>(&self, token: &'a str) -> (Vec<&'a str>, bool) {
        let n = token.len();
        if n <= self.min_component_len || n > 128 {
            return (vec![token], false);
        }

        // Schneller Großbuchstaben-Check (ASCII-Fast-Path ohne UTF-8-Dekodierung).
        let is_ascii = token.is_ascii();
        if is_ascii {
            if token.bytes().any(|b| b.is_ascii_uppercase()) {
                return (vec![token], false);
            }
        } else if token.chars().any(|c| c.is_uppercase()) {
            return (vec![token], false);
        }

        // Stack-DP-Tabelle (n <= 128 garantiert durch Check oben).
        let mut dp: [Option<PathNode>; 129] = [None; 129];
        if let Some(start) = dp.first_mut() {
            *start = Some(PathNode {
                prev: 0,
                segment_count: 0,
                min_segment_len: u16::MAX,
            });
        }

        let max_depth = to_u16(self.max_depth);
        let mut hit_depth_limit = false;

        if is_ascii {
            // Fast-Path: reines ASCII-Kleinbuchstaben-Token -> 0 Kopien, orig_offset == norm_offset,
            // char_count == byte_len.
            let bytes = token.as_bytes();
            for i in 0..n {
                let Some(current_node) = dp.get(i).copied().flatten() else {
                    continue;
                };
                if current_node.segment_count >= max_depth {
                    hit_depth_limit = true;
                    continue;
                }

                let mut trie_node = self.trie.root();
                for (offset, &b) in bytes.get(i..).unwrap_or_default().iter().enumerate() {
                    trie_node = match self.trie.step(trie_node, b) {
                        Some(next) => next,
                        None => break,
                    };
                    let seg_len = offset + 1;
                    if seg_len >= 2 && self.trie.is_terminal(trie_node) {
                        let end = i + seg_len;
                        // Direkter Treffer (gültig als mittlere oder letzte Komponente).
                        try_update_dp(&mut dp, i, end, current_node, seg_len);

                        // Fugenelemente nur zwischen Komponenten (also j < n).
                        if end < n {
                            let rem = bytes.get(end..).unwrap_or_default();
                            for &fuge in INTERFIXES {
                                let flen = fuge.len();
                                let j = end + flen;
                                if j < n && rem.starts_with(fuge) {
                                    try_update_dp(&mut dp, i, j, current_node, seg_len + flen);
                                }
                            }
                        }
                    }
                }
            }
        } else {
            // Non-ASCII-Pfad (Umlaute ä/ö/ü/ß): einmalige Normalisierung auf den Stack.
            // Da n <= 128 und ä/ö/ü/ß je 2 UTF-8-Bytes -> 2 ASCII-Bytes sind, gilt norm_len <= 128.
            let Some(map) = NormMap::build(token) else {
                return (vec![token], false);
            };
            let norm_bytes = map.bytes();
            let norm_len = map.len;

            for i_orig in 0..n {
                let i_norm = at(&map.orig_to_norm, i_orig, INVALID_ORIG_OFFSET);
                if i_norm == INVALID_ORIG_OFFSET {
                    continue;
                }
                let Some(current_node) = dp.get(i_orig).copied().flatten() else {
                    continue;
                };
                if current_node.segment_count >= max_depth {
                    hit_depth_limit = true;
                    continue;
                }

                let i_norm = usize::from(i_norm);
                let mut trie_node = self.trie.root();
                let tail = norm_bytes.get(i_norm..).unwrap_or_default();
                for (offset, &b) in tail.iter().enumerate() {
                    trie_node = match self.trie.step(trie_node, b) {
                        Some(next) => next,
                        None => break,
                    };
                    let seg_norm_len = offset + 1;
                    if seg_norm_len < 2 || !self.trie.is_terminal(trie_node) {
                        continue;
                    }
                    let end_norm = i_norm + seg_norm_len;
                    let end_orig = at(&map.norm_to_orig, end_norm, INVALID_ORIG_OFFSET);
                    if end_orig == INVALID_ORIG_OFFSET {
                        continue;
                    }
                    let j_orig = usize::from(end_orig);
                    if j_orig >= i_orig + 2 {
                        let sub_chars = map.chars_between(i_orig, j_orig);
                        try_update_dp(&mut dp, i_orig, j_orig, current_node, sub_chars);
                    }

                    // Fugenelemente nur zwischen Komponenten (j_orig < n).
                    if j_orig >= n {
                        continue;
                    }
                    let rem = norm_bytes.get(end_norm..).unwrap_or_default();
                    for &fuge in INTERFIXES {
                        let fuge_end_norm = end_norm + fuge.len();
                        if fuge_end_norm >= norm_len || !rem.starts_with(fuge) {
                            continue;
                        }
                        let fuge_end_orig =
                            at(&map.norm_to_orig, fuge_end_norm, INVALID_ORIG_OFFSET);
                        if fuge_end_orig == INVALID_ORIG_OFFSET {
                            continue;
                        }
                        let jf = usize::from(fuge_end_orig);
                        if jf < n && jf >= i_orig + 2 {
                            let sub_chars = map.chars_between(i_orig, jf);
                            try_update_dp(&mut dp, i_orig, jf, current_node, sub_chars);
                        }
                    }
                }
            }
        }

        // Backtrack optimal path if compound decomposition (>= 2 segments) was found
        if let Some(target_node) = dp.get(n).copied().flatten() {
            if target_node.segment_count >= 2 {
                let mut path = Vec::with_capacity(usize::from(target_node.segment_count));
                let mut curr = n;
                while curr > 0 {
                    let Some(node) = dp.get(curr).copied().flatten() else {
                        break;
                    };
                    let prev = usize::from(node.prev);
                    // `get(..)` liefert `None` bei Nicht-Zeichengrenzen oder `prev > curr`.
                    let Some(segment) = token.get(prev..curr) else {
                        break;
                    };
                    path.push(segment);
                    curr = prev;
                }
                path.reverse();
                return (path, hit_depth_limit);
            }
        }

        (vec![token], hit_depth_limit)
    }
}

impl Default for GermanCompoundSplitter {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug)]
struct PathNode {
    prev: u16,
    segment_count: u16,
    min_segment_len: u16,
}

/// Saturierende Konvertierung `usize -> u16` (alle Offsets sind durch `n <= 128` begrenzt).
#[inline]
fn to_u16(value: usize) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}

/// Bounds-geprüfter Lesezugriff auf eine `u16`-Tabelle mit Ersatzwert außerhalb des Bereichs.
#[inline]
fn at(table: &[u16], idx: usize, default: u16) -> u16 {
    table.get(idx).copied().unwrap_or(default)
}

/// Bounds-geprüfter Schreibzugriff; `None`, falls `idx` außerhalb der Tabelle liegt.
#[inline]
fn put(table: &mut [u16], idx: usize, value: u16) -> Option<()> {
    *table.get_mut(idx)? = value;
    Some(())
}

#[inline]
fn try_update_dp(
    dp: &mut [Option<PathNode>],
    i_orig: usize,
    j_orig: usize,
    current_node: PathNode,
    sub_char_count: usize,
) {
    let candidate = PathNode {
        prev: to_u16(i_orig),
        segment_count: current_node.segment_count.saturating_add(1),
        min_segment_len: current_node.min_segment_len.min(to_u16(sub_char_count)),
    };

    let Some(slot) = dp.get_mut(j_orig) else {
        return;
    };
    let update = match *slot {
        None => true,
        Some(existing) => {
            candidate.segment_count < existing.segment_count
                || (candidate.segment_count == existing.segment_count
                    && candidate.min_segment_len > existing.min_segment_len)
        }
    };

    if update {
        *slot = Some(candidate);
    }
}

/// Normalisierungspuffer samt Offset-Abbildungen für den Non-ASCII-Pfad (Umlaute/ß).
struct NormMap {
    buf: [u8; 256],
    len: usize,
    norm_to_orig: [u16; 257],
    orig_to_norm: [u16; 129],
    char_prefix: [u16; 129],
}

impl NormMap {
    /// Baut die Abbildung einmalig auf. `None`, falls die Invarianten (`n <= 128`) verletzt sind.
    fn build(token: &str) -> Option<Self> {
        let mut map = Self {
            buf: [0u8; 256],
            len: 0,
            norm_to_orig: [INVALID_ORIG_OFFSET; 257],
            orig_to_norm: [INVALID_ORIG_OFFSET; 129],
            char_prefix: [0u16; 129],
        };
        put(&mut map.norm_to_orig, 0, 0)?;
        put(&mut map.orig_to_norm, 0, 0)?;

        let mut chars_seen = 0u16;
        for (orig_idx, ch) in token.char_indices() {
            put(&mut map.orig_to_norm, orig_idx, to_u16(map.len))?;
            put(&mut map.char_prefix, orig_idx, chars_seen)?;
            let replacement: &[u8] = match ch {
                'ä' => b"ae",
                'ö' => b"oe",
                'ü' => b"ue",
                'ß' => b"ss",
                _ => &[],
            };
            let mut tmp = [0u8; 4];
            let enc: &[u8] = if replacement.is_empty() {
                ch.encode_utf8(&mut tmp).as_bytes()
            } else {
                replacement
            };
            let end = map.len.checked_add(enc.len())?;
            map.buf.get_mut(map.len..end)?.copy_from_slice(enc);
            map.len = end;
            chars_seen = chars_seen.saturating_add(1);
            let next_orig = orig_idx.checked_add(ch.len_utf8())?;
            put(&mut map.norm_to_orig, map.len, to_u16(next_orig))?;
            put(&mut map.orig_to_norm, next_orig, to_u16(map.len))?;
            put(&mut map.char_prefix, next_orig, chars_seen)?;
        }
        Some(map)
    }

    fn bytes(&self) -> &[u8] {
        self.buf.get(..self.len).unwrap_or_default()
    }

    /// Anzahl Zeichen im Originalbereich `[from, to)`.
    fn chars_between(&self, from: usize, to: usize) -> usize {
        usize::from(at(&self.char_prefix, to, 0).saturating_sub(at(&self.char_prefix, from, 0)))
    }
}

impl MorphologicalTokenizer for GermanCompoundSplitter {
    // ANCHOR[contextra-text:MORPH-027]
    // Ablauf der Komposita-Zerlegung (WP-15: 0-Allokation inkrementelle DP auf FlatTrie):
    // 1. Validierung: Abbruch falls Großbuchstaben vorhanden, Token zu kurz (<= min_component_len) oder > 128 Bytes.
    // 2. Einmalige Umlaut-Normalisierung in einen Stack-Puffer (Fast-Path ohne Kopie für reines ASCII)
    //    inkl. Mapping `norm_to_orig` und `orig_to_norm` sowie `char_prefix`.
    // 3. Stack-DP-Tabelle `dp: [Option<PathNode>; 129]` initialisieren.
    // 4. Für jede erreichbare Startposition `i` genau EIN inkrementeller `FlatTrie::step`-Walk mit
    //    sofortigem `break` bei fehlender Kante und direkter Fugenprüfung ohne zusätzlichen Trie-Lookup.
    // 5. Backtracking: Falls `dp[n]` mindestens 2 Segmente aufweist, Komponenten rekonstruieren.
    fn decompose<'a>(&self, token: &'a str) -> Vec<&'a str> {
        self.decompose_with_limit(token).0
    }

    // ANCHOR[contextra-text:MORPH-028]
    fn language(&self) -> &str {
        "de"
    }
}
