#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use super::*;
use proptest::prelude::*;

const COL: ColRef = (TenantId(7), CatalogColId(3));

fn hash_key() -> CatalogHashKey {
    CatalogHashKey::from_store_id(&[5; 16])
}

fn doc_key(text: &str) -> DocKey {
    DocKey::try_new(text.as_bytes().to_vec()).unwrap()
}

fn source(state: SourceState) -> SourceRow {
    SourceRow {
        doc_key: doc_key("kunde@example.org"),
        doc: DocState {
            state,
            version: 4,
            gen: GenerationId(2),
            slots: [1, 5, 9].map(ChunkSlot).into(),
        },
    }
}

fn collection(fingerprint: Option<(u32, Vec<u8>)>) -> CollectionRow {
    CollectionRow {
        name: CollectionName::try_new("akten").unwrap(),
        meta: ColMeta {
            generation: GenerationId(2),
            next_slot: 10,
            fingerprint,
            version_floor: 17,
        },
    }
}

fn read((key, value): &Row) -> Result<Option<CatalogRow>> {
    CatalogRow::decode(&hash_key(), key, value)
}

/// Je Zeilenart ein Beispiel samt erwartetem Leseergebnis.
fn samples() -> Vec<(Row, CatalogRow)> {
    let bound = collection(Some((384, b"modell".to_vec())));
    let unbound = collection(None);
    let active = source(SourceState::Active);
    let retired = source(SourceState::Retired);
    let vis = SlotVisibility {
        inserted: CommitSeq::from_wire(3),
        retired: Some(CommitSeq::from_wire(8)),
    };
    let (gen, slot) = (GenerationId(2), ChunkSlot(5));
    let times = vec![
        (10, CommitSeq::from_wire(4)),
        (10, CommitSeq::from_wire(6)),
        (12, CommitSeq::from_wire(7)),
    ];
    vec![
        (
            time_index_rows(&times).remove(0),
            CatalogRow::TimeIndex(times),
        ),
        (
            bound.encode(COL).unwrap(),
            CatalogRow::Collection(COL, bound),
        ),
        (
            unbound.encode(COL).unwrap(),
            CatalogRow::Collection(COL, unbound),
        ),
        (
            active.encode(&hash_key(), COL).unwrap(),
            CatalogRow::Source(COL, active),
        ),
        (
            retired.encode(&hash_key(), COL).unwrap(),
            CatalogRow::Source(COL, retired),
        ),
        (
            vis.encode(COL, gen, slot).unwrap(),
            CatalogRow::Visibility(COL, gen, slot, vis),
        ),
    ]
}

#[test]
fn rows_roundtrip() {
    for (row, expected) in samples() {
        assert_eq!(read(&row).unwrap(), Some(expected));
    }
}

#[test]
fn user_data_is_not_a_catalog_row() {
    let hash = hash_key().doc_hash(COL.0, COL.1, &doc_key("d"));
    for key in [
        CatalogKey::Manifest(COL, hash),
        CatalogKey::Slot(COL, GenerationId(0), ChunkSlot(0), SlotPart::Vector),
    ] {
        assert_eq!(read(&(key.encode(), b"beliebig".to_vec())).unwrap(), None);
    }
}

/// Die Zeilen tragen keine Prüfsumme, die liefert der SSTable-Block. Abgeschnittene Zeilen und
/// solche mit überzähligen Bytes dürfen trotzdem nie als etwas anderes durchgehen.
#[test]
fn truncated_rows_are_refused_or_differ() {
    for ((key, value), expected) in samples() {
        for len in 0..value.len() {
            let got = read(&(key.clone(), value[..len].to_vec()));
            assert!(
                !matches!(&got, Ok(Some(row)) if *row == expected),
                "{expected:?} bei Länge {len}"
            );
        }
        for len in 0..key.len() {
            assert!(read(&(key[..len].to_vec(), value.clone())).is_err());
        }
        let mut longer = key.clone();
        longer.push(0);
        assert!(read(&(longer, value)).is_err());
    }
}

#[test]
fn impossible_rows_are_refused() {
    let purged = SourceRow {
        doc: DocState::default(),
        ..source(SourceState::Active)
    };
    assert!(purged.encode(&hash_key(), COL).is_err());
    assert!(collection(Some((0, vec![1]))).encode(COL).is_err());
    for (inserted, retired) in [(0, None), (5, Some(4))] {
        let vis = SlotVisibility {
            inserted: CommitSeq::from_wire(inserted),
            retired: retired.map(CommitSeq::from_wire),
        };
        assert!(vis.encode(COL, GenerationId(0), ChunkSlot(0)).is_err());
    }

    let (key, good) = source(SourceState::Active)
        .encode(&hash_key(), COL)
        .unwrap();
    let patched = |at: usize, bytes: &[u8]| {
        let mut value = good.clone();
        value[at..at + bytes.len()].copy_from_slice(bytes);
        read(&(key.clone(), value))
    };
    assert!(patched(0, &[2]).is_err(), "Version");
    assert!(patched(1, &[2]).is_err(), "Purged");
    assert!(patched(2, &[0; 8]).is_err(), "Dokumentversion 0");
    assert!(patched(18, &u32::MAX.to_le_bytes()).is_err(), "Länge");
    assert!(patched(22, b"K").is_err(), "Schlüssel passt nicht zum Hash");
    let first_slot = good.len() - 12;
    assert!(patched(first_slot, &[5]).is_err(), "Slot doppelt");
}

