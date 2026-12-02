//! `S-01` / `D-41`: reines 64-Bit-Hash-Sharding über den gesamten Schlüssel.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use bytes::Bytes;
use contextra_store::memtable::MemTable;

fn assert_balanced(label: &str, make_key: impl Fn(usize) -> String) {
    const KEYS: usize = 16_000;
    let mt = MemTable::new();
    for i in 0..KEYS {
        mt.put(
            Bytes::from(make_key(i)),
            Bytes::from_static(b"v"),
            i as u64 + 1,
            1,
        );
    }
    let counts = mt.shard_entry_counts();
    let max = counts.iter().copied().max().unwrap();
    assert!(
        counts.iter().all(|&c| c > 0),
        "{label}: nicht alle Shards belegt: {counts:?}"
    );
    // max/avg <= 1,25
    assert!(
        max * counts.len() * 4 <= KEYS * 5,
        "{label}: Schieflage max={max}: {counts:?}"
    );
}

#[test]
fn test_memtable_shard_distribution_is_uniform_for_all_key_families() {
    assert_balanced("tenant", |i| format!("t:1:doc:{i:08}"));
    assert_balanced("tenant42", |i| format!("t:42:{i}"));
    assert_balanced("system", |i| format!("__col:{i}"));
    assert_balanced("user", |i| format!("user:{i}"));
}

#[test]
fn test_memtable_shard_for_is_stable_across_versions() {
    // XXH3-64, Seed 0 (`D-41`): feste Zuordnung, unabhängig von Prozess und Plattform.
    // XXH3-64("") = 0x2D06800538D394C2 ⇒ Shard 2.
    assert_eq!(MemTable::shard_for(b""), 2);
}
