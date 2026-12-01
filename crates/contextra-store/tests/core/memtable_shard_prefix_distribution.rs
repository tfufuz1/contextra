// ZWECK: MemTable Two-Band Shard Partitioning (`INV-MT-SHARD-1`, DEC-24) Verification.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use bytes::Bytes;
use contextra_store::memtable::{is_in_hash_band, MemTable};
use contextra_types::TxId;
use std::collections::{BTreeMap, HashMap};
use std::ops::Bound;

#[test]
fn test_memtable_shard_for_monotonicity_and_prefix_distribution() {
    let prefixes = [
        "__col:", "__meta:", "__sys:", "t1:", "t2:", "usr_1:", "usr_2:", "doc:", "vec:", "graph:",
    ];

    let mut shard_distribution: HashMap<usize, Vec<&'static str>> = HashMap::new();

    for &prefix in &prefixes {
        let shard = MemTable::shard_for(prefix.as_bytes());
        shard_distribution.entry(shard).or_default().push(prefix);

        let shard_computed = MemTable::shard_for(prefix.as_bytes());
        assert_eq!(shard, shard_computed);
    }

    // Verify INV-MT-SHARD-1: strict monotonicity for all keys outside the hash band B = [b"__", b"_\x60").
    let ordered_non_band_keys: &[&[u8]] = &[
        b"",
        b"\x00",
        b"0001",
        b"Z:0001",
        b"^:0001",
        b"_",
        b"_0001",
        b"_Z",
        b"_^",
        b"_\x60",
        b"_a:0001",
        b"_z:0001",
        b"doc:0001",
        b"graph:0001",
        b"t1:0001",
        b"t2:0001",
        b"usr_1:0001",
        b"usr_2:0001",
        b"vec:0001",
        b"\xff\xff",
    ];

    let mut prev_shard = 0;
    for &k in ordered_non_band_keys {
        assert!(
            !is_in_hash_band(k),
            "test key {:?} must be outside hash band",
            k
        );
        let shard = MemTable::shard_for(k);
        assert!(
            shard >= prev_shard,
            "INV-MT-SHARD-1 failed: non-band key {:?} shard {} < prev_shard {}",
            String::from_utf8_lossy(k),
            shard,
            prev_shard
        );
        prev_shard = shard;
    }

    // Verify hash-band distribution: 10_000 system keys spread reasonably across all 16 shards.
    let mut counts = [0usize; 16];
    for i in 0..10_000u32 {
        let key = format!("__col:{:08}", i);
        assert!(is_in_hash_band(key.as_bytes()));
        counts[MemTable::shard_for(key.as_bytes())] += 1;
    }
    let avg = 10_000 / 16;
    for (shard, &cnt) in counts.iter().enumerate() {
        assert!(
            cnt > 0 && cnt <= avg * 2,
            "Hash band imbalance on shard {shard}: {cnt} entries (avg {avg})"
        );
    }
}

#[test]
fn test_memtable_two_band_scan_and_iter_model_equivalence() {
    let mt = MemTable::new();
    let mut model: BTreeMap<Bytes, (Bytes, u64)> = BTreeMap::new();

    // Dense boundary keys around B = [b"__", b"_\x60") plus normal keys across all 16 shards.
    let keys: Vec<Vec<u8>> = vec![
        b"\x00a".to_vec(),
        b"0_key".to_vec(),
        b"Z_key".to_vec(),
        b"^_key".to_vec(),
        b"_".to_vec(),
        b"_0".to_vec(),
        b"_^".to_vec(),
        b"__".to_vec(),
        b"__a".to_vec(),
        b"__col:0001".to_vec(),
        b"__col:0002".to_vec(),
        b"__meta:0001".to_vec(),
        b"__sys:0001".to_vec(),
        b"__\xff".to_vec(),
        b"_\x60".to_vec(),
        b"_a".to_vec(),
        b"_z".to_vec(),
        b"a_key".to_vec(),
        b"doc:1".to_vec(),
        b"t:1:k".to_vec(),
        b"z_key".to_vec(),
        b"\xff\xff".to_vec(),
    ];

    for (idx, k) in keys.iter().enumerate() {
        let seq = (idx as u64) + 1;
        let val = format!("v{seq}").into_bytes();
        mt.put(Bytes::from(k.clone()), Bytes::from(val.clone()), seq, seq);
        model.insert(Bytes::from(k.clone()), (Bytes::from(val), seq));
        // Add a second version for every third key to verify version ordering in iter()/iter_latest()
        if idx % 3 == 0 {
            let seq2 = seq + 1000;
            let val2 = format!("v{seq2}").into_bytes();
            mt.put(
                Bytes::from(k.clone()),
                Bytes::from(val2.clone()),
                seq2,
                seq2,
            );
            model.insert(Bytes::from(k.clone()), (Bytes::from(val2), seq2));
        }
    }

    // 1. iter_latest() must match sorted BTreeMap model exactly.
    let latest = mt.iter_latest();
    let expected_latest: Vec<(Bytes, Bytes, u64)> = model
        .iter()
        .map(|(k, (v, s))| (k.clone(), v.clone(), *s))
        .collect();
    let actual_latest: Vec<(Bytes, Bytes, u64)> = latest
        .into_iter()
        .map(|(k, v, s, _)| (k, v, s))
        .collect();
    assert_eq!(actual_latest, expected_latest, "iter_latest() mismatch");

    // 2. iter() must be globally sorted by key, with ascending seq per key.
    let all = mt.iter();
    for pair in all.windows(2) {
        assert!(
            pair[0].0 < pair[1].0 || (pair[0].0 == pair[1].0 && pair[0].2 < pair[1].2),
            "iter() out of order: {:?} before {:?}",
            pair[0],
            pair[1]
        );
    }

    // 3. Prefix scans across band boundaries must match model exactly.
    for prefix in [
        b"".as_slice(),
        b"_",
        b"__",
        b"__col:",
        b"_\x60",
        b"_a",
        b"t:",
        b"doc:",
    ] {
        let mut target = BTreeMap::new();
        mt.scan_prefix_into(prefix, u64::MAX, TxId::new(u64::MAX), &mut target);
        let expected: BTreeMap<Bytes, (Bytes, u64)> = model
            .iter()
            .filter(|(k, _)| k.starts_with(prefix))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        assert_eq!(target, expected, "scan_prefix_into mismatch for {prefix:?}");
    }

    // 4. Exhaustive range scans across all boundary pairs.
    let boundary_points: &[&[u8]] = &[b"^", b"_", b"__", b"__col:0002", b"_\x60", b"_a", b"doc:1"];
    for &s in boundary_points {
        for &e in boundary_points {
            for (sb, eb) in [
                (Bound::Included(s), Bound::Included(e)),
                (Bound::Included(s), Bound::Excluded(e)),
                (Bound::Excluded(s), Bound::Included(e)),
                (Bound::Excluded(s), Bound::Excluded(e)),
            ] {
                let mut target = BTreeMap::new();
                mt.scan_range_into(sb, eb, u64::MAX, TxId::new(u64::MAX), &mut target);
                let expected: BTreeMap<Bytes, (Bytes, u64)> = if s < e
                    || (s == e && matches!((sb, eb), (Bound::Included(_), Bound::Included(_))))
                {
                    model
                        .range::<[u8], _>((sb, eb))
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect()
                } else {
                    BTreeMap::new()
                };
                assert_eq!(
                    target, expected,
                    "scan_range_into mismatch for ({sb:?}, {eb:?})"
                );
            }
        }
    }
}
