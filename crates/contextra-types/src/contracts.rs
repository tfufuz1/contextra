//! Verträge V1–V3 für den Speicherkern (`B-103`, `D-207`, `D-209`, `D-211`).

use serde::{Deserialize, Serialize};

use crate::error::ContextraError;
use crate::ids::CommitSeq;

/// Prioritätsspur für Commits (`P0` höchste Priorität bis `P3` niedrigste; `B-103`, `D-207`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
#[non_exhaustive]
pub enum CommitLane {
    /// Höchste Priorität (Steuerebene / Sicherheitsereignisse).
    P0 = 0,
    /// Hohe Priorität.
    P1 = 1,
    /// Normale Priorität.
    P2 = 2,
    /// Niedrige Priorität (Hintergrund / Bulk).
    P3 = 3,
}

impl From<CommitLane> for u8 {
    fn from(lane: CommitLane) -> Self {
        match lane {
            CommitLane::P0 => 0,
            CommitLane::P1 => 1,
            CommitLane::P2 => 2,
            CommitLane::P3 => 3,
        }
    }
}

impl TryFrom<u8> for CommitLane {
    type Error = ContextraError;

    fn try_from(raw: u8) -> Result<Self, Self::Error> {
        match raw {
            0 => Ok(Self::P0),
            1 => Ok(Self::P1),
            2 => Ok(Self::P2),
            3 => Ok(Self::P3),
            _ => Err(ContextraError::InvalidInput("invalid commit lane".into())),
        }
    }
}

/// Idempotenzschlüssel eines Schreibvorgangs (`B-103`, `D-207`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct IdempotencyKey {
    /// Eindeutige 16-Byte-Kennung des Schreibvorgangs.
    pub id: [u8; 16],
    /// Commit-Sequenz zum Zeitpunkt der Ausstellung.
    pub issued_at: CommitSeq,
}

/// Vertrauensgrad der Wanduhr (`SPEC §8.2`, `D-202`, `D-207`, `B-103`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
#[non_exhaustive]
pub enum WallTrust {
    /// Unbestätigte Wanduhr (ordnungs- und löschunwirksam).
    Untrusted = 0,
    /// Batteriegepufferte lokale Echtzeituhr (RTC).
    Rtc = 1,
    /// Synchronisierte Systemzeit (z. B. NTS/PTP).
    Synced = 2,
}

impl From<WallTrust> for u8 {
    fn from(trust: WallTrust) -> Self {
        match trust {
            WallTrust::Untrusted => 0,
            WallTrust::Rtc => 1,
            WallTrust::Synced => 2,
        }
    }
}

impl TryFrom<u8> for WallTrust {
    type Error = ContextraError;

    fn try_from(raw: u8) -> Result<Self, Self::Error> {
        match raw {
            0 => Ok(Self::Untrusted),
            1 => Ok(Self::Rtc),
            2 => Ok(Self::Synced),
            _ => Err(ContextraError::InvalidInput("invalid wall trust".into())),
        }
    }
}
