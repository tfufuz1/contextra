//! `WPS-02` Fertig-Kriterien für den Segmentcontainer `CSG2`:
//! Encode→Decode ist identisch (≥ 256 Fälle) und jeder Bitflip in einem Block ergibt
//! `SegmentCorrupt` mit genau diesem Blockindex.

use bytes::Bytes;
use contextra_crypto::KeyManager;
use contextra_store::csg2::{
    decode_csg2_text, decode_csg2_vector, decode_csg2_vis, encode_csg2_container, encode_csg2_text,
    encode_csg2_vector, encode_csg2_vis, Csg2Header, Csg2Kind, Csg2Reader, CSG2_HEADER_LEN,
};
use contextra_types::{CatalogColId, ChunkSlot, CommitSeq, ContextraError, GenerationId, TenantId};
use proptest::prelude::*;
use std::collections::BTreeSet;

fn header(block_size: u32) -> Csg2Header {
    Csg2Header {
        kind: Csg2Kind::Vector,
        version: 0,
        flags: 0,
        tenant: TenantId::SYSTEM,
        col: CatalogColId(3),
        gen: GenerationId(1),
        slot_lo: 0,
        slot_hi: 0,
        dim: 0,
        count: 0,
        blocks: 0,
        block_size,
    }
}

fn km() -> KeyManager {
    KeyManager::try_new("csg2-format-test", &[7; 32]).unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn vector_roundtrip(
        rows in prop::collection::btree_map(0u32..10_000, prop::collection::vec(-1e6f32..1e6, 4), 0..40),
        encrypted in any::<bool>(),
    ) {
        let vectors: Vec<_> = rows.into_iter().map(|(s, v)| (ChunkSlot(s), 4u32, v)).collect();
        let key = km();
        let km_opt = encrypted.then_some(&key);
        let (bytes, hdr, _) = encode_csg2_vector(
            TenantId::try_new(9).unwrap(), CatalogColId(1), GenerationId(2),
            &vectors, &BTreeSet::new(), km_opt,
        ).unwrap();
        prop_assert_eq!(hdr.is_encrypted(), encrypted);
        let (dhdr, dec) = decode_csg2_vector(Bytes::from(bytes), "v.csg", km_opt).unwrap();
        prop_assert_eq!(dhdr, hdr);
        prop_assert_eq!(dec, vectors);
    }

    #[test]
    fn text_and_vis_roundtrip(
        dl in prop::collection::btree_map(0u32..5_000, 1u32..500, 0..30),
        terms in prop::collection::btree_map("[a-z]{1,12}", prop::collection::btree_map(0u32..5_000, 1u32..9, 1..5), 0..20),
        vis in prop::collection::btree_map(0u32..5_000, (1u64..1_000, prop::option::of(1_000u64..2_000)), 0..30),
        encrypted in any::<bool>(),
    ) {
        let key = km();
        let km_opt = encrypted.then_some(&key);
        let dl: Vec<_> = dl.into_iter().map(|(s, l)| (ChunkSlot(s), l)).collect();
        let postings: Vec<_> = terms
            .into_iter()
            .map(|(t, p)| (t, p.into_iter().map(|(s, f)| (ChunkSlot(s), f)).collect::<Vec<_>>()))
            .collect();
        let (bytes, _, _) = encode_csg2_text(
            TenantId::SYSTEM, CatalogColId(1), GenerationId(0), &dl, &postings, &BTreeSet::new(), km_opt,
        ).unwrap();
        let (_, ddl, dpost) = decode_csg2_text(Bytes::from(bytes), "t.csg", km_opt).unwrap();
        prop_assert_eq!(ddl, dl);
        prop_assert_eq!(dpost, postings);

        let vis: Vec<_> = vis
            .into_iter()
            .map(|(s, (i, r))| (ChunkSlot(s), CommitSeq::from_wire(i), r.map(CommitSeq::from_wire)))
            .collect();
        let (bytes, _, _) = encode_csg2_vis(
            TenantId::SYSTEM, CatalogColId(1), GenerationId(0), &vis, km_opt,
        ).unwrap();
        let (_, dvis) = decode_csg2_vis(Bytes::from(bytes), "s.csg", km_opt).unwrap();
        prop_assert_eq!(dvis, vis);
    }

    #[test]
    fn bitflip_in_any_block_is_typed_corruption(
        payload in prop::collection::vec(any::<u8>(), 1..2_000),
        pick in any::<prop::sample::Index>(),
        bit in 0u8..8,
        encrypted in any::<bool>(),
    ) {
        let key = km();
        let km_opt = encrypted.then_some(&key);
        let (mut bytes, _) = encode_csg2_container(header(256), &payload, km_opt).unwrap();
        let reader = Csg2Reader::open(Bytes::from(bytes.clone()), "b.csg").unwrap();
        let blocks = reader.block_count();
        prop_assert!(blocks >= 1);
        let target = u32::try_from(pick.index(blocks as usize)).unwrap();
        // Blöcke liegen 64-Byte-ausgerichtet ab dem Header; Block i beginnt bei
        // Header + i * Speichergröße (Blockgröße + AEAD-Überhang, aufgerundet auf 64).
        let stored: usize = if encrypted { 256 + 28 } else { 256 };
        let stride = stored.div_ceil(64) * 64;
        let off = CSG2_HEADER_LEN + target as usize * stride;
        bytes[off] ^= 1 << bit;
        let reader = Csg2Reader::open(Bytes::from(bytes), "b.csg").unwrap();
        let err = reader.read_all_payload(km_opt).unwrap_err();
        match err {
            ContextraError::SegmentCorrupt(d) => prop_assert_eq!(d.block, target),
            other => prop_assert!(false, "unerwarteter Fehler: {other:?}"),
        }
    }
}

