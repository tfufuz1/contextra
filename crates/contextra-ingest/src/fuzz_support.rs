//! Modul
//!
//! # Zweck & Architektur
//! Komponente von `contextra-ingest` (Ring 2).
//! Stellt Parser-, Extraktions- oder Hilfsfunktionen fuer die strukturierte Dokumentverarbeitung bereit.
//!
//! # Invarianten
//! - Zero-Panic: Alle Operationen sind defensiv aufgebaut.
//! - Fail-Closed: Fehlerhafte oder unvollstaendige Daten fuehren zu typisierten Fehlern.
//! - Kein externer I/O ueber Netzwerk oder unkontrollierte Dateisystempfade.

// FILE-CONTEXT
// ZWECK: Fuzzing-Support-Modul für Ingestion-Fuzzing-Ziele (WP M4).
// INVARIANTEN: Zero-Panic für beliebige Eingabe-Bytes.
// STAND: TS:2026-10-31T00:00:00Z

use crate::extractor::{ExtractContext, ResourceBudget};
use crate::format::FormatId;
use crate::limits::{ExtractPolicy, IngestLimits};
use crate::registry::ExtractorRegistry;
use crate::sections::sections;

/// Fuzzing-Einstiegspunkt: Extraktion und Zerlegung wie im Produkt.
/// Muss für jede beliebige Eingabe panikfrei durchlaufen.
pub fn run(format: FormatId, data: &[u8]) {
    let registry = ExtractorRegistry::with_defaults();
    let (limits, policy) = (IngestLimits::default(), ExtractPolicy::default());
    let budget = ResourceBudget::new(limits.clone());
    let ctx = ExtractContext {
        limits: &limits,
        policy: &policy,
        budget: &budget,
        registry: &registry,
        filename: Some("fuzz_sample"),
    };

    // Ein typisierter Fehler ist ein gültiges Ergebnis; nur Panics zählen.
    if let Ok(ir) = registry.extract(format, data, &ctx) {
        std::hint::black_box(sections(&ir));
    }
}
