// ANCHOR[contextra-mvcc:TEST-SSI-FORGET-AND-BOUNDS-ROOT]
//! # Tests für SSI forget_from, Kapazitätsgrenzen und Phantom-Präfix-Konflikte
//!
//! Verifiziert das selektive Vergessen fehlgeschlagener Batches, die Einhaltung
//! von Kapazitätsobergrenzen und Konflikte durch Bereichs-Präfixe.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use contextra_mvcc::ssi::{ReadSet, SequenceLogSsiValidator, SsiValidator};
use contextra_types::{ContextraError, TxId};

// Prüft, dass forget_from alle Schreibregistrierungen eines abgebrochenen Batches ab einer Sequenznummer entfernt.
#[test]
fn forget_from_removes_keys_of_failed_batch() {
    let validator = SequenceLogSsiValidator::new();
    let tx1 = TxId::new(1);

    validator.record_commit_key(b"key1", 5);
    validator.record_commit_key(b"key2", 10);
    validator.record_commit_key(b"key3", 12);

    assert_eq!(validator.tracked_commit_keys(), 3);

    // Forget from seq 10 onwards (keys recorded for seq 10 and 12 should be removed)
    let removed = validator.forget_from(10);
    assert_eq!(removed, 2);
    assert_eq!(validator.tracked_commit_keys(), 1);

    // Validation for key1 at snapshot_seq 4 should still conflict (committed at 5)
    let mut rs1 = ReadSet::new();
    rs1.record_read(b"key1", 4);
    assert!(validator.validate(tx1, &rs1).is_err());

    // Validation for key2 at snapshot_seq 8 should succeed because key2 was removed by forget_from
    let mut rs2 = ReadSet::new();
    rs2.record_read(b"key2", 8);
    assert!(validator.validate(tx1, &rs2).is_ok());
}

// Prüft, dass die Anzahl der getrackten Commit-Schlüssel das konfigurierte Limit nicht überschreitet.
#[test]
fn committed_writes_bounded() {
    let max_keys = 5;
    let validator = SequenceLogSsiValidator::new_with_bounds(max_keys);

    for i in 0..1_000_000 {
        let seq = u64::try_from(i).expect("valid u64") + 1;
        validator.record_commit_key(format!("key_{i}").as_bytes(), seq);
        if (i + 1) % 5 == 0 {
            let removed = validator.prune_through(seq);
            assert!(removed > 0);
        }
    }

    // When capacity is reached without pruning:
    let bounded_val = SequenceLogSsiValidator::new_with_bounds(2);
    bounded_val.record_commit_key(b"k1", 10);
    bounded_val.record_commit_key(b"k2", 11);

    let tx = TxId::new(42);
    let mut rs = ReadSet::new();
    rs.record_read(b"non_existent_key", 100);

    // M-7: Die Grenze wird durch Vergröberung gehalten. Ein frischer Leser wird nicht abgewiesen,
    // ein Leser unterhalb der Vergröberungsgrenze scheitert weiterhin an echten Konflikten.
    assert!(bounded_val.tracked_commit_keys() <= 2);
    assert!(bounded_val.validate(tx, &rs).is_ok());
    let mut stale = ReadSet::new();
    stale.record_read(b"k1", 9);
    let res = bounded_val.validate(tx, &stale);
    assert!(matches!(res, Err(ContextraError::Conflict(_))));
}

// Prüft, dass das Hinzufügen eines passenden Schlüssels einen Konflikt mit einem gelesenen Präfix erzeugt.
#[test]
fn phantom_prefix_conflict() {
    let validator = SequenceLogSsiValidator::new();
    let tx_a = TxId::new(100);

    // Tx A reads prefix "user:" at snapshot_seq 10
    let mut rs_a = ReadSet::new();
    rs_a.record_prefix(b"user:".to_vec(), 10);

    // Tx B commits key "user:42" at commit_seq 15 (> snapshot_seq 10)
    validator.record_commit_key(b"user:42", 15);

    // Tx A validation must detect phantom conflict
    let res = validator.validate(tx_a, &rs_a);
    assert!(matches!(res, Err(ContextraError::Conflict(_))));

    // A commit without prefix match (e.g. "order:1") at commit_seq 15 should not conflict with prefix "user:"
    let validator2 = SequenceLogSsiValidator::new();
    validator2.record_commit_key(b"order:1", 15);
    assert!(validator2.validate(tx_a, &rs_a).is_ok());
}
