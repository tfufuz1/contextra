//! Der eine Analyseweg für Index- und Anfragezeit (I-TXT-1).
//!
//! Termmodell: NFC, Kleinschreibung, `ä→ae ö→oe ü→ue ß→ss`, nur die gefaltete Form. Ein Wort
//! zählt eine Position; Komposita-Teile und Kennungsbestandteile kommen mit Inkrement 0 hinzu.
//! `doc_len` ist die Summe der Inkremente. Bekannte Grenzen: kein Stemming, und die Faltung
//! vereint echte `ue`-Wörter mit `ü`.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

use crate::domain::DomainVocabulary;
#[cfg(feature = "domain-vocabs")]
use crate::domain::{LegalDomainVocabulary, MedicalDomainVocabulary};
use crate::error::{Result, TextError};
use crate::morphology::{normalize_umlauts, GermanCompoundSplitter};

/// Version der Termbildung. Jede Änderung, die andere Terme erzeugt, hebt sie an.
pub const ANALYZER_VERSION: u16 = 5;

/// Längste Eingabe in Bytes, die der Komposita-Zerleger annimmt.
const SPLITTER_MAX_BYTES: usize = 128;

/// Längste IBAN nach ISO 13616; weitere Zifferngruppen gehören nicht mehr dazu (B-414).
const IBAN_MAX_CHARS: usize = 34;

const STOPWORDS_DE: &str = "aber am an auch auf bei beim bin bis da das dass dem den der des die \
    durch ein eine einem einen einer eines er es für hat haben ich im in ist kann können mehr mit \
    muss müssen nach nicht noch oder sehr sie sind soll sollen um und von war waren wenn werden \
    wird wir zu zum zur über dann";

const STOPWORDS_EN: &str = "a an and are as at be but by for he her his i if in into is it its me \
    my no not of on or our she such that the their them then there these they this to was we will \
    with you your";

/// Sprache der Eingabe; wählt Stoppwörter und Komposita-Zerlegung.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Lang {
    /// Deutsch mit Komposita-Zerlegung.
    #[default]
    De,
    /// Englisch ohne Zerlegung.
    En,
}

/// Zugeschaltete Fachvokabulare (Default: keines).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DomainSet {
    /// Rechtsvokabular.
    pub legal: bool,
    /// Medizinvokabular.
    pub medical: bool,
}

/// Ressourcengrenzen. Überschreitungen sind Fehler, nichts wird abgeschnitten.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnalyzerLimits {
    /// Höchste Eingabelänge in Bytes.
    pub max_input_bytes: usize,
    /// Höchste Zahl emittierter Terme.
    pub max_terms: usize,
}

impl Default for AnalyzerLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 1 << 20,
            max_terms: 100_000,
        }
    }
}

/// Konfiguration von [`analyze`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnalyzerConfig {
    /// Sprache.
    pub lang: Lang,
    /// Fachvokabulare.
    pub domains: DomainSet,
    /// Grenzen.
    pub limits: AnalyzerLimits,
}

/// Ein gefalteter Suchterm, geordnet nach Bytes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Term(Box<str>);

impl Term {
    /// Ein beim Indexieren bereits gefalteter Term aus einem Segment.
    pub(crate) fn from_stored(term: &str) -> Self {
        Self(term.into())
    }

    /// Der Term als Text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Ergebnis von [`analyze`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Analysis {
    /// Alle Emissionen in Textreihenfolge; Wiederholungen zählen als `tf`.
    pub terms: Vec<Term>,
    /// Summe der Positionsinkremente.
    pub doc_len: u32,
    /// Wörter, die für den Zerleger zu lang waren oder die Segmentgrenze erreichten und ungeteilt blieben.
    pub splitter_limit_hits: u32,
}

impl Analysis {
    fn push(&mut self, term: String, increment: u32, limit: usize) -> Result<()> {
        if self.terms.len() >= limit {
            return Err(TextError::CapacityExceeded {
                requested: self.terms.len().saturating_add(1),
                maximum: limit,
            });
        }
        self.terms.push(Term(term.into_boxed_str()));
        self.doc_len = self.doc_len.saturating_add(increment);
        Ok(())
    }
}

