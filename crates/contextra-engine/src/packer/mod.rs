//! # Modul: packer
//!
//! **Zweck:** Deterministischer Kontext-Packer `recall` (`SPEC §8.6`, `D-123`, `AP-12`,
//! `I-ENG-5`).
//!
//! Reine Funktion `(Kandidaten, Optionen, Marker-Fn) -> RecallContext` ohne Zeit und
//! ohne Zufall:
//! - `max_chunks_per_doc = 3` (Standard)
//! - Byte-gleiche Chunk-Deduplizierung immer an
//! - Gierige Auswahl nach `score / token_cost` mit 3 % Marge
//! - Kürzung auf dichtestes Satzfenster statt Verwerfen
//! - Fortschrittsgarantie für mindestens einen Einzelblock
//! - Ordnung `StableFirst` `(doc_key, chunk_index)` oder `EdgesFirst`
//! - Marker `hex16(BLAKE3-keyed(install_key, block))` über `InstallKey::marker`,
//!   bei Vorkommen im Text mit Zähler neu
//! - Steuerzeichen entfernt

use std::collections::{BTreeMap, BTreeSet};

use contextra_crypto::InstallKey;
use contextra_types::{DegradedSignal, DocKey, Result};

/// Eingabekandidat für den Kontext-Packer.
#[derive(Debug, Clone)]
pub struct PackCandidate {
    pub doc_key: DocKey,
    pub chunk_index: u32,
    pub text: String,
    pub source: String,
    pub page: Option<u32>,
    pub heading_path: Vec<String>,
    pub score: f64,
    pub taint: bool,
}

/// Sortierstrategie für die finale Anordnung im gepackten Kontext.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PackOrder {
    /// Stabile Ordnung nach `(doc_key, chunk_index)`.
    #[default]
    StableFirst,
    /// Höchstbewertete Blöcke an Anfang und Ende (Lost-in-the-Middle-Mitigation).
    EdgesFirst,
}

/// Optionen für den Kontext-Packer `recall`.
#[derive(Debug, Clone)]
pub struct RecallOptions {
    /// Maximale Token-Anzahl im Ausgabekontext.
    pub budget_tokens: usize,
    /// Anzahl der abzurufenden Kandidaten (Standard: `50`).
    pub candidate_k: usize,
    /// Maximale Chunks je Dokument (Standard: `3`).
    pub max_chunks_per_doc: usize,
    /// Zeichen je Token für `ceil(utf8_chars / chars_per_token)` (Standard: `2.5`, konservativ für Deutsch und Code).
    pub chars_per_token: f64,
    /// Sortierstrategie der gepackten Blöcke.
    pub order: PackOrder,
}

impl Default for RecallOptions {
    fn default() -> Self {
        Self {
            budget_tokens: 4096,
            candidate_k: 50,
            max_chunks_per_doc: 3,
            chars_per_token: 2.5,
            order: PackOrder::StableFirst,
        }
    }
}

/// Belegeintrag für einen gepackten Block.
#[derive(Debug, Clone, PartialEq)]
pub struct RecallEvidence {
    pub handle: String,
    pub doc_key: DocKey,
    pub chunk_index: u32,
    pub source: String,
    pub page: Option<u32>,
    pub heading_path: Vec<String>,
    pub score: f64,
    pub taint: bool,
    pub tokens: usize,
}

/// Ergebnis des Kontext-Packers `recall`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RecallContext {
    /// Gerenderter Kontext mit kollisionsfreien Markern.
    pub context: String,
    /// Belegliste in Ausgabereihenfolge.
    pub evidence: Vec<RecallEvidence>,
    /// Verbrauchte Tokens.
    pub used_tokens: usize,
    /// Anzahl der nicht aufgenommenen Kandidaten.
    pub omitted: usize,
    /// Ob das Ergebnis degradiert ist (z. B. fehlende Vektoren).
    pub degraded: bool,
    /// Die Frist brach die Suche ab (`D-186`). Ein leerer Kontext heißt dann „unbekannt“.
    pub deadline_hit: bool,
    /// Wegen der Frist weniger Kandidaten als angefordert.
    pub underfilled: bool,
    /// Phasen, die kein vollständiges Ergebnis lieferten.
    pub degraded_signals: BTreeSet<DegradedSignal>,
}

/// Berechnet die deterministische Token-Schätzung `ceil(utf8_chars / chars_per_token)`.
pub fn estimate_tokens(text: &str, chars_per_token: f64) -> usize {
    let chars = text.chars().count();
    if chars == 0 {
        return 0;
    }
    let cpt = if chars_per_token.is_finite() && chars_per_token > 0.0 {
        chars_per_token
    } else {
        2.5
    };
    sat_usize(((chars as f64) / cpt).ceil().max(1.0))
}

