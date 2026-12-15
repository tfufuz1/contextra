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
}
