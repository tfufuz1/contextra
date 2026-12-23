#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use contextra_types::{
    ContextraError, ContextraErrorDto, Cursor, EraseTarget, ErasureError, ErasureException,
    ErasureId, ErasureState, ErasureStatus, Guarantee, LayerErrorKind, LayerState, LayerStatus,
    TargetKind, TenantId,
};
use proptest::prelude::*;

fn tenant(id: u64) -> TenantId {
    TenantId::try_new(id).unwrap()
}

/// TST-TYPES-01: `validate`: alle Verletzungen aus §4.2, inklusive `Collection{default}`.
#[test]
fn tst_types_01_validate_rules() {
    // Valid cases
    assert!(EraseTarget::Document {
        tenant: tenant(1),
        collection: "default".to_string(),
        key: "doc-1".to_string(),
    }
    .validate()
    .is_ok());

    assert!(EraseTarget::Collection {
        tenant: tenant(1),
        collection: "notes".to_string(),
    }
    .validate()
    .is_ok());

    assert!(EraseTarget::Tenant { tenant: tenant(1) }.validate().is_ok());

    // Empty collection
    assert!(matches!(
        EraseTarget::Document {
            tenant: tenant(1),
            collection: String::new(),
            key: "k".to_string(),
        }
        .validate(),
        Err(ErasureError::InvalidTarget(_))
    ));
    assert!(matches!(
        EraseTarget::Collection {
            tenant: tenant(1),
            collection: String::new(),
        }
        .validate(),
        Err(ErasureError::InvalidTarget(_))
    ));

    // Collection > 255 bytes
    assert!(matches!(
        EraseTarget::Collection {
            tenant: tenant(1),
            collection: "a".repeat(256),
        }
        .validate(),
        Err(ErasureError::InvalidTarget(_))
    ));
    assert!(EraseTarget::Collection {
        tenant: tenant(1),
        collection: "a".repeat(255),
    }
    .validate()
    .is_ok());

    // Collection with NUL byte
    assert!(matches!(
        EraseTarget::Collection {
            tenant: tenant(1),
            collection: "a\0b".to_string(),
        }
        .validate(),
        Err(ErasureError::InvalidTarget(_))
    ));

    // Reserved __ prefix
    assert!(matches!(
        EraseTarget::Document {
            tenant: tenant(1),
            collection: "__internal".to_string(),
            key: "k".to_string(),
        }
        .validate(),
        Err(ErasureError::InvalidTarget(_))
    ));
    assert!(matches!(
        EraseTarget::Collection {
            tenant: tenant(1),
            collection: "__sys".to_string(),
        }
        .validate(),
        Err(ErasureError::InvalidTarget(_))
    ));

    // Default collection cannot be erased as collection (K-5)
    assert!(matches!(
        EraseTarget::Collection {
            tenant: tenant(1),
            collection: "default".to_string(),
        }
        .validate(),
        Err(ErasureError::InvalidTarget(
            "default collection cannot be erased as collection"
        ))
    ));

    // Empty key
    assert!(matches!(
        EraseTarget::Document {
            tenant: tenant(1),
            collection: "c".to_string(),
            key: String::new(),
        }
        .validate(),
        Err(ErasureError::InvalidTarget(_))
    ));

    // Key > 4096 bytes
    assert!(matches!(
        EraseTarget::Document {
            tenant: tenant(1),
            collection: "c".to_string(),
            key: "x".repeat(4097),
        }
        .validate(),
        Err(ErasureError::InvalidTarget(_))
    ));
    assert!(EraseTarget::Document {
        tenant: tenant(1),
        collection: "c".to_string(),
        key: "x".repeat(4096),
    }
    .validate()
    .is_ok());

    // Key with NUL byte
    assert!(matches!(
        EraseTarget::Document {
            tenant: tenant(1),
            collection: "c".to_string(),
            key: "k\0v".to_string(),
        }
        .validate(),
        Err(ErasureError::InvalidTarget(_))
    ));
}

