#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use super::*;
use crate::catalog_key::source_sibling_prefix;
use contextra_ports::erasure::{KeyPattern, KeyScope, Verdict};
use contextra_types::{CatalogColId, TenantId};
use proptest::prelude::*;

const COL: ColRef = (TenantId(7), CatalogColId(3));

fn doc_key(text: &str) -> DocKey {
    DocKey::try_new(text.as_bytes().to_vec()).unwrap()
}

fn source(state: SourceState) -> DocState {
    DocState {
        state,
        version: 4,
        gen: GenerationId(2),
        slots: [1, 5, 9].map(ChunkSlot).into(),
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

/// Je Zeilenart ein Beispiel samt erwartetem Leseergebnis.
fn samples() -> Vec<(Vec<u8>, Vec<u8>, CatalogRow)> {
    let mut out = Vec::new();
    let times = vec![
        (10, CommitSeq::from_wire(4)),
        (10, CommitSeq::from_wire(6)),
        (12, CommitSeq::from_wire(7)),
    ];
    let row = time_index_rows(&times).remove(0);
    assert_eq!(row.seq, CommitSeq::from_wire(7), "letzte Änderung zählt");
    out.push((row.key, row.value.unwrap(), CatalogRow::TimeIndex(times)));
    for fingerprint in [None, Some((384, b"modell".to_vec()))] {
        let row = collection(fingerprint);
        let value = row.encode().unwrap();
        out.push((
            CatalogKey::Collection(COL).encode(),
            value,
            CatalogRow::Collection(COL, row),
        ));
    }
    for state in [SourceState::Active, SourceState::Retired] {
        let (dk, doc) = (doc_key("kunde@example.org"), source(state));
        out.push((
            CatalogKey::Source(COL, dk.clone()).encode(),
            encode_source(&doc).unwrap(),
            CatalogRow::Source(COL, dk, doc),
        ));
    }
    let (gen, slot) = (GenerationId(2), ChunkSlot(5));
    out.push((
        CatalogKey::Retired(COL, gen, slot).encode(),
        8u64.to_le_bytes().to_vec(),
        CatalogRow::Retired(COL, gen, slot, CommitSeq::from_wire(8)),
    ));
    out
}

#[test]
fn rows_roundtrip() {
    for (key, value, expected) in samples() {
        assert_eq!(CatalogRow::decode(&key, &value).unwrap(), expected);
    }
}

/// Die Zeilen tragen keine Prüfsumme, die liefert der SSTable-Block. Abgeschnittene dürfen
/// trotzdem nie als dieselbe Zeile durchgehen.
#[test]
fn truncated_rows_are_refused_or_differ() {
    for (key, value, expected) in samples() {
        for len in 0..value.len() {
            let got = CatalogRow::decode(&key, &value[..len]);
            assert!(
                !matches!(&got, Ok(row) if *row == expected),
                "{expected:?} bei Länge {len}"
            );
        }
        for len in 0..key.len() {
            let got = CatalogRow::decode(&key[..len], &value);
            assert!(!matches!(&got, Ok(row) if *row == expected));
        }
    }
}

#[test]
fn impossible_rows_are_refused() {
    assert!(encode_source(&DocState::default()).is_err(), "Purged");
    assert!(collection(Some((0, vec![1]))).encode().is_err());

    let key = CatalogKey::Source(COL, doc_key("a")).encode();
    let good = encode_source(&source(SourceState::Active)).unwrap();
    let patched = |at: usize, bytes: &[u8]| {
        let mut value = good.clone();
        value[at..at + bytes.len()].copy_from_slice(bytes);
        CatalogRow::decode(&key, &value)
    };
    assert!(patched(0, &[2]).is_err(), "Version");
    assert!(patched(1, &[2]).is_err(), "Purged");
    assert!(patched(2, &[0; 8]).is_err(), "Dokumentversion 0");
    assert!(patched(18, &[5]).is_err(), "Slot doppelt");

    let key = CatalogKey::Collection(COL).encode();
    let mut bomb = collection(None).encode().unwrap();
    bomb[21..25].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(CatalogRow::decode(&key, &bomb).is_err(), "Länge des Namens");
}

#[test]
fn time_index_is_split_and_checked() {
    let entries: Vec<_> = (1..=2_500u64)
        .map(|i| (i * 3, CommitSeq::from_wire(i * 2)))
        .collect();
    let rows = time_index_rows(&entries);
    assert_eq!(rows.len(), 3);
    assert!(rows.windows(2).all(|w| w[0].key < w[1].key));
    let read = |key: &[u8], value: &Option<Vec<u8>>| match CatalogRow::decode(
        key,
        value.as_ref().unwrap(),
    )? {
        CatalogRow::TimeIndex(block) => Ok(block),
        other => Err(malformed(&format!("{other:?}"))),
    };
    let mut back = Vec::new();
    for row in &rows {
        back.extend(read(&row.key, &row.value).unwrap());
    }
    assert_eq!(back, entries);
    assert!(time_index_rows(&[]).is_empty());

    assert!(
        read(&rows[1].key, &rows[0].value).is_err(),
        "fremder Schlüssel"
    );
    assert!(read(&rows[0].key, &Some(vec![ROW_VERSION])).is_err());
    let backwards = time_index_rows(&[(9, CommitSeq::from_wire(5)), (8, CommitSeq::from_wire(6))]);
    assert!(read(&backwards[0].key, &backwards[0].value).is_err());
}

/// Ein Löschauftrag nennt nur das Manifest; die Quellenzeile muss trotzdem mitgehen.
#[test]
fn erasing_a_manifest_covers_its_source_row() {
    use crate::erasure::gate::scope_contains;
    let (dk, other) = (doc_key("d:1"), doc_key("d:2"));
    let row = |dk: &DocKey| CatalogKey::Source(COL, dk.clone()).encode();
    let manifest = crate::record::manifest_key(COL.0, COL.1, &dk).to_vec();
    // Trifft der Auftrag die Zeile, muss auch die Dateiauswahl sie finden.
    let covers = |pattern: KeyPattern, key: &[u8]| {
        let hit = source_sibling_prefix(&pattern).is_some_and(|p| key.starts_with(&p));
        let scope = KeyScope::new(vec![(pattern, Verdict::In)]).unwrap();
        let contains = scope_contains(&scope, key);
        assert!(!contains || hit, "Datei mit gelöschter Quelle übersehen");
        (contains, hit)
    };
    let exact = KeyPattern::Exact(manifest.clone());
    assert_eq!(covers(exact.clone(), &row(&dk)), (true, true));
    assert_eq!(covers(exact, &row(&other)), (false, false));

    for len in 1..=manifest.len() {
        let prefix = KeyPattern::Prefix(manifest[..len].to_vec());
        assert_eq!(covers(prefix, &row(&dk)), (true, true), "Präfixlänge {len}");
    }
    for foreign in [&b"t:8:"[..], b"t:70:", b"t:7:c:30:", b"t:7:c:3:g:0:r:"] {
        let prefix = KeyPattern::Prefix(foreign.to_vec());
        assert_eq!(covers(prefix, &row(&dk)), (false, false));
    }
}

#[test]
fn text_keys_are_not_reserved() {
    for key in [b"t:1:c:1:gen".as_slice(), b"", b"\x00x", b"\x07x"] {
        assert!(!is_reserved(key));
    }
    for (key, ..) in samples() {
        assert!(is_reserved(&key));
        assert!(key.as_slice() < b"t:".as_slice());
    }
}

/// Zahlen mit gehäuften Grenzwerten, damit gleiche Vorderfelder oft vorkommen.
fn number() -> impl Strategy<Value = u64> {
    prop_oneof![0u64..3, Just(255), Just(256), Just(u64::MAX), any::<u64>()]
}

fn key() -> impl Strategy<Value = CatalogKey> {
    let doc = prop::collection::vec(prop_oneof![0u8..3, Just(255)], 1..4);
    (0u8..4, number(), any::<u32>(), number(), any::<u32>(), doc).prop_map(
        |(kind, tenant, col, gen, slot, doc)| {
            let col = (TenantId(tenant), CatalogColId(col % 3));
            match kind {
                0 => CatalogKey::TimeIndex(CommitSeq::from_wire(tenant)),
                1 => CatalogKey::Collection(col),
                2 => CatalogKey::Source(col, DocKey::try_new(doc).unwrap()),
                _ => CatalogKey::Retired(col, GenerationId(gen), ChunkSlot(slot)),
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
    fn accepted_rows_are_canonical(
        prefix in 0u8..8,
        rest in prop::collection::vec(any::<u8>(), 0..46),
        value in prop::collection::vec(any::<u8>(), 0..80),
    ) {
        let mut bytes = vec![prefix];
        bytes.extend(rest);
        if let Ok(key) = CatalogKey::decode(&bytes) {
            prop_assert_eq!(key.encode(), &bytes[..]);
        }
        match CatalogRow::decode(&bytes, &value) {
            Ok(CatalogRow::Collection(_, row)) => prop_assert_eq!(row.encode().unwrap(), value),
            Ok(CatalogRow::Source(_, _, doc)) => {
                prop_assert_eq!(encode_source(&doc).unwrap(), value);
            }
            Ok(_) | Err(_) => {}
        }
    }
}
