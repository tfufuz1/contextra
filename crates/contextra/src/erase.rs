//! # Modul: erase
//!
//! **Zweck:** Quellen löschen und nachweisen (`D-158`, PS §6.4).
//!
//! Weich (`soft`) heißt Retire: unsichtbar, die Bytes bleiben bis [`Contextra::purge`]
//! (crate::Contextra::purge). Sonst wird bis `Purged` gewartet und der Datenordner nach
//! Marken aus den gelöschten Texten durchsucht. Externe Kopien, Auslagerungsdateien und die
//! interne Verwaltung von SSDs deckt das nicht ab.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Seek, SeekFrom};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use contextra_engine::{
    CollectionHandle, EraseStage, ErasureMarks, ExpectedVersion, Principal, MAX_ERASE_BATCH_DOCS,
};
use contextra_ports::clock::{Clock, SystemClock};
use contextra_types::{AwaitLevel, ContextraError, DocKey};

/// Längste Inhaltsmarke in Bytes für Dateiziele bei `verify_erased`.
const MARK_MAX: usize = 64;
/// Blockgröße für den speicherbegrenzten Plattenscan (1 MiB).
const SCAN_BLOCK_BYTES: usize = 1 << 20;
/// Dateiname des Verschlüsselungskopfes im Store-Datenverzeichnis (`contextra_crypto::keys_file::KEYS_FILE`).
const KEYS_HEADER_FILE: &str = "keys.hdr";

/// Grund, warum ein Plattenscan nach einer Löschung nicht aussagekräftig möglich war (`SPEC-HO A1a`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotCheckable {
    /// Es lagen keine prüfbaren Inhaltsmarken vor (z. B. nur leere Texte).
    TextTooShort,
    /// Das Datenverzeichnis ist verschlüsselt; ein Klartextscan im Chiffrat beweist nichts.
    Encrypted,
}

/// Ehrliches Ergebnis des Plattenscans nach einer Löschung (`SPEC-HO A1a`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskCheck {
    /// Der Plattenscan war nicht möglich (kein Beweis für Sauberkeit).
    NotPossible(NotCheckable),
    /// Der Plattenscan hat alle Marken gesucht und keine Reste gefunden.
    Clean { files: usize, marks: NonZeroUsize },
    /// Der Plattenscan hat noch Vorkommen gelöschter Marken gefunden.
    Residue { occurrences: NonZeroUsize },
}

/// Ergebnis einer Quelle in [`Contextra::erase_batch`](crate::Contextra::erase_batch).
#[derive(Debug)]
#[non_exhaustive]
pub struct SourceErasure {
    /// Quelle wie übergeben.
    pub source: String,
    /// Betroffene Abschnitte oder der Grund, warum diese Quelle nicht gelöscht wurde.
    pub outcome: Result<usize, ContextraError>,
}

/// Bericht von [`Contextra::erase_batch`](crate::Contextra::erase_batch).
#[derive(Debug)]
#[non_exhaustive]
pub struct BatchEraseReport {
    /// Gesamtnachweis über alle gelöschten Quellen.
    pub report: EraseReport,
    /// Je übergebener Quelle ein Eintrag in Eingabereihenfolge.
    pub sources: Vec<SourceErasure>,
}

/// Nachweis von [`Contextra::delete_source`](crate::Contextra::delete_source) und
/// [`Contextra::purge`](crate::Contextra::purge).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct EraseReport {
    /// `Retired`: nur ausgeblendet. `Purged`: physisch entfernt. `Purging`: noch Reste.
    pub stage: EraseStage,
    /// Betroffene Abschnitte, bei `Purged` samt früheren Fassungen.
    pub chunks: usize,
    /// Durchsuchte Dateien; `0` bei weichem Löschen oder nicht prüfbarem Scan.
    pub files_scanned: usize,
    /// Durchsuchte Bytes; `0` bei weichem Löschen oder nicht prüfbarem Scan.
    pub bytes_scanned: u64,
    /// Gefundene Marken. Gleicher Text in einer anderen Quelle zählt mit.
    pub occurrences: usize,
    /// Ergebnis des Plattenscans (`None` bei weichem Löschen ohne Scan).
    pub disk_check: Option<DiskCheck>,
}

/// Ergebnis von [`verify_erased`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VerifyReport {
    /// `Purged`, wenn `disk_check` sauber (`Clean`) ist, sonst `Purging`.
    pub stage: EraseStage,
    /// Anzahl geprüfter Dateien unter `data_dir`.
    pub files_scanned: usize,
    /// Anzahl geprüfter Bytes unter `data_dir`.
    pub bytes_scanned: u64,
    /// Gefundene Treffer in `data_dir`.
    pub hits: usize,
    /// Unix-Zeitstempel (Sekunden).
    pub timestamp: u64,
    /// Ehrliches Ergebnis des Plattenscans.
    pub disk_check: DiskCheck,
    /// Geprüfte Dateien mit mehr als einem Hardlink (`D-193`; außerhalb Unix leer).
    pub hardlinked_files: Vec<PathBuf>,
}

