//! Deterministischer synthetisch-deutscher Korpus, Gold-Set und exakte BM25-Gegenkontrolle.

use std::collections::{BTreeMap, BTreeSet};

use contextra_text::{analyze, analyze_query, Analysis, AnalyzerConfig, Lang};
use contextra_types::ContextraError;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// Standardgröße des Korpus (100.000 Abschnitte à ~1,3 KB).
pub const DEFAULT_NUM_CHUNKS: usize = 100_000;
/// Feste Vektordimension für Last-/Speichertests.
pub const DEFAULT_VECTOR_DIM: usize = 384;
/// Anzahl der Gold-Set-Paraphrasen (≥ 300).
pub const GOLD_SET_SIZE: usize = 320;

/// Ein generierter Abschnitt des synthetischen Korpus.
#[derive(Debug, Clone)]
pub struct CorpusChunk {
    /// Eindeutiger Dokumentschlüssel (`doc-000000` ...).
    pub doc_key: String,
    /// Synthetisch-deutscher Text (~1,3 KB) mit Komposita und Schreibvarianten.
    pub text: String,
    /// Deterministischer Einheitsvektor der Dimension `dim`.
    pub vector: Vec<f32>,
}

/// Eine Frage des Gold-Sets mit Paraphrase (nicht wörtlich im Abschnitt).
#[derive(Debug, Clone)]
pub struct GoldQuestion {
    /// Laufende Nummer (0..GOLD_SET_SIZE).
    pub id: usize,
    /// Paraphrasierte Anfrage mit Schreibvarianten / zerlegten Komposita.
    pub query: String,
    /// Erwarteter Dokumentschlüssel des Gold-Abschnitts.
    pub expected_doc_key: String,
}

/// (Abschnittstext-Kompositum, Paraphrase-Variante mit Schreibvariante + Zerlegung)
const POOL_A: &[(&str, &str)] = &[
    ("Wärmepumpenförderung", "Foerderung fuer Waerme und Pumpen"),
    ("Straßenverkehrsordnung", "Ordnung im Strassen und Verkehr"),
    ("Überwachungsmaßnahme", "Massnahme zur Ueberwachung"),
    ("Straßenbahnnetzwerk", "Netzwerk der Strasse und Bahn"),
    (
        "Abfallwirtschaftskonzept",
        "Konzept fuer Abfall und Wirtschaft",
    ),
    ("Datenschutzgesetz", "Gesetz zum Schutz von Daten"),
    ("Krankenhausplanung", "Planung fuer Kranken und Haus"),
    ("Datenschutzrecht", "Recht zum Schutz von Daten"),
    ("Klimaschutzgesetz", "Gesetz zum Schutz fuer Klima"),
    ("Verkehrssicherheit", "Sicherheit im Verkehr"),
    ("Energiewendegesetz", "Gesetz zur Wende der Energie"),
    ("Wohnungsbaupolitik", "Politik fuer Wohnung und Bau"),
    ("Klimaschutzplan", "Plan zum Schutz fuer Klima"),
    ("Straßenbau", "Bau der Strasse"),
    ("Wärmepumpenanlage", "Anlage mit Waerme und Pumpen"),
    ("Verkehrsordnung", "Ordnung fuer den Verkehr"),
];

