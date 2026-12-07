//! Oracle: `forget_range`, `prune_through` und Coarsening verlieren nie einen Konflikt (E3).

use bytes::Bytes;
use contextra_store::txn::types::TxId;
use contextra_store::txn::{ReadSet, SequenceLogSsiValidator, SsiValidator};
use proptest::prelude::*;

fn key(id: u8) -> Bytes {
    Bytes::from(vec![b'k', id / 4, id % 4])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    // Wenige Schlüssel erzwingen "überschreiben, dann forget".
    #[test]
    fn no_false_negative_after_overwrite_and_forget(
        capacity in prop_oneof![Just(100_000usize), 8usize..64],
        steps in proptest::collection::vec((0u8..8, 0u8..8, 0u64..48, 0u64..48), 1..80),
    ) {
        let validator = SequenceLogSsiValidator::new_with_bounds(capacity);
        let mut live: Vec<(Bytes, u64)> = Vec::new();
        let mut pruned = 0u64;
        let mut next_seq = 1u64;
        for (action, id, a, b) in steps {
            match action {
                0..=4 => {
                    validator.record_commit_key(&key(id), next_seq);
                    live.push((key(id), next_seq));
                    next_seq += 1;
                }
                5 | 6 => {
                    let (first, last) = (a.min(b), a.max(b));
                    validator.forget_range(first, last);
                    live.retain(|(_, s)| *s < first || *s > last);
                }
                _ => {
                    validator.prune_through(a);
                    pruned = pruned.max(a);
                    live.retain(|(_, s)| *s > a);
                }
            }
        }
        for id in 0u8..8 {
            for snapshot in pruned..next_seq {
                let mut reads = ReadSet::new();
                reads.record_read(key(id).to_vec(), snapshot);
                let expected = live.iter().any(|(k, s)| *k == key(id) && *s > snapshot);
                let actual = validator.validate(TxId::new(1), &reads).is_err();
                prop_assert!(actual || !expected, "False Negative: key {id}, snapshot {snapshot}");
                // Ohne Kapazitätsdruck ist das Ergebnis exakt.
                if capacity == 100_000 {
                    prop_assert_eq!(actual, expected);
                }
            }
        }
    }
}