fn arb_target() -> impl Strategy<Value = EraseTarget> {
    let tid = (1u64..=100).prop_map(tenant);
    let s1 = "[a-z\0]{0,16}";
    let s2 = "[a-z\0]{0,16}";
    prop_oneof![
        (tid.clone(), s1, s2).prop_map(|(t, c, k)| EraseTarget::Document {
            tenant: t,
            collection: c,
            key: k,
        }),
        (tid.clone(), s1).prop_map(|(t, c)| EraseTarget::Collection {
            tenant: t,
            collection: c,
        }),
        tid.prop_map(|t| EraseTarget::Tenant { tenant: t }),
    ]
}

proptest! {
    /// TST-TYPES-02: `canonical_bytes` ist injektiv über Tag, Tenant und Strings (inkl. `\0`).
    #[test]
    fn tst_types_02_canonical_bytes_injective(t1 in arb_target(), t2 in arb_target()) {
        if t1 != t2 {
            prop_assert_ne!(t1.canonical_bytes(), t2.canonical_bytes());
        } else {
            prop_assert_eq!(t1.canonical_bytes(), t2.canonical_bytes());
        }
    }
}

#[test]
fn tst_types_02_delimiter_collision_resistance() {
    let a = EraseTarget::Document {
        tenant: tenant(1),
        collection: "a\0b".to_string(),
        key: "c".to_string(),
    };
    let b = EraseTarget::Document {
        tenant: tenant(1),
        collection: "a".to_string(),
        key: "b\0c".to_string(),
    };
    assert_ne!(a.canonical_bytes(), b.canonical_bytes());
}

/// TST-TYPES-03: Golden-Test für `canonical_bytes`, `target_hash`, JSON-Feldnamen und `ContextraErrorDto`.
#[test]
fn tst_types_03_golden_bytes_and_json_contract() {
    let target = EraseTarget::Document {
        tenant: tenant(7),
        collection: "docs".to_string(),
        key: "k1".to_string(),
    };
    assert_eq!(target.kind(), TargetKind::Document);
    assert_eq!(target.tenant(), tenant(7));

    let expected_bytes: Vec<u8> = vec![
        1, // tag = Document
        7, 0, 0, 0, 0, 0, 0, 0, // tenant = 7 LE
        4, 0, 0, 0, b'd', b'o', b'c', b's', // collection = "docs"
        2, 0, 0, 0, b'k', b'1', // key = "k1"
    ];
    assert_eq!(target.canonical_bytes(), expected_bytes);

    let key = [0x42u8; 32];
    let expected_hash = *blake3::keyed_hash(&key, &expected_bytes).as_bytes();
    assert_eq!(target.target_hash(&key), expected_hash);

    // Golden JSON field names for Guarantee and ErasureStatus (§7)
    let g = Guarantee::new(true, true, false).unwrap();
    let g_json: serde_json::Value = serde_json::to_value(g).unwrap();
    assert_eq!(
        g_json,
        serde_json::json!({
            "gated": true,
            "purged": true,
            "crypto_erased": false,
        })
    );

    let status = ErasureStatus {
        id: ErasureId::from_u128(1),
        state: ErasureState::Sealed,
        reached: g,
        layers: vec![LayerStatus {
            layer: "store".to_string(),
            state: LayerState::Verified,
            attempt: 1,
            remaining: Some(0),
        }],
        exceptions: vec![ErasureException::OutOfScopeExternalCopies],
        requested_at: 100,
        gated_at: Some(200),
        sealed_at: Some(300),
    };
    let s_json: serde_json::Value = serde_json::to_value(&status).unwrap();
    let obj = s_json.as_object().unwrap();
    for field in [
        "id",
        "state",
        "reached",
        "layers",
        "exceptions",
        "requested_at",
        "gated_at",
        "sealed_at",
    ] {
        assert!(obj.contains_key(field), "missing field {field}");
    }

    // Golden DTO for ContextraError::Erased (§6.3)
    let dto = ContextraErrorDto::from(&ContextraError::Erased);
    assert_eq!(dto.kind, "ERASED");
    assert!(dto.details.is_none());
    assert_eq!(
        dto.message,
        "Operation rejected: target is subject to erasure"
    );
}