fn stopwords(lang: Lang) -> &'static BTreeSet<String> {
    static DE: OnceLock<BTreeSet<String>> = OnceLock::new();
    static EN: OnceLock<BTreeSet<String>> = OnceLock::new();
    let (cell, raw) = match lang {
        Lang::De => (&DE, STOPWORDS_DE),
        Lang::En => (&EN, STOPWORDS_EN),
    };
    cell.get_or_init(|| raw.split_whitespace().map(normalize_umlauts).collect())
}

fn vocabularies(domains: DomainSet) -> Vec<&'static dyn DomainVocabulary> {
    #[cfg(feature = "domain-vocabs")]
    {
        let mut out: Vec<&'static dyn DomainVocabulary> = Vec::new();
        if domains.legal {
            out.push(&LegalDomainVocabulary);
        }
        if domains.medical {
            out.push(&MedicalDomainVocabulary);
        }
        out
    }
    #[cfg(not(feature = "domain-vocabs"))]
    {
        let _ = domains;
        Vec::new()
    }
}

/// Zerleger und geschützte Begriffe je Vokabularauswahl, einmal aufgebaut.
struct Lexicon {
    splitter: GermanCompoundSplitter,
    protected: BTreeSet<String>,
}

fn lexicon(domains: DomainSet) -> &'static Lexicon {
    static NONE: OnceLock<Lexicon> = OnceLock::new();
    static LEGAL: OnceLock<Lexicon> = OnceLock::new();
    static MEDICAL: OnceLock<Lexicon> = OnceLock::new();
    static BOTH: OnceLock<Lexicon> = OnceLock::new();
    let cell = match (domains.legal, domains.medical) {
        (false, false) => &NONE,
        (true, false) => &LEGAL,
        (false, true) => &MEDICAL,
        (true, true) => &BOTH,
    };
    cell.get_or_init(|| {
        let vocabularies = vocabularies(domains);
        Lexicon {
            splitter: GermanCompoundSplitter::with_domains(3, &vocabularies),
            protected: vocabularies
                .iter()
                .flat_map(|v| v.protected_terms())
                .map(|t| normalize_umlauts(t))
                .collect(),
        }
    })
}

/// Zerlegt `text` in Terme. `out` wird geleert und wiederverwendet.
///
/// # Errors
/// [`TextError::CapacityExceeded`], wenn Eingabe oder Termzahl die Grenzen überschreiten.
pub fn analyze(text: &str, cfg: &AnalyzerConfig, out: &mut Analysis) -> Result<()> {
    out.terms.clear();
    out.doc_len = 0;
    out.splitter_limit_hits = 0;
    if text.len() > cfg.limits.max_input_bytes {
        return Err(TextError::CapacityExceeded {
            requested: text.len(),
            maximum: cfg.limits.max_input_bytes,
        });
    }

    let text = bereinigt(text);
    let max = cfg.limits.max_terms;
    let mut chunks = text.split_whitespace().peekable();
    while let Some(chunk) = chunks.next() {
        let core = chunk.trim_matches(is_surrounding_punctuation);
        if is_iban_head(core) {
            let mut iban = core.to_string();
            let mut groups = Vec::new();
            while let Some(next) = chunks.next_if(|c| is_iban_group(c) && iban_passt(&iban, c)) {
                let group = next.trim_matches(is_surrounding_punctuation);
                iban.push_str(group);
                groups.push(group);
            }
            out.push(normalize_umlauts(&iban), 1, max)?;
            if !groups.is_empty() {
                for part in std::iter::once(core).chain(groups) {
                    out.push(normalize_umlauts(part), 0, max)?;
                }
            }
        } else if is_identifier(core) {
            out.push(normalize_umlauts(core), 1, max)?;
            for word in core.unicode_words() {
                if word != core {
                    out.push(normalize_umlauts(word), 0, max)?;
                }
                push_identifier_parts(word, core, cfg, out)?;
            }
        } else {
            for word in chunk.unicode_words() {
                push_word(word, cfg, out)?;
            }
        }
    }
    for reference in paragraph_references(&text) {
        out.push(reference, 0, max)?;
    }
    Ok(())
}

