#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use super::*;

fn sample() -> FusedFlushArtifacts {
    let segment = |kind, file: &str| SegmentRef {
        kind,
        tenant: TenantId::try_new(7).unwrap(),
        col: CatalogColId(3),
        gen: GenerationId(2),
        slot_lo: 1,
        slot_hi: 9,
        file: file.to_owned(),
        blake3_prefix: [5; 8],
        len: 4096,
    };
    FusedFlushArtifacts {
        segments: vec![
            segment(crate::csg2::Csg2Kind::Vector, "vec-a.csg"),
            SegmentRef {
                tenant: TenantId::SYSTEM,
                ..segment(crate::csg2::Csg2Kind::Text, "txt-b.csg")
            },
        ],
        hnsw_snapshots: vec![(9, "hnsw-c.snap".to_owned())],
    }
}

fn is_damage<T: std::fmt::Debug>(result: Result<T>) -> bool {
    matches!(result, Err(ContextraError::SegmentCorrupt(_)))
}

#[test]
fn roundtrip() {
    let seq = CommitSeq::from_wire(41);
    for artifacts in [FusedFlushArtifacts::default(), sample()] {
        let bytes = encode(seq, &artifacts).unwrap();
        assert_eq!(decode(&bytes).unwrap(), (seq, artifacts));
    }
}

#[test]
fn every_shortened_or_extended_value_is_damage() {
    let mut bytes = encode(CommitSeq::ZERO, &sample()).unwrap();
    for len in 0..bytes.len() {
        assert!(is_damage(decode(&bytes[..len])), "Länge {len}");
    }
    bytes.push(0);
    assert!(is_damage(decode(&bytes)));
}

/// Eine gefälschte Anzahl darf nichts reservieren, was die Datei nicht hergibt.
#[test]
fn forged_counts_are_damage() {
    let empty = encode(CommitSeq::ZERO, &FusedFlushArtifacts::default()).unwrap();
    for at in [9, 13] {
        let mut forged = empty.clone();
        forged[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(is_damage(decode(&forged)), "Zähler bei {at}");
    }
}

#[test]
fn names_stay_inside_the_store() {
    for name in ["", ".", "..", "../x", "a/b", "a\\b", "a\0b"] {
        let artifacts = FusedFlushArtifacts {
            hnsw_snapshots: vec![(1, name.to_owned())],
            ..FusedFlushArtifacts::default()
        };
        assert!(encode(CommitSeq::ZERO, &artifacts).is_err(), "{name:?}");
    }
    let mut bytes = encode(CommitSeq::ZERO, &sample()).unwrap();
    let at = bytes.windows(6).position(|w| w == b"hnsw-c").unwrap();
    bytes[at] = b'/';
    assert!(is_damage(decode(&bytes)));
}

#[test]
fn unknown_version_or_kind_is_refused() {
    let mut bytes = encode(CommitSeq::ZERO, &sample()).unwrap();
    bytes[0] = 2;
    assert!(matches!(
        decode(&bytes),
        Err(ContextraError::UnsupportedStoreVersion { .. })
    ));
    bytes[0] = VERSION;
    bytes[13] = 0xEE;
    assert!(is_damage(decode(&bytes)));
}

#[test]
fn reversed_slot_range_is_damage() {
    let mut artifacts = sample();
    artifacts.segments[0].slot_lo = 10;
    let bytes = encode(CommitSeq::ZERO, &artifacts).unwrap();
    assert!(is_damage(decode(&bytes)));
}
