//! # Modul: kv_lock.rs
//!
//! **Zweck:** Schlüsselbasierte Sperren zur Vermeidung von Write-Skews und Datenrennen.
//!
//! **Architektur:** Gehört zur Crate `contextra-engine` (Ring 3).
//! Eingehaltene Invarianten: Fail-Closed bei Fehlern, strikte Mandanten- und Indexisolation.

use tokio::sync::{Mutex, MutexGuard};

const KV_LOCK_SHARDS: usize = 16;

/// Shard-Index aus einem Hash: `hash % shard_count`, ohne den Hash vorab abzuschneiden.
/// Der Rest liegt unter `shard_count` und ist daher immer als `usize` darstellbar.
/// `shard_count == 0` wird von den Aufrufern ausgeschlossen (siehe `sorted_unique_shards`).
fn shard_of_hash(hash: u64, shard_count: usize) -> usize {
    let idx = hash.checked_rem(shard_count as u64).unwrap_or(0);
    usize::try_from(idx).unwrap_or(0)
}

// INV-HASHER-SEEDS: niemals randomisieren
const SEED_A: u64 = 0x9E37_79B9_7F4A_7C15;
const SEED_B: u64 = 0xBF58_476D_1CE4_E5B9;
const SEED_C: u64 = 0x94D0_49BB_1331_11EB;
const SEED_D: u64 = 0x2545_F491_4F6C_DD1D;

/// RAII guard holding a lock for a key shard.
pub(crate) struct KeyGuard<'a> {
    _guard: MutexGuard<'a, ()>,
}

// ANCHOR[contextra-engine:COL-KVK-023]
/// Dokumentation für `KvKeyLocks` im Rahmen der Collection- und Suchabstraktion.
pub(crate) struct KvKeyLocks {
    shards: [Mutex<()>; KV_LOCK_SHARDS],
    hasher: ahash::RandomState,
}

impl KvKeyLocks {
    // ANCHOR[contextra-engine:COL-NEW-029]
    /// Dokumentation für `new` im Rahmen der Collection- und Suchabstraktion.
    pub fn new() -> Self {
        // INV-HASHER-SEEDS: niemals randomisieren
        let hasher = ahash::RandomState::with_seeds(SEED_A, SEED_B, SEED_C, SEED_D);
        Self {
            shards: Default::default(),
            hasher,
        }
    }

    // ANCHOR[contextra-engine:COL-SHA-038]
    /// Dokumentation für `shard_idx` im Rahmen der Collection- und Suchabstraktion.
    pub fn shard_idx(&self, key: &str) -> usize {
        shard_of_hash(self.hasher.hash_one(key), KV_LOCK_SHARDS)
    }

    // ANCHOR[contextra-engine:COL-LOC-042]
    /// Dokumentation für `lock_shard` im Rahmen der Collection- und Suchabstraktion.
    pub async fn lock_shard<'a>(&'a self, idx: usize) -> KeyGuard<'a> {
        // allow: Index per Modulo auf KV_LOCK_SHARDS begrenzt, damit beweisbar in-bounds.
        #[allow(clippy::indexing_slicing)]
        let shard = &self.shards[idx % KV_LOCK_SHARDS];
        KeyGuard {
            _guard: shard.lock().await,
        }
    }

    // ANCHOR[contextra-engine:COL-LOC-047]
    /// Dokumentation für `lock_for` im Rahmen der Collection- und Suchabstraktion.
    pub async fn lock_for<'a>(&'a self, key: &str) -> KeyGuard<'a> {
        let idx = self.shard_idx(key);
        self.lock_shard(idx).await
    }

    // ANCHOR[contextra-engine:COL-TRY-053]
    /// Dokumentation für `try_lock_shard` im Rahmen der Collection- und Suchabstraktion.
    #[cfg(test)]
    pub fn try_lock_shard<'a>(&'a self, idx: usize) -> Option<KeyGuard<'a>> {
        self.shards[idx]
            .try_lock()
            .ok()
            .map(|guard| KeyGuard { _guard: guard })
    }

    // ANCHOR[contextra-engine:COL-TRY-061]
    /// Dokumentation für `try_lock_for` im Rahmen der Collection- und Suchabstraktion.
    #[cfg(test)]
    pub fn try_lock_for<'a>(&'a self, key: &str) -> Option<KeyGuard<'a>> {
        let idx = self.shard_idx(key);
        self.try_lock_shard(idx)
    }

    /// Locks multiple shards in ascending shard index order to prevent deadlocks across operations.
    /// Deduplicates by lock shard index to prevent self-deadlock when multiple keys map to the same shard.
    pub async fn lock_many_sorted<'a>(
        &'a self,
        keys: impl IntoIterator<Item = &'a str>,
    ) -> Vec<KeyGuard<'a>> {
        let shard_indices = sorted_unique_shards(keys, KV_LOCK_SHARDS, &self.hasher);

        let mut guards = Vec::with_capacity(shard_indices.len());
        for idx in shard_indices {
            guards.push(self.lock_shard(idx).await);
        }
        guards
    }
}

