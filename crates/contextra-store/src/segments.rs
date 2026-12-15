//! Gemeinsame Segment-Konstanten (`D-98`, `D-99`) und der einfache CRC-Rahmen der
//! `VisTable`-Snapshots. Vektor-, Text- und Sichtbarkeitssegmente liegen im Container
//! [`crate::csg2`] (`WPS-02`, `store_format` 8); das Altformat `CVSG`/`CTSG` ist entfernt.

use contextra_types::{ContextraError, Result};

/// Maximale Dateigröße für G3-Neuschreiben (`D-98`, Default 64 MiB).
pub const DEFAULT_MAX_REWRITE_FILE_BYTES: u64 = 64 * 1024 * 1024;
/// Standardgröße der Neuschreib-Reserve `RESERVE` (`2 × max_rewrite_file_bytes`, `D-98`).
///
/// Die Datei `RESERVE` legt `LsmConfig::erase_reserve_bytes` an (Default `0` = aus); der Wert
/// dient zugleich als Platzschwelle für die Rückkehr aus `ReadOnlyDegraded`.
pub const DEFAULT_ERASE_RESERVE_BYTES: u64 = 2 * DEFAULT_MAX_REWRITE_FILE_BYTES;
/// Standard-Bündelungsfenster für `erase`-Dateineuschreiben (`D-99`).
pub const DEFAULT_ERASE_REWRITE_WINDOW_SECS: u64 = 5;

const SEGMENT_VERSION: u8 = 1;

pub(crate) fn finish_segment_frame(magic: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let crc = crc32fast::hash(body);
    let mut out = Vec::with_capacity(9 + body.len());
    out.extend_from_slice(magic);
    out.push(SEGMENT_VERSION);
    out.extend_from_slice(body);
    out.extend_from_slice(&crc.to_le_bytes());
    out
}

pub(crate) fn verify_segment_frame<'a>(
    data: &'a [u8],
    expected_magic: &[u8; 4],
    what: &str,
) -> Result<&'a [u8]> {
    if data.len() < 9 || data.get(..4) != Some(expected_magic.as_slice()) {
        return Err(ContextraError::Serialization(
            format!("invalid {what} magic/header").into(),
        ));
    }
    if data.get(4).copied() != Some(SEGMENT_VERSION) {
        return Err(ContextraError::UnsupportedStoreVersion {
            found: format!("{what} version {:?}", data.get(4)).into_boxed_str(),
        });
    }
    let body_end = data.len() - 4;
    let body = data.get(5..body_end).unwrap_or(&[]);
    let expected_crc = u32::from_le_bytes(
        data.get(body_end..)
            .and_then(|s| s.first_chunk().copied())
            .ok_or_else(|| ContextraError::Serialization(format!("{what} crc missing").into()))?,
    );
    if crc32fast::hash(body) != expected_crc {
        return Err(ContextraError::checksum_mismatch(what, 0));
    }
    Ok(body)
}
