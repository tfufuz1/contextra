//! Deterministic Fixed Hasher for Hot-Path sets/maps where ordering or reproducible traversal is critical.
// Dieses Modul stellt die einzigen erlaubten `HashMap`/`HashSet`-Aliases mit festen `ahash`-Seeds bereit (siehe clippy.toml: disallowed-types).
#![allow(clippy::disallowed_types)]

use ahash::RandomState;
use std::collections::{HashMap, HashSet};

const FIXED_SEEDS: (u64, u64, u64, u64) = (
    0x2345_6789_abcd_ef01,
    0x3456_789a_bcde_f012,
    0x4567_89ab_cdef_0123,
    0x5678_9abc_def0_1234,
);

/// Returns a deterministic `RandomState` build hasher seeded with constant values.
pub fn fixed_hasher() -> RandomState {
    RandomState::with_seeds(FIXED_SEEDS.0, FIXED_SEEDS.1, FIXED_SEEDS.2, FIXED_SEEDS.3)
}

/// A deterministic `HashSet` using constant seeds.
pub type FixedHashSet<T> = HashSet<T, RandomState>;

/// A deterministic `HashMap` using constant seeds.
pub type FixedHashMap<K, V> = HashMap<K, V, RandomState>;

/// Creates a new deterministic `FixedHashSet` with the given capacity.
pub fn new_fixed_hashset<T>(capacity: usize) -> FixedHashSet<T> {
    HashSet::with_capacity_and_hasher(capacity, fixed_hasher())
}

/// Creates a new deterministic `FixedHashMap` with the given capacity.
pub fn new_fixed_hashmap<K, V>(capacity: usize) -> FixedHashMap<K, V> {
    HashMap::with_capacity_and_hasher(capacity, fixed_hasher())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixed_hasher_order_stability_across_instances() {
        let mut m1 = new_fixed_hashmap(32);
        let mut m2 = new_fixed_hashmap(32);
        for i in 0..64u64 {
            m1.insert(i, i * 10);
            m2.insert(i, i * 10);
        }
        let order1: Vec<(u64, u64)> = m1.into_iter().collect();
        let order2: Vec<(u64, u64)> = m2.into_iter().collect();
        assert_eq!(order1, order2);

        let mut s1 = new_fixed_hashset(32);
        let mut s2 = new_fixed_hashset(32);
        for i in 0..64u64 {
            s1.insert(i);
            s2.insert(i);
        }
        let set_order1: Vec<u64> = s1.into_iter().collect();
        let set_order2: Vec<u64> = s2.into_iter().collect();
        assert_eq!(set_order1, set_order2);
    }
}
