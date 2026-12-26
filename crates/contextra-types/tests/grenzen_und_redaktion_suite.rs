//! Grenzwerte, Fehlerabbildung und inhaltsfreie `Debug`-Ausgaben (`B-109` bis `B-113`).
#![allow(
    clippy::expect_used,
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]

use contextra_types::{
    BudgetStrategy, ContextChunk, ContextraError, DeploymentProfile, DocId, Edge, Embedding,
    Entity, EntityId, ErasureError, ErrorClass, FilterExpr, LayerErrorKind, ProfileId,
    ResourceBudget, ResourceTracker, TokenBudget, TxId, WorkflowState,
};
use serde_json::json;

#[test]
fn layer_fehler_behalten_layer_und_klasse() {
    let faelle = [
        (LayerErrorKind::Retryable, ErrorClass::Internal),
        (LayerErrorKind::Permanent, ErrorClass::Internal),
        (LayerErrorKind::Poisoned, ErrorClass::Internal),
        (LayerErrorKind::ScopeViolation, ErrorClass::Input),
        (LayerErrorKind::Cancelled, ErrorClass::Conflict),
    ];
    for (kind, klasse) in faelle {
        let fehler = ContextraError::from(ErasureError::Layer {
            layer: "vektor".into(),
            kind,
        });
        assert_eq!(fehler.class(), klasse, "{kind:?}");
        let text = fehler.to_string();
        assert!(
            text.contains("vektor") && text.contains(&format!("{kind:?}")),
            "{text}"
        );
    }
}

#[test]
fn debug_ausgaben_zeigen_keine_inhalte() {
    const GEHEIM: &str = "mustermann";
    let filter = FilterExpr::Not(Box::new(FilterExpr::And(
        Box::new(FilterExpr::Eq {
            field: "name".into(),
            value: json!(GEHEIM),
        }),
        Box::new(FilterExpr::Or(
            Box::new(FilterExpr::In {
                field: "tags".into(),
                values: vec![json!(GEHEIM), json!(GEHEIM)],
            }),
            Box::new(FilterExpr::Exists {
                field: "alter".into(),
                exists: true,
            }),
        )),
    )));
    let text = format!("{filter:?}");
    assert!(!text.contains(GEHEIM), "{text}");
    for teil in [
        "Not",
        "And",
        "Or",
        "Eq",
        "name",
        "In",
        "values: 2",
        "Exists",
    ] {
        assert!(text.contains(teil), "{teil} fehlt: {text}");
    }
    for blatt in [
        FilterExpr::Ne {
            field: "f".into(),
            value: json!(GEHEIM),
        },
        FilterExpr::Gt {
            field: "f".into(),
            value: json!(GEHEIM),
        },
        FilterExpr::Gte {
            field: "f".into(),
            value: json!(GEHEIM),
        },
        FilterExpr::Lt {
            field: "f".into(),
            value: json!(GEHEIM),
        },
        FilterExpr::Lte {
            field: "f".into(),
            value: json!(GEHEIM),
        },
        FilterExpr::NotIn {
            field: "f".into(),
            values: vec![json!(GEHEIM)],
        },
    ] {
        assert!(!format!("{blatt:?}").contains(GEHEIM));
    }

    let vektor = format!("{:?}", Embedding::new(vec![0.123_456, 0.5]));
    assert!(
        vektor.contains("dim: 2") && !vektor.contains("0.123"),
        "{vektor}"
    );

    let von = EntityId::new(1).expect("ungleich null");
    let nach = EntityId::new(2).expect("ungleich null");
    let mut entitaet = Entity::new(von, GEHEIM, GEHEIM);
    entitaet.attributes.insert(GEHEIM.into(), json!(GEHEIM));
    let kante = Edge::new(von, nach, GEHEIM);
    for text in [format!("{entitaet:?}"), format!("{kante:?}")] {
        assert!(!text.contains(GEHEIM), "{text}");
    }
}

#[test]
fn profile_id_lehnt_unbekannte_werte_auch_beim_deserialisieren_ab() {
    for profil in [
        DeploymentProfile::Micro,
        DeploymentProfile::Edge,
        DeploymentProfile::Standard,
        DeploymentProfile::Regulated,
    ] {
        let id = ProfileId::from(profil);
        let json = serde_json::to_string(&id).expect("serialisierbar");
        assert_eq!(serde_json::from_str::<ProfileId>(&json).ok(), Some(id));
        assert_eq!(DeploymentProfile::from(id), profil);
    }
    for unbekannt in ["0", "5", "99"] {
        assert!(serde_json::from_str::<ProfileId>(unbekannt).is_err());
    }
}

#[test]
fn token_anzahl_saettigt_statt_ueberzulaufen() {
    let chunk = ContextChunk {
        doc_id: DocId::new(1),
        content: String::new(),
        relevance: 0.0,
        token_count: usize::MAX,
        metadata: None,
        contextual_prefix: Some("praefix!".into()),
        links: Vec::new(),
    };
    assert_eq!(chunk.combined_token_count(), usize::MAX);
}

#[test]
fn anteile_stimmen_auch_nahe_der_typgrenze() {
    for limit in [0, 1, 7, 19, 20, 8_192, usize::MAX / 2, usize::MAX] {
        let breit = limit as u128;
        let budget = |s| {
            TokenBudget::new(limit, 0)
                .with_strategy(s)
                .effective_limit() as u128
        };
        assert_eq!(budget(BudgetStrategy::Conservative), breit * 4 / 5);
        assert_eq!(budget(BudgetStrategy::Aggressive), breit * 19 / 20);
    }
}

#[test]
fn speichergrenze_u64_max_bleibt_korrekt() {
    let tracker = ResourceTracker::new(ResourceBudget {
        memory_limit: u64::MAX,
    });
    tracker.consume_memory(u64::MAX / 2).expect("passt");
    // Früher: Schwelle `MAX / 100`, also „keine Kapazität“ schon bei halber Belegung.
    assert!(tracker.has_memory_capacity());
    assert!(matches!(
        tracker.consume_memory(u64::MAX),
        Err(ContextraError::MemoryBudgetExceeded { .. })
    ));
    assert_eq!(tracker.memory_used(), u64::MAX / 2);
}

#[test]
fn erschoepftes_token_budget_ist_eine_grenze_und_kein_interner_fehler() {
    let budget = TokenBudget::new(100, 0);
    let fehler = budget.reserve(101).map(|_| ()).expect_err("zu viel");
    assert!(
        matches!(fehler, ContextraError::LimitExceeded(_)),
        "{fehler:?}"
    );
    assert_eq!(fehler.class(), ErrorClass::Input);
    assert_eq!(budget.consumed(), 0);
}

#[test]
fn graph_hash_nimmt_nur_hexziffern() {
    let zustand = WorkflowState {
        tx: TxId::new(1),
        graph_hash: [0x05; 32],
    };
    let json = serde_json::to_string(&zustand).expect("serialisierbar");
    assert_eq!(
        serde_json::from_str::<WorkflowState>(&json).ok(),
        Some(zustand)
    );
    let vorzeichen = json.replace("05", "+5");
    assert!(serde_json::from_str::<WorkflowState>(&vorzeichen).is_err());
}
