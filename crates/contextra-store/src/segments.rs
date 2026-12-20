//! Gemeinsame Segment-Konstanten (`D-98`, `D-99`) und der einfache CRC-Rahmen der
//! `VisTable`-Snapshots. Vektor-, Text- und Sichtbarkeitssegmente liegen im Container
//! [`crate::csg2`] (`WPS-02`, `store_format` 8); das Altformat `CVSG`/`CTSG` ist entfernt.

use contextra_types::{ContextraError, Result};

/// Maximale Dateigröße für G3-Neuschreiben (`D-98`, Default 64 MiB).
pub const DEFAULT_MAX_REWRITE_FILE_BYTES: u64 = 64 * 1024 * 1024;
/// Standardgröße der Neuschreib-Reserve `RESERVE` für `Standard`/`Regulated`
/// (`INV-ENOSPC-1`: [`contextra_types::ERASE_RESERVE_MIN_BASE`], 264 MiB; die frühere Formel
/// `2 × max_rewrite_file_bytes` = 128 MiB unterschritt die SPEC-Untergrenze).
///
/// Die Datei `RESERVE` legt `LsmConfig::erase_reserve_bytes` an (Default `0` = aus); der Wert
/// dient zugleich als Platzschwelle für die Rückkehr aus `ReadOnlyDegraded`.
pub const DEFAULT_ERASE_RESERVE_BYTES: u64 = contextra_types::ERASE_RESERVE_MIN_BASE;

/// Mindest-Reserve je Profil (`INV-ENOSPC-1`, `D-192`): `Micro` 20, `Edge` 72, sonst 264 MiB.
#[must_use]
pub const fn erase_reserve_min_bytes(profile: contextra_types::DeploymentProfile) -> u64 {
    match profile {
        contextra_types::DeploymentProfile::Micro => contextra_types::ERASE_RESERVE_MIN_MICRO,
        contextra_types::DeploymentProfile::Edge => contextra_types::ERASE_RESERVE_MIN_EDGE,
        contextra_types::DeploymentProfile::Standard
        | contextra_types::DeploymentProfile::Regulated => contextra_types::ERASE_RESERVE_MIN_BASE,
    }
}

/// Standard-Bündelungsfenster für `erase`-Dateineuschreiben (`D-99`).
pub const DEFAULT_ERASE_REWRITE_WINDOW_SECS: u64 = 5;

/// Wählt unter `flush_mutex` einen eindeutigen Segment-Dateinamen, der weder im aktuellen
/// Manifest steht, noch im Datenverzeichnis existiert, noch in `pending-delete.list` vorkommt.
pub(crate) async fn choose_unique_segment_name(
    io: &crate::io_seam::StoreIo,
    data_dir: &std::path::Path,
    counter: &std::sync::atomic::AtomicU64,
    manifest_names: &std::collections::BTreeSet<String>,
    pending_names: &std::collections::BTreeSet<String>,
    mut format_candidate: impl FnMut(u32) -> String,
) -> Result<String> {
    for _ in 0..1_000_000 {
        let raw = counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let n = u32::try_from(raw % 1_000_000).unwrap_or(0);
        let candidate = format_candidate(n);
        if manifest_names.contains(&candidate) || pending_names.contains(&candidate) {
            continue;
        }
        if !io.exists(&data_dir.join(&candidate)).await? {
            return Ok(candidate);
        }
    }
    Err(ContextraError::Storage(
        "kein freier Segment-Dateiname im 1M-Namensraum gefunden".into(),
    ))
}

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

#[cfg(test)]
mod reserve_tests {
    use super::*;
    use contextra_types::DeploymentProfile as P;

    const MIB: u64 = 1024 * 1024;

    #[test]
    fn reserve_je_profil_entspricht_inv_enospc_1() {
        assert_eq!(erase_reserve_min_bytes(P::Micro), 20 * MIB);
        assert_eq!(erase_reserve_min_bytes(P::Edge), 72 * MIB);
        assert_eq!(erase_reserve_min_bytes(P::Standard), 264 * MIB);
        assert_eq!(erase_reserve_min_bytes(P::Regulated), 264 * MIB);
        assert_eq!(
            DEFAULT_ERASE_RESERVE_BYTES,
            erase_reserve_min_bytes(P::Standard)
        );
    }

    #[test]
    fn standard_reserve_deckt_zwei_neuschreib_dateien() {
        const { assert!(DEFAULT_ERASE_RESERVE_BYTES >= 2 * DEFAULT_MAX_REWRITE_FILE_BYTES) };
    }
}
