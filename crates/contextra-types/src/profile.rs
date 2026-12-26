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

use crate::error::ContextraError;

/// Persistierbare, ausdrücklich abgebildete Profilkennung (`SPEC §5.9`, `D-209`, `B-103`).
///
/// Darf niemals über `as u32` aus [`DeploymentProfile`] erzeugt werden.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[repr(transparent)]
#[serde(try_from = "u32")]
pub struct ProfileId(u32);

impl ProfileId {
    /// Kennung für [`DeploymentProfile::Micro`].
    pub const MICRO: Self = Self(1);
    /// Kennung für [`DeploymentProfile::Edge`].
    pub const EDGE: Self = Self(2);
    /// Kennung für [`DeploymentProfile::Standard`].
    pub const STANDARD: Self = Self(3);
    /// Kennung für [`DeploymentProfile::Regulated`].
    pub const REGULATED: Self = Self(4);
}

impl From<DeploymentProfile> for ProfileId {
    fn from(profile: DeploymentProfile) -> Self {
        match profile {
            DeploymentProfile::Micro => Self::MICRO,
            DeploymentProfile::Edge => Self::EDGE,
            DeploymentProfile::Standard => Self::STANDARD,
            DeploymentProfile::Regulated => Self::REGULATED,
        }
    }
}

impl From<ProfileId> for DeploymentProfile {
    fn from(id: ProfileId) -> Self {
        match id.0 {
            1 => Self::Micro,
            2 => Self::Edge,
            3 => Self::Standard,
            _ => Self::Regulated,
        }
    }
}

impl From<ProfileId> for u32 {
    fn from(id: ProfileId) -> Self {
        id.0
    }
}

impl TryFrom<u32> for ProfileId {
    type Error = ContextraError;

    fn try_from(raw: u32) -> Result<Self, Self::Error> {
        match raw {
            1 => Ok(Self::MICRO),
            2 => Ok(Self::EDGE),
            3 => Ok(Self::STANDARD),
            4 => Ok(Self::REGULATED),
            _ => Err(ContextraError::InvalidInput(
                "unsupported profile id".into(),
            )),
        }
    }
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
