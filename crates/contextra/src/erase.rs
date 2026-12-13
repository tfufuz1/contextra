//! # Modul: erase
//!
//! **Zweck:** Quellen löschen und nachweisen (`D-158`, PS §6.4).
//!
//! Weich (`soft`) heißt Retire: unsichtbar, die Bytes bleiben bis [`Contextra::purge`]
//! (crate::Contextra::purge). Sonst wird bis `Purged` gewartet und der Datenordner nach
//! Marken aus den gelöschten Texten durchsucht. Externe Kopien, Auslagerungsdateien und die
//! interne Verwaltung von SSDs deckt das nicht ab.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Path, PathBuf};

use contextra_engine::{CollectionHandle, EraseStage, EraseTarget, ExpectedVersion, Principal};
use contextra_ports::clock::{Clock, SystemClock};
use contextra_types::{AwaitLevel, ContextraError, DocKey};

/// Längste und kürzeste Inhaltsmarke in Bytes.
const MARK_MAX: usize = 64;
const MARK_MIN: usize = 8;
const BLOCK: usize = 1 << 20;

/// Nachweis von [`Contextra::delete_source`](crate::Contextra::delete_source) und
/// [`Contextra::purge`](crate::Contextra::purge).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EraseReport {
    /// `Retired`: nur ausgeblendet. `Purged`: physisch entfernt. `Purging`: noch Reste.
    pub stage: EraseStage,
    /// Betroffene Abschnitte, bei `Purged` samt früheren Fassungen.
    pub chunks: usize,
    /// Durchsuchte Dateien; `0` bei weichem Löschen.
    pub files_scanned: usize,
    /// Durchsuchte Bytes; `0` bei weichem Löschen.
    pub bytes_scanned: u64,
    /// Gefundene Marken. Gleicher Text in einer anderen Quelle zählt mit.
    pub occurrences: usize,
}

/// Ergebnis von [`verify_erased`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyReport {
    /// `Purged`, wenn `hits == 0`, sonst `Purging`.
    pub stage: EraseStage,
    /// Anzahl geprüfter Dateien unter `data_dir`.
    pub files_scanned: usize,
    /// Anzahl geprüfter Bytes unter `data_dir`.
    pub bytes_scanned: u64,
    /// Gefundene Treffer in `data_dir`.
    pub hits: usize,
    /// Unix-Zeitstempel (Sekunden).
    pub timestamp: u64,
}

/// Stabiler BLAKE3-Hash einer Quellenkennung (ohne Klartext).
pub fn source_hash(source: &str) -> String {
    blake3::hash(source.as_bytes()).to_hex().to_string()
}

/// Aktueller Unix-Zeitstempel in Sekunden über den `Clock`-Port.
pub fn unix_timestamp_s() -> u64 {
    SystemClock::new().now_unix_nanos() / 1_000_000_000
}

/// Durchsucht `data_dir` byteweise nach einer Quelle (Dateipfad) oder Bytefolge (WP4).
pub fn verify_erased(data_dir: &Path, target: &str) -> Result<VerifyReport, ContextraError> {
    let mut needles: BTreeSet<Vec<u8>> = BTreeSet::new();
    let path = Path::new(target);
    if path.is_file() {
        let bytes = std::fs::read(path)?;
        if let Ok(text) = std::str::from_utf8(&bytes) {
            for m in marks(&[text.to_string()]) {
                needles.insert(m.to_ascii_lowercase());
            }
        }
        if needles.is_empty() && bytes.len() >= MARK_MIN {
            let start = bytes.len().saturating_sub(MARK_MAX);
            if let Some(slice) = bytes.get(start..) {
                needles.insert(slice.to_ascii_lowercase());
            }
        } else if needles.is_empty() && !bytes.is_empty() {
            needles.insert(bytes.to_ascii_lowercase());
        }
    } else if !target.is_empty() {
        needles.insert(target.as_bytes().to_vec());
        needles.insert(target.as_bytes().to_ascii_lowercase());
    }

    let (files_scanned, bytes_scanned, hits) = if needles.is_empty() {
        scan(data_dir, &needles)?
    } else {
        scan_needles(data_dir, &needles)?
    };
    let timestamp = SystemClock::new().now_unix_nanos() / 1_000_000_000;
    let stage = if hits == 0 {
        EraseStage::Purged
    } else {
        EraseStage::Purging
    };
    Ok(VerifyReport {
        stage,
        files_scanned,
        bytes_scanned,
        hits,
        timestamp,
    })
}

pub(crate) async fn delete_source(
    col: &CollectionHandle,
    data_dir: &Path,
    source: &str,
    soft: bool,
) -> Result<EraseReport, ContextraError> {
    let doc_key = resolve(col, source)?;
    if soft {
        let chunks = col
            .get(
                &doc_key,
                &Principal::for_tenant(col.tenant()),
                contextra_engine::ScopeOpts {
                    exclude_tainted: false,
                },
            )
            .await?
            .chunks
            .len();
        col.delete(&doc_key, ExpectedVersion::Any).await?;
        return Ok(EraseReport {
            stage: EraseStage::Retired,
            chunks,
            files_scanned: 0,
            bytes_scanned: 0,
            occurrences: 0,
        });
    }
    let texts = col.erasable_texts(Some(&doc_key)).await?;
    let outcome = col
        .erase(EraseTarget::Document { doc_key }, AwaitLevel::Purged)
        .await?;
    verify(data_dir, outcome.stage, outcome.affected_slots, texts).await
}

