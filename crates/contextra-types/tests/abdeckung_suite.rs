//! Verhalten, das die Abdeckungsmessung als ungeprüft gezeigt hat: Anzeigetexte, stabile
//! Namen, Kennungs-Konversionen, Serde-Rundläufe und Randzweige.
#![allow(
    clippy::expect_used,
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]

use std::collections::BTreeSet;

use contextra_types::*;
use serde_json::json;

/// `Display` je Variante; die Texte erscheinen in Protokollen und Antworten.
fn anzeigen<T: std::fmt::Display>(faelle: &[(T, &str)]) {
    for (wert, text) in faelle {
        assert_eq!(wert.to_string(), *text);
    }
}

#[test]
fn anzeigetexte_sind_stabil() {
    anzeigen(&[
        (TargetKind::Document, "Document"),
        (TargetKind::Subject, "Subject"),
        (TargetKind::Collection, "Collection"),
        (TargetKind::Tenant, "Tenant"),
        (TargetKind::DocumentReplace, "DocumentReplace"),
        (TargetKind::Superseded, "Superseded"),
    ]);
    anzeigen(&[
        (ErasureIoStage::Scan, "scan"),
        (ErasureIoStage::Rewrite, "rewrite"),
        (ErasureIoStage::Sync, "sync"),
        (ErasureIoStage::Swap, "swap"),
        (ErasureIoStage::Unlink, "unlink"),
        (ErasureIoStage::Reserve, "reserve"),
        (ErasureIoStage::QuarantineSyncDir, "quarantine_sync_dir"),
    ]);
    anzeigen(&[
        (PendingListDefect::Truncated, "truncated"),
        (PendingListDefect::BadMagic, "bad_magic"),
        (PendingListDefect::InvalidPayload, "invalid_payload"),
        (PendingListDefect::MissingCrc, "missing_crc"),
        (PendingListDefect::CrcMismatch, "crc_mismatch"),
        (PendingListDefect::HeaderError, "header_error"),
        (PendingListDefect::InvalidUtf8, "invalid_utf8"),
        (PendingListDefect::UnsafePath, "unsafe_path"),
        (PendingListDefect::TrailingBytes, "trailing_bytes"),
    ]);
    anzeigen(&[
        (DurabilityMode::Synced, "synced"),
        (DurabilityMode::Buffered, "buffered"),
        (DurabilityMode::MemoryOnly, "memory-only"),
    ]);
    anzeigen(&[
        (Signal::Vector, "Vector"),
        (Signal::Text, "Text"),
        (Signal::Graph, "Graph"),
    ]);
    anzeigen(&[(TenantId::SYSTEM, "TenantId(0)")]);
    anzeigen(&[(CollectionId::new(2), "CollectionId(2)")]);
    anzeigen(&[(DocId::new(3), "DocId(3)")]);
    anzeigen(&[(TxId::new(4), "TxId(4)")]);
    anzeigen(&[(EntityId::new(5).expect("ungleich null"), "EntityId(5)")]);
    anzeigen(&[(GenerationId(6), "6")]);
    anzeigen(&[(CatalogColId(7), "7")]);
    anzeigen(&[(ChunkSlot(8), "8")]);
    anzeigen(&[(CollectionName::try_new("a-b").expect("gültig"), "a-b")]);
}

#[test]
fn metadaten_namen_entsprechen_der_serde_form() {
    for art in [
        SourceKind::Sensor,
        SourceKind::Perception,
        SourceKind::User,
        SourceKind::Operator,
        SourceKind::Planner,
        SourceKind::System,
    ] {
        assert_eq!(json!(art), json!(art.as_str()));
    }
    for stufe in [
        Trust::Perceived,
        Trust::HumanProvided,
        Trust::Verified,
        Trust::System,
    ] {
        assert_eq!(json!(stufe), json!(stufe.as_str()));
    }
    for uhr in [ClockKind::Boot, ClockKind::Process] {
        assert_eq!(json!(uhr), json!(uhr.as_str()));
    }
    for art in [
        MemoryType::Episodic,
        MemoryType::Semantic,
        MemoryType::Procedural,
        MemoryType::Working,
    ] {
        assert_eq!(json!(art), json!(art.as_metadata_key()));
    }
    assert!(matches!(
        MemoryType::Procedural.default_decay(),
        DecayFunction::StepFloor {
            access_count_floor: 50,
            ..
        }
    ));
}