/// NFC nach Entfernen der Artefakte aus PDF- und Office-Texten: weiche und unsichtbare
/// Trennzeichen fallen weg (sie stünden sonst im Term oder trennten das Wort), Ligaturen
/// werden aufgelöst (NFC zerlegt sie nicht).
fn bereinigt(text: &str) -> String {
    let mut roh = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\u{ad}' | '\u{200b}'..='\u{200d}' | '\u{2060}' | '\u{feff}' => {}
            '\u{fb00}' => roh.push_str("ff"),
            '\u{fb01}' => roh.push_str("fi"),
            '\u{fb02}' => roh.push_str("fl"),
            '\u{fb03}' => roh.push_str("ffi"),
            '\u{fb04}' => roh.push_str("ffl"),
            '\u{fb05}' | '\u{fb06}' => roh.push_str("st"),
            other => roh.push(other),
        }
    }
    roh.nfc().collect()
}

/// Bestandteile eines Kennungsworts. Unicode hält `01.02.2024`, `max.mueller` und `joint_3`
/// als je ein Wort zusammen; die Teile (samt Stammform) kommen mit Inkrement 0 dazu (B-404).
fn push_identifier_parts(
    word: &str,
    core: &str,
    cfg: &AnalyzerConfig,
    out: &mut Analysis,
) -> Result<()> {
    let max = cfg.limits.max_terms;
    for part in word.split(['.', ':', '_', ',']).filter(|p| !p.is_empty()) {
        let folded = normalize_umlauts(part);
        if cfg.lang == Lang::De {
            if let Some(stem) = light_stem(&folded) {
                out.push(stem.to_string(), 0, max)?;
            }
        }
        // Das ungeteilte Wort steht schon da.
        if part != word && part != core {
            out.push(folded, 0, max)?;
        }
    }
    Ok(())
}

/// Terme einer Anfrage, ohne Wiederholungen und nach Bytes sortiert.
///
/// # Errors
/// Wie [`analyze`].
pub fn analyze_query(text: &str, cfg: &AnalyzerConfig) -> Result<Vec<Term>> {
    let mut analysis = Analysis::default();
    analyze(text, cfg, &mut analysis)?;
    analysis.terms.sort_unstable();
    analysis.terms.dedup();
    Ok(analysis.terms)
}

/// Fingerabdruck über alles, was die Terme bestimmt: Version, Sprache, Vokabularauswahl,
/// Stoppwörter und die Wörterbuchdateien. Grenzen ändern keine Terme und fehlen deshalb.
pub fn analyzer_fingerprint(cfg: &AnalyzerConfig) -> [u8; 16] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&ANALYZER_VERSION.to_le_bytes());
    hasher.update(&[
        match cfg.lang {
            Lang::De => 0,
            Lang::En => 1,
        },
        u8::from(cfg.domains.legal),
        u8::from(cfg.domains.medical),
    ]);
    #[cfg(feature = "domain-vocabs")]
    let parts: [&str; 5] = [
        STOPWORDS_DE,
        STOPWORDS_EN,
        include_str!("data/german_words.txt"),
        include_str!("../data/legal_de.txt"),
        include_str!("../data/medical_de.txt"),
    ];
    #[cfg(not(feature = "domain-vocabs"))]
    let parts: [&str; 4] = [
        STOPWORDS_DE,
        STOPWORDS_EN,
        include_str!("data/german_words.txt"),
        "no-domain-vocabs",
    ];
    for part in parts {
        hasher.update(&(part.len() as u64).to_le_bytes());
        hasher.update(part.as_bytes());
    }
    let mut out = [0u8; 16];
    hasher.finalize_xof().fill(&mut out);
    out
}