/// TST-TYPES-04: `Guarantee`-Invariante; `meet` ist kommutativ, assoziativ, idempotent.
#[test]
fn tst_types_04_guarantee_invariants_and_lattice() {
    assert!(Guarantee::new(false, true, false).is_err());
    assert!(Guarantee::new(false, false, true).is_err());
    assert!(Guarantee::new(false, true, true).is_err());

    let valid = [
        (Guarantee::new(false, false, false).unwrap(), "G0"),
        (Guarantee::new(true, false, false).unwrap(), "G1"),
        (Guarantee::new(true, true, false).unwrap(), "G1+G3"),
        (Guarantee::new(true, false, true).unwrap(), "G1+G2"),
        (Guarantee::new(true, true, true).unwrap(), "G1+G2+G3"),
    ];
    for (g, lbl) in &valid {
        assert_eq!(g.label(), *lbl);
    }

    for (a, _) in &valid {
        // Idempotent
        assert_eq!(a.meet(*a), *a);
        for (b, _) in &valid {
            // Commutative
            assert_eq!(a.meet(*b), b.meet(*a));
            // Invariant preserved
            let m = a.meet(*b);
            assert!(!m.purged || m.gated);
            assert!(!m.crypto_erased || m.gated);
            for (c, _) in &valid {
                // Associative
                assert_eq!(a.meet(*b).meet(*c), a.meet(b.meet(*c)));
            }
        }
    }
}

/// TST-TYPES-05: Übergangsmatrix gleich §5 (alle 11×11 Paare).
#[test]
fn tst_types_05_state_transition_matrix() {
    let states = [
        ErasureState::Requested,
        ErasureState::Planned,
        ErasureState::Gating,
        ErasureState::Gated,
        ErasureState::KeysDestroying,
        ErasureState::Purging,
        ErasureState::Verifying,
        ErasureState::Sealed,
        ErasureState::Completed,
        ErasureState::Failed {
            layer: Some("store".to_string()),
            attempt: 1,
            gated: true,
        },
        ErasureState::Quarantined {
            layer: "store".to_string(),
        },
    ];

    // Indices:
    // 0: Requested
    // 1: Planned
    // 2: Gating
    // 3: Gated
    // 4: KeysDestroying
    // 5: Purging
    // 6: Verifying
    // 7: Sealed
    // 8: Completed
    // 9: Failed
    // 10: Quarantined
    let expected_allowed: [[bool; 11]; 11] = [
        // To: Req, Pla, Gat, Gtd, Key, Prg, Ver, Sea, Cmp, Fai, Qua
        [
            false, true, false, false, false, false, false, false, false, false, false,
        ], // 0 Requested
        [
            false, false, true, false, false, false, false, false, false, false, false,
        ], // 1 Planned
        [
            false, false, false, true, false, false, false, false, false, false, false,
        ], // 2 Gating
        [
            false, false, false, false, true, true, false, false, false, false, false,
        ], // 3 Gated
        [
            false, false, false, false, false, true, false, false, false, false, false,
        ], // 4 KeysDestroying
        [
            false, false, false, false, false, false, true, false, false, true, false,
        ], // 5 Purging
        [
            false, false, false, false, false, true, false, true, false, true, false,
        ], // 6 Verifying
        [
            false, false, false, false, false, false, false, false, true, false, false,
        ], // 7 Sealed
        [
            false, false, false, false, false, false, false, false, false, false, false,
        ], // 8 Completed
        [
            false, false, false, false, false, true, true, false, false, false, true,
        ], // 9 Failed
        [
            false, false, false, false, false, true, false, false, false, false, false,
        ], // 10 Quarantined
    ];

    for (from, row) in states.iter().zip(expected_allowed.iter()) {
        for (to, &allowed) in states.iter().zip(row.iter()) {
            assert_eq!(
                from.can_transition_to(to),
                allowed,
                "mismatch for transition {:?} -> {:?}",
                from,
                to
            );
        }
    }

    assert!(!ErasureState::Requested.is_terminal());
    assert!(!ErasureState::Sealed.is_terminal());
    assert!(ErasureState::Completed.is_terminal());

    assert!(!ErasureState::Requested.gate_active());
    assert!(!ErasureState::Planned.gate_active());
    assert!(ErasureState::Gating.gate_active());
    assert!(ErasureState::Gated.gate_active());
    assert!(ErasureState::KeysDestroying.gate_active());
    assert!(ErasureState::Purging.gate_active());
    assert!(ErasureState::Verifying.gate_active());
    assert!(ErasureState::Sealed.gate_active());
    assert!(ErasureState::Quarantined {
        layer: "store".to_string()
    }
    .gate_active());
    assert!(ErasureState::Failed {
        layer: None,
        attempt: 1,
        gated: false
    }
    .gate_active());
    assert!(!ErasureState::Completed.gate_active());

    assert_eq!(
        ErasureState::KeysDestroying.reached(),
        ErasureState::Gated.reached()
    );
    assert!(ErasureState::Sealed.reached().purged);
    assert!(ErasureState::Completed.reached().purged);
}

