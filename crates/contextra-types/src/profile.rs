//! Einsatzprofil für das Verhalten an Speicher-, I/O- und Sicherheitsgrenzen (`B-101`, `D-192`).

/// Betriebsprofil einer Contextra-Instanz (`D-192`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeploymentProfile {
    /// Unverändertes Standardverhalten (Desktop/Server).
    #[default]
    Standard,
    /// Ressourcenschonendes Profil für Edge-/Robotik-Ziele (z. B. 32 MiB/s I/O-Grenze, Warnung bei Same-Device-Credentials).
    Edge,
    /// Strenges Profil (z. B. Same-Device-Credentials und Hardlink-Klone verboten).
    Regulated,
    /// Kleinstprofil (128 MiB RAM, Copy-on-Write-Dateisysteme abgelehnt; `MICRO_MAX_RAM_MB`, `MICRO_REJECT_COW_FS`).
    Micro,
}

/// Kalendarische Aufbewahrungsklasse (`SPEC §9.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum RetentionClass {
    /// Personenbezogene Standarddaten mit Höchstfrist.
    StandardPii {
        /// Höchstdauer in Tagen (SPEC: 30).
        max_ttl_days: u32,
    },
    /// Gesetzlich aufzubewahrendes Protokoll mit Mindestfrist.
    StatutoryLog {
        /// Mindestfrist in Tagen (SPEC: 180 / 365 / 1825).
        min_retention_days: u32,
    },
    /// Rechtliche Sperre (`Restricted` + `Hold-DEK`).
    LegalHold {
        /// Kennung des Sperrgrunds.
        reason_id: u64,
    },
}
