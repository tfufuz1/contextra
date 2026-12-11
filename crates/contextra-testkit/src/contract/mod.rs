//! Vertragsprüfungen für Port-Implementierungen (aus `contextra-ports` verschoben, PLAN ports Schritt 2, `F1.3`).
//!
//! Das frühere `contract_tests` entfällt: es hatte keinen Aufrufer und doppelte die
//! Suiten in [`crate::conformance`] (`run_clock_suite`, `run_vfs_suite` usw.).
//!
//! `contextra-ports` bleibt damit frei von Test-Features (I-PORT-3). Adapter-Crates binden
//! diese Prüfungen als `dev-dependency` über `contextra-testkit` ein.

/// Statische Konformitätsprüfungen: jede Port-Methode ist in generischem Kontext aufrufbar.
pub mod conformance;
/// Versiegelungs-Port (`RecordSealer`, Stufe 2), noch ohne Produktionsnutzer.
pub mod seal;