pub(crate) async fn purge(
    collections: Vec<CollectionHandle>,
    data_dir: &Path,
) -> Result<EraseReport, ContextraError> {
    let mut stage = EraseStage::Purged;
    let mut chunks = 0usize;
    let mut texts = Vec::new();
    for col in collections {
        texts.extend(col.erasable_texts(None).await?);
        let outcome = col.purge_retired().await?;
        chunks = chunks.saturating_add(outcome.affected_slots);
        if outcome.stage == EraseStage::Purging {
            stage = EraseStage::Purging;
        }
    }
    verify(data_dir, stage, chunks, texts).await
}

/// Findet den Dokumentschlüssel zu einer Quelle, auch wenn sie schon weich gelöscht ist.
fn resolve(col: &CollectionHandle, source: &str) -> Result<DocKey, ContextraError> {
    let path = std::fs::canonicalize(source).or_else(|_| std::path::absolute(source))?;
    let path = path.to_str().unwrap_or(source).to_string();
    let known = col.sources(&Principal::for_tenant(col.tenant()))?;
    match known
        .into_iter()
        .find(|(_, s)| s.uri == source || s.uri == path)
    {
        Some((key, _)) => Ok(key),
        None => crate::ingest::doc_key(&path),
    }
}

async fn verify(
    data_dir: &Path,
    stage: EraseStage,
    chunks: usize,
    texts: Vec<String>,
) -> Result<EraseReport, ContextraError> {
    let data_dir = data_dir.to_path_buf();
    let (files_scanned, bytes_scanned, occurrences) =
        crate::ingest::blocking(move || scan(&data_dir, &marks(&texts))).await??;
    Ok(EraseReport {
        stage,
        chunks,
        files_scanned,
        bytes_scanned,
        occurrences,
    })
}

/// Marken: das Ende jedes Textes (der Anfang trägt oft gemeinsame Überschriften).
fn marks(texts: &[String]) -> BTreeSet<Vec<u8>> {
    texts
        .iter()
        .filter_map(|text| {
            let mut start = text.len().saturating_sub(MARK_MAX);
            while !text.is_char_boundary(start) {
                start += 1;
            }
            text.as_bytes().get(start..)
        })
        .filter(|mark| mark.len() >= MARK_MIN)
        .map(<[u8]>::to_vec)
        .collect()
}

/// Zählt die Vorkommen der Marken in allen Dateien unter `root`.
fn scan(root: &Path, marks: &BTreeSet<Vec<u8>>) -> Result<(usize, u64, usize), ContextraError> {
    let mut index: BTreeMap<&[u8], Vec<&[u8]>> = BTreeMap::new();
    for mark in marks {
        if let Some(head) = mark.get(..MARK_MIN) {
            index.entry(head).or_default().push(mark);
        }
    }
    let (mut files, mut total_bytes, mut found) = (0usize, 0u64, 0usize);
    let mut open: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = open.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                open.push(entry.path());
                continue;
            }
            let (hits, bytes) = scan_file(&entry.path(), &index)?;
            found = found.saturating_add(hits);
            total_bytes = total_bytes.saturating_add(bytes);
            files = files.saturating_add(1);
        }
    }
    Ok((files, total_bytes, found))
}

/// Zählt Vorkommen beliebiger Bytefolgen (auch kürzer als `MARK_MIN`, case-insensitiv).
fn scan_needles(
    root: &Path,
    needles: &BTreeSet<Vec<u8>>,
) -> Result<(usize, u64, usize), ContextraError> {
    let lower_needles: Vec<Vec<u8>> = needles.iter().map(|n| n.to_ascii_lowercase()).collect();
    let (mut files, mut total_bytes, mut found) = (0usize, 0u64, 0usize);
    let mut open: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = open.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                open.push(entry.path());
                continue;
            }
            let raw = std::fs::read(entry.path())?;
            total_bytes = total_bytes.saturating_add(raw.len() as u64);
            let lower = raw.to_ascii_lowercase();
            for needle in &lower_needles {
                if !needle.is_empty() && lower.len() >= needle.len() {
                    found = found.saturating_add(
                        lower.windows(needle.len()).filter(|w| *w == needle).count(),
                    );
                }
            }
            files = files.saturating_add(1);
        }
    }
    Ok((files, total_bytes, found))
}

/// Liest blockweise; die letzten `MARK_MAX - 1` Bytes wandern in den nächsten Block.
fn scan_file(
    path: &Path,
    index: &BTreeMap<&[u8], Vec<&[u8]>>,
) -> Result<(usize, u64), ContextraError> {
    let mut file = std::fs::File::open(path)?;
    let mut buffer = Vec::with_capacity(BLOCK + MARK_MAX);
    let mut found = 0usize;
    let mut total_bytes = 0u64;
    loop {
        let read = (&mut file).take(BLOCK as u64).read_to_end(&mut buffer)?;
        total_bytes = total_bytes.saturating_add(read as u64);
        let last = read == 0;
        // Vor dem Dateiende nur Positionen prüfen, an denen jede Marke ganz hineinpasst.
        let end = if last {
            buffer.len()
        } else {
            buffer.len().saturating_sub(MARK_MAX - 1)
        };
        for start in 0..end {
            let Some(rest) = buffer.get(start..) else {
                break;
            };
            if let Some(candidates) = rest.get(..MARK_MIN).and_then(|head| index.get(head)) {
                found =
                    found.saturating_add(candidates.iter().filter(|m| rest.starts_with(m)).count());
            }
        }
        if last {
            return Ok((found, total_bytes));
        }
        buffer.drain(..end);
    }
}
