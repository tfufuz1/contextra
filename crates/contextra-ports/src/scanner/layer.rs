// FILE-CONTEXT
// ZWECK: Definition der Schichten und Scantechniken (Vertrag V1, §12.7.4).
// INVARIANTEN: Schichten und Scantechniken definieren typsichere Parameter für Nachweis-Sessions.
// HOTSPOTS: [1-80]

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// Identifikator für die physische Storage-Schicht.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WitnessLayer {
    /// LSM Memtable
    LsmMemtable,
    /// SsTable Dateien über alle Level
    SsTableAllLevels,
    /// HNSW Vektorgraph-Index
    HnswIndex,
    /// Write-Ahead-Log Segmente
    WalAllSegments,
    /// Compressed Sparse Row Graph
    CsrGraph,
    /// In-Memory Embedding Cache
    EmbeddingCache,
    /// Unveränderliche Text-Segmente (V4, `D-69`, `D-102`)
    TextSegments,
    /// Unveränderliche Vektor-Segmente (V4, `D-69`, `D-102`)
    VectorSegments,
    /// Checkpoint-Backups (`D-75`, `D-102`)
    Checkpoints,
    /// Quarantäne-Verzeichnisse (`wal.quarantine/`, `quarantine/`, `D-91`, `D-102`)
    Quarantine,
    /// Benutzerdefinierte Schichtbezeichnung für Erweiterungen
    Custom(String),
}

/// Messart eines Löschnachweises je Schicht (`SPEC §5.3`, `D-102`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MeasureKind {
    /// Vollständige Prüfung aller aktiven Einheiten/Schlüssel/Slots.
    Complete,
    /// Stichprobenartige Inhaltsprüfung (`n` von `total` Einheiten).
    Sample {
        /// Geprüfte Stichprobenanzahl.
        n: u64,
        /// Gesamtzahl der Einheiten.
        total: u64,
    },
    /// Nicht erfasst und nicht zugesagt (§5.5: FS-Journal, CoW, Flash, Swap, externe Kopien).
    Declared,
    /// Schicht wurde nicht gemessen.
    NotMeasured,
}

/// Wire-Name der Text-Index-Schicht (Erasure A-3). Entspricht dem bisherigen `Custom("TextIndex")`.
pub const LAYER_TEXT: &str = "TextIndex";
/// Wire-Name der Checkpoint-Schicht (Erasure A-3). Journal-Format unverändert.
pub const LAYER_CHECKPOINTS: &str = "Checkpoints";

impl WitnessLayer {
    /// Text-Index-Schicht (`LAYER_TEXT`).
    pub fn text() -> Self {
        Self::from(LAYER_TEXT)
    }

    /// Checkpoint-Schicht (`LAYER_CHECKPOINTS`).
    pub fn checkpoints() -> Self {
        Self::from(LAYER_CHECKPOINTS)
    }

    /// Gibt den String-Namen der Schicht zurück.
    pub fn as_str(&self) -> &str {
        match self {
            Self::LsmMemtable => "LsmMemtable",
            Self::SsTableAllLevels => "SsTableAllLevels",
            Self::HnswIndex => "HnswIndex",
            Self::WalAllSegments => "WalAllSegments",
            Self::CsrGraph => "CsrGraph",
            Self::EmbeddingCache => "EmbeddingCache",
            Self::TextSegments => "TextSegments",
            Self::VectorSegments => "VectorSegments",
            Self::Checkpoints => "Checkpoints",
            Self::Quarantine => "Quarantine",
            Self::Custom(s) => s.as_str(),
        }
    }
}

impl From<&str> for WitnessLayer {
    fn from(s: &str) -> Self {
        match s {
            "LsmMemtable" => WitnessLayer::LsmMemtable,
            "SsTableAllLevels" => WitnessLayer::SsTableAllLevels,
            "HnswIndex" => WitnessLayer::HnswIndex,
            "WalAllSegments" => WitnessLayer::WalAllSegments,
            "CsrGraph" => WitnessLayer::CsrGraph,
            "EmbeddingCache" => WitnessLayer::EmbeddingCache,
            "TextSegments" => WitnessLayer::TextSegments,
            "VectorSegments" => WitnessLayer::VectorSegments,
            "Checkpoints" => WitnessLayer::Checkpoints,
            "Quarantine" => WitnessLayer::Quarantine,
            other => WitnessLayer::Custom(other.to_string()),
        }
    }
}

impl From<String> for WitnessLayer {
    fn from(s: String) -> Self {
        WitnessLayer::from(s.as_str())
    }
}

/// Angewandte Methode/Technik während der Verifikation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum ScanTechnique {
    /// Direkter struktureller Scan.
    Structural,
    /// Scan über entschlüsselte Ansicht.
    DecryptedView,
    /// Index-Introspektion.
    IndexIntrospection,
    /// Nadel-Scan (Needle Scan).
    NeedleScan,
    /// Schicht wurde in der aktuellen Ausführung nicht gemessen mit Begründung.
    NotMeasured(String),
    /// Schichtmessung ist aufgrund der Feature-Konfiguration deaktiviert.
    FeatureDisabled,
}

#[cfg(test)]
mod layer_constants_tests {
    use super::*;

    #[test]
    fn text_and_checkpoint_layers_use_stable_wire_names() {
        assert_eq!(
            WitnessLayer::text(),
            WitnessLayer::Custom("TextIndex".to_string())
        );
        assert_eq!(WitnessLayer::checkpoints(), WitnessLayer::Checkpoints);
        assert_eq!(WitnessLayer::text().as_str(), LAYER_TEXT);
        assert_eq!(WitnessLayer::checkpoints().as_str(), LAYER_CHECKPOINTS);
    }
}