#[test]
fn kennungen_konvertieren_verlustfrei() {
    assert_eq!(CatalogColId(1).as_u32(), 1);
    assert_eq!(CatalogColId(1).next(), Some(CatalogColId(2)));
    assert_eq!(CatalogColId(u32::MAX).next(), None);
    assert_eq!(ChunkSlot::ZERO.next(), Some(ChunkSlot(1)));
    assert_eq!(ChunkSlot(u32::MAX).next(), None);
    assert_eq!(ChunkSlot(9).as_u32(), 9);
    assert_eq!(
        ChunkSlot::from_be_bytes(ChunkSlot(9).to_be_bytes()),
        ChunkSlot(9)
    );
    assert_eq!(GenerationId::INITIAL.next(), Some(GenerationId(1)));
    assert_eq!(GenerationId(u64::MAX).next(), None);
    assert_eq!(GenerationId(3).as_u64(), 3);
    assert_eq!(
        CommitSeq::from_wire(1).checked_add(2),
        Some(CommitSeq::from_wire(3))
    );
    assert_eq!(CommitSeq::from_wire(u64::MAX).checked_add(1), None);
    assert_eq!(Seq::new(4).as_u64(), 4);
    assert_eq!(Timestamp::new(5).as_u64(), 5);
    assert_eq!(Timestamp::from_micros(6).as_micros(), 6);
    assert_eq!(ErasureId::new([1; 16]).as_bytes(), &[1; 16]);

    assert_eq!(TenantId::try_from(2).map(TenantId::inner).ok(), Some(2));
    assert!(TenantId::try_from(0).is_err());
    assert_eq!(CollectionId::from(3).inner(), 3);
    assert!(CollectionId::try_new(0).is_err());
    assert_eq!(DocId::from(4).inner(), 4);
    let name = "a".to_string();
    assert_eq!(
        CollectionName::try_from(name).expect("gültig").as_str(),
        "a"
    );
    let eins = EntityId::from_doc_id(DocId::new(1)).expect("ungleich null");
    assert_eq!(eins.get(), 1);
    assert_eq!(eins.as_bytes(), b"1");
    assert_eq!(EntityId::from_doc_id(DocId::MIN), None);
    assert!(EntityId::from_key("").is_err());
    assert!(DocId::from_key("").is_err());
    assert_eq!(
        EntityId::from_key("k").map(EntityId::inner).ok(),
        DocId::from_key("k").map(DocId::inner).ok()
    );

    let tenant = TenantRef::try_new(vec![1, 2]).expect("gültig");
    assert_eq!(tenant.as_bytes(), [1, 2]);
    assert_eq!(format!("{tenant:?}"), "TenantRef([REDACTED 2 bytes])");
    assert_eq!(tenant.into_inner(), vec![1, 2]);
    assert!(DocKey::try_new(Vec::new()).is_err());
    assert!(SubjectRef::try_new(vec![0; MAX_REF_LEN + 1]).is_err());
    assert!(CollectionRef::try_from(vec![1]).is_ok());
    assert!(OperatorRef::try_from(vec![1]).is_ok());
}

#[test]
fn token_budget_behaelt_stand_ueber_klon_und_serde() {
    let budget = TokenBudget::new(100, 0).with_reserved(10, 5);
    budget.consume(20);
    let klon = budget.clone();
    assert_eq!(klon, budget);
    klon.consume(1);
    assert_ne!(klon, budget);
    let json = serde_json::to_string(&budget).expect("serialisierbar");
    let gelesen: TokenBudget = serde_json::from_str(&json).expect("lesbar");
    assert_eq!(gelesen, budget);
    assert_eq!(gelesen.available(), 65);

    let standard = TokenBudget::default();
    assert_eq!(standard.effective_limit(), 8_192 * 4 / 5);
    assert_eq!(standard.consumed(), 0);
    assert_eq!(ResourceBudget::default().memory_limit, 2 << 30);
    let tracker = ResourceTracker::default();
    assert_eq!(tracker.budget().memory_limit, 2 << 30);
}