fn push_word(word: &str, cfg: &AnalyzerConfig, out: &mut Analysis) -> Result<()> {
    let lower = word.to_lowercase();
    let folded = normalize_umlauts(&lower);
    let lexicon = lexicon(cfg.domains);
    if stopwords(cfg.lang).contains(&folded) && !lexicon.protected.contains(&folded) {
        return Ok(());
    }
    let max = cfg.limits.max_terms;
    // Der gefaltete Originalterm bleibt immer erhalten; Stammform und Teile kommen dazu.
    out.push(folded.clone(), 1, max)?;
    if cfg.lang != Lang::De {
        return Ok(());
    }
    if !lexicon.protected.contains(&folded) {
        if let Some(stem) = light_stem(&folded) {
            out.push(stem.to_string(), 0, max)?;
        }
    }
    if lower.len() > SPLITTER_MAX_BYTES {
        out.splitter_limit_hits = out.splitter_limit_hits.saturating_add(1);
        return Ok(());
    }
    let (mut parts, hit_depth_limit) = lexicon.splitter.decompose_with_limit(&lower);
    // Flektierte Komposita (`…kündigungen`): das Grundwort steht nur ohne Endung im Wörterbuch.
    if parts.len() <= 1 && !lexicon.protected.contains(&folded) {
        if let Some(stem) = light_stem(&folded) {
            parts = lexicon.splitter.decompose_with_limit(stem).0;
        }
    }
    if hit_depth_limit && parts.len() == 1 {
        out.splitter_limit_hits = out.splitter_limit_hits.saturating_add(1);
    }
    if parts.len() > 1 {
        for part in parts {
            let part_folded = normalize_umlauts(part);
            let domain_word = lexicon.protected.contains(&part_folded);
            if part.chars().count() < MIN_PART_CHARS && !domain_word {
                continue;
            }
            match light_stem(&part_folded) {
                Some(stem) if !domain_word => {
                    out.push(stem.to_string(), 0, max)?;
                    out.push(part_folded, 0, max)?;
                }
                _ => out.push(part_folded, 0, max)?,
            }
        }
    }
    Ok(())
}

/// Kürzere Zerlegungsteile (`PS §6.2`) treffen zu viel und werden nicht indiziert; Wörter des
/// Fachvokabulars sind ausgenommen.
const MIN_PART_CHARS: usize = 5;

/// Leichte deutsche Stammform: genau eine Flexionsendung, nur bei reinen Wörtern und
/// ausreichend langem Rest. Index und Anfrage nutzen dieselbe Regel.
fn light_stem(word: &str) -> Option<&str> {
    const SUFFIXES: [(&str, usize); 8] = [
        ("ern", 4),
        ("em", 4),
        ("en", 4),
        ("er", 4),
        ("es", 4),
        ("e", 4),
        ("n", 5),
        ("s", 5),
    ];
    if !word.bytes().all(|b| b.is_ascii_lowercase()) {
        return None;
    }
    SUFFIXES.iter().find_map(|&(suffix, min_rest)| {
        word.strip_suffix(suffix)
            .filter(|rest| rest.len() >= min_rest)
    })
}

fn is_surrounding_punctuation(c: char) -> bool {
    matches!(
        c,
        '.' | ','
            | ';'
            | ':'
            | '!'
            | '?'
            | '('
            | ')'
            | '['
            | ']'
            | '{'
            | '}'
            | '<'
            | '>'
            | '"'
            | '\''
            | '„'
            | '“'
            | '”'
            | '‚'
            | '‘'
            | '’'
            | '»'
            | '«'
    )
}

/// E-Mail, URL oder Zeichenfolge mit Ziffer und innerem Trennzeichen (Version, Aktenzeichen).
fn is_identifier(chunk: &str) -> bool {
    let email = chunk
        .split_once('@')
        .is_some_and(|(user, host)| !user.is_empty() && host.contains('.'));
    let url = chunk.contains("://");
    let numbered = chunk.chars().any(|c| c.is_ascii_digit())
        && chunk
            .trim_matches(|c: char| !c.is_alphanumeric())
            .contains(['.', '-', '/', ':', '_']);
    email || url || numbered || is_symbolic_identifier(chunk)
}

