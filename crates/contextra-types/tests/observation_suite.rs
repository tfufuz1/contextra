//! `B-47a`: Herkunft ist Pflicht und wird beim Bau geprüft (`D-188`, `INV-ROB-3`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use contextra_types::metadata::{is_reserved_metadata_key, CTX_FIELD_NAMES};
use contextra_types::{
    ClockKind, ContextraError, MemoryType, Observation, ObservationParts, ObservePriority, Origin,
    OriginParts, SourceKind, Trust,
};
use serde_json::json;

fn herkunft() -> OriginParts {
    OriginParts {
        source_kind: SourceKind::Sensor,
        source_id: "lidar-vorn".to_string(),
        clock_id: [7; 16],
        clock_kind: ClockKind::Boot,
        boot_epoch: 3,
        mono_ns: 1_000,
        wall_ns: None,
        trust: Trust::Perceived,
        confidence: None,
    }
}

fn beobachtung() -> ObservationParts {
    ObservationParts::new(
        Origin::try_from(herkunft()).unwrap(),
        ObservePriority::P2Observation,
        MemoryType::Episodic,
        "Hindernis links",
    )
}

fn abgelehnt<T: std::fmt::Debug>(r: Result<T, ContextraError>) {
    assert!(matches!(r, Err(ContextraError::InvalidInput(_))), "{r:?}");
}

#[test]
fn gueltige_herkunft_wird_uebernommen() {
    let grenze = i64::MAX as u64;
    let o = Origin::try_from(OriginParts {
        source_id: "a".repeat(128),
        boot_epoch: grenze,
        mono_ns: grenze,
        wall_ns: Some(i64::MIN),
        confidence: Some(1.0),
        ..herkunft()
    })
    .unwrap();
    assert_eq!(o.mono_ns, grenze);
    assert_eq!(o.wall_ns, Some(i64::MIN), "Weltzeit wird nie geklemmt");
}

#[test]
fn ungueltige_herkunft_wird_abgelehnt_statt_geklemmt() {
    let zu_gross = i64::MAX as u64 + 1;
    let kaputt: [fn(&mut OriginParts, u64); 9] = [
        |p, g| p.mono_ns = g,
        |p, g| p.boot_epoch = g,
        |p, _| p.source_id.clear(),
        |p, _| p.source_id = "a".repeat(129),
        |p, _| p.source_id = "a\nb".to_string(),
        |p, _| p.confidence = Some(1.5),
        |p, _| p.confidence = Some(-0.1),
        |p, _| p.confidence = Some(f32::NAN),
        |p, _| p.confidence = Some(f32::INFINITY),
    ];
    for aendern in kaputt {
        let mut p = herkunft();
        aendern(&mut p, zu_gross);
        abgelehnt(Origin::try_from(p));
    }
}

#[test]
fn schutz_braucht_menschliche_oder_systemherkunft() {
    for (trust, erlaubt) in [
        (Trust::Perceived, false),
        (Trust::Verified, false),
        (Trust::HumanProvided, true),
        (Trust::System, true),
    ] {
        let mut b = beobachtung();
        b.origin = Origin::try_from(OriginParts {
            trust,
            ..herkunft()
        })
        .unwrap();
        b.pinned = true;
        assert_eq!(Observation::try_from(b).is_ok(), erlaubt, "{trust:?}");
    }
}

#[test]
fn ungueltige_beobachtung_wird_abgelehnt() {
    let kaputt: [fn(&mut ObservationParts); 9] = [
        |b| {
            b.extra_metadata
                .insert("_ctx.trust".to_string(), json!("system"));
        },
        |b| {
            b.extra_metadata.insert("liste".to_string(), json!([1]));
        },
        |b| {
            b.extra_metadata.insert("objekt".to_string(), json!({}));
        },
        |b| {
            b.extra_metadata.insert("u".to_string(), json!(u64::MAX));
        },
        |b| b.vector = Some(Vec::new()),
        |b| b.vector = Some(vec![0.0, f32::NAN]),
        |b| b.place = Some(String::new()),
        |b| b.mission = Some("m".repeat(129)),
        |b| b.observation_id = Some("a\0".to_string()),
    ];
    for aendern in kaputt {
        let mut b = beobachtung();
        aendern(&mut b);
        abgelehnt(Observation::try_from(b));
    }

    let mut b = beobachtung();
    b.vector = Some(vec![0.5]);
    b.place = Some("halle-2".to_string());
    b.extra_metadata.insert("n".to_string(), json!(-4));
    b.extra_metadata.insert("f".to_string(), json!(0.25));
    let o = Observation::try_from(b).unwrap();
    assert_eq!(o.origin.source_id, "lidar-vorn");
}

#[test]
fn debug_zeigt_keine_inhalte() {
    let mut b = beobachtung();
    b.place = Some("geheimraum".to_string());
    b.extra_metadata
        .insert("feld".to_string(), json!("geheimwert"));
    let text = format!("{:?}", Observation::try_from(b).unwrap());
    for inhalt in ["Hindernis", "geheimraum", "geheimwert", "lidar-vorn"] {
        assert!(!text.contains(inhalt), "{inhalt} in {text}");
    }
}

#[test]
fn feldnamen_sind_reserviert_und_eindeutig() {
    assert!(CTX_FIELD_NAMES.iter().all(|k| is_reserved_metadata_key(k)));
    let verschieden: BTreeSet<_> = CTX_FIELD_NAMES.iter().collect();
    assert_eq!(verschieden.len(), CTX_FIELD_NAMES.len());
}

#[test]
fn gespeicherte_namen_entsprechen_d188() {
    assert_eq!(SourceKind::Perception.as_str(), "perception");
    assert_eq!(Trust::HumanProvided.as_str(), "human_provided");
    assert_eq!(ClockKind::Process.as_str(), "process");
    for (wert, name) in [
        (serde_json::to_value(SourceKind::Planner), "planner"),
        (serde_json::to_value(Trust::HumanProvided), "human_provided"),
        (serde_json::to_value(ClockKind::Boot), "boot"),
    ] {
        assert_eq!(wert.unwrap(), json!(name));
    }
}