/// Pure, synchronous function to map string keys to unique shard indices in ascending order.
///
/// Deduplicates shard indices to prevent self-deadlock when multiple keys map to the same shard
/// and sorts indices in ascending order to prevent cross-operation deadlocks.
pub fn sorted_unique_shards<'a>(
    keys: impl IntoIterator<Item = &'a str>,
    shard_count: usize,
    hasher: &ahash::RandomState,
) -> Vec<usize> {
    if shard_count == 0 {
        return Vec::new();
    }
    let mut shard_indices: Vec<usize> = keys
        .into_iter()
        .map(|k| shard_of_hash(hasher.hash_one(k), shard_count))
        .collect();
    shard_indices.sort_unstable();
    shard_indices.dedup();
    shard_indices
}

impl Default for KvKeyLocks {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn test_prop_sorted_unique_shards_properties(
            keys in prop::collection::vec(".*", 0..100),
            shard_count in 1..64usize,
        ) {
            let hasher = ahash::RandomState::with_seeds(SEED_A, SEED_B, SEED_C, SEED_D);
            let str_keys: Vec<&str> = keys.iter().map(|s| s.as_str()).collect();

            let shards = sorted_unique_shards(str_keys.iter().copied(), shard_count, &hasher);

            // 1. Length <= shard_count
            prop_assert!(shards.len() <= shard_count);

            // 2. Strictly ascending (and thus no duplicates)
            for window in shards.windows(2) {
                prop_assert!(window[0] < window[1]);
            }

            // 3. Order independent: permuting input keys yields identical output
            let mut permuted_keys = str_keys.clone();
            permuted_keys.reverse();
            let permuted_shards = sorted_unique_shards(permuted_keys.iter().copied(), shard_count, &hasher);
            prop_assert_eq!(shards, permuted_shards);
        }
    }
}

#[allow(unexpected_cfgs)]
#[cfg(loom)]
mod loom_tests {
    use super::*;
    use loom::sync::Arc;
    use loom::sync::Mutex;
    use loom::thread;

    struct LoomKvKeyLocks {
        shards: Vec<Mutex<()>>,
        shard_count: usize,
        hasher: ahash::RandomState,
    }

    impl LoomKvKeyLocks {
        fn new(shard_count: usize) -> Self {
            let hasher = ahash::RandomState::with_seeds(SEED_A, SEED_B, SEED_C, SEED_D);
            let shards = (0..shard_count).map(|_| Mutex::new(())).collect();
            Self {
                shards,
                shard_count,
                hasher,
            }
        }

        fn acquire_multi_sorted(
            &self,
            keys: &[&str],
        ) -> contextra_types::Result<Vec<loom::sync::MutexGuard<'_, ()>>> {
            let shard_indices =
                sorted_unique_shards(keys.iter().copied(), self.shard_count, &self.hasher);
            let mut guards = Vec::with_capacity(shard_indices.len());
            for idx in shard_indices {
                let guard = self.shards[idx].lock().map_err(|_| {
                    contextra_types::ContextraError::Internal("Lock poisoned".to_string())
                })?;
                guards.push(guard);
            }
            Ok(guards)
        }
    }

    #[test]
    fn test_loom_multi_key_lock_deadlock_freedom() {
        loom::model(|| {
            let locks = Arc::new(LoomKvKeyLocks::new(4));

            let locks_t1 = Arc::clone(&locks);
            let t1 = thread::spawn(move || {
                let _guards = locks_t1
                    .acquire_multi_sorted(&["key_alpha", "key_beta"])
                    .expect("lock acquisition should succeed");
            });

            let locks_t2 = Arc::clone(&locks);
            let t2 = thread::spawn(move || {
                let _guards = locks_t2
                    .acquire_multi_sorted(&["key_beta", "key_alpha"])
                    .expect("lock acquisition should succeed");
            });

            t1.join().expect("thread 1 completes");
            t2.join().expect("thread 2 completes");
        });
    }

    #[test]
    fn test_loom_poisoned_mutex_returns_error() {
        loom::model(|| {
            let locks = Arc::new(LoomKvKeyLocks::new(4));

            let locks_poisoner = Arc::clone(&locks);
            let t_poisoner = thread::spawn(move || {
                let _guard = locks_poisoner.shards[0].lock().unwrap();
                panic!("Simulated panic to poison mutex shard 0");
            });

            let _ = t_poisoner.join(); // Ignore thread panic result

            // Now attempting acquire_multi_sorted for shard 0 must return ContextraError::Internal instead of panicking
            let res = locks.acquire_multi_sorted(&["key_0"]);
            assert!(
                matches!(res, Err(contextra_types::ContextraError::Internal(ref msg)) if msg == "Lock poisoned"),
                "Expected ContextraError::Internal('Lock poisoned'), got {:?}",
                res
            );
        });
    }
}

#[cfg(not(loom))]
#[cfg(test)]
mod non_loom_tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn test_multi_key_lock_deadlock_freedom_non_loom() {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();

        rt.block_on(async {
            let locks = Arc::new(KvKeyLocks::new());

            let locks_t1 = Arc::clone(&locks);
            let t1 = tokio::spawn(async move {
                let _guards = locks_t1.lock_many_sorted(["key_alpha", "key_beta"]).await;
            });

            let locks_t2 = Arc::clone(&locks);
            let t2 = tokio::spawn(async move {
                let _guards = locks_t2.lock_many_sorted(["key_beta", "key_alpha"]).await;
            });

            t1.await.unwrap();
            t2.await.unwrap();
        });
    }
}