/// Wandelt einen Token- oder Zeichenschätzwert in `usize`. Der `as`-Cast ist in Rust
/// sättigend definiert (NaN und negative Werte → 0, zu große → `usize::MAX`), daher
/// ohne Panic und ohne Wraparound; die Lints melden nur die gewollte Rundung.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn sat_usize(x: f64) -> usize {
    x as usize
}

/// Entfernt Steuerzeichen (außer `\n` und `\t`), deterministisch.
pub fn strip_control_chars(input: &str) -> String {
    input
        .chars()
        .filter(|&c| !c.is_control() || c == '\n' || c == '\t')
        .collect()
}

/// Kürzt einen Text deterministisch auf das erste Satzfenster innerhalb von `max_chars`.
fn trim_to_sentence_window(text: &str, max_chars: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        return text.to_string();
    }
    if max_chars == 0 {
        return String::new();
    }
    // Suche letztes Satzende (`.`, `!`, `?`, `\n`) innerhalb von max_chars.
    let mut best_end = max_chars;
    for i in (1..=max_chars).rev() {
        if let Some(&c) = chars.get(i - 1) {
            if matches!(c, '.' | '!' | '?' | '\n') {
                best_end = i;
                break;
            }
        }
    }
    chars.iter().take(best_end).collect()
}

/// Erzeugt einen kollisionsfreien 16-Hex-Zeichen-Marker über `InstallKey::marker`.
/// Kommt der Marker im Text vor, wird mit aufsteigendem Zähler neu abgeleitet.
pub fn derive_non_colliding_marker(install_key: &InstallKey, block_text: &str) -> Result<String> {
    let mut counter: u32 = 0;
    loop {
        let input = if counter == 0 {
            block_text.to_string()
        } else {
            format!("{counter}:{block_text}")
        };
        let bytes = install_key.marker(&input)?;
        let hex = encode_hex8(&bytes);
        if !block_text.contains(&hex) {
            return Ok(hex);
        }
        counter = counter.saturating_add(1);
    }
}

