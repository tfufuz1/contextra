//! Regressionstests zu `B-12`, `B-17`, `B-18`, `B-19` und `B-25`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_types::{
    CollectionName, ContextraError, DistanceMetric, ErasureError, ErasureState, ErrorClass,
    ScoredDocument, TokenBudget,
};

#[test]
fn b18_with_reserved_saettigt_statt_ueberzulaufen() {
    let budget = TokenBudget::new(100, 0).with_reserved(usize::MAX, 1);
    assert_eq!(budget.available(), 0);
}

#[test]
fn b17_failed_haelt_das_read_gate() {
    for layer in [None, Some("store".to_string())] {
        let state = ErasureState::Failed {
            layer,
            attempt: 1,
            gated: false,
        };
        assert!(state.gate_active());
        assert!(!state.is_terminal());
    }
}

#[test]
fn b19_collection_name_deserialisierung_validiert() {
    for bad in ["\"\"", "\"a/b\"", "\"_system\""] {
        assert!(
            serde_json::from_str::<CollectionName>(bad).is_err(),
            "{bad}"
        );
    }
    let name: CollectionName = serde_json::from_str("\"notizen\"").unwrap();
    assert_eq!(serde_json::to_string(&name).unwrap(), "\"notizen\"");
}

#[test]
fn b19_fuehrender_unterstrich_ist_reserviert() {
    assert!(CollectionName::try_new("_system").is_err());
    assert!(CollectionName::try_new("a_b").is_ok());
}

#[test]
fn b19_erasure_fehler_behalten_ihre_klasse() {
    let cases = [
        (ErasureError::IdempotencyConflict, ErrorClass::Conflict),
        (ErasureError::ScopeAmbiguous, ErrorClass::Conflict),
        (ErasureError::TenantViolation, ErrorClass::Input),
        (ErasureError::NotFound, ErrorClass::NotFound),
        (ErasureError::InvalidTransition, ErrorClass::Conflict),
        (ErasureError::Cancelled, ErrorClass::Conflict),
    ];
    for (source, class) in cases {
        let text = source.to_string();
        assert_eq!(ContextraError::from(source).class(), class, "{text}");
    }
}

#[test]
fn b12_b25_kanonische_typen_sind_vergleichbar() {
    fn braucht_eq_hash<T: Eq + std::hash::Hash>() {}
    braucht_eq_hash::<DistanceMetric>();
    fn braucht_partial_eq<T: PartialEq>() {}
    braucht_partial_eq::<ScoredDocument>();
}
