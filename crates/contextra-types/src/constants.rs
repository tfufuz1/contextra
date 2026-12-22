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

/// Ausrichtung aller versiegelten Dateien, Blöcke und Log-Gruppen (`[F]`, `SPEC Anhang A`, `B-103`).
pub const IO_ALIGN: usize = 4_096;
/// Größter direkt im Schlüsselindex gespeicherter Wert ohne Personenbezug (`[P]`, `SPEC Anhang A`, `B-103`).
pub const INLINE_VALUE_MAX: usize = 128;
/// Maximales Group-Commit-Fenster für Spuren P1–P3 in Mikrosekunden (`[P]`, `SPEC Anhang A`, `D-209`, `B-103`).
pub const GROUP_WINDOW_US_MAX: u64 = 250;
/// Maximale Anzahl Einträge je Group-Commit (`[P]`, `SPEC Anhang A`, `B-103`).
pub const GROUP_MAX_ITEMS: usize = 16;
/// Höchstlebensdauer eines Lese-Snapshots in Sekunden (`[P]`, `SPEC Anhang A`, `B-103`).
pub const SNAPSHOT_LEASE_SECS: u64 = 30;
/// Anteil toter Bytes in Basispunkten (50,00 %), ab dem umgelagert wird (`[P]`, `SPEC Anhang A`, `D-209`, `B-103`).
pub const RELOCATE_DEAD_RATIO_BPS: u16 = 5_000;
/// Umlagerungsschwelle in Basispunkten (25,00 %) bei Platzdruck (`[P]`, `SPEC Anhang A`, `DR1-13`).
pub const RELOCATE_PRESSURE_DEAD_RATIO_BPS: u16 = 2_500;
/// Platzdruck gilt unter diesem Anteil freien Speichers in Prozent (`[P]`, `SPEC Anhang A`, `DR1-13`).
pub const SPACE_PRESSURE_FREE_PCT: u8 = 15;
/// Grabstein-Anteil in Basispunkten (20,00 %), ab dem vorzeitig verdichtet wird (`[P]`, `SPEC Anhang A`, `DR1-13`).
pub const TOMBSTONE_COMPACT_DENSITY_BPS: u16 = 2_000;
/// Abstand der Vollprüfungen im Profil `Micro` in Tagen (`[P]`, `SPEC Anhang A`, `INV-SCRUB-1`, `DR1-16`).
pub const SCRUB_INTERVAL_DAYS_MICRO: u32 = 30;
/// Abstand der Vollprüfungen im Profil `Edge` in Tagen.
pub const SCRUB_INTERVAL_DAYS_EDGE: u32 = 14;
/// Abstand der Vollprüfungen im Profil `Base` in Tagen.
pub const SCRUB_INTERVAL_DAYS_BASE: u32 = 14;
/// Abstand der Vollprüfungen im Profil `Regulated` in Tagen.
pub const SCRUB_INTERVAL_DAYS_REGULATED: u32 = 7;
/// Leserate der Vollprüfung im Profil `Micro` in MiB/s (`[P]`, `SPEC Anhang A`, `B-504`, `DR1-12`).
pub const SCRUB_RATE_MIB_S_MICRO: u32 = 2;
/// Leserate der Vollprüfung im Profil `Edge` in MiB/s.
pub const SCRUB_RATE_MIB_S_EDGE: u32 = 8;
/// Leserate der Vollprüfung im Profil `Base` in MiB/s.
pub const SCRUB_RATE_MIB_S_BASE: u32 = 32;
/// Leserate der Vollprüfung im Profil `Regulated` in MiB/s.
pub const SCRUB_RATE_MIB_S_REGULATED: u32 = 16;
/// Frist bis zur physischen Entfernung im Profil `Regulated` in Stunden (`[P]`, `SPEC Anhang A`, `B-103`).
pub const PURGE_DEADLINE_HOURS_REGULATED: u32 = 24;
/// Frist bis zur physischen Entfernung in den übrigen Profilen in Stunden (`[P]`, `SPEC Anhang A`, `B-103`).
pub const PURGE_DEADLINE_HOURS_BASE: u32 = 168;
/// Offline-Frist für Höchstfristen (`StandardPii`) im Profil `Regulated` in Tagen (`[F]`, `SPEC Anhang A`, `B-103`).
pub const OFFLINE_PII_GRACE_DAYS_REGULATED: u8 = 0;
/// Offline-Frist für Höchstfristen (`StandardPii`) in den übrigen Profilen in Tagen (`[F]`, `SPEC Anhang A`, `B-103`).
pub const OFFLINE_PII_GRACE_DAYS_BASE: u8 = 7;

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

// Platzdruck muss früher umlagern als der Normalbetrieb, sonst wäre die Schwelle wirkungslos.
const _: () = assert!(RELOCATE_PRESSURE_DEAD_RATIO_BPS < RELOCATE_DEAD_RATIO_BPS);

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