#[test]
fn verfall_und_gewicht_an_den_raendern() {
    assert_eq!(ImportanceScore::default().value(), 0.5);
    let (start, spaeter) = (TxId::new(1), TxId::new(5));
    let stufe = DecayFunction::StepFloor {
        half_life_tx: 0,
        access_count_floor: 3,
    };
    assert_eq!(stufe.decay_factor(start, spaeter, 0), 0.0);
    assert_eq!(stufe.decay_factor(start, spaeter, 3), 0.5);
    let uhr = DecayFunction::WallClockExponential { half_life_secs: 0 };
    assert_eq!(uhr.decay_factor_wallclock(1, 2, start, spaeter, 0), 0.0);
    // Ohne Wanduhr bleibt der Wert unverändert.
    assert_eq!(uhr.decay_factor(start, spaeter, 0), 1.0);
}

#[test]
fn filtervergleiche_an_den_typgrenzen() {
    let meta = json!({"gross": 1e40, "klein": -1e40, "halb": 2.5, "minus": -2.5,
                      "zwei": 2, "name": "b", "liste": [1, 2]});
    let gt = |f: &str, v: serde_json::Value| {
        FilterExpr::Gt {
            field: f.into(),
            value: v,
        }
        .evaluate(&meta)
    };
    assert!(gt("gross", json!(u64::MAX)));
    assert!(!gt("klein", json!(i64::MIN)));
    assert!(gt("halb", json!(2)));
    assert!(!gt("minus", json!(-2)));
    assert!(gt("zwei", json!(1.5)));
    assert!(!gt("zwei", json!(2.0)));
    assert!(gt("name", json!("a")));
    assert!(!gt("name", json!(1)));
    assert!(!gt("fehlt", json!(1)));
    for fehlend in [
        FilterExpr::Gte {
            field: "fehlt".into(),
            value: json!(1),
        },
        FilterExpr::Lt {
            field: "fehlt".into(),
            value: json!(1),
        },
        FilterExpr::Lte {
            field: "fehlt".into(),
            value: json!(1),
        },
        FilterExpr::In {
            field: "fehlt".into(),
            values: vec![json!(1)],
        },
        FilterExpr::NotIn {
            field: "liste".into(),
            values: vec![json!(2.0)],
        },
    ] {
        assert!(!fehlend.evaluate(&meta), "{fehlend:?}");
    }

    // Die Grenze gilt auch im rechten Teilbaum.
    let blatt = FilterExpr::Exists {
        field: "a".into(),
        exists: true,
    };
    let lang = FilterExpr::In {
        field: "a".into(),
        values: vec![json!(0); MAX_FILTER_VALUES + 1],
    };
    let rechts = FilterExpr::Or(Box::new(blatt), Box::new(lang));
    assert!(rechts.validate_bounds().is_err());
}

#[test]
fn herkunftstext_ohne_gewichte() {
    assert_eq!(
        ProvenanceRecord::default().explain_human_readable(),
        "Keine Treffersignale für dieses Dokument vorhanden."
    );
    let nur_rang = ProvenanceRecord {
        signal_ranks: [("graph".to_string(), 1), ("rerank".to_string(), 2)].into(),
        coherence_bonus: -0.5,
        ..Default::default()
    };
    let text = nur_rang.explain_human_readable();
    for teil in ["Graph-Traversierung", "Rerank-Bewertung", "50 %", "-0.50"] {
        assert!(text.contains(teil), "{teil} fehlt: {text}");
    }
    let mit_bonus = ProvenanceRecord {
        coherence_bonus: 0.25,
        ..nur_rang
    };
    assert!(mit_bonus.explain_human_readable().contains("+0.25"));
}

#[test]
fn loeschziele_und_zustaende() {
    let sammlung = EraseTarget::Collection {
        tenant: TenantId::SYSTEM,
        collection: "c".into(),
    };
    let mandant = EraseTarget::Tenant {
        tenant: TenantId::SYSTEM,
    };
    assert_eq!(sammlung.kind(), TargetKind::Collection);
    assert_eq!(mandant.kind(), TargetKind::Tenant);
    assert_eq!(sammlung.tenant(), mandant.tenant());
    assert_eq!(format!("{mandant:?}"), "EraseTarget::Tenant { tenant: 0 }");
    assert_eq!(ErasureState::Gating.reached(), Guarantee::NONE);
    let quelle = ContextraError::Internal("x".into());
    let fehler = ErasureError::from((ErasureIoStage::Sync, &quelle));
    assert!(matches!(
        fehler,
        ErasureError::IoStage { os_errno: None, .. }
    ));
}

