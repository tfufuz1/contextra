//! Kodierer `CGE3`/`CGP3` (graph `G3`, `F1.5`, `D-33`, `D-134`).
//!
//! Golden-Fixtures frieren das Byte-Layout ein; ein Roundtrip-Proptest prüft beliebige Werte;
//! Altformate (bincode, rohes `f32`) und unbekannte Versionen ergeben `Incompatible`.

#![allow(clippy::indexing_slicing)] // Testcode: Byte-Positionen der Golden-Fixtures
#![allow(clippy::useless_conversion)] // `u64 → DocId`: nur mit `docid-128` eine echte Umwandlung

use contextra_graph::codec::{
    decode_edge_payload, decode_entity, encode_edge_payload, encode_entity, CodecError, EDGE_MAGIC,
    ENTITY_MAGIC,
};
use contextra_graph::csr::PersistedEdgePayload;
use contextra_types::{DocId, Entity, EntityId};
use proptest::prelude::*;

/// `CGE3` · v1 · id=0x0102 · name "ab" · typ "T".
const GOLDEN_ENTITY: &[u8] = &[
    b'C', b'G', b'E', b'3', 1, //
    0x02, 0x01, 0, 0, 0, 0, 0, 0, //
    2, 0, 0, 0, b'a', b'b', //
    1, 0, 0, 0, b'T',
];

/// `CGP3` · v1 · w=0.5 · doc=Some(7) · von=Some(-1) · bis=None.
const GOLDEN_EDGE: &[u8] = &[
    b'C', b'G', b'P', b'3', 1, //
    0x00, 0x00, 0x00, 0x3F, //
    1, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    1, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, //
    0,
];

fn golden_payload() -> PersistedEdgePayload {
    PersistedEdgePayload {
        weight: 0.5,
        source_doc_id: Some(DocId::new(7)),
        business_valid_from: Some(-1),
        business_valid_to: None,
    }
}

#[test]
fn g3_golden_entity() {
    let e = Entity::new(EntityId::new(0x0102), "ab", "T");
    assert_eq!(encode_entity(&e).unwrap(), GOLDEN_ENTITY);
    let back = decode_entity(GOLDEN_ENTITY).unwrap();
    assert_eq!(back.id, e.id);
    assert_eq!(&*back.name, "ab");
    assert_eq!(&*back.entity_type, "T");
}

#[test]
fn g3_golden_edge() {
    assert_eq!(encode_edge_payload(&golden_payload()), GOLDEN_EDGE);
    assert_eq!(decode_edge_payload(GOLDEN_EDGE).unwrap(), golden_payload());
}

#[test]
fn g3_altformat_und_fremde_version_inkompatibel() {
    // Altformat: rohes bincode-f32 (4 Byte) und ein bincode-Entity ohne Magic.
    assert!(matches!(
        decode_edge_payload(&0.75f32.to_le_bytes()),
        Err(CodecError::Incompatible(_))
    ));
    assert!(matches!(
        decode_entity(&[1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0]),
        Err(CodecError::Incompatible(_))
    ));
    let mut v2 = GOLDEN_EDGE.to_vec();
    v2[4] = 2;
    assert!(matches!(
        decode_edge_payload(&v2),
        Err(CodecError::Incompatible(_))
    ));
    let mut v2 = GOLDEN_ENTITY.to_vec();
    v2[4] = 2;
    assert!(matches!(
        decode_entity(&v2),
        Err(CodecError::Incompatible(_))
    ));
    assert_eq!(&ENTITY_MAGIC, b"CGE3");
    assert_eq!(&EDGE_MAGIC, b"CGP3");
}

#[test]
fn g3_defekte_datensaetze_sind_corrupt() {
    // Jede Kürzung ist defekt, nie still akzeptiert.
    for n in 5..GOLDEN_EDGE.len() {
        assert!(
            matches!(
                decode_edge_payload(&GOLDEN_EDGE[..n]),
                Err(CodecError::Corrupt(_))
            ),
            "n={n}"
        );
    }
    for n in 5..GOLDEN_ENTITY.len() {
        assert!(
            matches!(
                decode_entity(&GOLDEN_ENTITY[..n]),
                Err(CodecError::Corrupt(_))
            ),
            "n={n}"
        );
    }
    // Überzählige Bytes.
    let mut lang = GOLDEN_EDGE.to_vec();
    lang.push(0);
    assert!(matches!(
        decode_edge_payload(&lang),
        Err(CodecError::Corrupt(_))
    ));
    // NaN, ∞ und negatives Gewicht.
    for w in [f32::NAN, f32::INFINITY, -1.0f32] {
        let mut b = GOLDEN_EDGE.to_vec();
        b[5..9].copy_from_slice(&w.to_le_bytes());
        assert!(
            matches!(decode_edge_payload(&b), Err(CodecError::Corrupt(_))),
            "w={w}"
        );
    }
    // Ungültiges Tag-Byte.
    let mut b = GOLDEN_EDGE.to_vec();
    b[9] = 2;
    assert!(matches!(
        decode_edge_payload(&b),
        Err(CodecError::Corrupt(_))
    ));
    // Ungültiges UTF-8 im Namen.
    let mut b = GOLDEN_ENTITY.to_vec();
    b[17] = 0xFF;
    assert!(matches!(decode_entity(&b), Err(CodecError::Corrupt(_))));
}

#[test]
fn g3_fehler_bilden_auf_contextra_error_ab() {
    use contextra_types::ContextraError;
    let inc: ContextraError = CodecError::Incompatible("x".into()).into();
    assert!(matches!(
        inc,
        ContextraError::UnsupportedStoreVersion { .. }
    ));
    let cor: ContextraError = CodecError::Corrupt("x".into()).into();
    assert!(matches!(cor, ContextraError::SegmentCorrupt(_)));
}

proptest! {
    #[test]
    fn g3_roundtrip_entity(id in any::<u64>(), name in ".{0,40}", typ in ".{0,20}") {
        let e = Entity::new(EntityId::new(id), name.clone(), typ.clone());
        let back = decode_entity(&encode_entity(&e).unwrap()).unwrap();
        prop_assert_eq!(back.id, e.id);
        prop_assert_eq!(&*back.name, name.as_str());
        prop_assert_eq!(&*back.entity_type, typ.as_str());
    }

    #[test]
    fn g3_roundtrip_edge(
        w in 0.0f32..1.0e30,
        doc in proptest::option::of(any::<u64>()),
        from in proptest::option::of(any::<i64>()),
        to in proptest::option::of(any::<i64>()),
    ) {
        let p = PersistedEdgePayload {
            weight: w,
            source_doc_id: doc.map(|d| DocId::new(d.into())),
            business_valid_from: from,
            business_valid_to: to,
        };
        prop_assert_eq!(decode_edge_payload(&encode_edge_payload(&p)).unwrap(), p);
    }

    #[test]
    fn g3_beliebige_bytes_ohne_panik(bytes in proptest::collection::vec(any::<u8>(), 0..64)) {
        let _ = decode_entity(&bytes);
        let _ = decode_edge_payload(&bytes);
    }
}
