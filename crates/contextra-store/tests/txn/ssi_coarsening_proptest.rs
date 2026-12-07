// ANCHOR[contextra-store:TXN-TEST-SSI-COARSENING-PROPTEST-ROOT]
//! # Eigenschaftstest: 0 % False Negatives beim SSI-Coarsening
//!
//! Beweist mathematisch über Proptest, dass ein vergröberter (coarsened) Validator
//! niemals einen Write-Skew-Konflikt übersieht, der vom unbegrenzten Referenz-Validator
//! erkannt wird (Invariante B-16).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_store::txn::{ReadSet, SequenceLogSsiValidator, SsiValidator, TxId};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    // Eigenschaftstest: Verifiziert, dass Coarsening keine echten Konflikte maskiert (0 % False Negatives).
    #[test]
    fn prop_ssi_coarsening_zero_false_negatives(
        commit_keys in proptest::collection::vec("[a-z]{3}:[0-9]{3}", 20..100),
        read_keys in proptest::collection::vec("[a-z]{3}:[0-9]{3}", 5..20),
        snapshot_seq in 1u64..50u64,
        commit_seq in 51u64..100u64,
    ) {
        // 1. Uncoarsened reference validator (large capacity)
        let ref_validator = SequenceLogSsiValidator::new_with_bounds(1_000_000);

        // 2. Coarsened validator under test (small capacity to force coarsening)
        let coarsened_validator = SequenceLogSsiValidator::new_with_bounds(10);

        // Record commits in both validators
        for key in &commit_keys {
            ref_validator.record_commit_key(key.as_bytes(), commit_seq);
            coarsened_validator.record_commit_key(key.as_bytes(), commit_seq);
        }

        // Build read set at snapshot_seq < commit_seq
        let tx = TxId::new(12345);
        let mut read_set = ReadSet::new();
        for key in &read_keys {
            read_set.record_read(key.as_bytes(), snapshot_seq);
        }

        let ref_res = ref_validator.validate(tx, &read_set);
        let coarsened_res = coarsened_validator.validate(tx, &read_set);

        // ZERO FALSE NEGATIVES INVARIANT:
        // If reference model detects a conflict (ref_res is Err), coarsened_validator MUST ALSO detect a conflict (coarsened_res is Err).
        // (False positives are allowed: coarsened_res may be Err even if ref_res is Ok).
        if ref_res.is_err() {
            prop_assert!(
                coarsened_res.is_err(),
                "False negative detected! Reference validator found conflict for read_set at snapshot_seq {} vs commit_seq {}, but coarsened validator returned Ok()",
                snapshot_seq,
                commit_seq
            );
        }
    }

    // WP-1 (U-02 / Audit F-19): Langlebiger Snapshot blockiert Pruning; das Register bleibt
    // dennoch unter max_tracked_keys, disjunkte Schreiber werden nicht fail-closed abgewiesen
    // und kein Write-Skew rutscht durch.
    #[test]
    fn prop_long_lived_snapshot_bounds_register_and_blocks_write_skew(
        max_keys in 4usize..=32,
        ops in proptest::collection::vec((0u8..16, 0u8..3), 16..96),
    ) {
        use bytes::Bytes;
        use contextra_store::txn::SnapshotRegistry;
        use std::sync::Arc;

        let registry = Arc::new(SnapshotRegistry::new());
        let long_lived_pin = registry.register(1);
        let validator = SequenceLogSsiValidator::new_with_bounds(max_keys)
            .with_snapshot_registry(Arc::clone(&registry));
        let oracle = SequenceLogSsiValidator::new_with_bounds(1_000_000);

        let mut seq = 1u64;
        for (key_id, mode) in ops {
            seq += 1;
            let key = format!("ns:{:02}:k:{key_id:02}", key_id % 4);
            let key_bytes = Bytes::from(key.into_bytes());

            // Simuliere periodisches Prune mit aktivem langlebigem Snapshot (bound = 1).
            let bound = registry.min_for_compaction(seq);
            prop_assert_eq!(bound, 1);
            let _ = validator.prune_through(bound);
            let _ = oracle.prune_through(bound);

            match mode {
                0 => {
                    let reg = validator
                        .validate_and_register(
                            TxId::new(seq),
                            &ReadSet::new(),
                            [(key_bytes.clone(), seq)],
                        )
                        .expect("empty read set must register");
                    reg.confirm();
                    oracle.record_commit_key(&key_bytes, seq);
                }
                1 => {
                    #[allow(deprecated)]
                    validator
                        .validate_and_record(
                            TxId::new(seq),
                            &ReadSet::new(),
                            [key_bytes.as_ref()],
                            seq,
                        )
                        .expect("empty read set must record");
                    oracle.record_commit_key(&key_bytes, seq);
                }
                _ => {
                    // Vorläufige Registrierung ohne confirm() darf weder Kapazität sprengen
                    // noch ältere Konflikte zerstören.
                    let reg = validator
                        .validate_and_register(
                            TxId::new(seq),
                            &ReadSet::new(),
                            [(key_bytes.clone(), seq)],
                        )
                        .expect("empty read set must register");
                    drop(reg);
                }
            }

            prop_assert!(
                validator.tracked_commit_keys() < max_keys,
                "tracked_commit_keys {} reached max_keys {} at seq {}",
                validator.tracked_commit_keys(),
                max_keys,
                seq
            );

            // Disjunkter jüngster Schreiber am aktuellen Stand darf nicht fail-closed scheitern.
            let mut disjoint = ReadSet::new();
            disjoint.record_read(b"disjoint:fresh".to_vec(), seq);
            prop_assert!(
                validator.validate(TxId::new(seq + 10_000), &disjoint).is_ok(),
                "disjoint writer rejected fail-closed at seq {} (tracked={}/{})",
                seq,
                validator.tracked_commit_keys(),
                max_keys
            );
        }

        // Write-Skew-Oracle: jeder Konflikt gegen den langlebigen Snapshot (seq=1) oder
        // gegen einen jüngeren Snapshot muss erkannt werden (0 % False Negatives).
        let snap_recent = seq.saturating_sub(3);
        for key_id in 0u8..16 {
            let key = format!("ns:{:02}:k:{key_id:02}", key_id % 4);
            for snap in [long_lived_pin.seq_no(), snap_recent] {
                let mut rs = ReadSet::new();
                rs.record_read(key.as_bytes(), snap);
                if oracle.validate(TxId::new(999_001), &rs).is_err() {
                    prop_assert!(
                        validator.validate(TxId::new(999_001), &rs).is_err(),
                        "False negative (Write-Skew möglich) für key={key} bei snapshot={snap}"
                    );
                }
            }
        }

        drop(long_lived_pin);
    }
}