#[test]
fn kleine_konstruktoren_und_standardwerte() {
    let mut schreiber = ByteWriter::with_capacity(8);
    assert!(schreiber.is_empty());
    schreiber.u8(1);
    assert_eq!((schreiber.len(), schreiber.is_empty()), (1, false));
    let treffer = ScoredDocument::new(DocId::new(1), 0.5);
    assert_eq!((treffer.doc_id, treffer.score), (DocId::new(1), 0.5));
    let ppr: PprConfig = serde_json::from_value(json!({
        "damping_factor": 0.5, "max_iterations": 1, "convergence_epsilon": 0.1
    }))
    .expect("lesbar");
    assert!(ppr.warn_on_non_convergence);
    assert_eq!(PprConfig::default().max_iterations, 100);
    assert_eq!(AutoExtractionMode::default(), AutoExtractionMode::Enabled);
    for kaputt in [json!("zz"), json!("z".repeat(64))] {
        let zustand = json!({"tx": 1, "graph_hash": kaputt});
        assert!(serde_json::from_value::<WorkflowState>(zustand).is_err());
    }
    let falsche_dimension = DistanceMetric::Cosine.compute(&[1.0], &[1.0, 2.0]);
    assert!(falsche_dimension.is_err());
    let segment = ContextraError::wal_corruption_at(3, 4, "x").to_string();
    assert!(segment.contains("segment 3 at offset 4"), "{segment}");
    let signale: BTreeSet<_> = [DegradedSignal::Graph, DegradedSignal::IndexCatchingUp].into();
    assert_eq!(signale.len(), 2);
}

#[test]
fn kontextpraefix_steht_vor_dem_inhalt() {
    let mut chunk = ContextChunk {
        doc_id: DocId::new(1),
        content: "inhalt".into(),
        relevance: 0.0,
        token_count: 2,
        metadata: None,
        contextual_prefix: None,
        links: Vec::new(),
    };
    for leer in [None, Some(String::new())] {
        chunk.contextual_prefix = leer;
        assert_eq!(chunk.combined_text_owned(), "inhalt");
        assert_eq!(chunk.combined_token_count(), 2);
        assert!(!chunk.has_context_prefix());
    }
    chunk.contextual_prefix = Some("davor".into());
    assert_eq!(chunk.combined_text_owned(), "davor\n\ninhalt");
    assert!(chunk.has_context_prefix());
}

#[test]
fn nicht_endliche_vektoren_und_zu_breite_filter_werden_abgelehnt() {
    for wert in [f32::NAN, f32::INFINITY] {
        assert!(DistanceMetric::DotProduct.compute(&[wert], &[1.0]).is_err());
        assert!(DistanceMetric::Euclidean.compute(&[1.0], &[wert]).is_err());
    }
    // Ausgeglichener Baum: Die Knotengrenze greift lange vor der Tiefengrenze.
    let mut baum = FilterExpr::Exists {
        field: "a".into(),
        exists: true,
    };
    while baum.validate_bounds().is_ok() {
        baum = FilterExpr::And(Box::new(baum.clone()), Box::new(baum));
    }
    let fehler = baum.validate_bounds().expect_err("zu viele Knoten");
    assert!(fehler.to_string().contains("node count"), "{fehler}");
}

#[test]
#[allow(deprecated)]
fn veraltete_zugriffe_liefern_denselben_wert() {
    assert_eq!(CollectionId::new(1).as_u64(), 1);
    assert_eq!(DocId::new(2).as_u64(), 2);
    assert_eq!(EntityId::new(3).map(EntityId::as_u64), Some(3));
    assert_eq!(TxId::new(4).as_u64(), 4);
    assert_eq!(TenantId::new(5).as_u64(), 5);
}

#[test]
fn kontextfenster_zeigt_die_inhalte_zeilenweise() {
    let chunk = |content: &str| ContextChunk {
        doc_id: DocId::new(1),
        content: content.into(),
        relevance: 0.0,
        token_count: 1,
        metadata: None,
        contextual_prefix: None,
        links: Vec::new(),
    };
    let fenster = ContextWindow {
        chunks: vec![chunk("a"), chunk("b")],
        total_tokens: 2,
        truncated: false,
    };
    assert_eq!(fenster.to_string(), "a\nb");
}

#[test]
fn distanz_ausserhalb_von_f32_ist_ein_fehler() {
    assert!(DistanceMetric::Euclidean
        .compute(&[f32::MAX], &[f32::MIN])
        .is_err());
}