const POOL_B: &[(&str, &str)] = &[
    (
        "Wasserstoffinfrastruktur",
        "Infrastruktur fuer Wasser und Stoff",
    ),
    (
        "Betriebssicherheitsprüfung",
        "Pruefung der Sicherheit im Betrieb",
    ),
    (
        "Güterverkehrsverlagerung",
        "Verlagerung von Gueter und Verkehr",
    ),
    ("Genehmigungsverfahren", "Verfahren zur Genehmigung"),
    ("Verwaltungsvorschrift", "Vorschrift der Verwaltung"),
    ("Arbeitszeitgesetz", "Gesetz zur Arbeit und Zeit"),
    ("Datensicherheit", "Sicherheit der Daten"),
    ("Arbeitsvertrag", "Vertrag ueber Arbeit"),
    ("Kaufvertrag", "Vertrag ueber Kauf"),
    ("Wohnungsbaurecht", "Recht fuer Wohnung und Bau"),
    ("Steuerrecht", "Recht der Steuer"),
    ("Vertragsrecht", "Recht am Vertrag"),
    ("Tagesordnung", "Ordnung des Tages"),
    ("Bauordnung", "Ordnung beim Bau"),
    ("Prüfbericht", "Bericht zur Pruefung"),
    ("Großstadtplanung", "Planung einer Gross Stadt"),
];

const POOL_C: &[(&str, &str)] = &[
    (
        "Schadensersatzforderung",
        "Forderung auf Ersatz bei Schaden",
    ),
    (
        "Qualitätssicherungssystem",
        "System zur Sicherung der Qualitaet",
    ),
    ("Sicherheitsüberprüfung", "Ueberpruefung der Sicherheit"),
    (
        "Steuererklärungspflicht",
        "Pflicht zur Erklaerung der Steuer",
    ),
    ("Arbeitszeiterfassung", "Erfassung der Arbeit und Zeit"),
    ("Mindestlohnanpassung", "Anpassung beim Mindestlohn"),
    ("Tarifvertragsbindung", "Bindung an Tarif und Vertrag"),
    ("Dokumentationspflicht", "Pflicht zur Dokumentation"),
    ("Schadensersatzrecht", "Recht auf Ersatz bei Schaden"),
    ("Tarifvertragsrecht", "Recht zu Tarif und Vertrag"),
    ("Öffentlichkeitsarbeit", "Arbeit fuer Oeffentlichkeit"),
    ("Dokumentationsgesetz", "Gesetz zur Dokumentation"),
    ("Energiegesetz", "Gesetz fuer Energie"),
    ("Prüfberichtsordnung", "Ordnung zum Bericht der Pruefung"),
    ("Steuerprüfung", "Pruefung der Steuer"),
    ("Haftungsausschluss", "Ausschluss der Haftung"),
];

const FILLER_SENTENCES: &[&str] = &[
    "Im Rahmen der laufenden Überprüfung werden sämtliche Unterlagen fristgerecht vorgelegt und durch die zuständige Stelle bewertet.",
    "Die Umsetzung erfolgt schrittweise unter Berücksichtigung der geltenden technischen Normen sowie der haushaltsrechtlichen Vorgaben.",
    "Bei abweichenden Messergebnissen ist eine ergänzende Stellungnahme innerhalb von vierzehn Werktagen schriftlich einzureichen.",
    "Alle Beteiligten gewährleisten die nachvollziehbare Protokollierung der Arbeitsschritte gemäß den internen Qualitätsrichtlinien.",
    "Für Übergangszeiträume gelten die bestehenden Ausnahmeregelungen fort, sofern keine gesonderte Anordnung getroffen wurde.",
    "Die Archivierung digitaler Nachweise erfordert eine prüfsichere Ablage mit eindeutiger Kennzeichnung des Erstellungsdatums.",
    "Regelmäßige Kontrollen stellen sicher, dass sowohl materielle als auch formelle Anforderungen dauerhaft eingehalten werden.",
    "Abweichungen vom Regelbetrieb sind unverzüglich zu melden und durch geeignete Korrekturmaßnahmen zeitnah abzustellen.",
    "Die Abstimmung zwischen den beteiligten Fachabteilungen erfolgt über standardisierte Schnittstellen und dokumentierte Freigaben.",
    "Zusätzliche Erläuterungen zum Verfahren finden sich im Anhang der jeweiligen Durchführungsbestimmung.",
];