/// Robotik- und Code-Kennungen ohne Ziffer (B-404): `base_link` (Unterstrich zwischen
/// Buchstaben/Ziffern) oder Pfad mit führendem `/` (`/arm/joint`).
fn is_symbolic_identifier(chunk: &str) -> bool {
    let snake = chunk
        .trim_matches(|c: char| !c.is_alphanumeric())
        .split('_')
        .filter(|p| !p.is_empty())
        .count()
        > 1;
    let path = chunk
        .strip_prefix('/')
        .is_some_and(|rest| rest.chars().next().is_some_and(char::is_alphanumeric));
    snake || path
}

/// Ländercode plus zwei Prüfziffern, danach nur Buchstaben und Ziffern.
fn is_iban_head(chunk: &str) -> bool {
    let mut chars = chunk.chars();
    chunk.len() <= IBAN_MAX_CHARS
        && chars
            .by_ref()
            .take(2)
            .filter(char::is_ascii_uppercase)
            .count()
            == 2
        && chars.by_ref().take(2).filter(char::is_ascii_digit).count() == 2
        && chars.all(|c| c.is_ascii_alphanumeric())
}

/// Passt die nächste Gruppe noch in eine IBAN? Gruppen sind reines ASCII, Bytes = Zeichen.
fn iban_passt(iban: &str, chunk: &str) -> bool {
    let group = chunk.trim_matches(is_surrounding_punctuation);
    iban.len().saturating_add(group.len()) <= IBAN_MAX_CHARS
}

/// Folgegruppe einer gruppiert geschriebenen IBAN.
fn is_iban_group(chunk: &str) -> bool {
    let group = chunk.trim_matches(is_surrounding_punctuation);
    (1..=4).contains(&group.len())
        && group.chars().all(|c| c.is_ascii_alphanumeric())
        && group.chars().any(|c| c.is_ascii_digit())
}

/// `§ 4 Abs. 2 Satz 1` ergibt `§4`, `§4abs2`, `§4abs2satz1`. Linear, ohne Rückverfolgung.
///
/// Jede Gliederungsebene kommt je `§` nur einmal vor: Ohne diese Grenze wüchse die Kette mit
/// jeder Wiederholung und ihre Kopien quadratisch mit der Eingabe (B-413).
fn paragraph_references(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for after in text.split('§').skip(1) {
        let mut rest = after.trim_start();
        let Some(number) = take_number(&mut rest) else {
            continue;
        };
        let mut reference = format!("§{number}");
        out.push(reference.clone());
        let mut seen: Vec<&str> = Vec::new();
        loop {
            let mut ahead = rest.trim_start();
            let keyword = take_while(&mut ahead, char::is_alphabetic).to_lowercase();
            let keyword = match keyword.as_str() {
                "abs" | "absatz" => "abs",
                "satz" => "satz",
                "nr" | "nummer" => "nr",
                _ => break,
            };
            if seen.contains(&keyword) {
                break;
            }
            seen.push(keyword);
            ahead = ahead.strip_prefix('.').unwrap_or(ahead).trim_start();
            let Some(number) = take_number(&mut ahead) else {
                break;
            };
            reference.push_str(keyword);
            reference.push_str(&number);
            out.push(reference.clone());
            rest = ahead;
        }
    }
    out
}

/// Ziffern mit höchstens einem Buchstaben (`4`, `312b`).
fn take_number(rest: &mut &str) -> Option<String> {
    let mut number = take_while(rest, |c| c.is_ascii_digit()).to_string();
    if number.is_empty() {
        return None;
    }
    let mut chars = rest.chars();
    if let Some(letter) = chars.next().filter(char::is_ascii_lowercase) {
        if !chars.as_str().starts_with(char::is_alphanumeric) {
            number.push(letter);
            *rest = chars.as_str();
        }
    }
    Some(number)
}

fn take_while<'a>(rest: &mut &'a str, keep: impl Fn(char) -> bool) -> &'a str {
    let end = rest.find(|c| !keep(c)).unwrap_or(rest.len());
    let (head, tail) = rest.split_at_checked(end).unwrap_or((rest, ""));
    *rest = tail;
    head
}