/// TST-TYPES-06: `ErasureStatus`-JSON enthält keine Schlüssel-/Namensbytes.
#[test]
fn tst_types_06_status_json_no_target_bytes() {
    let status = ErasureStatus {
        id: ErasureId::from_u128(0xDEAD_BEEF),
        state: ErasureState::Purging,
        reached: Guarantee::new(true, false, false).unwrap(),
        layers: vec![LayerStatus {
            layer: "vector".to_string(),
            state: LayerState::Purging,
            attempt: 2,
            remaining: Some(10),
        }],
        exceptions: vec![],
        requested_at: 1,
        gated_at: Some(2),
        sealed_at: None,
    };
    let json = serde_json::to_string(&status).unwrap();
    assert!(!json.contains("secret_collection"));
    assert!(!json.contains("secret_key"));
}

/// TST-TYPES-07: `Debug`/`Display` enthalten keinen Zielinhalt.
#[test]
fn tst_types_07_debug_redacts_target_content() {
    let doc = EraseTarget::Document {
        tenant: tenant(7),
        collection: "super_secret_collection".to_string(),
        key: "super_secret_key_123".to_string(),
    };
    let dbg = format!("{doc:?}");
    assert!(!dbg.contains("super_secret_collection"));
    assert!(!dbg.contains("super_secret_key_123"));
    assert!(dbg.contains("[REDACTED]"));

    let coll = EraseTarget::Collection {
        tenant: tenant(7),
        collection: "another_secret_coll".to_string(),
    };
    let coll_dbg = format!("{coll:?}");
    assert!(!coll_dbg.contains("another_secret_coll"));
    assert!(coll_dbg.contains("[REDACTED]"));
}

/// TST-TYPES-08: `Cursor::new` lehnt 257 Byte ab.
#[test]
fn tst_types_08_cursor_max_len() {
    assert!(Cursor::new(vec![]).is_ok());
    let c256 = Cursor::new(vec![0xAB; Cursor::MAX_LEN]).unwrap();
    assert_eq!(c256.as_bytes().len(), 256);
    assert!(matches!(
        Cursor::new(vec![0xAB; Cursor::MAX_LEN + 1]),
        Err(ErasureError::InvalidCursor)
    ));
}

/// TST-TYPES-09: `ErasureError::kind` deckt alle Varianten ab (Exhaustivitätstest ohne `strum`).
#[test]
fn tst_types_09_erasure_error_kind_exhaustive() {
    let all_variants = [
        (
            ErasureError::InvalidTarget("bad"),
            LayerErrorKind::Permanent,
        ),
        (ErasureError::InvalidCursor, LayerErrorKind::Permanent),
        (ErasureError::IdempotencyConflict, LayerErrorKind::Permanent),
        (ErasureError::ScopeAmbiguous, LayerErrorKind::Permanent),
        (
            ErasureError::TenantViolation,
            LayerErrorKind::ScopeViolation,
        ),
        (ErasureError::NotFound, LayerErrorKind::Permanent),
        (ErasureError::InvalidTransition, LayerErrorKind::Permanent),
        (ErasureError::JournalPoisoned, LayerErrorKind::Poisoned),
        (ErasureError::Busy { active: 4 }, LayerErrorKind::Retryable),
        (
            ErasureError::InsufficientSpace {
                needed: 100,
                available: 10,
            },
            LayerErrorKind::Retryable,
        ),
        (
            ErasureError::Layer {
                layer: "store".to_string(),
                kind: LayerErrorKind::Retryable,
            },
            LayerErrorKind::Retryable,
        ),
        (ErasureError::Cancelled, LayerErrorKind::Cancelled),
        (
            ErasureError::Io("disk".to_string()),
            LayerErrorKind::Retryable,
        ),
        (
            ErasureError::from((
                contextra_types::ErasureIoStage::Rewrite,
                &ContextraError::Io(std::io::Error::from_raw_os_error(5)),
            )),
            LayerErrorKind::Retryable,
        ),
        (
            ErasureError::PendingUnlink {
                outstanding_files: 2,
            },
            LayerErrorKind::Retryable,
        ),
        (
            ErasureError::PendingListCorrupt(contextra_types::PendingListDefect::BadMagic),
            LayerErrorKind::Permanent,
        ),
    ];

    for (err, expected_kind) in all_variants {
        assert_eq!(err.kind(), expected_kind);
        let ctx_err: ContextraError = err.into();
        let msg = ctx_err.to_string();
        assert!(!msg.contains('/'), "PII/Pfad-Leak in Fehlertext: {msg}");
    }
    let pending: ContextraError = ErasureError::PendingUnlink {
        outstanding_files: 3,
    }
    .into();
    assert!(
        matches!(pending, ContextraError::Conflict(_)),
        "PendingUnlink muss Conflict statt Storage sein: {pending:?}"
    );
}