#[test]
fn time_index_is_split_and_checked() {
    let entries: Vec<_> = (1..=2_500u64)
        .map(|i| (i * 3, CommitSeq::from_wire(i * 2)))
        .collect();
    let rows = time_index_rows(&entries);
    assert_eq!(rows.len(), 3);
    assert!(rows.windows(2).all(|w| w[0].0 < w[1].0));
    let mut back = Vec::new();
    for row in &rows {
        if let Some(CatalogRow::TimeIndex(block)) = read(row).unwrap() {
            back.extend(block);
        }
    }
    assert_eq!(back, entries);
    assert!(time_index_rows(&[]).is_empty());

    let foreign_key = (rows[1].0.clone(), rows[0].1.clone());
    assert!(read(&foreign_key).is_err(), "Block unter fremdem Schlüssel");
    assert!(read(&(rows[0].0.clone(), vec![ROW_VERSION])).is_err());
    let backwards = time_index_rows(&[(9, CommitSeq::from_wire(5)), (8, CommitSeq::from_wire(6))]);
    assert!(read(&backwards[0]).is_err());
}

#[test]
fn keys_hide_the_document_key() {
    let plain = b"kunde@example.org";
    let (key, value) = source(SourceState::Active)
        .encode(&hash_key(), COL)
        .unwrap();
    let contains = |hay: &[u8]| hay.windows(plain.len()).any(|w| w == plain);
    assert!(contains(&value), "Positivkontrolle");
    assert!(!contains(&key));

    let dk = doc_key("kunde@example.org");
    let base = hash_key().doc_hash(COL.0, COL.1, &dk);
    assert_eq!(base, hash_key().doc_hash(COL.0, COL.1, &dk));
    assert_ne!(base, hash_key().doc_hash(TenantId(8), COL.1, &dk));
    assert_ne!(base, hash_key().doc_hash(COL.0, CatalogColId(4), &dk));
    let other_store = CatalogHashKey::from_store_id(&[6; 16]);
    assert_ne!(base, other_store.doc_hash(COL.0, COL.1, &dk));
    let encrypted = CatalogHashKey::from_derived([5; 32]);
    assert_ne!(base, encrypted.doc_hash(COL.0, COL.1, &dk));
}

#[test]
fn text_keys_of_the_old_schema_are_not_reserved() {
    for key in [b"t:1:c:1:gen".as_slice(), b"", b"\x00x", b"\x07x"] {
        assert!(!is_reserved(key));
    }
    for ((key, _), _) in samples() {
        assert!(is_reserved(&key));
        assert!(key.as_slice() < b"t:".as_slice());
    }
}

/// Zahlen mit gehäuften Grenzwerten, damit gleiche Vorderfelder oft vorkommen.
fn number() -> impl Strategy<Value = u64> {
    prop_oneof![0u64..3, Just(255), Just(256), Just(u64::MAX), any::<u64>()]
}

fn key() -> impl Strategy<Value = CatalogKey> {
    let hash = prop_oneof![Just([0u8; 32]), Just([255u8; 32]), any::<[u8; 32]>()];
    let part = prop_oneof![Just(SlotPart::Record), Just(SlotPart::Vector)];
    (0u8..6, number(), number(), number(), number(), hash, part).prop_map(
        |(kind, tenant, col, gen, slot, hash, part)| {
            let col = (TenantId(tenant), CatalogColId(col as u32));
            let (gen, slot, hash) = (GenerationId(gen), ChunkSlot(slot as u32), DocHash(hash));
            match kind {
                0 => CatalogKey::TimeIndex(CommitSeq::from_wire(tenant)),
                1 => CatalogKey::Collection(col),
                2 => CatalogKey::Source(col, hash),
                3 => CatalogKey::Manifest(col, hash),
                4 => CatalogKey::Slot(col, gen, slot, part),
                _ => CatalogKey::Visibility(col, gen, slot),
            }
        },
    )
}

/// Unter Miri wenige Fälle und keine Ablage der Gegenbeispiele: Sie braucht ein Dateisystem.
fn config() -> ProptestConfig {
    let mut config = ProptestConfig::with_cases(if cfg!(miri) { 8 } else { 2_000 });
    config.failure_persistence = None;
    config
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn byte_order_is_key_order(a in key(), b in key()) {
        prop_assert_eq!(a.cmp(&b), a.encode().cmp(&b.encode()));
        prop_assert_eq!(CatalogKey::decode(&a.encode()).unwrap(), a);
    }

    /// Was sich lesen lässt, ist genau so geschrieben worden: keine zweite Schreibweise.
    #[test]
    fn accepted_keys_are_canonical(
        prefix in 0u8..8,
        rest in prop::collection::vec(any::<u8>(), 0..46),
    ) {
        let mut bytes = vec![prefix];
        bytes.extend(rest);
        if let Ok(key) = CatalogKey::decode(&bytes) {
            prop_assert_eq!(key.encode(), bytes);
        }
    }

    #[test]
    fn arbitrary_values_never_panic(
        key in key(),
        value in prop::collection::vec(any::<u8>(), 0..80),
    ) {
        let row = (key.encode(), value);
        if let Ok(Some(CatalogRow::Collection(col, decoded))) = read(&row) {
            prop_assert_eq!(decoded.encode(col).unwrap(), row);
        }
    }
}