/// Stabiler BLAKE3-Hash einer Quellenkennung (ohne Klartext).
pub fn source_hash(source: &str) -> String {
    blake3::hash(source.as_bytes()).to_hex().to_string()
}

/// Aktueller Unix-Zeitstempel in Sekunden über den `Clock`-Port.
pub fn unix_timestamp_s() -> u64 {
    SystemClock::new().now_unix_nanos() / 1_000_000_000
}

fn is_encrypted_dir(data_dir: &Path) -> bool {
    data_dir.join(KEYS_HEADER_FILE).exists()
}

fn evaluate_disk_check(
    encrypted: bool,
    marks_count: usize,
    files_scanned: usize,
    occurrences: usize,
) -> DiskCheck {
    if encrypted {
        return DiskCheck::NotPossible(NotCheckable::Encrypted);
    }
    if let Some(occurrences) = NonZeroUsize::new(occurrences) {
        return DiskCheck::Residue { occurrences };
    }
    match NonZeroUsize::new(marks_count) {
        Some(marks) => DiskCheck::Clean {
            files: files_scanned,
            marks,
        },
        None => DiskCheck::NotPossible(NotCheckable::TextTooShort),
    }
}

/// Durchsucht `data_dir` byteweise nach einer Quelle (Dateipfad) oder Bytefolge (WP4).
///
/// # Fehler
/// `InvalidInput`, wenn `target` leer ist.
pub fn verify_erased(data_dir: &Path, target: &str) -> Result<VerifyReport, ContextraError> {
    if target.is_empty() {
        return Err(ContextraError::InvalidInput(
            "verify_erased: Ziel darf nicht leer sein".into(),
        ));
    }
    let timestamp = unix_timestamp_s();
    if is_encrypted_dir(data_dir) {
        return Ok(VerifyReport {
            stage: EraseStage::Purging,
            files_scanned: 0,
            bytes_scanned: 0,
            hits: 0,
            timestamp,
            disk_check: DiskCheck::NotPossible(NotCheckable::Encrypted),
            hardlinked_files: Vec::new(),
        });
    }
    let mut needles: BTreeSet<Vec<u8>> = BTreeSet::new();
    let path = Path::new(target);
    if path.is_file() {
        let bytes = read_tail_bytes(path, MARK_MAX)?;
        if !bytes.is_empty() {
            needles.insert(bytes.to_ascii_lowercase());
        }
    } else {
        needles.insert(target.as_bytes().to_vec());
        needles.insert(target.as_bytes().to_ascii_lowercase());
    }

    if needles.is_empty() {
        return Ok(VerifyReport {
            stage: EraseStage::Purging,
            files_scanned: 0,
            bytes_scanned: 0,
            hits: 0,
            timestamp,
            disk_check: DiskCheck::NotPossible(NotCheckable::TextTooShort),
            hardlinked_files: Vec::new(),
        });
    }

    let (files_scanned, bytes_scanned, hits, hardlinked_files) = scan_needles(data_dir, &needles)?;
    let disk_check = evaluate_disk_check(false, needles.len(), files_scanned, hits);
    let stage = if matches!(disk_check, DiskCheck::Clean { .. }) {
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
        disk_check,
        hardlinked_files,
    })
}

pub(crate) async fn delete_source(
    col: &CollectionHandle,
    data_dir: &Path,
    encrypted: bool,
    source: &str,
    soft: bool,
) -> Result<EraseReport, ContextraError> {
    let doc_key = resolve(col, source).await?;
    if soft {
        return Ok(retired_report(delete_logically(col, &doc_key).await?));
    }
    let (outcome, marks) = col.erase_with_marks(doc_key, AwaitLevel::Purged).await?;
    verify(
        data_dir,
        encrypted,
        outcome.stage,
        outcome.affected_slots,
        marks,
    )
    .await
}