/// TST-TYPES-10: `ErasureId::from_u128(x).as_u128() == x`; `Display` 32 Zeichen; `Debug` <= 4 Byte.
#[test]
fn tst_types_10_erasure_id_u128_display_debug() {
    let val: u128 = 0x0123_4567_89ab_cdef_fedc_ba98_7654_3210;
    let id = ErasureId::from_u128(val);
    assert_eq!(id.as_u128(), val);

    let disp = format!("{id}");
    assert_eq!(disp.len(), 32);
    assert_eq!(disp, "0123456789abcdeffedcba9876543210");

    let dbg = format!("{id:?}");
    assert_eq!(dbg, "ErasureId(01234567..)");
    assert!(!dbg.contains("89ab"));
}

/// S1: Die Retry-Klasse eines Layer-Fehlers ist die gemeldete, nicht pauschal `Permanent`.
#[test]
fn layer_fehler_behaelt_seine_klasse() {
    for kind in [
        LayerErrorKind::Retryable,
        LayerErrorKind::Permanent,
        LayerErrorKind::Poisoned,
    ] {
        let err = ErasureError::Layer {
            layer: "text".into(),
            kind,
        };
        assert_eq!(err.kind(), kind);
    }
}

/// S2: Kein Pfad durch den Automaten erreicht `Sealed` ohne `Gated` und `Purging`.
#[test]
fn kein_pfad_erreicht_sealed_ohne_gating_und_purging() {
    fn kandidaten() -> Vec<ErasureState> {
        let mut v = vec![
            ErasureState::Requested,
            ErasureState::Planned,
            ErasureState::Gating,
            ErasureState::Gated,
            ErasureState::KeysDestroying,
            ErasureState::Purging,
            ErasureState::Verifying,
            ErasureState::Sealed,
            ErasureState::Completed,
            ErasureState::Quarantined {
                layer: "store".to_string(),
            },
        ];
        // Über serde gebaut, damit auch ein Zustand ohne Phasenangabe geprüft wird.
        for json in [
            r#"{"Failed":{"layer":null,"attempt":1}}"#,
            r#"{"Failed":{"layer":null,"attempt":1,"gated":false}}"#,
            r#"{"Failed":{"layer":null,"attempt":1,"gated":true}}"#,
        ] {
            v.push(serde_json::from_str(json).unwrap());
        }
        v
    }

    let states = kandidaten();
    let mut seen: Vec<(ErasureState, bool, bool)> = vec![(ErasureState::Requested, false, false)];
    let mut i = 0;
    while let Some((state, gated, purging)) = seen.get(i).cloned() {
        i += 1;
        if matches!(state, ErasureState::Sealed | ErasureState::Completed) {
            assert!(
                gated && purging,
                "{state:?}: gated={gated} purging={purging}"
            );
        }
        for next in states.iter().filter(|n| state.can_transition_to(n)) {
            let entry = (
                next.clone(),
                gated || *next == ErasureState::Gated,
                purging || *next == ErasureState::Purging,
            );
            if !seen.contains(&entry) {
                seen.push(entry);
            }
        }
    }
    assert!(seen.iter().any(|(s, _, _)| *s == ErasureState::Completed));
}