const QUERY_FRAMES: &[&str] = &[
    "Welche Vorgaben betreffen",
    "Wie gestaltet sich die Regelung zu",
    "Unter welchen Voraussetzungen gilt",
    "Was ist massgeblich fuer",
];

/// Berechnet den Gold-Slot-Index für Frage `g` bei `total_chunks`.
pub fn gold_chunk_index(g: usize, total_chunks: usize) -> usize {
    let step = (total_chunks / GOLD_SET_SIZE).max(1);
    (g * step).min(total_chunks.saturating_sub(1))
}

/// Ordnet einem Gold-Index `g` eine eindeutige `(a, b, c)`-Signatur zu.
/// Da `16 * 16 * 16 = 4096 > 320`, ist jede Kombination eindeutig;
/// Hintergrund-Abschnitte vermeiden diese ersten `GOLD_SET_SIZE` Tripel.
fn gold_triple(g: usize) -> (usize, usize, usize) {
    let a = (g / 256) % 5;
    let b = (g / 16) % POOL_B.len();
    let c = g % POOL_C.len();
    (a, b, c)
}

fn chunk_rng(seed: u64, idx: usize) -> StdRng {
    let mixed = seed
        ^ (idx as u64)
            .wrapping_mul(0x9e37_79b9_7f4a_7c15)
            .wrapping_add(1);
    StdRng::seed_from_u64(mixed)
}

/// Erzeugt einen einzelnen Abschnitt deterministisch aus `(seed, idx, total_chunks, dim)`.
pub fn generate_chunk(seed: u64, idx: usize, total_chunks: usize, dim: usize) -> CorpusChunk {
    let mut rng = chunk_rng(seed, idx);
    let doc_key = format!("doc-{idx:06}");

    let step = (total_chunks / GOLD_SET_SIZE).max(1);
    let maybe_gold = if idx % step == 0 && idx / step < GOLD_SET_SIZE {
        Some(idx / step)
    } else {
        None
    };

    let (a_idx, b_idx, c_idx) = if let Some(g) = maybe_gold {
        gold_triple(g)
    } else {
        // Wähle ein Tripel außerhalb der ersten 5 POOL_A-Einträge (a >= 5).
        let a = 5 + rng.gen_range(0..(POOL_A.len() - 5));
        let b = rng.gen_range(0..POOL_B.len());
        let c = rng.gen_range(0..POOL_C.len());
        (a, b, c)
    };

    let term_a = POOL_A.get(a_idx).map_or("Wärmepumpenförderung", |p| p.0);
    let term_b = POOL_B.get(b_idx).map_or("Eigenheimzulagenantrag", |p| p.0);
    let term_c = POOL_C.get(c_idx).map_or("Schadensersatzforderung", |p| p.0);

    let mut text = String::with_capacity(1400);
    text.push_str(&format!(
        "Abschnitt {idx}: Im Kontext von {term_a} sowie {term_b} wird {term_c} verbindlich geregelt. "
    ));

    // Schreibvariante (umlautfrei) gelegentlich in Hintergrundtexten einstreuen.
    if idx % 3 == 0 {
        text.push_str("Die Massnahme beruecksichtigt zudem oeffentliche Belange und prueft groessere Ausnahmen. ");
    }

    while text.len() < 1220 {
        let s_idx = rng.gen_range(0..FILLER_SENTENCES.len());
        if let Some(sentence) = FILLER_SENTENCES.get(s_idx) {
            text.push_str(sentence);
            text.push(' ');
        }
    }

    let mut vector = Vec::with_capacity(dim);
    if dim > 0 {
        let mut norm_sq = 0.0_f64;
        for _ in 0..dim {
            let v: f32 = rng.gen_range(-1.0..1.0);
            norm_sq += f64::from(v) * f64::from(v);
            vector.push(v);
        }
        #[allow(clippy::cast_possible_truncation)]
        let norm = norm_sq.sqrt().max(1e-12) as f32;
        for v in &mut vector {
            *v /= norm;
        }
    }

    CorpusChunk {
        doc_key,
        text,
        vector,
    }
}