pub(crate) async fn erase_batch(
    col: &CollectionHandle,
    data_dir: &Path,
    encrypted: bool,
    sources: Vec<String>,
    soft: bool,
) -> Result<BatchEraseReport, ContextraError> {
    if sources.len() > MAX_ERASE_BATCH_DOCS {
        return Err(ContextraError::InvalidInput(
            format!(
                "erase_batch: {} Quellen überschreiten {MAX_ERASE_BATCH_DOCS}",
                sources.len()
            )
            .into(),
        ));
    }
    let mut keys = Vec::with_capacity(sources.len());
    for source in &sources {
        keys.push(resolve(col, source).await?);
    }

    let (items, marks) = if soft {
        (Vec::new(), ErasureMarks::default())
    } else {
        col.erase_batch_with_marks(keys.clone(), AwaitLevel::Purged)
            .await?
    };
    let mut by_key: BTreeMap<DocKey, Result<usize, ContextraError>> = items
        .into_iter()
        .map(|item| (item.doc_key, item.outcome.map(|o| o.affected_slots)))
        .collect();

    let mut chunks = 0usize;
    let mut results = Vec::with_capacity(sources.len());
    for (source, key) in sources.into_iter().zip(keys) {
        // Eine mehrfach genannte Quelle meldet beim zweiten Mal `NotFound`.
        let outcome = if soft {
            delete_logically(col, &key).await
        } else {
            by_key
                .remove(&key)
                .unwrap_or_else(|| Err(ContextraError::NotFound(format!("{key:?}").into())))
        };
        if let Ok(n) = &outcome {
            chunks = chunks.saturating_add(*n);
        }
        results.push(SourceErasure { source, outcome });
    }

    let report = if soft {
        retired_report(chunks)
    } else {
        verify(data_dir, encrypted, EraseStage::Purged, chunks, marks).await?
    };
    Ok(BatchEraseReport {
        report,
        sources: results,
    })
}

/// Blendet ein Dokument aus (`Retired`) und liefert die Zahl seiner Abschnitte.
async fn delete_logically(col: &CollectionHandle, key: &DocKey) -> Result<usize, ContextraError> {
    let chunks = col
        .get(
            key,
            &Principal::for_tenant(col.tenant()),
            contextra_engine::ScopeOpts {
                exclude_tainted: false,
            },
        )
        .await?
        .chunks
        .len();
    col.delete(key, ExpectedVersion::Any).await?;
    Ok(chunks)
}

fn retired_report(chunks: usize) -> EraseReport {
    EraseReport {
        stage: EraseStage::Retired,
        chunks,
        files_scanned: 0,
        bytes_scanned: 0,
        occurrences: 0,
        disk_check: None,
    }
}

pub(crate) async fn purge(
    collections: Vec<CollectionHandle>,
    data_dir: &Path,
    encrypted: bool,
) -> Result<EraseReport, ContextraError> {
    let mut stage = EraseStage::Purged;
    let mut chunks = 0usize;
    let mut marks = ErasureMarks::default();
    for col in collections {
        let (outcome, col_marks) = col.purge_retired_with_marks().await?;
        marks.extend(col_marks);
        chunks = chunks.saturating_add(outcome.affected_slots);
        if outcome.stage == EraseStage::Purging {
            stage = EraseStage::Purging;
        }
    }
    verify(data_dir, encrypted, stage, chunks, marks).await
}

/// Findet den Dokumentschlüssel zu einer Quelle, auch wenn sie schon weich gelöscht ist.
async fn resolve(col: &CollectionHandle, source: &str) -> Result<DocKey, ContextraError> {
    let owned = source.to_string();
    let path = crate::ingest::blocking(move || {
        std::fs::canonicalize(&owned).or_else(|_| std::path::absolute(&owned))
    })
    .await??;
    let path = path.to_str().unwrap_or(source).to_string();
    let principal = Principal::for_tenant(col.tenant());
    let direct = crate::ingest::doc_key(&path)?;
    match col
        .get(&direct, &principal, contextra_engine::ScopeOpts::default())
        .await
    {
        Ok(_) => return Ok(direct),
        Err(ContextraError::NotFound(_)) => {}
        Err(e) => return Err(e),
    }
    let known = col.sources(&principal)?;
    match known
        .into_iter()
        .find(|(_, s)| s.uri == source || s.uri == path)
    {
        Some((key, _)) => Ok(key),
        None => Ok(direct),
    }
}

fn read_tail_bytes(path: &Path, max_bytes: usize) -> Result<Vec<u8>, ContextraError> {
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    let start = len.saturating_sub(max_bytes as u64);
    file.seek(SeekFrom::Start(start))?;
    let mut buf = Vec::with_capacity(max_bytes.min(usize::try_from(len).unwrap_or(max_bytes)));
    file.take(max_bytes as u64).read_to_end(&mut buf)?;
    Ok(buf)
}

