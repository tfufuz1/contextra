//! Test-Suite für `WS-8`-Anker (`FusionMode`, `FfiStatusCode`, `SubjectId`, `RegisterId`; `B-103`).
#![allow(clippy::expect_used)] // Test-Assertions in Integrationstest-Suite (B-105).

use contextra_types::{ErrorClass, FfiStatusCode, FusionMode, RegisterId, SubjectId};

#[test]
fn ffi_status_code_zahlenwerte_fest() {
    let cases = [
        (FfiStatusCode::CTX_OK, 0i32),
        (FfiStatusCode::CTX_DEGRADED, 1),
        (FfiStatusCode::CTX_DEADLINE, 2),
        (FfiStatusCode::CTX_REJECTED, 3),
        (FfiStatusCode::CTX_ERR_INPUT, 10),
        (FfiStatusCode::CTX_ERR_CONFIG, 11),
        (FfiStatusCode::CTX_ERR_IO, 12),
        (FfiStatusCode::CTX_ERR_CORRUPT, 13),
        (FfiStatusCode::CTX_ERR_CAPACITY, 14),
        (FfiStatusCode::CTX_ERR_P0_OVERFLOW, 15),
        (FfiStatusCode::CTX_ERR_POLICY, 16),
        (FfiStatusCode::CTX_ERR_POISONED, 17),
        (FfiStatusCode::CTX_ERR_PANIC, 18),
        (FfiStatusCode::CTX_ERR_INTERNAL, 19),
        (FfiStatusCode::CTX_ERR_NOT_FOUND, 20),
        (FfiStatusCode::CTX_ERR_CONFLICT, 21),
        (FfiStatusCode::CTX_ERR_BUSY, 22),
    ];

    for (code, raw) in cases {
        assert_eq!(i32::from(code), raw);
        assert_eq!(FfiStatusCode::try_from(raw).expect("gültiger Code"), code);
    }

    assert!(FfiStatusCode::try_from(-1).is_err());
    assert!(FfiStatusCode::try_from(4).is_err());
    assert!(FfiStatusCode::try_from(99).is_err());
}

#[test]
fn error_class_zu_ffi_status_code() {
    assert_eq!(
        FfiStatusCode::from(ErrorClass::Input),
        FfiStatusCode::CTX_ERR_INPUT
    );
    assert_eq!(
        FfiStatusCode::from(ErrorClass::NotFound),
        FfiStatusCode::CTX_ERR_NOT_FOUND
    );
    assert_eq!(
        FfiStatusCode::from(ErrorClass::Conflict),
        FfiStatusCode::CTX_ERR_CONFLICT
    );
    assert_eq!(
        FfiStatusCode::from(ErrorClass::Overloaded),
        FfiStatusCode::CTX_ERR_BUSY
    );
    assert_eq!(
        FfiStatusCode::from(ErrorClass::Degraded),
        FfiStatusCode::CTX_DEGRADED
    );
    assert_eq!(
        FfiStatusCode::from(ErrorClass::Expired),
        FfiStatusCode::CTX_DEADLINE
    );
    assert_eq!(
        FfiStatusCode::from(ErrorClass::Integrity),
        FfiStatusCode::CTX_ERR_CORRUPT
    );
    assert_eq!(
        FfiStatusCode::from(ErrorClass::OutcomeUnknown),
        FfiStatusCode::CTX_ERR_IO
    );
    assert_eq!(
        FfiStatusCode::from(ErrorClass::Internal),
        FfiStatusCode::CTX_ERR_INTERNAL
    );
}

#[test]
fn subject_id_und_register_id_nonzero_und_roundtrip() {
    assert!(SubjectId::try_new(0).is_none());
    assert!(SubjectId::try_from(0).is_err());
    let s = SubjectId::try_new(42).expect("ungleich 0");
    assert_eq!(s.get(), 42);
    assert_eq!(u64::from(s), 42);
    assert_eq!(SubjectId::try_from(42).expect("gültig"), s);
    let sj = serde_json::to_string(&s).expect("serialisierbar");
    assert_eq!(
        serde_json::from_str::<SubjectId>(&sj).expect("deserialisierbar"),
        s
    );

    assert!(RegisterId::try_new(0).is_none());
    assert!(RegisterId::try_from(0).is_err());
    let r = RegisterId::try_new(u64::MAX).expect("ungleich 0");
    assert_eq!(r.get(), u64::MAX);
    assert_eq!(u64::from(r), u64::MAX);
    assert_eq!(RegisterId::try_from(u64::MAX).expect("gültig"), r);
    let rj = serde_json::to_string(&r).expect("serialisierbar");
    assert_eq!(
        serde_json::from_str::<RegisterId>(&rj).expect("deserialisierbar"),
        r
    );
}

#[test]
fn fusion_mode_und_non_exhaustive_match() {
    assert_eq!(FusionMode::default(), FusionMode::WeightedRrf);

    let mode = FusionMode::ConvexCombination;
    let json = serde_json::to_string(&mode).expect("serialisierbar");
    assert_eq!(
        serde_json::from_str::<FusionMode>(&json).expect("deserialisierbar"),
        mode
    );

    let label = match mode {
        FusionMode::WeightedRrf => "rrf",
        FusionMode::ConvexCombination => "convex",
        _ => "other",
    };
    assert_eq!(label, "convex");

    let code_label = match FfiStatusCode::CTX_ERR_P0_OVERFLOW {
        FfiStatusCode::CTX_OK => "ok",
        FfiStatusCode::CTX_ERR_P0_OVERFLOW => "p0_overflow",
        FfiStatusCode::CTX_ERR_PANIC => "panic",
        _ => "other",
    };
    assert_eq!(code_label, "p0_overflow");
}