/// Erzeugt das Gold-Set von `GOLD_SET_SIZE` (320) Paraphrase-Fragen.
pub fn generate_gold_set(seed: u64, total_chunks: usize) -> Vec<GoldQuestion> {
    let mut questions = Vec::with_capacity(GOLD_SET_SIZE);
    for g in 0..GOLD_SET_SIZE {
        let idx = gold_chunk_index(g, total_chunks);
        let (a_idx, b_idx, c_idx) = gold_triple(g);
        let para_a = POOL_A
            .get(a_idx)
            .map_or("Foerderung von Waerme Pumpen", |p| p.1);
        let para_b = POOL_B
            .get(b_idx)
            .map_or("Antrag auf Zulage fuer Eigenheim", |p| p.1);
        let para_c = POOL_C
            .get(c_idx)
            .map_or("Forderung nach Ersatz von Schaden", |p| p.1);
        let frame_idx = (usize::try_from(seed).unwrap_or(0).wrapping_add(g)) % QUERY_FRAMES.len();
        let frame = QUERY_FRAMES
            .get(frame_idx)
            .copied()
            .unwrap_or("Welche Vorgaben betreffen");
        let query = format!("{frame} {para_a} bei {para_b} und {para_c}?");
        questions.push(GoldQuestion {
            id: g,
            query,
            expected_doc_key: format!("doc-{idx:06}"),
        });
    }
    questions
}

/// Kennzahlen für Retrieval-Qualität.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct QualityMetrics {
    pub recall_at_10: f64,
    pub mrr: f64,
    pub queries: usize,
}