fn encode_hex8(bytes: &[u8; 8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(16);
    for &b in bytes {
        let hi = usize::from(b >> 4);
        let lo = usize::from(b & 0x0f);
        if let (Some(&c1), Some(&c2)) = (HEX.get(hi), HEX.get(lo)) {
            out.push(c1 as char);
            out.push(c2 as char);
        }
    }
    out
}

/// Reine Funktion: packt `candidates` deterministisch unter `opts` und `install_key`.
pub fn pack_recall(
    candidates: &[PackCandidate],
    opts: &RecallOptions,
    install_key: &InstallKey,
    degraded: bool,
) -> Result<RecallContext> {
    if candidates.is_empty() {
        return Ok(RecallContext {
            context: String::new(),
            evidence: Vec::new(),
            used_tokens: 0,
            omitted: 0,
            degraded,
            deadline_hit: false,
            underfilled: false,
            degraded_signals: BTreeSet::new(),
        });
    }

    // 1. Steuerzeichen entfernen + byte-gleiche Dedup + max_chunks_per_doc.
    let mut seen_hashes: BTreeSet<[u8; 32]> = BTreeSet::new();
    let mut per_doc_count: BTreeMap<DocKey, usize> = BTreeMap::new();
    let mut filtered: Vec<(PackCandidate, String, usize)> = Vec::new();
    let mut omitted: usize = 0;

    for cand in candidates {
        let clean = strip_control_chars(&cand.text);
        let hash = *blake3::hash(clean.as_bytes()).as_bytes();
        if !seen_hashes.insert(hash) {
            omitted += 1;
            continue;
        }
        let doc_cnt = per_doc_count.entry(cand.doc_key.clone()).or_insert(0);
        if opts.max_chunks_per_doc > 0 && *doc_cnt >= opts.max_chunks_per_doc {
            omitted += 1;
            continue;
        }
        *doc_cnt += 1;
        let tokens = estimate_tokens(&clean, opts.chars_per_token).max(1);
        filtered.push((cand.clone(), clean, tokens));
    }

    // 2. Gierige Sortierung nach score / token_cost (deterministischer Tie-Break).
    filtered.sort_by(|a, b| {
        let dens_a = a.0.score / (a.2 as f64);
        let dens_b = b.0.score / (b.2 as f64);
        dens_b
            .total_cmp(&dens_a)
            .then_with(|| a.0.doc_key.cmp(&b.0.doc_key))
            .then_with(|| a.0.chunk_index.cmp(&b.0.chunk_index))
    });

    // 3 % Sicherheitsmarge auf dem Budget.
    let effective_budget = sat_usize(((opts.budget_tokens as f64) * 0.97).floor());
    let mut used_tokens: usize = 0;
    let mut selected: Vec<(PackCandidate, String, usize)> = Vec::new();

    for (cand, clean, tokens) in filtered {
        if used_tokens + tokens <= effective_budget {
            used_tokens += tokens;
            selected.push((cand, clean, tokens));
        } else if selected.is_empty() {
            // Fortschrittsgarantie: mindestens ein Einzelblock wird aufgenommen,
            // bei Bedarf auf Satzfenster gekürzt.
            let max_chars = sat_usize(
                ((effective_budget.max(1) as f64) * opts.chars_per_token)
                    .floor()
                    .max(1.0),
            );
            let trimmed = trim_to_sentence_window(&clean, max_chars);
            let trimmed_tokens = estimate_tokens(&trimmed, opts.chars_per_token).max(1);
            used_tokens += trimmed_tokens;
            selected.push((cand, trimmed, trimmed_tokens));
        } else {
            let remaining = effective_budget.saturating_sub(used_tokens);
            if remaining >= 16 {
                let max_chars = sat_usize(((remaining as f64) * opts.chars_per_token).floor());
                let trimmed = trim_to_sentence_window(&clean, max_chars);
                let trimmed_tokens = estimate_tokens(&trimmed, opts.chars_per_token).max(1);
                if used_tokens + trimmed_tokens <= effective_budget && !trimmed.is_empty() {
                    used_tokens += trimmed_tokens;
                    selected.push((cand, trimmed, trimmed_tokens));
                    continue;
                }
            }
            omitted += 1;
        }
    }

    // 3. Ordnung anwenden.
    match opts.order {
        PackOrder::StableFirst => {
            selected.sort_by(|a, b| {
                a.0.doc_key
                    .cmp(&b.0.doc_key)
                    .then_with(|| a.0.chunk_index.cmp(&b.0.chunk_index))
            });
        }
        PackOrder::EdgesFirst => {
            // Absteigend nach Score sortieren, dann abwechselnd vorn/hinten anordnen.
            selected.sort_by(|a, b| {
                b.0.score
                    .total_cmp(&a.0.score)
                    .then_with(|| a.0.doc_key.cmp(&b.0.doc_key))
                    .then_with(|| a.0.chunk_index.cmp(&b.0.chunk_index))
            });
            let mut front = Vec::new();
            let mut back = Vec::new();
            for (i, item) in selected.into_iter().enumerate() {
                if i % 2 == 0 {
                    front.push(item);
                } else {
                    back.push(item);
                }
            }
            back.reverse();
            front.extend(back);
            selected = front;
        }
    }

    // 4. Rendering mit kollisionsfreien Markern.
    let mut context = String::new();
    let mut evidence = Vec::with_capacity(selected.len());

    for (i, (cand, text, tokens)) in selected.into_iter().enumerate() {
        let marker = derive_non_colliding_marker(install_key, &text)?;
        if i > 0 {
            context.push('\n');
        }
        context.push_str(&format!("[{marker}]\n{text}\n[/{marker}]"));
        evidence.push(RecallEvidence {
            handle: marker,
            doc_key: cand.doc_key,
            chunk_index: cand.chunk_index,
            source: cand.source,
            page: cand.page,
            heading_path: cand.heading_path,
            score: cand.score,
            taint: cand.taint,
            tokens,
        });
    }

    Ok(RecallContext {
        context,
        evidence,
        used_tokens,
        omitted,
        degraded,
        deadline_hit: false,
        underfilled: false,
        degraded_signals: BTreeSet::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_install_key() -> (tempfile::TempDir, InstallKey) {
        let dir = tempfile::tempdir().unwrap();
        let vfs = contextra_store::io_seam::RealFs;
        let key = InstallKey::load_or_create(&vfs, dir.path()).unwrap();
        (dir, key)
    }

    #[test]
    fn recall_is_byte_stable_and_respects_budget() {
        let (_dir, key) = test_install_key();
        let cands = vec![
            PackCandidate {
                doc_key: DocKey::try_new("doc-b".into()).unwrap(),
                chunk_index: 0,
                text: "Zweiter Satz. Noch ein Satz.".to_string(),
                source: "src-b".to_string(),
                page: Some(1),
                heading_path: vec!["H1".to_string()],
                score: 0.9,
                taint: false,
            },
            PackCandidate {
                doc_key: DocKey::try_new("doc-a".into()).unwrap(),
                chunk_index: 0,
                text: "Erster Satz.\x07 Mit Steuerzeichen.".to_string(),
                source: "src-a".to_string(),
                page: None,
                heading_path: vec![],
                score: 0.8,
                taint: false,
            },
        ];
        let opts = RecallOptions::default();
        let r1 = pack_recall(&cands, &opts, &key, false).unwrap();
        let r2 = pack_recall(&cands, &opts, &key, false).unwrap();
        assert_eq!(r1.context, r2.context);
        assert!(!r1.context.contains('\x07'));
        assert_eq!(r1.evidence.len(), 2);
        // StableFirst: doc-a vor doc-b
        assert_eq!(
            r1.evidence[0].doc_key,
            DocKey::try_new("doc-a".into()).unwrap()
        );
        assert_eq!(
            r1.evidence[1].doc_key,
            DocKey::try_new("doc-b".into()).unwrap()
        );
    }

    #[test]
    fn marker_in_text_yields_other_marker() {
        let (_dir, key) = test_install_key();
        let base = "Hallo Welt";
        let m0 = encode_hex8(&key.marker(base).unwrap());
        let text_with_marker = format!("{base} {m0}");
        let m1 = derive_non_colliding_marker(&key, &text_with_marker).unwrap();
        assert!(!text_with_marker.contains(&m1));
    }

    #[test]
    fn empty_budget_dedup_edges_first_and_trimming() {
        let (_dir, key) = test_install_key();
        let empty = pack_recall(&[], &RecallOptions::default(), &key, true).unwrap();
        assert!(empty.context.is_empty());
        assert!(empty.degraded);
        assert!((RecallOptions::default().chars_per_token - 2.5).abs() < f64::EPSILON);
        assert_eq!(estimate_tokens("abcde", f64::NAN), 2);
        assert_eq!(estimate_tokens("", 3.0), 0);
        assert_eq!(estimate_tokens("abcdef", 0.0), 3);
        assert_eq!(trim_to_sentence_window("abc", 0), "");

        let cands = vec![
            PackCandidate {
                doc_key: DocKey::try_new("d1".into()).unwrap(),
                chunk_index: 0,
                text: "Erster Satz! Zweiter Satz. Und noch ein sehr langer dritter Satz der ueber das Budget hinausgeht.".to_string(),
                source: "s1".into(),
                page: None,
                heading_path: vec![],
                score: 10.0,
                taint: false,
            },
            // Duplikat (bytegleich) -> wird übersprungen
            PackCandidate {
                doc_key: DocKey::try_new("d1".into()).unwrap(),
                chunk_index: 1,
                text: "Erster Satz! Zweiter Satz. Und noch ein sehr langer dritter Satz der ueber das Budget hinausgeht.".to_string(),
                source: "s1".into(),
                page: None,
                heading_path: vec![],
                score: 9.0,
                taint: false,
            },
            PackCandidate {
                doc_key: DocKey::try_new("d1".into()).unwrap(),
                chunk_index: 2,
                text: "Zweiter Block.".to_string(),
                source: "s1".into(),
                page: None,
                heading_path: vec![],
                score: 8.0,
                taint: false,
            },
            // Überschreitet max_chunks_per_doc = 2
            PackCandidate {
                doc_key: DocKey::try_new("d1".into()).unwrap(),
                chunk_index: 3,
                text: "Dritter Block.".to_string(),
                source: "s1".into(),
                page: None,
                heading_path: vec![],
                score: 7.0,
                taint: false,
            },
            PackCandidate {
                doc_key: DocKey::try_new("d2".into()).unwrap(),
                chunk_index: 0,
                text: "Kurz.".to_string(),
                source: "s2".into(),
                page: None,
                heading_path: vec![],
                score: 6.0,
                taint: false,
            },
            PackCandidate {
                doc_key: DocKey::try_new("d3".into()).unwrap(),
                chunk_index: 0,
                text: "Noch ein Satz? Ja, ein weiterer langer Satz fuer das zweite Budgetfenster.".to_string(),
                source: "s3".into(),
                page: None,
                heading_path: vec![],
                score: 5.0,
                taint: false,
            },
        ];

        // EdgesFirst + Budget mit Rest-Trimming
        let opts = RecallOptions {
            budget_tokens: 45,
            candidate_k: 10,
            max_chunks_per_doc: 2,
            chars_per_token: 3.0,
            order: PackOrder::EdgesFirst,
        };
        let packed = pack_recall(&cands, &opts, &key, false).unwrap();
        assert!(!packed.evidence.is_empty());
        assert!(packed.omitted >= 2);

        // Fortschrittsgarantie bei winzigem Budget (selected.is_empty() -> trim_to_sentence_window)
        let tiny = RecallOptions {
            budget_tokens: 5,
            candidate_k: 10,
            max_chunks_per_doc: 3,
            chars_per_token: 3.0,
            order: PackOrder::StableFirst,
        };
        let tiny_packed = pack_recall(&cands[..1], &tiny, &key, false).unwrap();
        assert_eq!(tiny_packed.evidence.len(), 1);
    }
}