/// S3: Deserialisierung läuft durch dieselben Prüfungen wie die Konstruktoren.
#[test]
fn deserialisierung_prueft_guarantee_und_cursor() {
    for json in [
        r#"{"gated":false,"purged":true,"crypto_erased":false}"#,
        r#"{"gated":false,"purged":false,"crypto_erased":true}"#,
    ] {
        assert!(serde_json::from_str::<Guarantee>(json).is_err(), "{json}");
    }
    let g = Guarantee::new(true, true, false).unwrap();
    let json = serde_json::to_string(&g).unwrap();
    assert_eq!(serde_json::from_str::<Guarantee>(&json).unwrap(), g);

    let zu_lang = serde_json::to_string(&vec![7u8; Cursor::MAX_LEN + 1]).unwrap();
    assert!(serde_json::from_str::<Cursor>(&zu_lang).is_err());
    let max = serde_json::to_string(&vec![7u8; Cursor::MAX_LEN]).unwrap();
    let c: Cursor = serde_json::from_str(&max).unwrap();
    assert_eq!(serde_json::to_string(&c).unwrap(), max);
}

#[test]
fn fehler_vor_dem_gate_fuehrt_nie_weiter() {
    let failed = |gated| ErasureState::Failed {
        layer: None,
        attempt: 1,
        gated,
    };
    for vor in [
        ErasureState::Requested,
        ErasureState::Planned,
        ErasureState::Gating,
    ] {
        assert!(vor.can_transition_to(&failed(false)));
        assert!(!vor.can_transition_to(&failed(true)));
    }
    for nach in [
        ErasureState::Purging,
        ErasureState::Verifying,
        ErasureState::Sealed,
        ErasureState::Quarantined {
            layer: "store".into(),
        },
    ] {
        assert!(!failed(false).can_transition_to(&nach));
    }
    // Einziger Rückweg: das Gate nachholen (`B-106`).
    assert!(failed(false).can_transition_to(&ErasureState::Gating));
    assert!(!failed(true).can_transition_to(&ErasureState::Gating));
    assert!(ErasureState::Purging.can_transition_to(&failed(true)));
    assert!(!ErasureState::Purging.can_transition_to(&failed(false)));
}

/// S3/S6 (AP2): Deserialisierung prüft Referenzen, Fusionsgewichte und Importance.
#[test]
fn deserialisierung_prueft_refs_gewichte_und_importance() {
    use contextra_types::{DocKey, FusionWeights, ImportanceScore};

    assert!(serde_json::from_str::<DocKey>("[]").is_err());
    let lang = serde_json::to_string(&vec![1u8; 5000]).unwrap();
    assert!(serde_json::from_str::<DocKey>(&lang).is_err());
    assert!(serde_json::from_str::<DocKey>("[1,2,3]").is_ok());

    assert!(serde_json::from_str::<FusionWeights>(
        r#"{"vector":-5,"text":100,"graph":0,"metadata":0}"#
    )
    .is_err());
    assert!(serde_json::from_str::<FusionWeights>(
        r#"{"vector":0.5,"text":0.3,"graph":0.2,"metadata":0.0}"#
    )
    .is_ok());
    assert!(serde_json::from_str::<FusionWeights>(
        r#"{"vector":0.5,"text":0.3,"graph":0.2,"metadata":0.5}"#
    )
    .is_err());

    assert!(serde_json::from_str::<ImportanceScore>("42").is_err());
    assert!(serde_json::from_str::<ImportanceScore>("-0.1").is_err());
    assert!(serde_json::from_str::<ImportanceScore>("0.7").is_ok());
}

#[test]
fn busy_und_platzmangel_werden_zu_retrybaren_bzw_degradierten_fehlern() {
    use contextra_types::ContextraError;
    let busy: ContextraError = ErasureError::Busy { active: 4 }.into();
    assert!(matches!(busy, ContextraError::Overloaded { .. }));
    let platz: ContextraError = ErasureError::InsufficientSpace {
        needed: 10,
        available: 1,
    }
    .into();
    assert!(matches!(platz, ContextraError::ReadOnlyDegraded));
}

