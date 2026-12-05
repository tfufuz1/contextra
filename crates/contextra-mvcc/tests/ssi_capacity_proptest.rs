//! M-7: Die Kapazität wird durch korrekte Vergröberung durchgesetzt, nicht durch Abweisung.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_mvcc::{ReadSet, SequenceLogSsiValidator, SsiValidator, TxId};
use proptest::prelude::*;

#[derive(Debug, Clone)]
enum Op {
    Commit(Vec<Vec<u8>>),
    /// `validate_and_register` mit leerem ReadSet; `false` nimmt die Registrierung zurück.
    Register(Vec<Vec<u8>>, bool),
    /// Registrierung mit zurückliegender Sequenz (Reihenfolge nicht monoton).
    Late(Vec<u8>, u64),
    Prune(u64),
    Forget(u64, u64),
    /// Punkt- oder Präfix-Lesezugriff mit einem Snapshot `lag` hinter der Spitze.
    Check(Vec<u8>, bool, u64),
}

fn key() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(prop_oneof![Just(b'a'), Just(b'b'), Just(b'c')], 0..4)
}

fn op() -> impl Strategy<Value = Op> {
    let keys = || prop::collection::vec(key(), 1..6);
    prop_oneof![
        4 => keys().prop_map(Op::Commit),
        2 => (keys(), any::<bool>()).prop_map(|(k, c)| Op::Register(k, c)),
        1 => (key(), 0u64..20).prop_map(|(k, l)| Op::Late(k, l)),
        1 => (0u64..40).prop_map(Op::Prune),
        1 => (0u64..20, 0u64..5).prop_map(|(l, w)| Op::Forget(l, w)),
        6 => (key(), any::<bool>(), 0u64..40).prop_map(|(k, p, l)| Op::Check(k, p, l)),
    ]
}

fn register(v: &SequenceLogSsiValidator, keys: &[Vec<u8>], seq: u64, confirm: bool) {
    let writes: Vec<_> = keys.iter().map(|k| (k.clone().into(), seq)).collect();
    let registration = v
        .validate_and_register(TxId::new(seq), &ReadSet::new(), writes)
        .unwrap();
    if confirm {
        registration.confirm();
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn bounded_register_rejects_a_superset_and_never_exceeds_its_bound(
        capacity in 0usize..32,
        ops in prop::collection::vec(op(), 1..120),
    ) {
        let exact = SequenceLogSsiValidator::new_with_bounds(usize::MAX / 100);
        let bounded = SequenceLogSsiValidator::new_with_bounds(capacity);
        let mut head = 1u64;
        for op in ops {
            match op {
                Op::Commit(keys) => {
                    head += 1;
                    for v in [&exact, &bounded] {
                        v.record_commit_keys(keys.iter().map(Vec::as_slice), head);
                    }
                }
                Op::Register(keys, confirm) => {
                    head += 1;
                    for v in [&exact, &bounded] {
                        register(v, &keys, head, confirm);
                    }
                }
                Op::Late(k, lag) => {
                    for v in [&exact, &bounded] {
                        v.record_commit_key(&k, head.saturating_sub(lag));
                    }
                }
                Op::Prune(lag) => {
                    for v in [&exact, &bounded] {
                        v.prune_through(head.saturating_sub(lag));
                    }
                }
                Op::Forget(lag, width) => {
                    let last = head.saturating_sub(lag);
                    for v in [&exact, &bounded] {
                        v.forget_range(last.saturating_sub(width), last);
                    }
                }
                Op::Check(k, prefix, lag) => {
                    let mut reads = ReadSet::new();
                    let snapshot = head.saturating_sub(lag);
                    if prefix {
                        reads.record_prefix(k, snapshot);
                    } else {
                        reads.record_read(k, snapshot);
                    }
                    if exact.validate(TxId::new(1), &reads).is_err() {
                        prop_assert!(bounded.validate(TxId::new(1), &reads).is_err());
                    }
                }
            }
            prop_assert!(
                bounded.tracked_commit_keys() <= capacity,
                "{} > {capacity}",
                bounded.tracked_commit_keys()
            );
        }
    }
}

#[test]
fn long_lived_reader_does_not_block_fresh_transactions() {
    const CAPACITY: usize = 64;
    let validator = SequenceLogSsiValidator::new_with_bounds(CAPACITY);
    let mut old = ReadSet::new();
    // Wird von der ersten Transaktion geschrieben: ein echter Konflikt für diesen Leser.
    old.record_read(1u64.to_be_bytes().to_vec(), 0);

    // Der alte Leser verhindert jedes Pruning; die Last übersteigt die Kapazität weit.
    for seq in 1..=2_000u64 {
        let mut fresh = ReadSet::new();
        fresh.record_read(b"untouched".to_vec(), seq - 1);
        // Auch ein leicht zurückliegender Snapshot liegt oberhalb der Vergröberungsgrenze.
        fresh.record_read(b"lagging".to_vec(), seq.saturating_sub(8));
        validator
            .validate_and_register(
                TxId::new(seq),
                &fresh,
                [(seq.to_be_bytes().to_vec().into(), seq)],
            )
            .unwrap_or_else(|e| panic!("fresh transaction {seq} rejected: {e}"))
            .confirm();
        assert!(validator.tracked_commit_keys() <= CAPACITY);
    }

    let error = validator.validate(TxId::new(9_999), &old).unwrap_err();
    assert!(
        error.to_string().contains("below coarsening boundary"),
        "{error}"
    );
}
