//! Schema-Versionierungsstrukturen und Hilfsfunktionen für SSTable- und WAL-Manifest-Übergänge (ADR-082).
//!
//! # Zweck & Architektur-Rolle: Ring 0
//!
//! Dieses Modul definiert Typen zur Identifikation und Aushandlung von Datenformatversionen
//! in persistenten Manifesten von SSTable (Sorted String Table) und WAL (Write-Ahead-Log).
//! Insbesondere wird hier die Bitbreite von Dokument-Identifikatoren (`DocIdWidth`: 64 vs. 128 Bit)
//! typensicher modelliert, um Inkompatibilitäten frühzeitig abzufangen.

use serde::{Deserialize, Serialize};

// ANCHOR[contextra-types:SCHEMA-001]
/// Indicates the DocId bit-width expected or produced by a schema version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
// ANCHOR[contextra-types:SCH-001]
/// Gibt die von einer Schemaversion erwartete oder erzeugte Bitbreite einer `DocId` an.
pub enum DocIdWidth {
    /// 64-bit DocId format (8-byte BLAKE3 truncation).
    Bit64 = 64,
    /// 128-bit DocId format (16-byte BLAKE3 truncation, ADR-082).
    Bit128 = 128,
}

impl DocIdWidth {
    // ANCHOR[contextra-types:SCHEMA-002]
    /// Returns the active `DocIdWidth`.
    ///
    /// `DocId` ist fest `u64` (I-TYP-3); `Bit128` bleibt nur, damit ältere Schemata lesbar sind.
    pub fn current() -> Self {
        Self::Bit64
    }
}
