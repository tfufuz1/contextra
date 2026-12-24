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