/// Exakte Brute-Force-BM25-Referenz über `num_chunks` (Akzeptanzkriterium 4: 10.000 Abschnitte).
pub fn brute_force_bm25_reference(
    seed: u64,
    num_chunks: usize,
    questions: &[GoldQuestion],
) -> Result<QualityMetrics, ContextraError> {
    let cfg = AnalyzerConfig {
        lang: Lang::De,
        ..Default::default()
    };
    let mut analysis = Analysis::default();

    let mut postings: BTreeMap<String, Vec<(usize, u32)>> = BTreeMap::new();
    let mut doc_lens: Vec<u32> = Vec::with_capacity(num_chunks);
    let mut doc_keys: Vec<String> = Vec::with_capacity(num_chunks);
    let mut total_len: u64 = 0;

    for idx in 0..num_chunks {
        let chunk = generate_chunk(seed, idx, num_chunks, 0);
        analyze(&chunk.text, &cfg, &mut analysis)
            .map_err(|e| ContextraError::Internal(format!("analyze: {e}").into()))?;
        let mut tf: BTreeMap<String, u32> = BTreeMap::new();
        for t in &analysis.terms {
            *tf.entry(t.as_str().to_string()).or_insert(0) += 1;
        }
        for (term, freq) in tf {
            postings.entry(term).or_default().push((idx, freq));
        }
        doc_lens.push(analysis.doc_len.max(1));
        total_len += u64::from(analysis.doc_len.max(1));
        doc_keys.push(chunk.doc_key);
    }

    let avgdl = (total_len as f64) / (num_chunks.max(1) as f64);
    let n_docs = num_chunks as f64;
    let k1 = 1.2_f64;
    let b = 0.75_f64;

    let mut hits_at_10 = 0usize;
    let mut rr_sum = 0.0_f64;

    for q in questions {
        let q_terms = analyze_query(&q.query, &cfg)
            .map_err(|e| ContextraError::Internal(format!("analyze_query: {e}").into()))?;
        let mut scores: BTreeMap<usize, f64> = BTreeMap::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for term in q_terms {
            if !seen.insert(term.as_str().to_string()) {
                continue;
            }
            if let Some(plist) = postings.get(term.as_str()) {
                let df = plist.len() as f64;
                let idf = ((n_docs - df + 0.5) / (df + 0.5) + 1.0).ln();
                for &(doc_idx, tf) in plist {
                    let dl = f64::from(doc_lens.get(doc_idx).copied().unwrap_or(1));
                    let tf_f = f64::from(tf);
                    let denom = tf_f + k1 * (1.0 - b + b * (dl / avgdl));
                    let score = idf * ((tf_f * (k1 + 1.0)) / denom);
                    *scores.entry(doc_idx).or_insert(0.0) += score;
                }
            }
        }
        let mut ranked: Vec<(usize, f64)> = scores.into_iter().collect();
        ranked.sort_by(|x, y| {
            y.1.partial_cmp(&x.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| x.0.cmp(&y.0))
        });
        ranked.truncate(10);

        if let Some((pos, _)) = ranked
            .iter()
            .enumerate()
            .find(|(_, (idx, _))| doc_keys.get(*idx) == Some(&q.expected_doc_key))
        {
            hits_at_10 += 1;
            rr_sum += 1.0 / ((pos + 1) as f64);
        }
    }

    let q_count = questions.len().max(1) as f64;
    Ok(QualityMetrics {
        recall_at_10: (hits_at_10 as f64) / q_count,
        mrr: rr_sum / q_count,
        queries: questions.len(),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn corpus_is_deterministic_and_paraphrases_not_verbatim() {
        let c1 = generate_chunk(42, 0, 10_000, 384);
        let c2 = generate_chunk(42, 0, 10_000, 384);
        assert_eq!(c1.text, c2.text);
        assert_eq!(c1.vector, c2.vector);
        assert!(c1.text.len() >= 1200 && c1.text.len() <= 1600);
        assert_eq!(c1.vector.len(), 384);

        let gold = generate_gold_set(42, 10_000);
        assert_eq!(gold.len(), GOLD_SET_SIZE);
        for q in &gold {
            let idx: usize = q
                .expected_doc_key
                .strip_prefix("doc-")
                .unwrap()
                .parse()
                .unwrap();
            let chunk = generate_chunk(42, idx, 10_000, 0);
            assert!(
                !chunk.text.contains(&q.query),
                "Gold-Frage darf nicht wörtlich im Abschnitt stehen"
            );
        }
    }

    #[test]
    fn pool_paraphrases_share_analyzed_terms() {
        let cfg = AnalyzerConfig {
            lang: Lang::De,
            ..Default::default()
        };
        let mut failures = Vec::new();
        for (name, pool) in [("A", POOL_A), ("B", POOL_B), ("C", POOL_C)] {
            for (compound, para) in pool {
                let c_terms: BTreeSet<String> = analyze_query(compound, &cfg)
                    .unwrap()
                    .into_iter()
                    .map(|t| t.as_str().to_string())
                    .collect();
                let p_terms: BTreeSet<String> = analyze_query(para, &cfg)
                    .unwrap()
                    .into_iter()
                    .map(|t| t.as_str().to_string())
                    .collect();
                let overlap: Vec<_> = c_terms.intersection(&p_terms).collect();
                if overlap.is_empty() {
                    failures.push(format!(
                        "{name}: {compound} ({c_terms:?}) vs {para} ({p_terms:?})"
                    ));
                }
            }
        }
        assert!(
            failures.is_empty(),
            "Fehlende Ueberlappung:\n{}",
            failures.join("\n")
        );
    }

    #[test]
    fn brute_force_reference_validates_gold_set_on_10k() {
        let gold = generate_gold_set(42, 10_000);
        let metrics = brute_force_bm25_reference(42, 10_000, &gold).unwrap();
        assert!(
            metrics.recall_at_10 >= 0.95,
            "erwarteter Recall@10 >= 0.95 auf 10k, war {}",
            metrics.recall_at_10
        );
    }
}