/// `B-55c` Nr. 1: Die Stufe bleibt bis zum `ContextraError` erkennbar, ohne Pfad im Text.
#[test]
fn quarantaene_sync_fehler_nennt_stufe_und_errno() {
    let err = ErasureError::from((
        contextra_types::ErasureIoStage::QuarantineSyncDir,
        &ContextraError::Io(std::io::Error::from_raw_os_error(5)),
    ));
    assert_eq!(err.kind(), LayerErrorKind::Retryable);
    let text = ContextraError::from(err).to_string();
    assert!(
        text.contains("quarantine_sync_dir") && text.contains("Some(5)"),
        "{text}"
    );
}

/// Die JSON-Form ist Teil der MCP-Antworten; die ersten fünf Namen stammen aus `contextra-engine`.
#[test]
fn erase_stage_json_form_ist_stabil() {
    use contextra_types::EraseStage as S;
    for stufe in [
        S::Retired,
        S::Gated,
        S::Purging,
        S::Purged,
        S::Restricted,
        S::CryptoErased,
    ] {
        // Ohne Platzhalterarm: eine neue Stufe braucht hier einen Namen.
        let name = match stufe {
            S::Retired => "retired",
            S::Gated => "gated",
            S::Purging => "purging",
            S::Purged => "purged",
            S::Restricted => "restricted",
            S::CryptoErased => "crypto_erased",
        };
        let json = serde_json::to_string(&stufe).unwrap();
        assert_eq!(json, format!("\"{name}\""));
        assert_eq!(serde_json::from_str::<S>(&json).unwrap(), stufe);
    }
}

/// `B-106`: Kein nicht abgeschlossener Zustand ist eine Sackgasse, jeder hat einen Weg nach
/// `Completed`. Die `Failed`-Kandidaten kommen über serde, also auch in der Form alter Journale.
#[test]
fn b106_jeder_offene_zustand_hat_einen_weg_nach_completed() {
    let mut states = vec![
        ErasureState::Requested,
        ErasureState::Planned,
        ErasureState::Gating,
        ErasureState::Gated,
        ErasureState::KeysDestroying,
        ErasureState::Purging,
        ErasureState::Verifying,
        ErasureState::Sealed,
        ErasureState::Completed,
        ErasureState::Quarantined {
            layer: "store".to_string(),
        },
    ];
    for json in [
        r#"{"Failed":{"layer":null,"attempt":1}}"#,
        r#"{"Failed":{"layer":null,"attempt":1,"gated":true}}"#,
    ] {
        states.push(serde_json::from_str(json).unwrap());
    }

    for start in &states {
        let mut erreicht = vec![start.clone()];
        let mut i = 0;
        while let Some(von) = erreicht.get(i).cloned() {
            i += 1;
            for nach in states.iter().filter(|n| von.can_transition_to(n)) {
                if !erreicht.contains(nach) {
                    erreicht.push(nach.clone());
                }
            }
        }
        assert!(
            erreicht.contains(&ErasureState::Completed),
            "Sackgasse: {start:?}"
        );
    }
}

/// `B-107`: Gespeicherte Ausnahmen der früheren Stände bleiben lesbar; die neue
/// Variante übersteht Schreiben und Lesen.
#[test]
fn alte_ausnahmen_bleiben_lesbar_und_hardlink_ueberlebt_den_rundlauf() {
    let alt = r#"["OutOfScopeExternalCopies",{"LegalHold":{"checkpoint":"c"}},
        {"NotMeasured":{"layer":"l"}},{"FeatureDisabled":{"layer":"f"}},
        {"Unprovenanced":{"objects":3}},{"OverlappingSnapshotPinned":{"min_seq":9}}]"#;
    let gelesen: Vec<ErasureException> = serde_json::from_str(alt).unwrap();
    assert_eq!(
        gelesen,
        vec![
            ErasureException::OutOfScopeExternalCopies,
            ErasureException::LegalHold {
                checkpoint: "c".into()
            },
            ErasureException::NotMeasured { layer: "l".into() },
            ErasureException::FeatureDisabled { layer: "f".into() },
            ErasureException::Unprovenanced { objects: 3 },
            ErasureException::OverlappingSnapshotPinned { min_seq: 9 },
        ]
    );

    let neu = ErasureException::ExternalHardlink { files: 2 };
    let json = serde_json::to_string(&neu).unwrap();
    assert_eq!(json, r#"{"ExternalHardlink":{"files":2}}"#);
    assert_eq!(
        serde_json::from_str::<ErasureException>(&json).unwrap(),
        neu
    );
}
