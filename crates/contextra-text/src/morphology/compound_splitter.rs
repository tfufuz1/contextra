//! Zerlegung deutscher Komposita mittels Dynamischer Programmierung (DP) und Wörterbuch-Trie.

use super::stopwords::normalize_umlauts;
use super::trie::FlatTrie;
use crate::domain::{DomainVocabulary, LegalDomainVocabulary, MedicalDomainVocabulary};
use std::collections::HashSet;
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
/// 1. **Eingebettetes Wörterbuch**: Tausende deutsche Stämme, Grundwörter und Affixe im [`Trie`].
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
    pub fn with_dictionary(min_len: usize, custom_words: HashSet<String>) -> Self {
        let words = custom_words.into_iter().filter_map(|word| {
            let norm = normalize_umlauts(&word);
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
    /// Erzeugt einen Zerleger mit allen eingebauten Fachdomänen (Recht & Medizin).
    pub fn new_with_all_domains() -> Self {
        let legal = LegalDomainVocabulary;
        let medical = MedicalDomainVocabulary;
        Self::with_domains(3, &[&legal, &medical])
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

#[inline]
fn try_update_dp(
    dp: &mut [Option<PathNode>; 129],
    i_orig: usize,
    j_orig: usize,
    current_node: PathNode,
    sub_char_count: usize,
) {
    let candidate = PathNode {
        prev: i_orig as u16,
        segment_count: current_node.segment_count + 1,
        min_segment_len: current_node
            .min_segment_len
            .min(sub_char_count.min(u16::MAX as usize) as u16),
    };

    let update = match dp[j_orig] {
        None => true,
        Some(existing) => {
            candidate.segment_count < existing.segment_count
                || (candidate.segment_count == existing.segment_count
                    && candidate.min_segment_len > existing.min_segment_len)
        }
    };

    if update {
        dp[j_orig] = Some(candidate);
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
        let n = token.len();
        if n <= self.min_component_len || n > 128 {
            return vec![token];
        }

        // Schneller Großbuchstaben-Check (ASCII-Fast-Path ohne UTF-8-Dekodierung).
        let is_ascii = token.is_ascii();
        if is_ascii {
            if token.bytes().any(|b| b.is_ascii_uppercase()) {
                return vec![token];
            }
        } else if token.chars().any(|c| c.is_uppercase()) {
            return vec![token];
        }

        // Stack-DP-Tabelle (n <= 128 garantiert durch Check oben).
        let mut dp: [Option<PathNode>; 129] = [None; 129];
        dp[0] = Some(PathNode {
            prev: 0,
            segment_count: 0,
            min_segment_len: u16::MAX,
        });

        let max_depth = self.max_depth.min(u16::MAX as usize) as u16;

        if is_ascii {
            // Fast-Path: reines ASCII-Kleinbuchstaben-Token -> 0 Kopien, orig_offset == norm_offset,
            // char_count == byte_len.
            let bytes = token.as_bytes();
            for i in 0..n {
                let current_node = match dp[i] {
                    Some(node) => node,
                    None => continue,
                };
                if current_node.segment_count >= max_depth {
                    continue;
                }

                let mut trie_node = self.trie.root();
                for (offset, &b) in bytes[i..].iter().enumerate() {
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
                            let rem = &bytes[end..];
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
            let mut norm_buf = [0u8; 256];
            let mut norm_to_orig = [INVALID_ORIG_OFFSET; 257];
            let mut orig_to_norm = [INVALID_ORIG_OFFSET; 129];
            let mut char_prefix = [0u16; 129];

            let mut norm_len = 0usize;
            let mut chars_seen = 0u16;
            norm_to_orig[0] = 0;
            orig_to_norm[0] = 0;
            char_prefix[0] = 0;

            for (orig_idx, ch) in token.char_indices() {
                orig_to_norm[orig_idx] = norm_len as u16;
                char_prefix[orig_idx] = chars_seen;
                let replacement: &[u8] = match ch {
                    'ä' => b"ae",
                    'ö' => b"oe",
                    'ü' => b"ue",
                    'ß' => b"ss",
                    _ => &[],
                };
                if !replacement.is_empty() {
                    if norm_len + 2 > norm_buf.len() {
                        return vec![token];
                    }
                    norm_buf[norm_len] = replacement[0];
                    norm_buf[norm_len + 1] = replacement[1];
                    norm_len += 2;
                } else {
                    let mut tmp = [0u8; 4];
                    let enc = ch.encode_utf8(&mut tmp).as_bytes();
                    if norm_len + enc.len() > norm_buf.len() {
                        return vec![token];
                    }
                    norm_buf[norm_len..norm_len + enc.len()].copy_from_slice(enc);
                    norm_len += enc.len();
                }
                chars_seen += 1;
                let next_orig = orig_idx + ch.len_utf8();
                norm_to_orig[norm_len] = next_orig as u16;
                orig_to_norm[next_orig] = norm_len as u16;
                char_prefix[next_orig] = chars_seen;
            }

            let norm_bytes = &norm_buf[..norm_len];

            for i_orig in 0..n {
                let i_norm = orig_to_norm[i_orig];
                if i_norm == INVALID_ORIG_OFFSET {
                    continue;
                }
                let current_node = match dp[i_orig] {
                    Some(node) => node,
                    None => continue,
                };
                if current_node.segment_count >= max_depth {
                    continue;
                }

                let i_norm = i_norm as usize;
                let mut trie_node = self.trie.root();
                for (offset, &b) in norm_bytes[i_norm..].iter().enumerate() {
                    trie_node = match self.trie.step(trie_node, b) {
                        Some(next) => next,
                        None => break,
                    };
                    let seg_norm_len = offset + 1;
                    if seg_norm_len >= 2 && self.trie.is_terminal(trie_node) {
                        let end_norm = i_norm + seg_norm_len;
                        let end_orig = norm_to_orig[end_norm];
                        if end_orig != INVALID_ORIG_OFFSET {
                            let j_orig = end_orig as usize;
                            if j_orig >= i_orig + 2 {
                                let sub_chars =
                                    (char_prefix[j_orig] - char_prefix[i_orig]) as usize;
                                try_update_dp(&mut dp, i_orig, j_orig, current_node, sub_chars);
                            }

                            // Fugenelemente nur zwischen Komponenten (j_orig < n).
                            if j_orig < n {
                                let rem = &norm_bytes[end_norm..];
                                for &fuge in INTERFIXES {
                                    let flen = fuge.len();
                                    let fuge_end_norm = end_norm + flen;
                                    if fuge_end_norm < norm_len && rem.starts_with(fuge) {
                                        let fuge_end_orig = norm_to_orig[fuge_end_norm];
                                        if fuge_end_orig != INVALID_ORIG_OFFSET {
                                            let jf = fuge_end_orig as usize;
                                            if jf < n && jf >= i_orig + 2 {
                                                let sub_chars = (char_prefix[jf]
                                                    - char_prefix[i_orig])
                                                    as usize;
                                                try_update_dp(
                                                    &mut dp,
                                                    i_orig,
                                                    jf,
                                                    current_node,
                                                    sub_chars,
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Backtrack optimal path if compound decomposition (>= 2 segments) was found
        if let Some(target_node) = dp[n] {
            if target_node.segment_count >= 2 {
                let mut path = Vec::with_capacity(target_node.segment_count as usize);
                let mut curr = n;
                while curr > 0 {
                    if let Some(node) = dp[curr] {
                        let prev = node.prev as usize;
                        if token.is_char_boundary(prev) && token.is_char_boundary(curr) {
                            path.push(&token[prev..curr]);
                        } else {
                            break;
                        }
                        curr = prev;
                    } else {
                        break;
                    }
                }
                path.reverse();
                return path;
            }
        }

        vec![token]
    }

    // ANCHOR[contextra-text:MORPH-028]
    fn language(&self) -> &str {
        "de"
    }
}
