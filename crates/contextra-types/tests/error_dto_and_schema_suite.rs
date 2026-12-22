#![allow(deprecated)]
//! Integrations-Testsuite für ContextraErrorDto und Schema-Versionierung.
//! Prüft JSON-Serialisierung von Fehler-Details und Schema-Kompatibilität.

//! Error DTO, schema versioning, and error conversion test suite for `contextra-types`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use contextra_types::*;

#[test]
/// Prüft Konstruktion von `ContextraErrorDto` mit und ohne zusätzliche strukturierte JSON-Details.
fn test_error_dto_new_and_with_details() {
    let dto = ContextraErrorDto::new("NotFound", "Document doc_100 not found");
    assert_eq!(dto.kind, "NotFound");
    assert_eq!(dto.message, "Document doc_100 not found");
    assert!(dto.details.is_none());

    let dto_details = ContextraErrorDto::with_details(
        "Storage",
        "Disk I/O failed",
        serde_json::json!({"path": "/var/data/seg_1.sst", "errno": 5}),
    );

    assert_eq!(dto_details.kind, "Storage");
    assert_eq!(dto_details.message, "Disk I/O failed");
    assert!(dto_details.details.is_some());

    let details_val = dto_details.details.unwrap();
    assert_eq!(
        details_val.get("path"),
        Some(&serde_json::json!("/var/data/seg_1.sst"))
    );
    assert_eq!(details_val.get("errno"), Some(&serde_json::json!(5)));
}

#[test]
/// Prüft die formatierte Text- und Debug-Ausgabe von `ContextraErrorDto`.
fn test_error_dto_display_and_formatting() {
    let dto = ContextraErrorDto::new("InvalidInput", "Key cannot be empty");
    let disp = format!("{dto}");
    assert!(disp.contains("InvalidInput"));
    assert!(disp.contains("Key cannot be empty"));

    let debug = format!("{dto:?}");
    assert!(debug.contains("ContextraErrorDto"));
}

#[test]
/// Prüft die aktuelle Breite von `DocIdWidth`.
fn test_doc_id_width_current() {
    assert_eq!(DocIdWidth::current(), DocIdWidth::Bit64);
}