// WP-1 (U-02 / Audit F-19): Langlebiger Snapshot + 1 Mio. Commits über validate_and_register.
// Belegt: Register bleibt streng unter Obergrenze (< DEFAULT_MAX_TRACKED_COMMIT_KEYS),
// disjunkte Schreiber committen durchgängig, und Write-Skew wird sowohl vom langlebigen
// als auch vom jüngsten Snapshot deterministisch blockiert.
#[test]
fn test_long_lived_snapshot_one_million_commits_bounded_and_no_write_skew() {
    use bytes::Bytes;
    use contextra_store::txn::ssi::DEFAULT_MAX_TRACKED_COMMIT_KEYS;
    use contextra_store::txn::SnapshotRegistry;
    use std::sync::Arc;

    const TOTAL_COMMITS: u64 = 1_000_000;
    const BOUND: usize = 256;
    const _: () = assert!(BOUND < DEFAULT_MAX_TRACKED_COMMIT_KEYS);

    let registry = Arc::new(SnapshotRegistry::new());
    let long_lived_pin = registry.register(1);
    let validator = SequenceLogSsiValidator::new_with_bounds(BOUND)
        .with_snapshot_registry(Arc::clone(&registry));

    // Seed: ein Commit direkt nach dem langlebigen Snapshot für den Write-Skew-Nachweis.
    validator
        .validate_and_register(
            TxId::new(2),
            &ReadSet::new(),
            [(Bytes::from_static(b"acct:pinned_target"), 2)],
        )
        .expect("seed commit")
        .confirm();

    for seq in 3..=TOTAL_COMMITS {
        // Alle 10 000 Commits: disjunkte Transaktion mit nicht-leerem ReadSet zum frischen Stand.
        let mut read_set = ReadSet::new();
        if seq % 10_000 == 0 {
            read_set.record_read(b"disjoint:probe".to_vec(), seq - 1);
            let prune_bound = registry.min_for_compaction(seq);
            assert_eq!(prune_bound, 1);
            let _ = validator.prune_through(prune_bound);
        }

        let key = Bytes::copy_from_slice(&seq.to_be_bytes());
        let reg = validator
            .validate_and_register(TxId::new(seq), &read_set, [(key, seq)])
            .expect("disjoint commit must not be rejected fail-closed");
        reg.confirm();

        if seq % 50_000 == 0 {
            let tracked = validator.tracked_commit_keys();
            assert!(
                tracked < BOUND,
                "tracked_commit_keys {tracked} exceeded bound {BOUND} at seq {seq}"
            );
        }
    }

    let final_tracked = validator.tracked_commit_keys();
    assert!(
        final_tracked < BOUND,
        "final tracked_commit_keys {final_tracked} exceeded bound {BOUND}"
    );

    // 1. Write-Skew aus dem langlebigen Snapshot (seq = 1) gegen Commit bei seq = 2: MUSS abgewiesen werden.
    let mut skew_old = ReadSet::new();
    skew_old.record_read(b"acct:pinned_target".to_vec(), long_lived_pin.seq_no());
    assert!(
        validator
            .validate(TxId::new(TOTAL_COMMITS + 1), &skew_old)
            .is_err(),
        "Write-Skew aus langlebigem Snapshot darf nach 1 Mio. Commits nicht durchrutschen"
    );

    // 2. Aktueller Write-Skew zweier überkreuz lesender Transaktionen am aktuellen Stand: genau eine committet.
    let snap = TOTAL_COMMITS;
    let mut rs_a = ReadSet::new();
    rs_a.record_read(b"bank:a".to_vec(), snap);
    let mut rs_b = ReadSet::new();
    rs_b.record_read(b"bank:b".to_vec(), snap);

    let reg_a = validator
        .validate_and_register(
            TxId::new(TOTAL_COMMITS + 2),
            &rs_a,
            [(Bytes::from_static(b"bank:b"), TOTAL_COMMITS + 1)],
        )
        .expect("Tx A must commit");
    reg_a.confirm();

    let res_b = validator.validate_and_register(
        TxId::new(TOTAL_COMMITS + 3),
        &rs_b,
        [(Bytes::from_static(b"bank:a"), TOTAL_COMMITS + 2)],
    );
    assert!(
        res_b.is_err(),
        "Tx B muss wegen Write-Skew nach 1 Mio. Commits abgewiesen werden"
    );

    // 3. Disjunkte Transaktion am frischen Stand nach 1 Mio. Commits: MUSS erfolgreich sein.
    let mut disjoint_end = ReadSet::new();
    disjoint_end.record_read(b"unrelated:key".to_vec(), TOTAL_COMMITS + 1);
    assert!(
        validator
            .validate(TxId::new(TOTAL_COMMITS + 4), &disjoint_end)
            .is_ok(),
        "Disjunkte Transaktion darf nach 1 Mio. Commits nicht fail-closed scheitern"
    );

    drop(long_lived_pin);
}
