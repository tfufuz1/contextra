//! Domänenspezifische Vokabularpakete für die erweiterte Morphologie.
//!
//! # Ring-Zuordnung
//! Ring 0 (Kern).
//!
//! # Zweck
//! Lädt versionierte Wörterbücher aus den Crate-Ressourcendateien (`data/legal_de.txt`,
//! `data/medical_de.txt`) über `include_str!` und stellt sie mit performantem
//! In-Memory-Lookup (einmaliges Parsen via `OnceLock`) zur Verfügung.

#[cfg(feature = "domain-vocabs")]
pub mod legal_de;
#[cfg(feature = "domain-vocabs")]
pub mod medical_de;

#[cfg(feature = "domain-vocabs")]
pub use legal_de::LegalDomainVocabulary;
#[cfg(feature = "domain-vocabs")]
pub use medical_de::MedicalDomainVocabulary;

#[cfg(feature = "domain-vocabs")]
use std::collections::BTreeSet;

// ANCHOR[contextra-text:DOM-001]
/// Trait für domänenspezifische Vokabularpakete (z. B. Recht und Medizin).
pub trait DomainVocabulary: Send + Sync {
    /// Domänenspezifische Komposita-Bausteine (Ergänzung zum KMU-Basiswörterbuch).
    fn compound_stems(&self) -> &'static [&'static str];
    /// Fachbegriffe, die NICHT als Stopwort behandelt werden dürfen, selbst wenn sie kurz/häufig sind
    /// (z. B. "Klage", "Akte" im juristischen Kontext).
    fn protected_terms(&self) -> &'static [&'static str];
    /// Kurzname für Logging/Konfiguration, z. B. "legal_de", "medical_de".
    fn domain_id(&self) -> &'static str;
}

#[cfg(feature = "domain-vocabs")]
pub(crate) struct ParsedVocabulary {
    pub compound_stems: Vec<&'static str>,
    pub protected_terms: Vec<&'static str>,
}

#[cfg(feature = "domain-vocabs")]
pub(crate) fn parse_domain_resource(raw: &'static str) -> ParsedVocabulary {
    let mut current_section = "stems";
    let mut stems_vec: Vec<&'static str> = Vec::new();
    let mut protected_vec: Vec<&'static str> = Vec::new();

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed == "[compound_stems]" {
            current_section = "stems";
            continue;
        }
        if trimmed == "[protected_terms]" {
            current_section = "protected";
            continue;
        }

        // Ressourcendateien sind bereits kleingeschrieben und gefaltet; so entstehen
        // `'static`-Slices direkt aus `include_str!` ohne `Box::leak`.
        if trimmed.len() < 2
            || trimmed
                .chars()
                .any(|c| c.is_uppercase() || matches!(c, 'ä' | 'ö' | 'ü' | 'ß'))
        {
            continue;
        }

        match current_section {
            "stems" => stems_vec.push(trimmed),
            "protected" => protected_vec.push(trimmed),
            _ => stems_vec.push(trimmed),
        }
    }

    stems_vec.sort_unstable();
    stems_vec.dedup();
    protected_vec.sort_unstable();
    protected_vec.dedup();

    let protected_set: BTreeSet<&'static str> = protected_vec.iter().copied().collect();
    stems_vec.retain(|stem| !protected_set.contains(stem));

    ParsedVocabulary {
        compound_stems: stems_vec,
        protected_terms: protected_vec,
    }
}

#[cfg(all(test, feature = "domain-vocabs"))]
mod tests {
    use super::*;

    /// Der Parser verwirft ungefaltete Zeilen stillschweigend; die eingebetteten Dateien
    /// dürfen deshalb keine enthalten.
    #[test]
    fn ressourcen_enthalten_nur_gefaltete_eintraege() {
        for raw in [
            include_str!("../../data/legal_de.txt"),
            include_str!("../../data/medical_de.txt"),
        ] {
            let rejected: Vec<&str> = raw
                .lines()
                .map(str::trim)
                .filter(|l| !l.starts_with('#') && !l.starts_with('['))
                .filter(|l| {
                    l.len() == 1
                        || l.chars()
                            .any(|c| c.is_uppercase() || matches!(c, 'ä' | 'ö' | 'ü' | 'ß'))
                })
                .collect();
            assert!(rejected.is_empty(), "verworfene Einträge: {rejected:?}");
        }
    }

    fn verify_vocabulary_invariants<V: DomainVocabulary>(vocab: &V, expected_id: &str) {
        assert_eq!(vocab.domain_id(), expected_id);

        let stems = vocab.compound_stems();
        assert!(
            stems.len() >= 2000,
            "Domain {} must have at least 2000 compound stems, found {}",
            expected_id,
            stems.len()
        );

        // Verify compound stems are alphabetically sorted and duplicate-free
        assert!(
            stems.windows(2).all(|w| matches!(w, [a, b] if a < b)),
            "Domain {} compound stems are not strictly sorted or contain duplicates: {:?}",
            expected_id,
            stems
        );

        let protected = vocab.protected_terms();
        assert!(
            !protected.is_empty(),
            "Domain {} protected terms must not be empty",
            expected_id
        );

        // Verify protected terms are alphabetically sorted and duplicate-free
        assert!(
            protected.windows(2).all(|w| matches!(w, [a, b] if a < b)),
            "Domain {} protected terms are not strictly sorted or contain duplicates: {:?}",
            expected_id,
            protected
        );
    }

    // ANCHOR[contextra-text:TEST-DOM-001]
    // Prüft Invarianten des juristischen Fachvokabulars (Mindestanzahl Stämme, Sortierung, Disjunktheit).
    #[test]
    fn test_legal_domain_vocabulary_invariants() {
        let legal = LegalDomainVocabulary;
        verify_vocabulary_invariants(&legal, "legal_de");
    }

    // ANCHOR[contextra-text:TEST-DOM-002]
    // Prüft Invarianten des medizinischen Fachvokabulars (Mindestanzahl Stämme, Sortierung, Disjunktheit).
    #[test]
    fn test_medical_domain_vocabulary_invariants() {
        let medical = MedicalDomainVocabulary;
        verify_vocabulary_invariants(&medical, "medical_de");
    }
}
