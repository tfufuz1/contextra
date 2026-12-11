//! Eingabegrenze für `k` einer `HybridQuery` (PLAN Schritt 3, Wurzel `RP-5`, I-TYP-5).

#![allow(clippy::expect_used)]

use contextra_types::{ContextraError, HybridQuery, MAX_SEARCH_K};
use proptest::prelude::*;

#[test]
fn hybrid_query_accepts_bounds() {
    for k in [1, MAX_SEARCH_K] {
        let q = HybridQuery::builder().with_k(k).build();
        assert!(matches!(q, Ok(ref q) if q.k == k), "k = {k}");
    }
    // Ohne `with_k` gilt der Standardwert und ist gültig.
    assert!(HybridQuery::builder().build().is_ok());
}

#[test]
fn validate_rejects_mutated_k() {
    let mut q = HybridQuery::builder().build().expect("gültig");
    q.k = 0;
    assert!(matches!(q.validate(), Err(ContextraError::InvalidInput(_))));
    q.k = MAX_SEARCH_K + 1;
    assert!(matches!(q.validate(), Err(ContextraError::InvalidInput(_))));
}

proptest! {
    #[test]
    fn hybrid_query_rejects_huge_k(k in prop_oneof![0usize..=2 * MAX_SEARCH_K, any::<usize>()]) {
        let res = HybridQuery::builder().with_k(k).build();
        if (1..=MAX_SEARCH_K).contains(&k) {
            prop_assert!(res.is_ok());
        } else {
            prop_assert!(matches!(res, Err(ContextraError::InvalidInput(_))));
        }
    }
}
