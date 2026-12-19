//! Zentrale Konstanten aus `SPEC Anhang A` und `INV-ENOSPC-1` (`B-100`, `R-14`: jede Konstante genau einmal).

const MIB: u64 = 1024 * 1024;

/// Maximale Record-Größe im Profil `Micro` (`SPEC Anhang A`).
pub const MAX_RECORD_BYTES_MICRO: usize = 256 * 1024;
/// Maximale Record-Größe im Profil `Edge`.
pub const MAX_RECORD_BYTES_EDGE: usize = 1024 * 1024;
/// Maximale Record-Größe im Profil `Base`.
pub const MAX_RECORD_BYTES_BASE: usize = 4 * 1024 * 1024;

/// Maximale Dateigröße im Profil `Micro`.
pub const MAX_FILE_BYTES_MICRO: u64 = 4 * MIB;
/// Maximale Dateigröße im Profil `Edge`.
pub const MAX_FILE_BYTES_EDGE: u64 = 16 * MIB;
/// Maximale Dateigröße im Profil `Base`.
pub const MAX_FILE_BYTES_BASE: u64 = 64 * MIB;

/// Log-Segmentgröße im Profil `Micro`.
pub const LOG_SEGMENT_BYTES_MICRO: u64 = 2 * MIB;
/// Log-Segmentgröße im Profil `Edge`.
pub const LOG_SEGMENT_BYTES_EDGE: u64 = 8 * MIB;
/// Log-Segmentgröße im Profil `Base`.
pub const LOG_SEGMENT_BYTES_BASE: u64 = 32 * MIB;

/// Lösch-Reserve im Profil `Micro` (`INV-ENOSPC-1`, SPEC-Vorgabe 20 MiB).
pub const ERASE_RESERVE_MIN_MICRO: u64 = 20 * MIB;
/// Lösch-Reserve im Profil `Edge` (72 MiB).
pub const ERASE_RESERVE_MIN_EDGE: u64 = 72 * MIB;
/// Lösch-Reserve im Profil `Base` (264 MiB).
pub const ERASE_RESERVE_MIN_BASE: u64 = 264 * MIB;

/// Obergrenze für per `mlock` gesperrten Tresorspeicher in Bytes.
pub const MAX_LOCKED_VAULT_BYTES: usize = 524_288;
/// Ab dieser Kandidatenzahl wird SQ8 exakt gescannt statt über den Index.
pub const EXACT_SQ8_SCAN_THRESHOLD: usize = 5_000;
/// Anteil der Queue-Kapazität, der P0-Beobachtungen vorbehalten ist.
pub const P0_QUEUE_RATIO: f64 = 0.5;
/// Höchstzahl AEAD-Nachrichten je Teilschlüssel.
pub const AEAD_MAX_MESSAGES_PER_SUBKEY: u64 = 1 << 30;
/// Argon2-Speicher (KiB) im Profil `Micro`.
pub const ARGON2_MEM_KIB_MICRO: u32 = 19_456;
/// Argon2-Speicher (KiB) im Profil `Edge`.
pub const ARGON2_MEM_KIB_EDGE: u32 = 65_536;
/// Untergrenze für `ef` bei der Recall-Suche.
pub const RECALL_EF_FLOOR: usize = 128;

/// Kooperative Abbruchprüfung alle `DEADLINE_CHECK_STRIDE` Schritte in Suchschleifen (`D-204`).
pub const DEADLINE_CHECK_STRIDE: usize = 64;

/// RAM-Grenze (MiB) des Profils `DeploymentProfile::Micro`.
pub const MICRO_MAX_RAM_MB: u32 = 128;
/// `DeploymentProfile::Micro` lehnt Copy-on-Write-Dateisysteme ab.
pub const MICRO_REJECT_COW_FS: bool = true;

/// Obergrenze `C_max` je zwei Checkpoints in MiB (`B-8`): 1/3/4.
const C_MAX_MICRO: u64 = MIB;
const C_MAX_EDGE: u64 = 3 * MIB;
const C_MAX_BASE: u64 = 4 * MIB;

/// `ceil(1,33 · ceil(1,15 · (2·F + L + 2·C)))` in ganzzahliger Rechnung.
const fn erase_reserve_soll(file: u64, seg: u64, c_max: u64) -> u64 {
    let b_min = (115 * (2 * file + seg + 2 * c_max)).div_ceil(100);
    (133 * b_min).div_ceil(100)
}

// INV-ENOSPC-1: die SPEC-Reserve deckt die Formel je Profil.
const _: () = assert!(
    ERASE_RESERVE_MIN_MICRO
        >= erase_reserve_soll(MAX_FILE_BYTES_MICRO, LOG_SEGMENT_BYTES_MICRO, C_MAX_MICRO)
);
const _: () = assert!(
    ERASE_RESERVE_MIN_EDGE
        >= erase_reserve_soll(MAX_FILE_BYTES_EDGE, LOG_SEGMENT_BYTES_EDGE, C_MAX_EDGE)
);
const _: () = assert!(
    ERASE_RESERVE_MIN_BASE
        >= erase_reserve_soll(MAX_FILE_BYTES_BASE, LOG_SEGMENT_BYTES_BASE, C_MAX_BASE)
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erase_reserve_entspricht_spec() {
        assert_eq!(ERASE_RESERVE_MIN_MICRO, 20 * MIB);
        assert_eq!(ERASE_RESERVE_MIN_EDGE, 72 * MIB);
        assert_eq!(ERASE_RESERVE_MIN_BASE, 264 * MIB);
    }

    #[test]
    fn formel_ist_knapp_unter_der_reserve() {
        // Die SPEC-Werte sind aufgerundet, nicht großzügig: Faktor 1,1 reicht nicht mehr.
        let soll = erase_reserve_soll(MAX_FILE_BYTES_EDGE, LOG_SEGMENT_BYTES_EDGE, C_MAX_EDGE);
        assert!(soll <= ERASE_RESERVE_MIN_EDGE && soll * 100 > ERASE_RESERVE_MIN_EDGE * 95);
    }

    #[test]
    fn p0_anteil_und_vault() {
        assert_eq!(MAX_LOCKED_VAULT_BYTES, 524_288);
        assert!((P0_QUEUE_RATIO - 0.5).abs() < f64::EPSILON);
    }
}