#[test]
fn header_and_footer_corruption_is_rejected_on_open() {
    let (bytes, _) = encode_csg2_container(header(256), &[1u8; 700], None).unwrap();
    for off in [
        0usize,
        10,
        bytes.len() - 1,
        bytes.len() - 10,
        bytes.len() - 40,
    ] {
        let mut b = bytes.clone();
        b[off] ^= 0x01;
        let err = Csg2Reader::open(Bytes::from(b), "h.csg").unwrap_err();
        assert!(
            matches!(err, ContextraError::SegmentCorrupt(_)),
            "off {off}: {err:?}"
        );
    }
}

#[test]
fn encrypted_block_without_key_is_typed_error() {
    let key = km();
    let (bytes, _) = encode_csg2_container(header(256), &[5u8; 100], Some(&key)).unwrap();
    let reader = Csg2Reader::open(Bytes::from(bytes), "k.csg").unwrap();
    assert!(matches!(
        reader.read_all_payload(None),
        Err(ContextraError::SegmentCorrupt(_))
    ));
}

fn dir_snapshot(dir: &std::path::Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (
                e.file_name().to_string_lossy().into_owned(),
                std::fs::read(e.path()).unwrap(),
            )
        })
        .collect()
}

/// `WPS-02`/`E-1`: Ein Verzeichnis mit `store_format = 6` (Altformat `CVSG`/`CTSG`) wird
/// typisiert abgelehnt und bleibt bitgleich (`D-92`).
#[tokio::test]
async fn store_format_6_with_legacy_segments_is_rejected_untouched() {
    use contextra_store::manifest::{Manifest, ManifestEntry};
    use contextra_store::{LsmConfig, LsmStorage};

    let dir = tempfile::tempdir().unwrap();
    let manifest = Manifest::open(&dir.path().join("MANIFEST")).await.unwrap();
    manifest
        .append(&ManifestEntry::StoreFormat { version: 6 })
        .await
        .unwrap();
    drop(manifest);
    std::fs::write(
        dir.path()
            .join("vec-t0-c1-g0-s00000000000000000001-p0000.vseg"),
        b"CVSG\x01legacy",
    )
    .unwrap();
    let before = dir_snapshot(dir.path());

    let err = LsmStorage::open(LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    })
    .await
    .err()
    .expect("store_format 6 must be rejected");
    assert!(
        matches!(err, ContextraError::UnsupportedStoreVersion { .. }),
        "expected UnsupportedStoreVersion, got {err:?}"
    );
    assert_eq!(
        dir_snapshot(dir.path()),
        before,
        "directory must stay bit-identical"
    );
}

/// V-1: Ein Vektorsegment hat genau eine Dimension; gemischte Längen werden abgelehnt.
#[test]
fn vector_mixed_dimension_is_rejected() {
    let vectors = vec![
        (ChunkSlot(0), 2u32, vec![1.0, 2.0]),
        (ChunkSlot(1), 3u32, vec![1.0, 2.0, 3.0]),
    ];
    let err = encode_csg2_vector(
        TenantId::SYSTEM,
        CatalogColId(1),
        GenerationId(1),
        &vectors,
        &BTreeSet::new(),
        None,
    )
    .unwrap_err();
    assert!(matches!(err, ContextraError::Serialization(_)), "{err:?}");
}
