//! Modul
//!
//! # Zweck & Architektur
//! Komponente von `contextra-ingest` (Ring 2).
//! Stellt Parser-, Extraktions- oder Hilfsfunktionen fuer die strukturierte Dokumentverarbeitung bereit.
//!
//! # Invarianten
//! - Zero-Panic: Alle Operationen sind defensiv aufgebaut.
//! - Fail-Closed: Fehlerhafte oder unvollstaendige Daten fuehren zu typisierten Fehlern.
//! - Kein externer I/O ueber Netzwerk oder unkontrollierte Dateisystempfade.

// FILE-CONTEXT
// ZWECK: Sicheres Entpacken und Lesen von ZIP-Archiven mit Zip-Bomb-Schutz (P00B/P04).
// INVARIANTEN: Zero-Panic, ResourceBudget-Prüfung, keine Unsafe-Islands.
// STAND: TS:2026-11-08T00:00:00Z

use crate::error::{IngestError, LimitKind};
use crate::extractor::ResourceBudget;
use std::io::Cursor;
use zip::ZipArchive;

/// Kleinere Einträge dürfen stärker komprimiert sein: Gleichförmiges XML erreicht das
/// auch in echten Dokumenten, und ihr Schaden bleibt begrenzt.
const RATIO_FLOOR_BYTES: u64 = 6 << 20;

/// Safe Zip archive reader enforcing resource limits (z. B. für OPC / DOCX / PPTX).
#[derive(Debug)]
pub struct SafeArchive<'a> {
    archive: ZipArchive<Cursor<&'a [u8]>>,
}

impl<'a> SafeArchive<'a> {
    /// Opens a ZIP archive from raw input bytes and checks entry count limits.
    pub fn new(bytes: &'a [u8], budget: &ResourceBudget) -> Result<Self, IngestError> {
        let cursor = Cursor::new(bytes);
        let archive = ZipArchive::new(cursor).map_err(|e| IngestError::Corrupt {
            format: None,
            detail: format!("Ungültiges ZIP-Archiv: {e}"),
        })?;

        let entry_count = u64::try_from(archive.len()).unwrap_or(u64::MAX);
        let max_entries = u64::from(budget.limits.max_archive_entries);
        if entry_count > max_entries {
            return Err(IngestError::LimitExceeded {
                kind: LimitKind::ArchiveEntries,
                limit: max_entries,
                observed: entry_count,
            });
        }

        Ok(Self { archive })
    }

    /// Reads raw bytes for a file entry matching `name` (case-insensitive / path normalized).
    pub fn read_entry(
        &mut self,
        name: &str,
        budget: &ResourceBudget,
    ) -> Result<Vec<u8>, IngestError> {
        // Prevent path traversal
        if name.contains("..") {
            return Err(IngestError::Corrupt {
                format: None,
                detail: format!("Gefährlicher Dateipfad im Archiv: {name}"),
            });
        }

        let normalized_target = name.replace('\\', "/");
        let mut target_index = None;

        for idx in 0..self.archive.len() {
            if let Ok(Ok(entry_name)) = self
                .archive
                .by_index(idx)
                .map(|f| f.name().map(|n| n.replace('\\', "/")))
            {
                if entry_name.eq_ignore_ascii_case(&normalized_target)
                    || entry_name
                        .trim_start_matches('/')
                        .eq_ignore_ascii_case(&normalized_target)
                {
                    target_index = Some(idx);
                    break;
                }
            }
        }

        let index = target_index.ok_or_else(|| IngestError::Corrupt {
            format: None,
            detail: format!("Archiv-Eintrag nicht gefunden: {name}"),
        })?;

        let mut file = self
            .archive
            .by_index(index)
            .map_err(|e| IngestError::Corrupt {
                format: None,
                detail: format!("Fehler beim Lesen des Archiv-Eintrags: {e}"),
            })?;

        let uncompressed_size = file.size();
        budget.charge_decompressed(uncompressed_size)?;
        let ratio = uncompressed_size / file.compressed_size().max(1);
        let max_ratio = u64::from(budget.limits.max_compression_ratio);
        if uncompressed_size > RATIO_FLOOR_BYTES && ratio > max_ratio {
            return Err(IngestError::LimitExceeded {
                kind: LimitKind::CompressionRatio,
                limit: max_ratio,
                observed: ratio,
            });
        }

        // DoS-Schutz: Niemals unvalidierte Größen direkt vorab allozieren
        // Max initial capacity auf 64 KiB deckeln, Rest wächst dynamisch mit Leseoperationen
        let initial_cap = (usize::try_from(uncompressed_size).unwrap_or(0)).min(64 * 1024);
        let mut content = Vec::with_capacity(initial_cap);
        let mut chunk = [0u8; 8192];
        loop {
            let n = std::io::Read::read(&mut file, &mut chunk)
                .map_err(|e| read_error(&e, uncompressed_size))?;
            if n == 0 {
                break;
            }
            content.extend_from_slice(chunk.get(..n).ok_or_else(|| IngestError::Corrupt {
                format: None,
                detail: "Puffergrenzenfehler beim Lesen".into(),
            })?);
        }

        Ok(content)
    }

    /// Checks if an entry exists in the archive.
    pub fn has_entry(&mut self, name: &str) -> bool {
        let normalized_target = name.replace('\\', "/");
        for idx in 0..self.archive.len() {
            if let Ok(Ok(entry_name)) = self
                .archive
                .by_index(idx)
                .map(|f| f.name().map(|n| n.replace('\\', "/")))
            {
                if entry_name.eq_ignore_ascii_case(&normalized_target)
                    || entry_name
                        .trim_start_matches('/')
                        .eq_ignore_ascii_case(&normalized_target)
                {
                    return true;
                }
            }
        }
        false
    }
}

/// `zip` bricht ab, sobald ein Eintrag mehr liefert, als sein Kopf angibt. Das ist eine
/// gefälschte Größe und damit eine Grenzüberschreitung. Die Meldung ist das einzige
/// Unterscheidungsmerkmal; `docx_gelogene_groesse_wird_beim_lesen_begrenzt` wacht darüber.
fn read_error(error: &std::io::Error, declared: u64) -> IngestError {
    if error.to_string().contains("larger than its declared") {
        IngestError::LimitExceeded {
            kind: LimitKind::DecompressedBytes,
            limit: declared,
            observed: declared.saturating_add(1),
        }
    } else {
        IngestError::Corrupt {
            format: None,
            detail: format!("Fehler beim Dekomprimieren: {error}"),
        }
    }
}
