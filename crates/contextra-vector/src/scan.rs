//! Scanner-Nachweis für physisch entfernte Vektoren (`D-102`, `VEC-WP-32`).
//!
//! Prüft Dateien, Byte-Puffer und aktive [`VectorWriter`] auf verbleibende Marker-Vektoren
//! inklusive Positivkontrolle.

use std::path::Path;

use crate::error::{Result, VectorError};
use crate::index::VectorWriter;
use crate::types::ChunkSlot;

/// Messart eines [`VectorScanner`]-Laufs (`D-102`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanMeasurement {
    /// Vollständiger Scan aller Bytes bzw. Slots.
    Complete,
    /// Stichproben-Scan.
    Sample,
    /// Deklariert, ohne vollständige Byteprüfung.
    Declared,
    /// Nicht gemessen.
    NotMeasured,
}

/// Ergebnis eines [`VectorScanner`]-Laufs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanReport {
    /// Verwendete Messart.
    pub measurement: ScanMeasurement,
    /// Anzahl geprüfter Bytes.
    pub bytes_scanned: usize,
    /// Anzahl gefundener Marker-Treffer.
    pub hits: usize,
}

/// Scanner zum Nachweis, dass nach `compact_into`/`erase` keine Marker-Bytes verbleiben.
pub struct VectorScanner;

impl VectorScanner {
    /// Durchsucht `bytes` vollständig nach Little-Endian-`f32`-Mustern der `markers`.
    pub fn scan_bytes(bytes: &[u8], markers: &[&[f32]]) -> ScanReport {
        let mut hits = 0usize;
        for &marker in markers {
            if marker.is_empty() {
                continue;
            }
            let pattern_len = marker.len().saturating_mul(4);
            if pattern_len == 0 || bytes.len() < pattern_len {
                continue;
            }
            let mut pattern = Vec::with_capacity(pattern_len);
            for &v in marker {
                pattern.extend_from_slice(&v.to_le_bytes());
            }
            hits = hits.saturating_add(
                bytes
                    .windows(pattern.len())
                    .filter(|w| *w == pattern.as_slice())
                    .count(),
            );
        }
        ScanReport {
            measurement: ScanMeasurement::Complete,
            bytes_scanned: bytes.len(),
            hits,
        }
    }

    /// Mappt `path` schreibgeschützt und durchsucht die Datei vollständig.
    pub fn scan_file(path: &Path, markers: &[&[f32]]) -> Result<ScanReport> {
        let file = std::fs::File::open(path)
            .map_err(|e| VectorError::Io(format!("VectorScanner open failed: {e}")))?;
        let mapped = crate::persistence::mmap::map_file(&file)
            .map_err(|e| VectorError::Io(format!("VectorScanner map failed: {e}")))?;
        Ok(Self::scan_bytes(&mapped, markers))
    }

    /// Durchsucht alle gespeicherten Rohvektoren eines [`VectorWriter`] vollständig.
    pub fn scan_writer(writer: &VectorWriter, markers: &[&[f32]]) -> ScanReport {
        let mut bytes_scanned = 0usize;
        let mut hits = 0usize;
        for slot in writer.slots() {
            if let Some(vec_data) = writer.raw_vector(ChunkSlot(slot)) {
                bytes_scanned = bytes_scanned.saturating_add(vec_data.len().saturating_mul(4));
                for &marker in markers {
                    if !marker.is_empty() && vec_data == marker {
                        hits = hits.saturating_add(1);
                    }
                }
            }
        }
        ScanReport {
            measurement: ScanMeasurement::Complete,
            bytes_scanned,
            hits,
        }
    }
}