async fn verify(
    data_dir: &Path,
    encrypted: bool,
    stage: EraseStage,
    chunks: usize,
    marks: ErasureMarks,
) -> Result<EraseReport, ContextraError> {
    if encrypted || is_encrypted_dir(data_dir) {
        return Ok(EraseReport {
            stage,
            chunks,
            files_scanned: 0,
            bytes_scanned: 0,
            occurrences: 0,
            disk_check: Some(DiskCheck::NotPossible(NotCheckable::Encrypted)),
        });
    }
    let marks_count = marks.len();
    if marks_count == 0 {
        return Ok(EraseReport {
            stage,
            chunks,
            files_scanned: 0,
            bytes_scanned: 0,
            occurrences: 0,
            disk_check: Some(DiskCheck::NotPossible(NotCheckable::TextTooShort)),
        });
    }
    let data_dir = data_dir.to_path_buf();
    let (files_scanned, bytes_scanned, occurrences) =
        crate::ingest::blocking(move || marks.scan_dir(&data_dir)).await??;
    let disk_check = evaluate_disk_check(false, marks_count, files_scanned, occurrences);
    Ok(EraseReport {
        stage,
        chunks,
        files_scanned,
        bytes_scanned,
        occurrences,
        disk_check: Some(disk_check),
    })
}

/// Zählt Vorkommen beliebiger Bytefolgen blockweise (1 MiB, auch kürzer als `MARK_MIN`,
/// case-insensitiv) ohne Voll-Datei-Allokation im RAM und erfasst Dateien mit > 1 Hardlink.
fn scan_needles(
    root: &Path,
    needles: &BTreeSet<Vec<u8>>,
) -> Result<(usize, u64, usize, Vec<PathBuf>), ContextraError> {
    let lower_needles: Vec<Vec<u8>> = needles
        .iter()
        .filter(|n| !n.is_empty())
        .map(|n| n.to_ascii_lowercase())
        .collect();
    let max_len = lower_needles.iter().map(Vec::len).max().unwrap_or(0);
    let (mut files, mut total_bytes, mut found) = (0usize, 0u64, 0usize);
    let mut hardlinked_files = Vec::new();
    let mut open: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = open.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                open.push(entry.path());
                continue;
            }
            let path = entry.path();
            if has_multiple_hardlinks(&path)? {
                hardlinked_files.push(path.clone());
            }
            let (hits, bytes) = scan_file_needles(&path, &lower_needles, max_len)?;
            found = found.saturating_add(hits);
            total_bytes = total_bytes.saturating_add(bytes);
            files = files.saturating_add(1);
        }
    }
    hardlinked_files.sort();
    Ok((files, total_bytes, found, hardlinked_files))
}

fn has_multiple_hardlinks(path: &Path) -> Result<bool, ContextraError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(std::fs::metadata(path)?.nlink() > 1)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(false)
    }
}

fn scan_file_needles(
    path: &Path,
    lower_needles: &[Vec<u8>],
    max_len: usize,
) -> Result<(usize, u64), ContextraError> {
    let mut file = std::fs::File::open(path)?;
    if max_len == 0 {
        return Ok((0, file.metadata()?.len()));
    }
    let overlap = max_len.saturating_sub(1);
    let mut buffer = Vec::with_capacity(SCAN_BLOCK_BYTES.saturating_add(overlap));
    let mut found = 0usize;
    let mut total_bytes = 0u64;
    loop {
        let prev_len = buffer.len();
        let read = (&mut file)
            .take(SCAN_BLOCK_BYTES as u64)
            .read_to_end(&mut buffer)?;
        total_bytes = total_bytes.saturating_add(read as u64);
        if let Some(new_bytes) = buffer.get_mut(prev_len..) {
            new_bytes.make_ascii_lowercase();
        }
        let last = read == 0;
        let end = if last {
            buffer.len()
        } else {
            buffer.len().saturating_sub(overlap)
        };
        for start in 0..end {
            let Some(rest) = buffer.get(start..) else {
                break;
            };
            for needle in lower_needles {
                if rest.starts_with(needle) {
                    found = found.saturating_add(1);
                }
            }
        }
        if last {
            return Ok((found, total_bytes));
        }
        buffer.drain(..end);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn scan_needles_finds_needle_across_block_boundary() {
        let dir = tempfile::tempdir().unwrap();
        let needle = b"boundary-canary-marke";
        // Platziere die Marke genau über die 1-MiB-Grenze hinweg.
        let mut content = vec![b'x'; (1 << 20) - 5];
        content.extend_from_slice(needle);
        content.extend_from_slice(&[b'y'; 1024]);
        std::fs::write(dir.path().join("big.bin"), &content).unwrap();

        let mut needles = BTreeSet::new();
        needles.insert(needle.to_vec());
        let (files, bytes, hits, hardlinked) = scan_needles(dir.path(), &needles).unwrap();
        assert_eq!(files, 1);
        assert_eq!(bytes, content.len() as u64);
        assert_eq!(hits, 1);
        assert!(hardlinked.is_empty());
    }
}
