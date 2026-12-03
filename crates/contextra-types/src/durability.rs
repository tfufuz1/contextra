//! Kanonischer Durability-Modus (`S-04`).

use serde::{Deserialize, Serialize};

/// Wann ein bestätigter Commit einen Absturz überlebt.
///
/// Nur [`DurabilityMode::Synced`] gibt eine Crash-Garantie.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum DurabilityMode {
    /// `fsync` vor jeder Commit-Bestätigung.
    #[default]
    Synced,
    /// Schreiben ohne `fsync` je Commit; erst `flush`/`close` synchronisieren.
    Buffered,
    /// Keine Persistenz.
    MemoryOnly,
}

impl DurabilityMode {
    /// `true`, wenn eine Commit-Bestätigung einen Stromausfall überlebt.
    pub const fn survives_power_loss(self) -> bool {
        matches!(self, Self::Synced)
    }
}

impl std::fmt::Display for DurabilityMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Synced => "synced",
            Self::Buffered => "buffered",
            Self::MemoryOnly => "memory-only",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_synced_promises_power_loss_survival() {
        assert_eq!(DurabilityMode::default(), DurabilityMode::Synced);
        assert!(DurabilityMode::Synced.survives_power_loss());
        assert!(!DurabilityMode::Buffered.survives_power_loss());
        assert!(!DurabilityMode::MemoryOnly.survives_power_loss());
    }
}
