//! Integrations-Testsuite für Serde-Roundtrips über alle Domänentypen.
//! Testet JSON-Serialisierung auf Byte-Exaktheit und Fehlertoleranz.

//! Exhaustive Serde roundtrip and invalid payload rejection test suite for `contextra-types`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use contextra_types::error::StepId;
use contextra_types::*;
use std::sync::Arc;

#[test]
/// Prüft die JSON-Serialisierung und -Deserialisierung aller numerischen Identifikatoren.
fn test_exhaustive_serde_json_strings_and_bytes() {
    let tenant = TenantId::try_new(999).unwrap();
    let json_t = serde_json::to_string(&tenant).unwrap();
    assert_eq!(json_t, "999");
    assert_eq!(serde_json::from_str::<TenantId>("999").unwrap(), tenant);
    assert_eq!(
        serde_json::from_str::<TenantId>("0").unwrap(),
        TenantId::SYSTEM
    );

    let collection = CollectionId::try_new(500).unwrap();
    let json_c = serde_json::to_string(&collection).unwrap();
    assert_eq!(json_c, "500");
    assert_eq!(
        serde_json::from_str::<CollectionId>("500").unwrap(),
        collection
    );

    let doc = DocId::new(123456789);
    let json_d = serde_json::to_string(&doc).unwrap();
    assert_eq!(json_d, "123456789");
    assert_eq!(serde_json::from_str::<DocId>("123456789").unwrap(), doc);

    let entity_id = EntityId::try_new(987654321).unwrap();
    let json_e = serde_json::to_string(&entity_id).unwrap();
    assert_eq!(json_e, "987654321");
    assert_eq!(
        serde_json::from_str::<EntityId>("987654321").unwrap(),
        entity_id
    );

    let tx = TxId::new(100000);
    let json_tx = serde_json::to_string(&tx).unwrap();
    assert_eq!(json_tx, "100000");
    assert_eq!(serde_json::from_str::<TxId>("100000").unwrap(), tx);

    let step = StepId::new(12);
    let json_step = serde_json::to_string(&step).unwrap();
    assert_eq!(json_step, "12");
    assert_eq!(serde_json::from_str::<StepId>("12").unwrap(), step);
}

#[test]
/// Prüft, dass fehlerhaft formatierte JSON-Eingaben und unbekannte Enum-Werte strikt abgewiesen werden.
fn test_serde_invalid_json_payloads_rejected() {
    // Malformed JSON strings
    assert!(serde_json::from_str::<TenantId>("invalid_num").is_err());
    assert!(serde_json::from_str::<CollectionId>("\"abc\"").is_err());
    assert!(serde_json::from_str::<DocId>("null").is_err());
    assert!(serde_json::from_str::<TxId>("[]").is_err());
    assert!(serde_json::from_str::<StepId>("{}").is_err());

    // Invalid enum variants
    assert!(serde_json::from_str::<DistanceMetric>("\"UnknownMetric\"").is_err());
    assert!(serde_json::from_str::<MemoryType>("\"UnknownType\"").is_err());
    assert!(serde_json::from_str::<LinkRelation>("\"NonExistent\"").is_err());
    assert!(serde_json::from_str::<Signal>("\"InvalidSignal\"").is_err());
    assert!(serde_json::from_str::<OnSignalFailure>("\"InvalidPolicy\"").is_err());
}

#[test]
/// Prüft die JSON-Serialisierung komplex geschachtelter Strukturen wie `ContextWindow`.
fn test_serde_complex_nested_structures() {
    let chunk = ContextChunk {
        doc_id: DocId::new(101),
        content: "Chunk text".to_string(),
        relevance: 0.99,
        token_count: 15,
        metadata: Some(serde_json::json!({"tags": ["rust", "database"]})),
        contextual_prefix: Some("Overview".to_string()),
        links: vec![MemoryLink {
            target: DocId::new(202),
            relation: LinkRelation::Elaborates,
            created_at_tx: TxId::new(5),
        }],
    };

    let window = ContextWindow {
        chunks: vec![chunk],
        total_tokens: 15,
        truncated: false,
    };

    let window_json = serde_json::to_string(&window).unwrap();
    let window_deser: ContextWindow = serde_json::from_str(&window_json).unwrap();
    assert_eq!(window_deser.chunks.len(), 1);
    assert_eq!(
        window_deser
            .chunks
            .first()
            .unwrap()
            .links
            .first()
            .unwrap()
            .relation,
        LinkRelation::Elaborates
    );
}

#[test]
/// Prüft die hexadezimale Serialisierung des 32-Byte-Hashes in `WorkflowState`.
fn test_workflow_state_hex_serialization() {
    let hash = [0x12u8; 32];
    let state = WorkflowState {
        tx: TxId::new(42),
        graph_hash: hash,
    };

    let json = serde_json::to_string(&state).unwrap();
    assert!(json.contains("1212121212121212121212121212121212121212121212121212121212121212"));

    let deser: WorkflowState = serde_json::from_str(&json).unwrap();
    assert_eq!(deser.graph_hash, hash);
    assert_eq!(deser.tx, TxId::new(42));
}

#[test]
/// Prüft die Serialisierung von Entitäts-Attributen in einer `BTreeMap`.
fn test_entity_and_edge_attribute_maps() {
    let mut attrs = std::collections::BTreeMap::new();
    attrs.insert("level".to_string(), serde_json::json!(5));
    attrs.insert("active".to_string(), serde_json::json!(true));

    let entity = Entity {
        id: EntityId::try_new(1).unwrap(),
        name: Arc::from("Agent Alpha"),
        entity_type: Arc::from("SystemAgent"),
        attributes: attrs,
    };

    let json = serde_json::to_string(&entity).unwrap();
    let deser: Entity = serde_json::from_str(&json).unwrap();
    assert_eq!(deser.id, EntityId::try_new(1).unwrap());
    assert_eq!(deser.attributes.get("level"), Some(&serde_json::json!(5)));
}

/// `Debug` landet in Protokollen: weder Inhalt noch Metadaten oder Anfragetext dürfen darin stehen.
#[test]
fn debug_ausgaben_enthalten_keine_dokumentinhalte() {
    let chunk = contextra_types::ContextChunk {
        doc_id: contextra_types::DocId::new(7),
        content: "Kontonummer GEHEIM-INHALT".into(),
        relevance: 0.5,
        token_count: 3,
        metadata: Some(serde_json::json!({"mail": "GEHEIM-METADATEN"})),
        contextual_prefix: Some("GEHEIM-PREFIX".into()),
        links: Vec::new(),
    };
    let rewrite = contextra_types::QueryRewriteOutput::new(
        Some("GEHEIM-TEXTANFRAGE".into()),
        Some("GEHEIM-SEMANTIK".into()),
        vec!["GEHEIM-ANKER".into()],
    );
    let entry = contextra_types::ScoredEntry {
        id: "x".into(),
        final_score: 1.0,
        metadata: Some(serde_json::json!({"n": "GEHEIM-EINTRAG"})),
    };
    let ausgabe = format!("{chunk:?} {chunk:#?} {rewrite:?} {entry:?}");
    assert!(!ausgabe.contains("GEHEIM"), "{ausgabe}");
    assert!(ausgabe.contains("doc_id"), "{ausgabe}");
}
